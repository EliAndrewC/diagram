// A plan read for its sections: each task's, and each block. It stands in the guards' crate because the guards read a plan too, in
// their own process, and the gate's crates can use a guard crate but not the reverse.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use fancy_regex::Regex;

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// A heading, its level and its title.
pub static HEAD: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^(#{2,4})\s+(.*)$"));
pub static TASK_ID: LazyLock<Regex> = LazyLock::new(|| re(r"\b([ST]\d+[a-z]?)\b"));
static ANY_HEAD: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^#{2,4}\s.*$"));

// `{task id: its section}`: every heading that names a task id, to where its section ends ([`end_of`]). A title that opens with
// the id is that task's own, and every one of its own headings counts; the first heading that only mentions the id stands for a
// task with none of its own.
#[must_use]
pub fn task_sections(plan: &str) -> BTreeMap<String, String> {
    ordered_sections(plan).into_iter().collect()
}

// The sections, each task that a heading mentions without being its own first, in the order of those headings, then the tasks that
// only their own headings name (`archive` moves them so).
#[must_use]
pub fn ordered_sections(plan: &str) -> Vec<(String, String)> {
    section_spans(plan)
        .into_iter()
        .map(|(t, spans)| (t, spans.iter().map(|(a, b)| &plan[*a..*b]).collect()))
        .collect()
}

// The places where a task's section stands in `plan`, as byte spans in document order, adjacent ones joined. A section whose own
// headings stand apart has one place for each run of them. Joined into one text it stands nowhere in the plan, so whoever puts a
// section back needs the places.
#[must_use]
pub fn section_places(plan: &str, task: &str) -> Vec<(usize, usize)> {
    let spans = section_spans(plan)
        .into_iter()
        .find(|(t, _)| t == task)
        .map(|(_, s)| s)
        .unwrap_or_default();
    let mut places: Vec<(usize, usize)> = Vec::new();
    for (a, b) in spans {
        match places.last_mut() {
            Some(last) if last.1 == a => last.1 = b,
            _ => places.push((a, b)),
        }
    }
    places
}

// Each heading that is one task's or a bundle's own, in document order: the ids it opens with, and its section's bytes, to the next heading at
// its level or above. A heading that only mentions a task is none.
#[must_use]
pub fn led_spans(plan: &str) -> Vec<(Vec<&str>, (usize, usize))> {
    let heads = heads(plan);
    let own = heads.iter().enumerate().map(|(i, (at, _, title))| {
        let ids = leading_tasks(title.trim());
        (ids, (*at, end_of(&heads, i, plan)))
    });
    own.filter(|(ids, _)| !ids.is_empty()).collect()
}

// Every heading of `plan`: where it starts, its level and its title.
fn heads(plan: &str) -> Vec<(usize, usize, &str)> {
    HEAD.captures_iter(plan)
        .map_while(Result::ok)
        .map(|c| {
            let at = c.get(0).map_or(0, |g| g.start());
            (
                at,
                c.get(1).map_or(0, |g| g.as_str().len()),
                c.get(2).map_or("", |g| g.as_str()),
            )
        })
        .collect()
}

// The level `make task-add` heads a task's section at.
// PROCESS: NONE
const TASK_LEVEL: usize = 3;

// Where the section of heading `i` of `heads` ends in `plan`: at the next heading at its level or above; or, for a task's section
// headed above [`TASK_LEVEL`] (`## S5 - ...`), at the next task-level heading that is the own heading of tasks its title does not
// name, else it takes in the section of every later task.
fn end_of(heads: &[(usize, usize, &str)], i: usize, plan: &str) -> usize {
    let (_, level, title) = heads[i];
    let task_headed = !leading_tasks(title.trim()).is_empty();
    let another = |next: &str| {
        let theirs = leading_tasks(next.trim());
        !theirs.is_empty() && !theirs.iter().any(|t| tasks_in(title).any(|m| m == *t))
    };
    heads[i + 1..]
        .iter()
        .find(|(_, lv, next)| *lv <= level || (*lv == TASK_LEVEL && task_headed && another(next)))
        .map_or(plan.len(), |(at, ..)| *at)
}

// Every heading of `plan` as (where it starts, its title, where its section ends): the one cut of a plan into sections.
#[must_use]
pub fn headed_spans(plan: &str) -> Vec<(usize, &str, usize)> {
    let heads = heads(plan);
    let spans = heads.iter().enumerate();
    spans
        .map(|(i, (at, _, title))| (*at, *title, end_of(&heads, i, plan)))
        .collect()
}

// [`ordered_sections`] as byte spans: a mentioned task's one heading, or each of a task's own headings not inside another.
fn section_spans(plan: &str) -> Vec<(String, Vec<(usize, usize)>)> {
    let heads = heads(plan);
    let (mut own, mut mentioned) = (Spans::default(), Spans::default());
    for (i, (at, _, title)) in heads.iter().enumerate() {
        let end = end_of(&heads, i, plan);
        let own_of = leading_tasks(title.trim());
        for t in tasks_in(title) {
            if own_of.contains(&t) {
                let spans = own.of(t);
                if !spans.iter().any(|(a, b)| a <= at && end <= *b) {
                    spans.push((*at, end));
                }
            } else {
                let spans = mentioned.of(t);
                if spans.is_empty() {
                    spans.push((*at, end));
                }
            }
        }
    }
    for (t, spans) in own.all {
        *mentioned.of(&t) = spans;
    }
    mentioned.all
}

// Each task's spans in the order the tasks came, and where each task stands in them: an archive has thousands of tasks, and to look through
// them all for each heading grows with the square of it.
#[derive(Default)]
struct Spans {
    all: Vec<(String, Vec<(usize, usize)>)>,
    place: std::collections::HashMap<String, usize>,
}

impl Spans {
    // The spans of `task`, empty at first.
    fn of(&mut self, task: &str) -> &mut Vec<(usize, usize)> {
        let at = self.place.get(task).copied().unwrap_or_else(|| {
            self.place.insert(task.to_owned(), self.all.len());
            self.all.push((task.to_owned(), Vec::new()));
            self.all.len() - 1
        });
        &mut self.all[at].1
    }
}

// The title, after the id, of the first heading that `make task-add` writes in a task's unfilled section
// (`plan::template::TEMPLATE`, whose test pins this copy): a heading `### <task> STUB_TITLE` stands only in a section nobody has
// written. The review-round guard reads it to count no round of a stub.
pub const STUB_TITLE: &str = "(<why: the finding or measurement that files it>)";

// The task id a title opens with, if it opens with one.
#[must_use]
pub fn leading_task(title: &str) -> Option<&str> {
    let own = title.strip_prefix(['S', 'T'])?;
    let digits = own.len() - own.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let mut after = own[digits..].chars();
    let first = after.next();
    let letter = first.is_some_and(|c| c.is_ascii_lowercase());
    let next = if letter { after.next() } else { first };
    let ends = digits > 0 && !next.is_some_and(in_word);
    ends.then(|| &title[..1 + digits + usize::from(letter)])
}

// Is `c` of a word, so that an id beside it is none?
fn in_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

// Every task id `title` names, in order, as [`TASK_ID`] finds them. By hand, as is [`leading_task`]: each is asked of every heading of a
// plan and its archive, some 33,000, and the pattern costs some 9,000 instructions a call however short the title (S2304).
fn tasks_in(title: &str) -> impl Iterator<Item = &str> {
    let could = title.match_indices(['S', 'T']).map(|(at, _)| at);
    let starts = could.filter(|at| !title[..*at].chars().next_back().is_some_and(in_word));
    starts.filter_map(|at| leading_task(&title[at..]))
}

// A bundle's heading: a list of task ids, then its marker - `(bundle)`, or the Decisions, Approach, part B or performance
// checklist heading of its section. A list followed by anything else (`## T<a>, T<b> - <a title>`) is none, and is its first
// task's own.
static BUNDLE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^([ST]\d+[a-z]?(?:,\s*[ST]\d+[a-z]?)+)\s+(?:\(bundle\)|Decisions\b|Approach\b|part B\b|Performance checklist\b)",
    )
});

