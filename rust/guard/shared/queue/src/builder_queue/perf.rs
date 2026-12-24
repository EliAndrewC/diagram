// THE PERFORMANCE TAG: is a task performance work, read by the facts, the policy and the readings alike. Its own module, below them
// all, so the facts name nothing above the policy.

use fancy_regex::Regex;

fn build(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// Is a task performance work, which is offered ahead of the ordinary? Its line carries the `[perf]` tag after its id, or it was filed
// with `make task-add ... PERF=1`, whose one mark is the checklist heading it writes into the task's plan section (`### T<n>
// Performance checklist`, the plan crate's `template::PERFORMANCE`; the task crate's test pins the two together). `title` is the line
// after the id, `plan` the feature's plan.md.
#[must_use]
pub fn performance(id: &str, title: &str, plan: &str) -> bool {
    // the heading as text first: a pattern built and run over the whole plan for every box costs the Stop hook a tenth of a second
    let heading = format!("### {id} Performance checklist");
    l7r_records::features::waits::perf_tagged(title)
        || (plan.contains(&heading)
            && build(&format!(r"(?m)^{}\b", fancy_regex::escape(&heading)))
                .is_match(plan)
                .unwrap_or(false))
}
