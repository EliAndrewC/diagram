// THE PERFORMANCE TAG (feature 451 FR-013; moved down from the set-down's readings by 499 T90): is a task performance work, read by
// the facts, the policy and the readings alike. Its own module, below them all, so the facts name nothing above the policy.

use std::sync::LazyLock;

use fancy_regex::Regex;

fn build(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// FR-013's tag: `[perf]` among the bracketed tags right after the id (`- [ ] T28 [P] [perf] ...`), never a `[perf]` the title quotes - T28's
// own line names "a [perf] tag" in its prose. A moved task's leading `(<feature> T<n>)` stands before the tags (461 T222: 462's
// `- [ ] T509 (451 T509) [perf] ...` and T22 read as no performance work); no other parenthesis does.
static PERF_TAG: LazyLock<Regex> =
    LazyLock::new(|| build(r"^(?:\(\d+ T\d+\) +)?(?:\[[^\]\n]*\] +)*\[perf\](?: |$)"));

// Is a task performance work (feature 451 FR-013, the GM 2026-11-20: "can we in general priotitize performance improvements going
// forward?")? Its line carries the `[perf]` tag after its id, or it was filed with `make task-add ... PERF=1`, whose one mark is the
// checklist heading it writes into the task's plan section (`### T<n> Performance checklist`, the plan crate's `template::PERFORMANCE`;
// the task crate's test pins the two together). `title` is the line after the id, `plan` the feature's plan.md.
#[must_use]
pub fn performance(id: &str, title: &str, plan: &str) -> bool {
    // the heading as text first (451 T102): a pattern built and run over the whole plan for every box cost the Stop hook 0.1 s of CPU
    // once its picker walked past a waiting T22, measured 2026-11-21 (a fixture copy of 451, the plan emptied: 0.01 s)
    let heading = format!("### {id} Performance checklist");
    PERF_TAG.is_match(title).unwrap_or(false)
        || (plan.contains(&heading)
            && build(&format!(r"(?m)^{}\b", fancy_regex::escape(&heading)))
                .is_match(plan)
                .unwrap_or(false))
}
