// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.dropped_change_named
// Hands in a change that was dropped under the round arbiter's ruling. Where the base already holds a file's change in a form of its
// own, the conflict is resolved by taking the base's side whole, and the verified end (`carry::apply::verified`) reads that as the
// change dropped. Without a way through, such work could only be committed onto `staging` by hand, past every check that `make
// builder-done` asks.
//
// The way through is the ruling named: `make builder-done ... RULED="<trigger>"` on the resume. The trigger's row in the feature's
// `arbiter.jsonl` must rule `continue` or `accept`. It is read in the tree, as applied onto the base, and then in the coordinator's
// tree, where a ruling is recorded before its filing. Each file of the work outside `specs/` that its `what` names, by its path or by a
// tail of two components or more (`spec_lint/tests.rs`), is held as a file resolved by a rule is: a `<file> (dropped under the round
// arbiter's <trigger>)` line in the end's `kept` list. The commit's message names the ruling ([`into_msg`]). Everything else the
// hand-in asks still runs.
//
// The files come from the ruling's own words and not from a list the builder gives, because the waiver is the arbiter's and covers only
// the files it names. A file it did not name stays a dropped change.

use std::path::Path;

use super::super::unfinished::{git, lines};

// The variable `make builder-done` passes the ruling's trigger in.
pub(super) const VAR: &str = "RULED";

// The rulings that waive: the arbiter let the work go on, or accepted it as it stands.
const WAIVING: [&str; 2] = ["continue", "accept"];

// The `kept` lines that the ruling `given` names for the work `sha` applied in `tree`; none where nothing is given. Its row is read
// from `homes` in turn, and the first that holds the trigger answers. A trigger with no row, a ruling that waives nothing, or a `what`
// that names no file of the work is refused, with its fix.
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

// Whether `what` names `file` by its whole path or by a tail of two components or more, standing as a word of its own: no character of
// a path before it, and none but a full stop after it.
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

// Where a ruling is read, in turn: the feature's directory in the tree, then in the coordinator's tree, where a ruling is recorded
// before it is filed onto `staging`.
pub(super) fn homes(f: &l7r_gate_task_brief::builder_done::Found) -> Vec<std::path::PathBuf> {
    let coordinator = l7r_base::layout::Layout::from_common(f.common()).coordinator();
    [f.tree(), coordinator.as_path()]
        .into_iter()
        .filter_map(|t| l7r_gate_task_base::place::spec_dir(t, f.feature()))
        .collect()
}

// `msg` with a line naming the ruling `given` that the hand-in ran under, so that the commit records it. The line goes after the
// subject and before the body, which leaves the body's Decisions list as it was. Where nothing is given, `msg` is unchanged.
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
