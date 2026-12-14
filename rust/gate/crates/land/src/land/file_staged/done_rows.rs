//! THE DONE ROWS A LANDING WROTE IN THE CLONE, FILED WITH IT (477 T262): a landing that settles the round arbiter's tooling fix whose
//! home feature `make file-staged` held back writes the fix's done row to the clone's own `specs/<home>/arbiter.jsonl` (477 T254,
//! `reviews::closing::landing::held_homes`), since the landing's tree has no such directory; step 2 left that log uncommitted as
//! another agent's draft, so the hold the row lifts stood until the session remembered to commit it by hand. A changed
//! `specs/<feature>/arbiter.jsonl` is the coordinator's where its only change from HEAD is lines appended, each a done row (`fix_of`
//! named, `status` `done`) - what a landing's or a hand tick's settling wrote (`settle_landing`, `settle_ticked`, gone with
//! 486 T16), and `make arbiter-fix-done LANDING=` of a ticked task still writes (477 T250); a log with any other change, a
//! ruling's own line among them, is left and named.

use std::path::Path;

use super::super::unfinished::git;

/// Whether `line` is a done row: a JSON object naming the fix it settles (`fix_of`) and `status` `done`.
fn done_row(line: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(line)
        .is_ok_and(|v| v["status"] == "done" && v["fix_of"].is_string())
}

/// Whether the clone's changed `path` is a feature's arbiter.jsonl whose only change from HEAD is done rows appended.
pub(super) fn settled_s(tree: &Path, path: &str) -> Result<bool, String> {
    let mut parts = path.split('/');
    let (Some("specs"), Some(_), Some("arbiter.jsonl"), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Ok(false);
    };
    // a log deleted from the tree, or one HEAD lacks, is no appending
    let Ok(now) = std::fs::read_to_string(tree.join(path)) else {
        return Ok(false);
    };
    let (rc, was) = git(tree, &["show", &format!("HEAD:{path}")])?;
    let Some(added) = now.strip_prefix(was.as_str()).filter(|_| rc == 0) else {
        return Ok(false);
    };
    let mut rows = added.lines().filter(|l| !l.trim().is_empty()).peekable();
    Ok(rows.peek().is_some() && rows.all(done_row))
}

#[cfg(test)]
mod tests {
    use l7r_gate_core::ci::fixtures::{git, put};
    use l7r_shared::tempdir::TempDir;

    use super::{done_row, settled_s};

    const LOG: &str = "specs/451-x/arbiter.jsonl";
    const DONE: &str = "{\"fix_of\":\"ask:a\",\"status\":\"done\"}";

    #[test]
    fn a_done_row_names_its_fix_and_is_done() {
        assert!(done_row(DONE));
        assert!(!done_row("{\"fix_of\":\"ask:a\",\"status\":\"open\"}"));
        assert!(!done_row("{\"status\":\"done\"}"));
        assert!(!done_row("not json"));
    }

    /// Each ground on which a changed path is no settling's: not a feature's own arbiter.jsonl, deleted, new to HEAD, rewritten,
    /// unchanged, or a line appended that is no done row; and the one that is, a row laid after a last line with no newline.
    #[test]
    fn a_log_is_a_settling_s_only_where_done_rows_alone_are_appended() {
        let dir = TempDir::new("done-rows-grounds");
        let tree = dir.path();
        git(tree, &["init", "-q", "-b", "main"]);
        assert_eq!(settled_s(tree, "docs/arbiter.jsonl"), Ok(false));
        assert_eq!(settled_s(tree, "specs/451-x/sub/arbiter.jsonl"), Ok(false));
        assert_eq!(settled_s(tree, LOG), Ok(false));
        put(tree, LOG, &format!("{DONE}\n"));
        assert_eq!(settled_s(tree, LOG), Ok(false));
        put(tree, LOG, "{\"trigger\":\"ask:a\"}");
        git(tree, &["add", "-A"]);
        git(tree, &["commit", "-qm", "a ruling"]);
        assert_eq!(settled_s(tree, LOG), Ok(false));
        put(tree, LOG, &format!("{{\"trigger\":\"ask:a\"}}\n{DONE}\n"));
        assert_eq!(settled_s(tree, LOG), Ok(true));
        put(
            tree,
            LOG,
            &format!("{{\"trigger\":\"ask:a\"}}\n{DONE}\n{{}}\n"),
        );
        assert_eq!(settled_s(tree, LOG), Ok(false));
        put(tree, LOG, &format!("{{\"trigger\":\"ask:b\"}}\n{DONE}\n"));
        assert_eq!(settled_s(tree, LOG), Ok(false));
    }
}
