// Finishes a merge of main that stopped on a feature's archive, by the archive's merge rule (`karo_records::features::archive::merge`).
// It serves the merges of main that git runs by itself: the pulls of `scripts/sync-with-main.sh`, the merge of main in
// `scripts/land-tooling.sh`, and the lane's bringing of a batch onto main (`onto_main`). `karo-gate land --merge-archive`, run in the
// stopped tree, resolves and stages each archive index and note and each plan.md ([`by_section`]), and commits the merge where nothing
// else is unmerged. A merge made by the taking's rules or a carry resolves the archive inside `carry::resolve_all` instead.
//
// It is a step after the merge and not a merge driver, because a driver sees one file, while the rule renames the part files of the
// stopped side with `git mv`, which cannot run while git holds the index for the merge.

use std::path::Path;

use karo_gate_core::Reply;

use super::unfinished::{git, lines};

// The rule by which a feature's plan.md is resolved, as the report names it.
const SECTIONS: &str = "by section: the carry's rule, the incoming side's archive markers kept";

// Added to a section rule's stop: which side its words mean here, since the rule was written for the carry.
const SIDES: &str = "; there the clone is the side merged in, the builder HEAD";

// Merges the `plan.md` of a feature, or a part it was split into, by the carry's section rule (`carry/sections.rs`), in the merge
// stopped in `root`, then writes and stages it. Returns None for any other path and where a side lacks the file, and the rule's words
// where it stops.
//
// git's own merge stops where main archived a section, leaving a marker in its place, and the other side filed a new one beside it.
// The section rule settles that: it drops a section that one side removed and the other left alone, and keeps each side's new sections
// and the markers of the side that archived. A section that one side archived and the other edited is archived too, with the edit
// carried into its archive part.
fn by_section(root: &Path, path: &str) -> Result<Option<Result<(), String>>, String> {
    // plan.md, or a part that it was split into
    if !super::carry::plan_file(path) {
        return Ok(None);
    }
    let mut sides = Vec::new();
    for stage in 1..=3 {
        let (rc, text) = git(root, &["show", &format!(":{stage}:{path}")])?;
        if rc != 0 {
            return Ok(None);
        }
        sides.push(text);
    }
    // The section rule keeps the archive markers of the side it calls the clone. Here that must be main's side, stage 3, because a
    // landing writes the markers there.
    let three = [sides[0].as_str(), sides[2].as_str(), sides[1].as_str()];
    match super::carry::sections::archived::by_section(root, path, "MERGE_HEAD", "HEAD", three) {
        Ok(text) => {
            std::fs::write(root.join(path), text).map_err(super::io)?;
            git(root, &["add", "--", path])?;
            Ok(Some(Ok(())))
        }
        Err(why) => Ok(Some(Err(why))),
    }
}

// Finishes the merge stopped in `root`: resolves each archive path by its rule and each feature's plan.md by section ([`by_section`]),
// and commits the merge. Returns each path with its rule.
//
// # Errors
//
// In one line: no merge is stopped here, a path that no rule here resolves (those that were resolved stay staged), an index that is
// not JSON, or a commit that git refuses.
pub fn finish(root: &Path) -> Result<Vec<String>, String> {
    let unmerged = lines(&git(root, &["diff", "--name-only", "--diff-filter=U"])?.1);
    if unmerged.is_empty() {
        return Err("no unmerged path - no merge stopped here".to_owned());
    }
    let mut done = karo_records::features::archive::merge::resolve(root, &unmerged, "MERGE_HEAD")?;
    let mut rest: Vec<String> = Vec::new();
    for p in &unmerged {
        if done.iter().any(|(d, _)| d == p) {
            continue;
        }
        match by_section(root, p)? {
            Some(Ok(())) => done.push((p.clone(), SECTIONS.to_owned())),
            Some(Err(why)) => rest.push(format!("{p} ({why}{SIDES})")),
            None => rest.push(p.clone()),
        }
    }
    if !rest.is_empty() {
        return Err(format!(
            "left to the merge's own resolution: {}",
            rest.join(", ")
        ));
    }
    let (rc, out) = git(
        root,
        &["-c", "core.editor=true", "commit", "-q", "--no-edit"],
    )?;
    if rc != 0 {
        return Err(format!(
            "the merge's commit failed: {}",
            lines(&out).join(" | ")
        ));
    }
    Ok(done
        .into_iter()
        .map(|(p, rule)| format!("{p} ({rule})"))
        .collect())
}

// `karo-gate land --merge-archive`. Exit 0: the merge is committed and each path named. Exit 1: it is not, and the merge still stands.
#[must_use]
pub fn cli(root: &Path) -> Reply {
    let (stderr, code) = match finish(root) {
        Ok(done) => (
            format!(
                "merge-archive: the merge committed; resolved {}\n",
                done.join(", ")
            ),
            0,
        ),
        Err(why) => (format!("merge-archive: not finished - {why}\n"), 1),
    };
    Reply {
        stdout: String::new(),
        stderr,
        code,
    }
}

#[cfg(test)]
mod tests;
