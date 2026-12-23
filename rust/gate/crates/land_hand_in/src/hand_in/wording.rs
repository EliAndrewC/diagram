// Asks at the hand-in what the tick would refuse later. Two kinds of task owe no plan review for what their section says: one that
// declares `**Wording only.**`, which may change only its records and a glossary entry, and one with a filing checklist, which may
// change no code. Each is refused where its work changed any other file, or where it has no start for the tick to read its commits
// from. The check is the tick's (`l7r_gate_task_tick::wording`), with the tree's changed paths against the base in place of the task's
// commits.
//
// It is asked at `staged` alone. There no first pass is asked, so only the lane's tick would refuse the work, once it is on `staging`.
// At the other bases the first pass asks the tick's own refusal.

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
    if let Ok((0, text)) = super::super::unfinished::git(tree, &["diff", "--name-only", base]) {
        out.extend(text.lines().filter(|l| !l.is_empty()).map(str::to_owned));
    }
    for new in l7r_base::untracked::under(tree, &[]) {
        if !out.contains(&new) {
            out.push(new);
        }
    }
    out
}

// Each task's refusal of the hand-in, its feature's spec directory `d` read in the applied tree. A check that cannot answer refuses
// too, and never clears.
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
