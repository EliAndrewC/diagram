//! A MERGE OF MAIN STOPPED ON A FEATURE'S ARCHIVE, FINISHED BY THE ARCHIVE'S MERGE RULE (464 T133; the rule is
//! `l7r_shared::speckit::archive::merge`): for the merges of main that git runs itself - the pulls of `scripts/sync-with-main.sh`
//! (sync-in's and the push's locked pull), `scripts/land-tooling.sh`'s merge of main, and the lane's bringing of a prefix onto main
//! (`l7r_gate_lane`'s `onto_main`). `l7r-gate land --merge-archive`, run in the stopped tree: each archive index and note resolved and
//! staged, and where nothing else stands unmerged the merge committed. The merges made by the taking's rules (the handout's base, the
//! take into `staging`, the filing, a carry) resolve the archive inside `carry::resolve_all` instead.
//!
//! WHY a step after the merge, not a merge driver: a driver sees one file, and the rule renames the stopped side's part files
//! (`git mv`), which a driver cannot do while git holds the index.

use std::path::Path;

use l7r_gate_core::Reply;

use super::unfinished::{git, lines};

/// The rule a feature's plan.md is resolved by, as the report names it.
const SECTIONS: &str = "by section: the carry's rule, the incoming side's archive markers kept";

/// What a section rule's stop adds: which side its words name, the rule written for the carry.
const SIDES: &str = "; there the clone is the side merged in, the builder HEAD";

/// A feature's `plan.md` (`specs/<feature>/plan.md`) of the stopped merge in `root` merged by the carry's section rule
/// (`carry/sections.rs`), written and staged: none for any other path or a side without the file, the rule's stop where it stops.
///
/// WHY (477 T145): on 2026-12-07 the pages tree's sync-in (its 8eaf4441ba merging main's c54c4fc6a8) stopped on 477's plan.md - main
/// had archived T139 (its marker where the section stood) and dropped T140's stub, the pages side kept both open and filed T141 after
/// them - and the session merged it by hand (e7efe9c132). The section rule drops a section one side removed and the other left
/// alone, keeps each side's new sections and the archiving side's markers, so it settles that case as the hand did.
/// A section one side archived at its tick and the other edited is archived, the edit carried into its part and staged (477 T501).
fn by_section(root: &Path, path: &str) -> Result<Option<Result<(), String>>, String> {
    // plan.md or a rolled-over part of it (477 T329)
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
    // the incoming side (stage 3, main in every merge of main) stands as the rule's clone, whose markers a landing writes; a
    // section one side archived and the other edited carried into its part (477 T501)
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

/// The stopped merge in `root` finished: each archive path resolved, with its rule, each feature's plan.md by section ([`by_section`]),
/// and the merge committed - or why not (no merge stopped, a path no rule here resolves, a side's index not JSON), the paths it could
/// resolve left staged.
///
/// # Errors
/// The reasons above, one line.
pub fn finish(root: &Path) -> Result<Vec<String>, String> {
    let unmerged = lines(&git(root, &["diff", "--name-only", "--diff-filter=U"])?.1);
    if unmerged.is_empty() {
        return Err("no unmerged path - no merge stopped here".to_owned());
    }
    let mut done = l7r_shared::speckit::archive::merge::resolve(root, &unmerged)?;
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

/// `l7r-gate land --merge-archive`: exit 0, the merge committed and each path named; 1 where it is not (the merge left as it stands).
pub(super) fn cli(root: &Path) -> Reply {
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
