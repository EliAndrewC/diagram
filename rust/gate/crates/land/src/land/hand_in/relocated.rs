//! A CHANGE ITS RESOLVER MOVED TO ANOTHER FILE (477 T90): a hand-in's conflict resolved by taking the base's side of a file whole and
//! laying the work's change into another file - the base having moved that code there - leaves the file at the base's text, which
//! the verified end (`carry::apply::verified`) reads as the change dropped, as it must read a careless `--ours`. Met by 477 T88's
//! r325 hand-in (2026-12-07): its `land.rs` dispatch arm, moved by 477 T89 into `land/verbs.rs`, was refused "does not hold the
//! applied commit's" `land.rs` until a comment edit made `land.rs` differ from the base.
//!
//! THE ROAD IS THE RESOLVER NAMING IT: `make builder-done ... MOVED="<file>=<the file it moved to> ..."` on the resume. Each named
//! file is held as a rule-resolved one is (a `<file> (moved by its resolver to <to>)` line in the end's `kept` list, kept beside the
//! stop's base file and printed nowhere), where the file is one of the work's own outside `specs/` and the file it went to stands changed in the working
//! tree. WHY NAMED, NOT FOUND: the change moved is the resolver's rewrite, not a copy - r325's three added lines of `land.rs` stood
//! in `verbs.rs` one of three alike (`return` and the root's call rewritten for the new home) - so no reading of the lines tells a
//! moved change from a dropped one, and a rule that guessed would pass the drop the end exists to catch. A decision.

use std::fmt::Write as _;
use std::path::Path;

use super::super::unfinished::{git, lines};

/// The variable `make builder-done` passes the resolver's names in.
pub(super) const VAR: &str = "MOVED";

/// The `kept` lines `given` names for the work `sha` applied in `tree`, one `<file> (moved by its resolver to <to>)` each; a name
/// that does not hold - no `=`, a file not of the work outside `specs/`, a file it went to unchanged in the working tree - is the
/// refusal, said with its fix.
pub(super) fn named(tree: &Path, sha: &str, given: &str) -> Result<Vec<String>, String> {
    let names = ["diff-tree", "--no-commit-id", "--name-only", "-r", sha];
    let own = lines(&git(tree, &names)?.1);
    given
        .split_whitespace()
        .map(|pair| {
            let fix = "name each as <file>=<the file it moved to>, the first a file of the work outside specs/, the second changed in the tree";
            let Some((from, to)) = pair.split_once('=') else {
                return Err(format!("{VAR}={pair}: no `=` - {fix}"));
            };
            if from.starts_with("specs/") || !own.iter().any(|o| o == from) {
                return Err(format!("{VAR}={pair}: {from} is no file of the work outside specs/ - {fix}"));
            }
            let status = ["status", "--porcelain", "--", to];
            if to == from || git(tree, &status)?.1.trim().is_empty() {
                return Err(format!("{VAR}={pair}: {to} stands unchanged in the working tree, so nothing shows the change went there - {fix}"));
            }
            Ok(format!("{from} (moved by its resolver to {to})"))
        })
        .collect()
}

/// An end not verified, said: each failure, and where a file is read as dropped, the road for a change its resolver moved.
pub(super) fn told(fails: &[String]) -> String {
    let mut said = fails.join("\n  ");
    if fails
        .iter()
        .any(|f| f.contains(" does not hold the applied commit's "))
    {
        let _ = write!(said, "\n  a file whose change the resolution moved into another file (its own side taken whole, the base having moved the code): name it on the run again, {VAR}=\"<file>=<the file it moved to>\"; a change dropped because the base already holds it in its own form, under a round arbiter's ruling naming the file: run it again with RULED=\"<the ruling's trigger>\"; any other change dropped is put back in the file");
    }
    said
}