// The tasks whose own heading `title` is: every id that a bundle lists, else the id it opens with, else none.
#[must_use]
pub fn leading_tasks(title: &str) -> Vec<&str> {
    let bundle = title.contains(',').then(|| BUNDLE.captures(title));
    let listed = bundle
        .and_then(|found| found.ok().flatten())
        .and_then(|c| c.get(1))
        .map(|m| m.as_str());
    match listed {
        Some(list) => list.split(',').map(str::trim).collect(),
        None => leading_task(title).into_iter().collect(),
    }
}

// The line of a section that names a task built inside it, at a line's start or as a list item: `Built here: T<n> - <what>`,
// `<what>` not empty, or the same with its label in bold, `- **Built here**: T<n> - <what>`, as a section that follows the
// template's bold fields writes it. A form not read here leaves the task with no host, and its tick is refused. The gate's plan
// crate and `make owed` both read it here, since `make owed` can build on no gate crate.
static BUILT_HERE: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?m)^(?:- )?(?:Built here|\*\*Built here\*\*): ([ST][0-9]+[a-z]?) - (\S[^\n]*)$")
});

// Each `Built here:` line of `section`: (its offset, the task it names, what was built).
#[must_use]
pub fn built_here(section: &str) -> Vec<(usize, String, String)> {
    BUILT_HERE
        .captures_iter(section)
        .map_while(Result::ok)
        .filter_map(|c| {
            Some((
                c.get(0)?.start(),
                c[1].to_owned(),
                c[2].trim_end().to_owned(),
            ))
        })
        .collect()
}

