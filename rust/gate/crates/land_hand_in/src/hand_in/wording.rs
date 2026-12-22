// A WORDING-ONLY SECTION ASKED AT THE HAND-IN ONTO `staging` (483 T49): the tick's wording check (`l7r_gate_task_tick::wording`, 385
// D138) asked of each task whose plan section declares `**Wording only.**`, the tree's changed paths against the base read in place
// of the commits since its `make task-start` - a path beyond the feature's records and a glossary entry, or no start for the tick
// to read its commits from, refuses it, nothing committed. WHY: at `staged` no first pass is asked (462 T592), so 483 T47's hand-in
// (6db4007da4, five history entries under `docs/process/`) went onto `staging` and only the lane's tick refused it, ejected at
// lane-427 as repair r466 (2026-12-12). Asked at `staged` alone: at the other bases the first pass asks the tick's own refusal.

use l7r_base::plan_text::task_sections;
use l7r_records::features::archive::plan_parts;

use super::Asked;

// The tree's changed paths against `base`: tracked (index and work tree) and untracked, the order git gives them.
pub fn changed(asked: &Asked) -> Vec<String> {
    against(asked.tree, asked.base)
}

// [`changed`] of a tree and a base alone.
pub fn against(tree: &std::path::Path, base: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for args in [
        &["diff", "--name-only", base][..],
        &["ls-files", "--others", "--exclude-standard"][..],
    ] {
        if let Ok((0, text)) = super::super::unfinished::git(tree, args) {
            for line in text.lines().filter(|l| !l.is_empty()) {
                if !out.iter().any(|o| o == line) {
                    out.push(line.to_owned());
                }
            }
        }
    }
    out
}

// Each task's refusal of the hand-in in the feature's spec directory `d` of the applied tree; a check that cannot say is a
// refusal too, never a clear.
pub fn refusals(asked: &Asked, d: &std::path::Path) -> Vec<String> {
    let mut sections = task_sections(&plan_parts::full(d));
    let paths = changed(asked);
    asked
        .tasks
        .iter()
        .filter_map(|task| {
            let section = sections.remove(task.as_str());
            match l7r_gate_task_tick::wording::hand_in_refusal(
                asked.tree,
                d,
                task,
                section.as_deref(),
                &paths,
            ) {
                Ok(why) => Some(why).filter(|w| !w.is_empty()),
                Err(why) => Some(format!(
                    "{task}'s wording-only check could not be asked: {why}"
                )),
            }
        })
        .collect()
}
