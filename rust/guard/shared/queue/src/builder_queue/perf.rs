// THE PERFORMANCE TAG: is a task performance work, read by the facts, the policy and the readings alike. Its own module, below them
// all, so the facts name nothing above the policy.

use std::sync::LazyLock;

use fancy_regex::Regex;

fn build(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// The tag: `[perf]` among the bracketed tags right after the id (`- [ ] T28 [P] [perf] ...`), never a `[perf]` the title quotes. A moved
// task's leading `(<feature> T<n>)` stands before the tags (`- [ ] T509 (451 T509) [perf] ...`); no other parenthesis does.
static PERF_TAG: LazyLock<Regex> =
    LazyLock::new(|| build(r"^(?:\(\d+ T\d+\) +)?(?:\[[^\]\n]*\] +)*\[perf\](?: |$)"));

// Is a task performance work, which is offered ahead of the ordinary? Its line carries the `[perf]` tag after its id, or it was filed
// with `make task-add ... PERF=1`, whose one mark is the checklist heading it writes into the task's plan section (`### T<n>
// Performance checklist`, the plan crate's `template::PERFORMANCE`; the task crate's test pins the two together). `title` is the line
// after the id, `plan` the feature's plan.md.
#[must_use]
pub fn performance(id: &str, title: &str, plan: &str) -> bool {
    // the heading as text first: a pattern built and run over the whole plan for every box costs the Stop hook a tenth of a second
    let heading = format!("### {id} Performance checklist");
    PERF_TAG.is_match(title).unwrap_or(false)
        || (plan.contains(&heading)
            && build(&format!(r"(?m)^{}\b", fancy_regex::escape(&heading)))
                .is_match(plan)
                .unwrap_or(false))
}