// (key, text, offset) of every block: each heading line to the next heading, and the text before the first as `preamble`.
#[must_use]
pub fn blocks(plan: &str) -> Vec<(String, String, usize)> {
    let heads: Vec<(usize, &str)> = ANY_HEAD
        .find_iter(plan)
        .map_while(Result::ok)
        .map(|m| (m.start(), m.as_str()))
        .collect();
    let first = heads.first().map_or(plan.len(), |(a, _)| *a);
    let mut out = vec![("preamble".to_owned(), plan[..first].to_owned(), 0)];
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for (i, (at, line)) in heads.iter().enumerate() {
        let end = heads.get(i + 1).map_or(plan.len(), |(a, _)| *a);
        let key = line.trim();
        let count = seen.entry(key).or_default();
        *count += 1;
        let shown = if *count == 1 {
            key.to_owned()
        } else {
            format!("{key}#{count}")
        };
        out.push((shown, plan[*at..end].to_owned(), *at));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{
        blocks, built_here, headed_spans, leading_task, leading_tasks, ordered_sections,
        section_places, task_sections, tasks_in, TASK_ID,
    };

    #[test]
    fn a_plan_reads_as_its_sections_and_blocks() {
        let plan = "# plan\n\n## T01 the bath\n\nbody\n\n### T01 notes\n\nmore\n\n## About T02 and T03\n\nx\n\n## T02 the well\n\ny\n\n## T01 again\n\nz\n\n## T03\n\n## T03\n";
        let sections = task_sections(plan);
        assert!(sections["T01"].contains("the bath"));
        assert!(sections["T01"].contains("### T01 notes") && sections["T01"].contains("T01 again"));
        assert_eq!(sections["T02"], "## T02 the well\n\ny\n\n");
        assert!(sections["T03"].starts_with("## T03"));
        assert_eq!(ordered_sections(plan).len(), 3);
        assert_eq!(leading_task(" T5a stuff".trim()), Some("T5a"));
        assert_eq!(leading_task("the T5"), None);
        let b = blocks(plan);
        assert_eq!((b[0].0.as_str(), b[0].2), ("preamble", 0));
        assert_eq!(b[1].0, "## T01 the bath");
        let keys: Vec<&str> = b.iter().map(|x| x.0.as_str()).collect();
        assert!(keys.contains(&"## T03") && keys.contains(&"## T03#2"));
        assert_eq!(blocks("no heads")[0].1, "no heads");
    }

    #[test]
    fn a_built_here_line_names_its_task_in_each_of_its_forms() {
        let section = "Built here: T5 - a\n- Built here: T6a - b \n- **Built here**: T7 - c\nso Built here: T8 - d\nBuilt here: T9 -\n";
        let got = built_here(section);
        assert_eq!(got[0], (0, "T5".to_owned(), "a".to_owned()));
        assert_eq!(got[1].2, "b");
        let ids: Vec<&str> = got.iter().map(|(_, t, _)| t.as_str()).collect();
        assert_eq!(ids, ["T5", "T6a", "T7"]);
    }

    // A task's section as the places it stands: one place where its headings stand together, one a run where they stand apart, the
    // mentioning heading for a task with no own heading, none for a task the plan does not name.
    #[test]
    fn a_section_reads_as_the_places_it_stands() {
        let plan = "# plan\n\n## T01 the bath\n\nbody\n\n### T01 Approach\n\nmore\n\n## About T02\n\nx\n\n## T03 the well\n\ny\n\n## T01 part B\n\nz\n";
        let at = |s: &str| plan.find(s).unwrap();
        let split = section_places(plan, "T01");
        let want = vec![
            (at("## T01 the bath"), at("## About")),
            (at("## T01 part B"), plan.len()),
        ];
        assert_eq!(split, want);
        let joined: String = split.iter().map(|(a, b)| &plan[*a..*b]).collect();
        let section = task_sections(plan)["T01"].clone();
        assert_eq!(joined, section);
        let whole = section_places(plan, "T03");
        let one = vec![(at("## T03"), at("## T01 part B"))];
        assert_eq!(whole, one);
        let mention = section_places(plan, "T02");
        let heading = vec![(at("## About T02"), at("## T03"))];
        assert_eq!(mention, heading);
        let none = section_places(plan, "T09");
        assert!(none.is_empty());
    }

    // A task's section headed `##` in place of `###` ends at the next task's own heading; its own headings, and those of a task its
    // title names, stay in it.
    #[test]
    fn a_task_headed_above_its_level_takes_in_no_later_task() {
        let plan = "## S1 - a fix\n\nx\n\n### S1 Approach\n\ny\n\n### Notes\n\n### S2 (why)\n\nBuilt here: S3 - z\n\n## T4, T5 - two\n\n### T5 Decisions\n\n### T6 next\n";
        let at = |s: &str| plan.find(s).unwrap();
        let sections = task_sections(plan);
        assert_eq!(sections["S1"], plan[..at("### S2")]);
        assert_eq!(sections["S2"], plan[at("### S2")..at("## T4")]);
        assert!(sections["T4"].contains("T5 Decisions") && !sections["T4"].contains("T6 next"));
        assert_eq!(headed_spans(plan)[0], (0, "S1 - a fix", at("### S2")));
    }

    // A bundle's headings, `### T<a>, T<b>, T<c> (bundle)` and its Approach, are owned by every task they list, so each reads the
    // one section byte for byte. A list heading without the marker (`## T<a>, T<b> - <a title>`) stays its first task's own.
    #[test]
    fn a_bundle_heading_is_each_listed_task_s_own() {
        let plan = "# plan\n\n### T05, T06, T07 (bundle)\n\nthe table\n\n### T05, T06, T07 Approach (checklist part A)\n\n1. x\n\n### T08 the next\n\ny\n";
        let sections = task_sections(plan);
        let want = plan[plan.find("### T05").unwrap()..plan.find("### T08").unwrap()].to_owned();
        assert_eq!(sections["T05"], want);
        assert_eq!(sections["T06"], want);
        assert_eq!(sections["T07"], want);
        let members = leading_tasks("T05, T06, T07 (bundle)");
        assert_eq!(members, ["T05", "T06", "T07"]);
        let approach = leading_tasks("T05, T06 Approach (checklist part A)");
        assert_eq!(approach, ["T05", "T06"]);
        let decisions = leading_tasks("T05, T06 Decisions");
        assert_eq!(decisions, ["T05", "T06"]);
        let old = "# plan\n\n## T17, T16, T27 - three claims\n\nx\n\n## T16 its own\n\ny\n";
        let old_sections = task_sections(old);
        assert_eq!(old_sections["T16"], "## T16 its own\n\ny\n");
        assert!(old_sections["T17"].starts_with("## T17, T16"));
        let not = leading_tasks("T17, T16, T27 - three claims");
        assert_eq!(not, ["T17"]);
        let none = leading_tasks("the T5");
        assert!(none.is_empty());
    }

    // Would catch the ids read by hand told apart from those the pattern reads: a letter too many, a word on either side, one at the end.
    #[test]
    fn the_ids_of_a_title_are_those_the_pattern_finds() {
        for title in [
            "T05, S12a and T7",
            "S2304 Approach",
            "ST5 T5b_ T5bc T S Tx xT5 T5\u{e9} \u{e9}T5 -T5-",
            "T12ab",
            "TT5 S5S6",
            "",
        ] {
            let found = TASK_ID.find_iter(title).map_while(Result::ok);
            let found: Vec<(usize, &str)> = found.map(|m| (m.start(), m.as_str())).collect();
            let ids: Vec<&str> = found.iter().map(|(_, id)| *id).collect();
            assert_eq!(tasks_in(title).collect::<Vec<_>>(), ids, "{title}");
            let first = found.first().filter(|(at, _)| *at == 0);
            assert_eq!(leading_task(title), first.map(|(_, id)| *id), "{title}");
        }
    }
}
