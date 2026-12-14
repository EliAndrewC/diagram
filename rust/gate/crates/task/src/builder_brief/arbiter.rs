//! THE ROUND ARBITER'S TOOLING FIX A TASK BUILDS (468 T160): a task line citing `ask:<trigger>` whose fix is open - in any feature's
//! `arbiter.jsonl`, no `done` or `declined` row of `make arbiter-fix-done` since (`reviews`' `open_fixes_in`) - is briefed to hand it
//! in with `make builder-done ... ARBITER_FIX=` (461 T144). WHY: 468 T156 and T157 cited their rulings, their briefs named no
//! `ARBITER_FIX=`, neither hand-in recorded its fix, and at 04:05Z 2026-12-05 batch lane-170 refused 463's ticks on the open fix and
//! ejected 463's chain (9.2 min) until the coordinator recorded both by hand. Any feature's record, not the brief's own: 468 T156's
//! ruling stands in 463's. Read where the task lines are read - `staging` at `staged` ([`super::spec_of`]), else the clone's files.

use std::path::Path;

use l7r_gate_reviews::reviews::closing::{landing, open_fixes_in};

/// The `ask:` triggers `line` cites: `ask:` and its run of letters, digits, `.`, `_`, `-`, a closing `.` or `-` not its own.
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

/// Every feature's `arbiter.jsonl` text: at `staging` when `staged` (one `git grep` for the files citing `trigger`, then each read),
/// else the clone's own files.
fn records(clone: &Path, staged: Option<&str>, trigger: &str) -> Vec<String> {
    let Some(rev) = staged else {
        return std::fs::read_dir(clone.join("specs"))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|d| std::fs::read_to_string(d.path().join("arbiter.jsonl")).ok())
            .collect();
    };
    let (_, listed) = crate::git(
        clone,
        &[
            "grep",
            "-l",
            "-F",
            trigger,
            rev,
            "--",
            "specs/*/arbiter.jsonl",
        ],
    );
    String::from_utf8_lossy(&listed)
        .lines()
        .map(|blob| String::from_utf8_lossy(&crate::git(clone, &["show", blob]).1).into_owned())
        .collect()
}

/// Is `trigger`'s fix already made and pending on a task `ours` does not name - a `pending` row of it in `records`, read where the
/// task lines are, its task `<feature number> <task>` (486 T16, plan D8; 477 T190)? WHY: T190's line named
/// `ask:r376-t24-unrevertable` as the example of its gap, its brief put that trigger on its hand-in line, and that hand-in would have
/// moved the fix 477 T187 built and handed in onto T190. A row on the brief's own task (a repair's brief of it) is named again.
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

/// The triggers the task `lines` cite whose tooling fix is open, each once in the order cited - but one another task's hand-in
/// already keeps pending ([`pending_elsewhere`]; `ours` names the brief's own tasks by feature and id).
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
