// Where a plan's sections stand in it, found by their opening lines: a search for each section from the plan's start reads the whole text
// before it, and the standalone home's plan is every one of its task files as one text.

use std::collections::HashMap;

// Each line of a plan that opens with `#`, and the offsets it stands at, in order.
pub(super) struct Places<'p> {
    plan: &'p str,
    heads: HashMap<&'p str, Vec<usize>>,
}

impl<'p> Places<'p> {
    pub(super) fn of(plan: &'p str) -> Self {
        let mut heads: HashMap<&str, Vec<usize>> = HashMap::new();
        let mut at = 0;
        for line in plan.split_inclusive('\n') {
            if line.starts_with('#') {
                heads.entry(first_line(line)).or_default().push(at);
            }
            at += line.len();
        }
        Self { plan, heads }
    }

    // The span of `section` in the plan: the first place its opening line heads the whole of it. A section whose headings stand apart is
    // in no one piece, and has none.
    pub(super) fn span_of(&self, section: &str) -> Option<(usize, usize)> {
        self.heads
            .get(first_line(section))?
            .iter()
            .find(|at| self.plan[**at..].starts_with(section))
            .map(|at| (*at, *at + section.len()))
    }
}

fn first_line(text: &str) -> &str {
    text.split('\n').next().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::super::super::sections::task_sections;
    use super::Places;

    // It would catch a section placed at another's heading, or one in two pieces given a place.
    #[test]
    fn a_section_is_placed_where_a_search_of_the_whole_plan_finds_it() {
        let plan = "# Plan\n\nwords of ### T1 (one)\n\n### T1 (one)\n\nfirst\n\n### T2 (two)\n\nsecond\n\n### T1 again\n\nmore\n\n\
                    ### T3 (three)\n\n#### T3 Approach\n\nthird\n\n### T4 (four) \u{2192}\n\nlast";
        let places = Places::of(plan);
        let sections = task_sections(plan);
        assert_eq!(sections.len(), 4);
        for section in sections.values() {
            let searched = plan
                .find(section.as_str())
                .map(|at| (at, at + section.len()));
            assert_eq!(places.span_of(section), searched);
        }
        assert_eq!(places.span_of(&sections["T1"]), None);
        assert_eq!(places.span_of("### T9 (absent)\n"), None);
    }

    // It would catch the first of two like headings taken for the section, whatever stands below it.
    #[test]
    fn a_repeated_heading_is_told_by_what_stands_below_it() {
        let plan = "### T1 (one)\n\nfirst\n\n### T1 (one)\n\nsecond\n";
        let at = plan.rfind("###").unwrap();
        let places = Places::of(plan);
        assert_eq!(places.span_of(&plan[at..]), Some((at, plan.len())));
        assert_eq!(places.span_of("### T1 (one)\n"), Some((0, 13)));
    }
}
