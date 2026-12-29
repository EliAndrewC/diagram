// The done rows of the round arbiter's tooling fixes, filed with the session's own files. `make arbiter-fix-done LANDING=` of a task
// already ticked adds the fix's done row beside its ruling in the clone. Left as another agent's draft, the row would
// never reach `staging`, and the hold it lifts would stand.
//
// So a changed file of rulings is the coordinator's where its only change from HEAD is rows appended, each a done row
// (`fix_of` named, `status` `done`), a new `rulings/<subject>.jsonl` of such rows alone among them: a ruling still in the
// `arbiter.jsonl` of before has its fix's row there. One with any other change, a ruling's own line among them, is left and named.

use std::path::Path;

use karo_records::features::rulings;

use super::super::unfinished::git;

// Whether `line` is a done row: a JSON object naming the fix it settles (`fix_of`) and `status` `done`.
fn done_row(line: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(line)
        .is_ok_and(|v| v["status"] == "done" && v["fix_of"].is_string())
}

// Whether the clone's changed `path` is a file of rulings whose only change from HEAD is done rows appended.
pub(super) fn settled_s(tree: &Path, path: &str) -> Result<bool, String> {
    if !rulings::is_place(path) {
        return Ok(false);
    }
    // a log deleted from the tree is no appending
    let Ok(now) = std::fs::read_to_string(tree.join(path)) else {
        return Ok(false);
    };
    // "" where HEAD lacks it
    let (rc, held) = git(tree, &["show", &format!("HEAD:{path}")])?;
    let was = if rc == 0 { held } else { String::new() };
    let (had, has) = (rulings::in_file(path, &was), rulings::in_file(path, &now));
    let Some(added) = has.strip_prefix(had.as_str()) else {
        return Ok(false);
    };
    let rows: Vec<&str> = added.lines().filter(|l| !l.trim().is_empty()).collect();
    // nothing else of the file changed: without the rows it is the file HEAD has
    let bare = rulings::without(path, &now, &|l| rows.contains(&l));
    Ok(!rows.is_empty() && rows.iter().all(|r| done_row(r)) && bare.trim_end() == was.trim_end())
}

#[cfg(test)]
mod tests {
    use karo_gate_core::ci::fixtures::{git, put};
    use karo_os::tempdir::TempDir;

    use super::{done_row, settled_s};

    const LOG: &str = "specs/open/features/451-x/arbiter.jsonl";
    const DONE: &str = "{\"fix_of\":\"ask:a\",\"status\":\"done\"}";

    #[test]
    fn a_done_row_names_its_fix_and_is_done() {
        assert!(done_row(DONE));
        assert!(!done_row("{\"fix_of\":\"ask:a\",\"status\":\"open\"}"));
        assert!(!done_row("{\"status\":\"done\"}"));
        assert!(!done_row("not json"));
    }

    // Each ground on which a changed path is no settling's: no place of a ruling, deleted, rewritten,
    // unchanged, or a line appended that is no done row; and the one that is, a row laid after a last line with no newline.
    #[test]
    fn a_log_is_a_settling_s_only_where_done_rows_alone_are_appended() {
        let dir = TempDir::new("done-rows-grounds");
        let tree = dir.path();
        crate::held::init(tree);
        assert_eq!(settled_s(tree, "docs/arbiter.jsonl"), Ok(false));
        assert_eq!(
            settled_s(tree, "specs/open/features/451-x/sub/arbiter.jsonl"),
            Ok(false)
        );
        assert_eq!(settled_s(tree, LOG), Ok(false));
        // new to HEAD: done rows alone, and a ruling
        let new = "specs/open/features/451-x/rulings/a.jsonl";
        put(tree, new, &format!("{DONE}\n"));
        assert_eq!(settled_s(tree, new), Ok(true));
        put(tree, new, &format!("{{\"trigger\":\"ask:a\"}}\n{DONE}\n"));
        assert_eq!(settled_s(tree, new), Ok(false));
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

    // Would catch: a task's file filed with another agent's edit of its plan in it, because a done row stands there too.
    #[test]
    fn a_task_s_file_is_a_settling_s_only_where_its_rulings_alone_changed() {
        const TASK: &str = "specs/open/standalone-tasks/S5.md";
        let dir = TempDir::new("done-rows-task");
        let tree = dir.path();
        crate::held::init(tree);
        let file = |plan: &str, rows: &str| {
            format!("---\nid: S5\ntitle: a\n---\n\n{plan}\n\n## Rulings\n\n```jsonl\n{rows}```\n")
        };
        let ruling = "{\"trigger\":\"ask:S5\"}\n";
        put(tree, TASK, &file("Why.", ruling));
        git(tree, &["add", "-A"]);
        git(tree, &["commit", "-qm", "a ruling"]);
        let both = format!("{ruling}{DONE}\n");
        put(tree, TASK, &file("Why.", &both));
        assert_eq!(settled_s(tree, TASK), Ok(true));
        put(tree, TASK, &file("Why, half written.", &both));
        assert_eq!(settled_s(tree, TASK), Ok(false));
        // a task's file new to HEAD is an agent's draft
        let new = "specs/open/standalone-tasks/S6.md";
        put(tree, new, &file("Why.", &format!("{DONE}\n")));
        assert_eq!(settled_s(tree, new), Ok(false));
    }
}
