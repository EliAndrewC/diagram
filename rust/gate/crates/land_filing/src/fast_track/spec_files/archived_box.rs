// A task's box left out of a merged tasks.md where the merged archive holds the task. The union and the archive's rule each settle
// their own files. Where the merge base lacks the box - filed and ticked on one line of commits, the same tick archived on the
// other - the box is one side's addition and the archive part the other's, so both are laid and spec-lint refuses every tree
// started there. 97e8c879e7 put 519 T40 on `develop` so.
//
// So the merged tree's files are read together, after every other rule. A task id on two task lines there, and of neither side, is this
// merge's doubling, and one copy stands: the archive's, else the one in a rolled-over part of tasks.md. The later copy is left out:
//
// - Beside the archive's copy, whatever its mark or the lines under it, as the tick's rule has it (`carry/settled.rs`: a removal
//   wins). It stops where the two boxes' own lines differ past the mark, since two tasks may have taken one id, and where a finding
//   folded under the box is not in the archive's copy.
// - Beside a part's copy, where the two blocks are the same. It stops where they differ, a choice between the sides.
//
// An id that a side already holds twice is not this merge's, and stands (spec-lint and `taken_ids::introduced` name it). A part left
// with no box is dropped by the next tick (`tasks_parts::tidy`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use l7r_gate_plan::plan::folded::FOLDED;
use l7r_records::features::tasks::{all_text_at, done_text_at, id_key, line_id, taken};

use super::super::super::carry::{once, tasks_md};
use super::super::super::unfinished::{git, lines};
use super::{file, written};

// The features whose files under `specs/` differ between `side` and `of`: each one's name and its directory's path, `/` at its end.
fn features(tree: &Path, side: &str, of: &str) -> Result<BTreeSet<(String, String)>, String> {
    let args = [
        "diff",
        "--no-renames",
        "--name-only",
        side,
        of,
        "--",
        "specs/",
    ];
    let (_, out) = git(tree, &args)?;
    Ok(lines(&out)
        .iter()
        .filter_map(|p| {
            let (name, rest) = l7r_gate_core::spec_dir::feature_of(p)?;
            Some((name.to_owned(), p.strip_suffix(rest)?.to_owned()))
        })
        .collect())
}

// The ids on two task lines of feature `name` in `of` and of neither side, keyed by [`id_key`].
fn doubled(tree: &Path, sides: [&str; 2], of: &str, name: &str) -> BTreeSet<String> {
    let twice = |at: &str| -> BTreeSet<String> {
        taken(&all_text_at(tree, at, name))
            .iter()
            .map(|id| id_key(id))
            .collect()
    };
    let mut ids = twice(of);
    if !ids.is_empty() {
        for side in sides {
            let own = twice(side);
            ids.retain(|id| !own.contains(id));
        }
    }
    ids
}

// `text`'s blocks of the tasks `ids`, by id, the first of each.
fn held(text: &str, ids: &BTreeSet<String>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for unit in once::units(text) {
        if let Some(id) = line_id(&unit).map(id_key).filter(|id| ids.contains(id)) {
            out.entry(id).or_insert(unit);
        }
    }
    out
}

// A block's own line without its mark, `- [ ] ` or `- [x] `.
fn words(block: &str) -> &str {
    let line = block.lines().next().unwrap_or_default().trim_end();
    line.split_once("] ").map_or(line, |(_, words)| words)
}

// Why `block` is not left out beside the archive's copy `kept`, none where it is.
fn beside_archived(block: &str, kept: &str) -> Option<String> {
    if words(block) != words(kept) {
        return Some("the archive holds the id with other words - two tasks may have taken it: keep one, file the other anew".to_owned());
    }
    block
        .lines()
        .find(|l| l.starts_with(FOLDED) && !kept.lines().any(|k| k == *l))
        .map(|note| format!("a finding folded under the box is not in the archive's copy, and would be lost: {}", note.trim()))
}

// Why `block` is not left out beside a part's copy `kept`, none where it is.
fn beside_part(block: &str, kept: &str) -> Option<String> {
    (block.trim_end() != kept.trim_end())
        .then(|| "a rolled-over part holds it with other words - keep one".to_owned())
}

// The merged tree `of` with each box this merge of `sides` laid beside its archived or rolled-over copy left out - or the path and why
// both copies were left (the file's opening comment).
pub(super) fn once_filed(tree: &Path, sides: [&str; 2], of: &str) -> Result<String, String> {
    let [a, b] = [features(tree, sides[0], of)?, features(tree, sides[1], of)?];
    let mut files = Vec::new();
    for (name, dir) in a.intersection(&b) {
        let ids = doubled(tree, sides, of, name);
        if ids.is_empty() {
            continue;
        }
        let archived = held(&done_text_at(tree, of, name), &ids);
        let mut rolled: BTreeMap<String, String> = BTreeMap::new();
        let (parts, main) = (format!("{dir}tasks/"), format!("{dir}tasks.md"));
        let args = ["ls-tree", "-r", "--name-only", of, "--", &parts, &main];
        // `tasks/` sorts after `tasks.md`, and a part's copy is the one kept
        for path in lines(&git(tree, &args)?.1)
            .into_iter()
            .rev()
            .filter(|p| tasks_md(p))
        {
            let (mode, text) = file(tree, of, &path)?;
            let mut out = String::new();
            for unit in once::units(&text) {
                let id = line_id(&unit).map(id_key).filter(|id| ids.contains(id));
                let why = match &id {
                    Some(id) if archived.contains_key(id) => beside_archived(&unit, &archived[id]),
                    Some(id) if rolled.contains_key(id) => beside_part(&unit, &rolled[id]),
                    _ => {
                        out += &unit;
                        rolled.extend(id.map(|id| (id, unit)));
                        continue;
                    }
                };
                if let Some(why) = why {
                    let said = unit.lines().next().unwrap_or_default();
                    return Err(format!("{path} ({why}: {said})"));
                }
            }
            if out != text {
                files.push((mode, path, out));
            }
        }
    }
    if files.is_empty() {
        return Ok(of.to_owned());
    }
    written(tree, of, &files, &[])
}
