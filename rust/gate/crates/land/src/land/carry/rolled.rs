// A BOX ONE SIDE ROLLED OVER INTO A PART IS NO REMOVAL (494 T96): a filing that grows a feature's tasks.md past the md-size bar
// rolls its open boxes into `tasks/<n>-...md` (477 T330), so tasks.md lacks them on that side while they stand open in a part. The
// tick's rule ([`super::settled`]) read that as a removal, and an edit of the box on the other side - a finding folded under it
// (477 T26) - as work the removal would lose, and stopped. Here, before the merge: a box the base's tasks.md holds, one side's
// tasks.md lacks and its parts hold open, and the other side's tasks.md holds edited and open, is put back to the base's words on
// the editing side, so the merge drops it from tasks.md as the roll did, and the edit is carried to the part it now stands in
// ([`laid`]). A box truly ticked or withdrawn stands in no part of its side, so it is not read here and stops as before.
//
// WHY: on 2026-12-19 snapshot check-3272 (6795aac553) ran green in 16.3 min and was not promoted - its merge with develop
// (d160f62c1e) refused 494 T83 for its folded note, where develop's filing of 494 T95 (a453e7aebc) had rolled T83, note and all,
// into `tasks/09-t76-to-t89.md` while the snapshot ran.

// A box's edit on one side, owed to the part the other side rolled the box into.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::land) struct Moved {
    pub task: String,
    pub base: String,
    pub edit: String,
}

// The block of task `task` in `text` - its box line and the indented lines under it - or none.
fn block_of<'a>(text: &'a str, task: &str) -> Option<&'a str> {
    let mut at = 0;
    let mut start = None;
    for line in text.split_inclusive('\n') {
        match start {
            None if super::settled::id(line) == Some(task) => start = Some(at),
            Some(_) if !line.starts_with([' ', '\t']) || line.trim().is_empty() => break,
            _ => {}
        }
        at += line.len();
    }
    start.map(|s| &text[s..at])
}

// The task ids of the boxes in `text`, in order.
fn ids(text: &str) -> Vec<&str> {
    text.lines().filter_map(super::settled::id).collect()
}

// The three tasks.md sides - base, ours, theirs - with each box one side rolled into its `parts` (ours' and theirs', each the parts'
// texts joined) and the other side edited open put back to the base's words on the editing side; and each such edit (the module's
// doc).
pub(in crate::land) fn unrolled(sides: [&str; 3], parts: [&str; 2]) -> ([String; 3], Vec<Moved>) {
    let mut out = sides.map(str::to_owned);
    let mut moved = Vec::new();
    let boxes = ids(sides[0])
        .into_iter()
        .filter_map(|t| Some((t, block_of(sides[0], t)?)));
    for (task, base) in boxes {
        for (x, y) in [(1, 2), (2, 1)] {
            let rolled = block_of(sides[x], task).is_none()
                && block_of(parts[x - 1], task).is_some_and(|b| b.starts_with("- [ ] "));
            let edit = block_of(sides[y], task).filter(|e| *e != base && e.starts_with("- [ ] "));
            if let (true, Some(edit)) = (rolled, edit) {
                out[y] = out[y].replacen(edit, base, 1);
                moved.push(Moved {
                    task: task.to_owned(),
                    base: base.to_owned(),
                    edit: edit.to_owned(),
                });
            }
        }
    }
    (out, moved)
}

// The part `part` with `moved`'s edit laid where it holds the box in the base's words: none where it holds no such box or the edit
// already (the roll took the edit with it); why not where it holds the box in a third form, both sides having changed it.
pub(in crate::land) fn laid(part: &str, moved: &Moved) -> Result<Option<String>, String> {
    match block_of(part, &moved.task) {
        None => Ok(None),
        Some(b) if b == moved.edit => Ok(None),
        Some(b) if b == moved.base => Ok(Some(part.replacen(b, &moved.edit, 1))),
        Some(b) => Err(format!(
            "both sides changed one task's block differently, one in a rolled-over part: {}",
            b.lines().next().unwrap_or("")
        )),
    }
}

#[cfg(test)]
mod tests;
