// A CHANGE DROPPED UNDER THE ROUND ARBITER'S RULING (477 T537): a hand-in's file the base already holds in its own form - 477
// T515's `spec_lint/plan_twice.rs` and `spec_lint/tests.rs`, which `staging` held as T520's `repair(&words)` - resolved by taking
// the base's side whole reads at the verified end (`carry::apply::verified`) as the change dropped, and no road took it. 477 T515
// was then committed onto `staging` by hand under `ask:t515-hand-in` (90f1884a89), past every check `make builder-done` asks:
// its new knobs `SILENT_S`, `MAKING_S` and `HANDING_IN_S` went in with no audit-register entry, and lane-474 to lane-478 all
// refused on push-checks rows naming no change of their own (2026-12-14).
//
// THE ROAD IS THE RULING NAMED: `make builder-done ... RULED="<trigger>"` on the resume. The trigger's row in the feature's
// `arbiter.jsonl` (the tree's, as applied onto the base, else the coordinator's tree's, where a ruling is recorded before its
// filing) must rule `continue` or `accept`, and each file of the work outside `specs/` its `what` names - by its path, or by a tail
// of two components or more (`spec_lint/tests.rs`) - is held as a rule-resolved one is (a `<file> (dropped under the round
// arbiter's <trigger>)` line in the end's `kept` list), and the commit's message names the ruling ([`into_msg`]). Everything else the hand-in asks still
// runs: the end's other failures, the first pass, the audit register's delta check, the commit on the task branch. WHY THE
// RULING'S OWN WORDS, NOT A LIST GIVEN: the waiver is the arbiter's, scoped to the files it names ("This ruling waives one thing
// only"), so a file it did not name stays a dropped change. A decision.

use std::path::Path;

use super::super::unfinished::{git, lines};

// The variable `make builder-done` passes the ruling's trigger in.
pub(super) const VAR: &str = "RULED";

// The rulings that waive: the arbiter let the work go on, or accepted it as it stands.
const WAIVING: [&str; 2] = ["continue", "accept"];

// The `kept` lines the ruling `given` names for the work `sha` applied in `tree`, its rows read from `homes` in turn (the first
// holding the trigger answers); nothing given is nothing held. A trigger with no row, a ruling that waives nothing, or a `what`
// naming no file of the work is the refusal, said with its fix.
pub fn named(
    tree: &Path,
    sha: &str,
    homes: &[std::path::PathBuf],
    given: &str,
) -> Result<Vec<String>, String> {
    let trigger = given.trim();
    if trigger.is_empty() {
        return Ok(Vec::new());
    }
    let Some(row) = homes.iter().find_map(|h| row_of(h, trigger)) else {
        let read: Vec<String> = homes.iter().map(|h| h.display().to_string()).collect();
        return Err(format!("{VAR}={trigger}: no ruling of that trigger in {} - give the trigger as the round arbiter's ruling records it (ask:<slug>), or ask it (make arbiter-ask)", read.join(" or ")));
    };
    let field = |k: &str| {
        row.get(k)
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let ruling = field("ruling");
    if !WAIVING.contains(&ruling.as_str()) {
        return Err(format!("{VAR}={trigger}: its ruling is `{ruling}`, which waives nothing - only a `continue` or `accept` ruling holds a dropped file"));
    }
    let what = field("what");
    let names = ["diff-tree", "--no-commit-id", "--name-only", "-r", sha];
    let held: Vec<String> = lines(&git(tree, &names)?.1)
        .into_iter()
        .filter(|f| !f.starts_with("specs/") && names_file(&what, f))
        .map(|f| format!("{f} (dropped under the round arbiter's {trigger})"))
        .collect();
    if held.is_empty() {
        return Err(format!("{VAR}={trigger}: its ruling's `what` names no file of the work outside specs/ - it waives nothing here; put the change back in the file, or ask the arbiter to name it"));
    }
    Ok(held)
}

// The last row of `home`'s `arbiter.jsonl` whose trigger is `trigger`, if any.
fn row_of(home: &Path, trigger: &str) -> Option<serde_json::Value> {
    let text = std::fs::read_to_string(home.join("arbiter.jsonl")).ok()?;
    text.lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|r| r.get("trigger").and_then(serde_json::Value::as_str) == Some(trigger))
        .next_back()
}

// Whether `what` names `file` by its whole path or a tail of two components or more, standing as a word of its own (no path
// character before it).
pub(super) fn names_file(what: &str, file: &str) -> bool {
    let parts: Vec<&str> = file.split('/').collect();
    (0..parts.len().saturating_sub(1).max(1)).any(|i| {
        let tail = parts[i..].join("/");
        what.match_indices(&tail).any(|(at, _)| {
            let before = what[..at].chars().last();
            let after = what[at + tail.len()..].chars().next();
            !before.is_some_and(path_char) && !after.is_some_and(|c| path_char(c) && c != '.')
        })
    })
}

// A character a path's component is made of.
fn path_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | '/')
}

// Where a ruling is read, in turn: the feature's directory in the tree (its `arbiter.jsonl` as applied onto the base), then in the
// coordinator's tree (the layout resolver's), where a ruling stands recorded before its filing onto `staging`.
pub(super) fn homes(f: &l7r_gate_task_brief::builder_done::Found) -> Vec<std::path::PathBuf> {
    let coordinator = l7r_base::layout::Layout::from_common(f.common()).coordinator();
    [f.tree(), coordinator.as_path()]
        .into_iter()
        .filter_map(|t| l7r_gate_task_base::place::spec_dir(t, f.feature()))
        .collect()
}

// `msg` with a line naming the ruling `given` the hand-in ran under, after the subject and before the body (the Decisions list
// stays the body's own), so the commit records it as 477 T515's hand commit did by hand; nothing given is `msg` unchanged.
pub(super) fn into_msg(msg: &str, given: &str) -> String {
    let trigger = given.trim();
    if trigger.is_empty() {
        return msg.to_owned();
    }
    let line = format!("Handed in under the round arbiter's {trigger} ({VAR}=): each file its ruling names held at the verified end, its change the base's already; every other check asked");
    with_line(msg, &line)
}

// `msg` with `line` after its subject and before its body.
pub(super) fn with_line(msg: &str, line: &str) -> String {
    let msg = msg.trim();
    let (subject, body) = msg.split_once('\n').unwrap_or((msg, ""));
    let body = body.trim();
    if body.is_empty() {
        format!("{subject}\n\n{line}")
    } else {
        format!("{subject}\n\n{line}\n\n{body}")
    }
}
