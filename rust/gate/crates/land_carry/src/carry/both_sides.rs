// Both sides' added lines kept: the blocks each added at one place, the clone's first, and git's own merge of three files.

use super::*;

// A line both sides may add at one place of a tasks.md and keep: a list line (an Occasions line, a task's line), its continuation,
// or a blank.
pub(super) fn listed(line: &str) -> bool {
    line.starts_with("- ") || line.starts_with([' ', '\t']) || line.trim().is_empty()
}

// The kind of file whose added lines are kept from both sides, which decides what each side may add at one place.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    // `specs/open/features/*/tasks.md`: list lines, each with its continuation lines - an Occasions line, a task's box with its research line.
    Tasks,
    // `specs/open/features/*/request.md`: whole `## ` sections, each a dated section of the GM's words.
    Request,
}

// One side's added lines as its blocks: in a tasks.md a list line with its continuation lines (a blank its own block), in a
// request.md a `## ` heading with the lines under it.
pub(super) fn blocks(lines: &[&str], kind: Kind) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in lines {
        let opens = match kind {
            Kind::Tasks => line.starts_with("- ") || line.trim().is_empty(),
            Kind::Request => line.starts_with("## "),
        };
        match out.last_mut() {
            Some(last) if !opens => last.push_str(line),
            _ => out.push((*line).to_owned()),
        }
    }
    out
}

// A block's first line.
pub(super) fn head(block: &str) -> &str {
    block.split_inclusive('\n').next().unwrap_or("")
}

// One conflicting hunk both sides only added to, with both kept: ours, then the blocks of theirs that ours lacks - or why it is left
// to a hand.
//
// It works by block and never by line: two filed boxes have the same `      research: rendering` line under them, and dropping theirs'
// lines that ours holds too would leave the second box without it. A block of theirs is dropped where ours has it whole, and in a
// tasks.md also where theirs is the bare list line of a block ours has. One list line with different lines under it on each side
// stops, as one heading of a request over different words does: that is a choice between the sides, not an addition. A request's
// sections stand a blank line apart.
pub(super) fn both(ours: &[&str], theirs: &[&str], kind: Kind) -> Result<String, String> {
    for side in [ours, theirs] {
        let odd = match kind {
            Kind::Tasks => side
                .iter()
                .find(|l| !listed(l))
                .map(|l| ("line", "list line", l)),
            // a side opens with a section's heading, so what it added is whole sections and nothing of another's
            Kind::Request => side
                .iter()
                .find(|l| !l.trim().is_empty())
                .filter(|l| !l.starts_with("## "))
                .map(|l| ("block", "`## ` section", l)),
        };
        if let Some((what, wanted, line)) = odd {
            return Err(format!(
                "an added {what} that is no {wanted}: {}",
                line.trim_end()
            ));
        }
    }
    let held = blocks(ours, kind);
    let mut out: String = ours.concat();
    for block in blocks(theirs, kind) {
        let same_line = held.iter().any(|h| head(h) == head(&block));
        // ours has it whole, or has the list line theirs adds bare
        if held.contains(&block) || (kind == Kind::Tasks && same_line && block == head(&block)) {
            continue;
        }
        // one list line with different lines under it on each side, or one heading over different words, is a choice between them
        if same_line && !head(&block).trim().is_empty() {
            return Err(match kind {
                Kind::Tasks => format!(
                    "both sides added one list line with different lines under it: {}",
                    head(&block).trim_end()
                ),
                Kind::Request => format!(
                    "both sides added one section, differently: {}",
                    head(&block).trim_end()
                ),
            });
        }
        if kind == Kind::Request && !block.trim().is_empty() && !out.ends_with("\n\n") {
            out.push('\n');
        }
        out += &block;
    }
    Ok(out)
}

// Why a hunk both sides changed is left to a hand.
pub(super) const CHANGED: &str = "a hunk both sides changed, not only added to";

// A diff3 merge (`git merge-file -p --diff3`) with every conflict resolved by keeping both sides ([`both`]), or why not: a hunk with
// base lines between its sides, which both changed, that the tick's rule ([`settled`], for a tasks.md alone) does not settle, or a side
// that added what `kind` does not keep.
pub(super) fn keep_both(merged: &str, kind: Kind) -> Result<String, String> {
    let mut out = String::new();
    // 0 outside a conflict, 1 in ours, 2 in the base, 3 in theirs
    let mut part = 0;
    let (mut ours, mut base, mut theirs): (Vec<&str>, Vec<&str>, Vec<&str>) =
        (Vec::new(), Vec::new(), Vec::new());
    for line in merged.split_inclusive('\n') {
        match (part, line.get(..7)) {
            (0, Some("<<<<<<<")) => part = 1,
            (1, Some("|||||||")) => part = 2,
            (2, Some("=======")) => part = 3,
            (3, Some(">>>>>>>")) => {
                part = 0;
                // a hunk with base lines reaches here in a tasks.md alone, and only the tick's rule may settle it
                out += &if base.is_empty() {
                    both(&ours, &theirs, kind)?
                } else {
                    settled::merged(&ours, &base, &theirs)?
                };
                ours.clear();
                base.clear();
                theirs.clear();
            }
            (0, _) => out += line,
            (1, _) => ours.push(line),
            (2, _) if kind == Kind::Tasks => base.push(line),
            (2, _) => return Err(CHANGED.to_owned()),
            (_, _) => theirs.push(line),
        }
    }
    Ok(out)
}

// `git merge-file -p --diff3` of three files, ours first: the merge with its conflicts marked.
pub(super) fn merge_file(root: &Path, files: &[String]) -> Result<String, String> {
    let args = [
        "merge-file",
        "-p",
        "--diff3",
        &files[1],
        &files[0],
        &files[2],
    ];
    Ok(git(root, &args)?.1)
}
