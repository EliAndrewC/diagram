// THE ROUND ARBITER'S TOOLING FIX A TASK BUILDS. A task line citing `ask:<trigger>` whose fix is open - in any feature's
// rulings, no `done` or `declined` row of `make arbiter-fix-done` since (`reviews`' `open_fixes_in`) - is briefed to hand
// it in with `make builder-done ... ARBITER_FIX=`. Without that on its hand-in line the builder records no fix, and the landing
// refuses the feature's ticks over the open one and ejects the batch's work behind it. Any feature's record is read, not the
// brief's own alone, since a ruling can stand in another feature's. It is read where the task lines are: `staging` where the repository has it
// ([`super::spec_of`]), else the clone's files.

use std::path::Path;

use karo_gate_reviews::reviews::closing::{landing, open_fixes_in};
use karo_records::features::rulings;

// The `ask:` triggers `line` cites: `ask:` and its run of letters, digits, `.`, `_`, `-`, a closing `.` or `-` not its own.
fn cited(line: &str) -> Vec<String> {
    line.match_indices("ask:")
        .map(|(i, _)| {
            let rest = &line[i + 4..];
            let end = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')))
                .unwrap_or(rest.len());
            format!("ask:{}", rest[..end].trim_end_matches(['.', '-']))
        })
        .filter(|t| t.len() > 4)
        .collect()
}

// Every feature's rulings and the standalone tasks': at `staging` when `staged` (one `git grep` for the files citing `trigger`, then each read),
// else the clone's own files.
fn records(clone: &Path, staged: Option<&str>, trigger: &str) -> Vec<String> {
    let Some(rev) = staged else {
        return rulings::homes(clone)
            .into_iter()
            .map(|d| rulings::text(&d))
            .collect();
    };
    let args = ["grep", "-l", "-F", trigger, rev, "--", "specs"];
    let (_, listed) = crate::git(clone, &args);
    let listed = String::from_utf8_lossy(&listed);
    let blobs = listed
        .lines()
        .filter_map(|b| Some((b, b.split_once(':')?.1)));
    blobs
        .filter(|(_, path)| rulings::is_place(path))
        .map(|(blob, path)| {
            let (_, text) = crate::git(clone, &["show", blob]);
            rulings::in_file(path, &String::from_utf8_lossy(&text))
        })
        .collect()
}

// Is `trigger`'s fix already made and pending on a task `ours` does not name - a `pending` row of it in `records`, read where the
// task lines are, its task `<feature number> <task>`? A task line can cite a trigger only as an example, and with it on that task's
// hand-in line, the hand-in would move the fix another task built onto this one. A row on the brief's own task (a repair's brief of
// it) is named again.
fn pending_elsewhere(records: &[String], trigger: &str, ours: &dyn Fn(&str, &str) -> bool) -> bool {
    records
        .iter()
        .flat_map(|r| landing::pending_in(r))
        .any(|row| {
            let text = |k: &str| row.get(k).and_then(serde_json::Value::as_str).unwrap_or("");
            let (feature, task) = text("task").split_once(' ').unwrap_or(("", text("task")));
            text("fix_of") == trigger && !ours(feature, task)
        })
}

// The triggers the task `lines` cite whose tooling fix is open, each once in the order cited - but one another task's hand-in
// already keeps pending ([`pending_elsewhere`]; `ours` names the brief's own tasks by feature and id).
pub(super) fn open_asks<'a>(
    clone: &Path,
    staged: Option<&str>,
    lines: impl IntoIterator<Item = &'a str>,
    ours: &dyn Fn(&str, &str) -> bool,
) -> Vec<String> {
    let mut open: Vec<String> = Vec::new();
    for t in lines.into_iter().flat_map(cited) {
        if open.contains(&t) {
            continue;
        }
        let records = records(clone, staged, &t);
        if !pending_elsewhere(&records, &t, ours)
            && records
                .iter()
                .any(|r| open_fixes_in(r).iter().any(|(k, _)| *k == t))
        {
            open.push(t);
        }
    }
    open
}

#[cfg(test)]
mod tests {
    // Catches a fix ruled with the standalone tasks left off the brief of the task that builds it.
    #[test]
    fn a_fix_ruled_with_the_standalone_tasks_is_open_to_the_task_that_cites_it() {
        let root = karo_os::tempdir::TempDir::new("brief-asks-alone");
        let home = root.join("specs/open/standalone-tasks");
        std::fs::create_dir_all(&home).unwrap();
        let row = "{\"trigger\": \"ask:s7-row\", \"fix\": \"open\", \"tooling_fix\": \"x\"}\n";
        std::fs::write(home.join("arbiter.jsonl"), row).unwrap();
        let line = ["- [ ] S9 the fix (ask:s7-row)"];
        let open = super::open_asks(root.path(), None, line, &|_, _| true);
        assert_eq!(open, ["ask:s7-row"]);
    }

    #[test]
    fn a_cited_trigger_ends_at_its_run() {
        let said = super::cited("ruling ask:tier-463-T149-stuck, 2026-12-05; (ask:468-lane-169-stopped.) ask: bare ask:x-");
        assert_eq!(
            said,
            [
                "ask:tier-463-T149-stuck",
                "ask:468-lane-169-stopped",
                "ask:x"
            ]
        );
    }
}
