// THE PERFORMANCE TAG: is a task performance work, read by the facts, the policy and the readings alike. Its own module, below them
// all, so the facts name nothing above the policy.

use fancy_regex::Regex;

fn build(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// The lines of `plan` that [`performance`] reads, the checklist headings: a caller that asks it of many tasks gives it these, or each asks a
// whole plan again, megabytes for the standalone tasks' one (0.46 s of a ranking, 2026-12-25).
#[must_use]
pub fn headings(plan: &str) -> String {
    plan.lines()
        .filter(|l| l.starts_with("### ") && l.contains(" Performance checklist"))
        .flat_map(|l| [l, "\n"])
        .collect()
}

// Is a task performance work, which is offered ahead of the ordinary? Its line carries the `[perf]` tag after its id, as
// `make task-add ... PERF=1` writes it, or its plan section holds the heading that PERF=1 left as its one mark before it wrote the tag
// (`### T<n> Performance checklist`, the plan crate's `template::PERFORMANCE_WAS`): tasks filed then are open still. `title` is the line
// after the id, `plan` the feature's plan.md.
#[must_use]
pub fn performance(id: &str, title: &str, plan: &str) -> bool {
    // the heading as text first: a pattern built and run over the whole plan for every box costs the Stop hook a tenth of a second
    let heading = format!("### {id} Performance checklist");
    karo_records::features::waits::perf_tagged(title)
        || (plan.contains(&heading)
            && build(&format!(r"(?m)^{}\b", fancy_regex::escape(&heading)))
                .is_match(plan)
                .unwrap_or(false))
}
