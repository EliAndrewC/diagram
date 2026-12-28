// Asks at the hand-in what the tick would refuse later. Two kinds of task owe no plan review for what their section says: one that
// declares `**Wording only.**`, which may change only the specs, a saved measurement and a glossary entry, and one with a filing
// checklist, which may change no code. Each is refused where its work changed any other file. The check is the tick's
// (`l7r_gate_task_tick::wording`), with the tree's changed paths against the base in place of the task's commits.
//
// A hand-in is not asked the landing's first pass, so without this only the lane's tick would refuse the work, once it is on `staging`.

use l7r_os::plan_text::task_sections;
use l7r_records::features::archive::plan_parts;

use super::Asked;

// The tree's changed paths against `base`: tracked (index and work tree) and untracked, the order git gives them, a name that
// is not ASCII as it stands and not quoted.
pub fn changed(asked: &Asked) -> Vec<String> {
    against(asked.tree, asked.base)
}

// [`changed`] of a tree and a base alone.
pub fn against(tree: &std::path::Path, base: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let asked = ["-c", "core.quotePath=false", "diff", "--name-only", base];
    if let Ok((0, text)) = super::super::unfinished::git(tree, &asked) {
        out.extend(text.lines().filter(|l| !l.is_empty()).map(str::to_owned));
    }
    for new in l7r_base::untracked::under(tree, &[]) {
        if !out.contains(&new) {
            out.push(new);
        }
    }
    out
}

// Each task's refusal of the hand-in, its feature's spec directory `d` read in the applied tree.
pub fn refusals(asked: &Asked, d: &std::path::Path) -> Vec<String> {
    let mut sections = task_sections(&plan_parts::full(d));
    let paths = changed(asked);
    asked
        .tasks
        .iter()
        .filter_map(|task| {
            let section = sections.remove(task.as_str());
            let why = l7r_gate_task_tick::wording::hand_in_refusal(
                asked.tree,
                d,
                task,
                section.as_deref(),
                &paths,
            );
            Some(why).filter(|w| !w.is_empty())
        })
        .collect()
}
