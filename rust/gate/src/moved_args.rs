// MAKE'S TASK ARGUMENTS READ THROUGH THE TASK MAP (489 T06, plan D10 (b), spec FR-005): a command naming a task by `F=` and `T=`
// - the tick, `task-start`, `task-unstart`, `task-withdraw`, `task-tag`, `builder-brief`, `builder-tree take`, the hand-in (`land
// --hand-in`, `make builder-done`), `plan section` and `plan decide` - names a task moved out of a closing feature (`make
// task-move`, 489 T05) by its old reference, and is run on the task it moved to, resolved once here where the binary reads its
// arguments, before any command looks a directory up (`l7r_records::features::moved::resolve_args`). WHY: after 477's and 485's
// close their directories are read by no live work (FR-008); a session or a brief written before the move still says `F=477
// T=T241`. The command's reply says what it read.

use std::path::Path;

use l7r_records::features::moved;

// Where each command takes its feature and its tasks among its words (the verb first): `(feature, tasks)`.
fn places(args: &[String]) -> Option<(usize, usize)> {
    let word = |i: usize| args.get(i).map_or("", String::as_str);
    match (word(0), word(1)) {
        ("tick", w) if w.starts_with("--") => None,
        ("tick" | "task-start" | "task-unstart" | "task-withdraw" | "task-tag", _) => Some((1, 2)),
        ("builder-brief", _) => Some((2, 1)),
        ("builder-tree", "take") | ("land", "--hand-in") => Some((3, 2)),
        ("plan", "section" | "decide" | "record-task") => Some((2, 3)),
        _ => None,
    }
}

// `args` with a moved task's feature and tasks read where they stand now by the map under `root`, and the line saying so; `None`
// where the command takes no task, or nothing it names moved.
#[must_use]
pub fn resolved(args: &[String], root: &Path) -> Option<(Vec<String>, String)> {
    let (f, t) = places(args)?;
    let (feature, tasks) = (args.get(f)?, args.get(t)?);
    let (to_feature, to_tasks) = moved::resolve_args(root, feature, tasks)?;
    let said = format!(
        "{}: F={feature} T={tasks} moved ({}): read as F={to_feature} T={to_tasks}\n",
        args[0],
        moved::MAP
    );
    let mut out = args.to_vec();
    out[f] = to_feature;
    out[t] = to_tasks;
    Some((out, said))
}

#[cfg(test)]
mod tests;
