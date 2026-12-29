// The freeze on a page while its checks run, the test for a text put back, and what a cascade of checks is counted by.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{json, Value};

use super::super::{arbiter, common_dir, load, save};
use super::reply;
use super::text;
use super::{
    dispatches, falsy, git_stdout, has_subject, open_round, running, subject_of_path, t_of, GEN,
    SIMILAR, STALE_S, WORD,
};

fn edits_of(state: &Value, subject: &str) -> Vec<(String, String, String)> {
    state
        .get("edits")
        .and_then(|m| m.get(subject))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|e| {
            let row = e.as_array()?;
            Some((
                row.first()?.as_str()?.to_owned(),
                row.get(1)?.as_str()?.to_owned(),
                row.get(2)?.as_str()?.to_owned(),
            ))
        })
        .collect()
}

fn proposed(state: &Value, subject: &str, old: &str, new: &str) -> bool {
    !old.is_empty()
        && edits_of(state, subject).iter().any(|(_, b_old, b_new)| {
            b_old.find(old).is_some_and(|i| {
                let head = &b_old[..i];
                b_new.starts_with(&format!("{head}{new}"))
            })
        })
}

// PROCESS: CHECKS_DECIDE_THEN_FREEZE.page_frozen
// PROCESS: CHECKS_DECIDE_THEN_FREEZE.round_edits_alone
// Why an Edit to `path` is refused now, or "".
#[must_use]
#[expect(
    clippy::similar_names,
    reason = "the edit's old and new text, beside the clock"
)]
pub fn edit_refusal(state: &Value, path: &str, old: &str, new: &str, now: f64) -> String {
    let s = subject_of_path(path);
    if s.is_empty() || open_round(state, &s, now).is_empty() {
        return String::new();
    }
    let live_now = running(state, &s, now);
    if !live_now.is_empty() {
        let names: BTreeSet<&str> = live_now.iter().map(|d| text(d, "check")).collect();
        let stale = live_now.iter().filter(|d| now - t_of(d) > STALE_S).count();
        let tail = if stale > 0 {
            format!(" ({stale} silent past 90 minutes: `make check-closed SUBJECT={s} REASON=...` closes it)")
        } else {
            String::new()
        };
        return format!(
            "{s} is frozen while its checks run ({}) - edit it once every check of the round has returned{tail}",
            names.into_iter().collect::<Vec<_>>().join(", ")
        );
    }
    if proposed(state, &s, old, new) {
        return String::new();
    }
    let blocks = edits_of(state, &s);
    if blocks.is_empty() {
        format!("{s}'s checks returned no edit to apply; answer them (`make record-checked`) before editing it (FR-003b)")
    } else {
        format!("{s}'s checks have returned, and this edit is none of the {} edit(s) they proposed - apply those (`make apply-edits FROM=<the reply>`, or by hand), answer the checks, then make any other change", blocks.len())
    }
}

// Each reply a `make apply-edits` of `command` puts in: its text, or as an `Err` the name of one that cannot be read now. A name is read
// through the variables and loops of the command itself. Only a call `karo_base::make` reads counts, never a mention in a heredoc, a
// task title or a substitution.
fn replies(command: &str) -> Vec<Result<String, String>> {
    if !command.contains("apply-edits") {
        return Vec::new();
    }
    let home = karo_text::env::var("HOME");
    let named = |text: &str| karo_base::make::values(text, "apply-edits", "FROM");
    karo_tree_walk::tree::settled_words(command, &home, &named)
        .into_iter()
        .map(|from| {
            from.and_then(|f| {
                if Path::new(&f).is_file() {
                    Ok(reply::reply_file(&f))
                } else {
                    Err(f)
                }
            })
        })
        .collect()
}

// Whether `command` applies a reply that cannot be read now, so that no page of it is known.
#[must_use]
pub fn applies_unread(command: &str) -> bool {
    replies(command).iter().any(Result::is_err)
}

// PROCESS: CHECKS_DECIDE_THEN_FREEZE.page_frozen
// PROCESS: CHECKS_DECIDE_THEN_FREEZE.round_edits_alone
// Why a `make apply-edits FROM=<reply>` of `command` is refused now, or "": every such call's reply is judged, the first refused said.
#[must_use]
pub fn apply_refusal(state: &Value, command: &str, now: f64) -> String {
    replies(command)
        .iter()
        .map(|reply| match reply {
            Ok(text) => applied_refusal(state, &reply::blocks(text), now),
            Err(name) => unread_refusal(state, name, now),
        })
        .find(|refusal| !refusal.is_empty())
        .unwrap_or_default()
}

// The pages the replies that `command` applies would edit.
#[must_use]
pub fn applied_pages(command: &str) -> Vec<String> {
    replies(command)
        .into_iter()
        .flatten()
        .flat_map(|text| reply::blocks(&text))
        .map(|(path, _, _)| subject_of_path(&path))
        .filter(|s| !s.is_empty())
        .collect()
}

// PROCESS: CHECKS_DECIDE_THEN_FREEZE.round_edits_alone
// Why a reply that cannot be read may not go in now, or "": it may edit any page, so any page's open round refuses it.
fn unread_refusal(state: &Value, name: &str, now: f64) -> String {
    let open = dispatches(state)
        .into_iter()
        .flat_map(super::subjects_of)
        .any(|s| !open_round(state, &s, now).is_empty());
    if !open {
        return String::new();
    }
    format!("the reply `{name}` cannot be read before this command runs, and a page's checks are open - write the reply first, then run `make apply-edits FROM=<its full path>` as a command of its own")
}

// Why the `blocks` of one reply, each `(path, old, new)`, may not go in now, or "".
#[must_use]
pub fn applied_refusal(state: &Value, blocks: &[(String, String, String)], now: f64) -> String {
    for (path, old, new) in blocks {
        let s = subject_of_path(path);
        if s.is_empty() || open_round(state, &s, now).is_empty() {
            continue;
        }
        if !running(state, &s, now).is_empty() {
            return edit_refusal(state, path, old, new, now);
        }
        let listed = edits_of(state, &s)
            .iter()
            .any(|(p, o, n)| p == path && o == old && n == new);
        if !listed && !proposed(state, &s, old, new) {
            return format!("a block of this reply for {s} is not one its round's checks returned - apply only this round's replies (FR-003b)");
        }
    }
    String::new()
}

fn word_set(t: &str) -> BTreeSet<String> {
    WORD.find_iter(&t.to_lowercase())
        .map_while(Result::ok)
        .map(|m| m.as_str().to_owned())
        .collect()
}

fn shares(a: &BTreeSet<String>, b: &BTreeSet<String>, base: usize) -> bool {
    #[expect(
        clippy::cast_precision_loss,
        reason = "word counts of a page block are far below 2^52"
    )]
    let need = SIMILAR * base as f64;
    #[expect(
        clippy::cast_precision_loss,
        reason = "word counts of a page block are far below 2^52"
    )]
    let have = a.intersection(b).count() as f64;
    have >= need
}

// A block of the latest version that is a block an earlier version had and a later one had dropped; its first words, or "".
#[must_use]
pub fn oscillation(versions: &[Vec<String>]) -> String {
    if versions.len() < 3 {
        return String::new();
    }
    let (last, prev) = (&versions[versions.len() - 1], &versions[versions.len() - 2]);
    for b in last {
        let wb = word_set(b);
        if prev.iter().any(|p| {
            let wp = word_set(p);
            shares(&wb, &wp, wp.len().max(1))
        }) {
            continue;
        }
        for (i, vi) in versions[..versions.len() - 2].iter().enumerate() {
            for a in vi {
                let wa = word_set(a);
                if wa.len() >= 5 && shares(&wa, &wb, wa.len()) {
                    let gone = versions[i + 1..versions.len() - 1]
                        .iter()
                        .any(|vj| !vj.iter().any(|c| shares(&wa, &word_set(c), wa.len())));
                    if gone {
                        return b.split_whitespace().take(12).collect::<Vec<_>>().join(" ");
                    }
                }
            }
        }
    }
    String::new()
}

// The cascade's window: the merge base of the clone's HEAD and `develop` (`karo_os::work_base`), and its commit time; HEAD and 0 where there is no such
// base.
#[must_use]
pub fn window(root: &Path) -> (String, f64) {
    let base = karo_os::work_base::merge_base(root);
    if base.is_empty() {
        return (git_stdout(root, &["rev-parse", "HEAD"]), 0.0);
    }
    let since = git_stdout(root, &["show", "-s", "--format=%ct", &base])
        .parse()
        .unwrap_or(0.0);
    (base, since)
}

// When each check dispatch asked from the tree `root` was made, for [`dispatches_since`]: the state is every tree's, and the cascade
// weighs these over that one tree's changed lines. A pre-write source-reader read is not counted, nor a row that names no tree, nor one
// still pending that no guard's pass was marked on (`passed`): its call was refused, by whichever guard, and never ran.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.cascade_tripped
#[must_use]
pub fn dispatch_times(state: &Value, root: &Path) -> Vec<f64> {
    let tree = root.to_string_lossy();
    dispatches(state)
        .into_iter()
        .filter(|d| text(d, "tree") == tree)
        .filter(|d| d.get("prewrite").is_none_or(|p| falsy(Some(p))))
        .filter(|d| text(d, "state") != "pending" || !falsy(d.get("passed")))
        .map(t_of)
        .collect()
}

// When a builder last took the pool tree `root`, 0 where the pool's record names no holder: a tree is taken again and again, and the
// checks of the task before are none of this one's.
#[must_use]
pub fn taken_at(root: &Path) -> f64 {
    let pool = load(&common_dir(root).join("builder-pool.json"));
    let tree = root.to_string_lossy();
    pool.get("trees")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|held| text(held, "tree") == tree)
        .map(|held| arbiter::epoch_iso(text(held, "since")))
        .fold(0.0, f64::max)
}

// The check dispatches made at or after `since`.
#[must_use]
pub fn dispatches_since(times: &[f64], since: f64) -> u64 {
    times.iter().map(|t| u64::from(*t >= since)).sum()
}

#[cfg(test)]
thread_local! {
    static COUNTED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// How many times this thread has counted changed lines ([`changed_lines`], its work-tree diff), for the tests.
#[cfg(test)]
pub(crate) fn counted() -> usize {
    COUNTED.with(std::cell::Cell::get)
}

// The tree's last count of changed lines, in its own git directory: `{"base": <merge base>, "lines": <count>}`.
const LINES_KEPT: &str = "cascade-lines.json";
// PROCESS: NONE - how many times the dispatches a kept count must reach to be used without counting again. A tree's changed lines fall
// below that only by undoing work, so a count nearer than this is taken again.
const KEPT_OVER: u64 = 2;
// PROCESS: NONE - how long a check waits for another's count: long enough to outlast a process that holds a copy of the lock for the
// instant it starts, never long enough for a count itself.
const COUNT_WAIT_S: f64 = 0.05;

// [`changed_lines`] for a cascade of `dispatches`: the tree's kept count where one of the same base settles it, and None where another
// call is counting this tree now, whose answer serves both. The count is kept because a tree on `develop` can stand thousands of files
// past `origin/main`, where the diff takes seconds, and a record check's dispatch asks for it.
#[must_use]
pub fn changed_lines_for(root: &Path, base: &str, dispatches: u64) -> Option<u64> {
    let file = karo_text::layout::own_git_dir(root).join(LINES_KEPT);
    let kept = load(&file);
    let lines = kept.get("lines").and_then(Value::as_u64).unwrap_or(0);
    if text(&kept, "base") == base && lines >= dispatches.saturating_mul(KEPT_OVER) {
        return Some(lines);
    }
    let lock = file.with_extension("lock");
    let _counting = karo_os::tool::flock_within(&lock, COUNT_WAIT_S).ok()??;
    let lines = changed_lines(root, base);
    let _ = save(&file, &json!({"base": base, "lines": lines}));
    Some(lines)
}

// Hand-written lines the clone's delta changed against `base`, the window's: what the cascade's dispatches are measured against.
#[must_use]
pub fn changed_lines(root: &Path, base: &str) -> u64 {
    #[cfg(test)]
    COUNTED.with(|n| n.set(n.get() + 1));
    let mut total = 0;
    // No index refresh is written back: a work-tree diff takes the clone's index lock where an entry is stale, and a commit running there
    // would die on it. The count is the same, since a file whose content is unchanged adds 0 lines either way.
    let diff = [
        "-c",
        "diff.autoRefreshIndex=false",
        "diff",
        "--numstat",
        base,
    ];
    for raw in git_stdout(root, &diff).lines() {
        let parts: Vec<&str> = raw.split('\t').collect();
        if parts.len() == 3 && !GEN.is_match(parts[2]).unwrap_or(false) {
            if let (Ok(a), Ok(b)) = (parts[0].parse::<u64>(), parts[1].parse::<u64>()) {
                total += a + b;
            }
        }
    }
    total
}

// What [`close_dispatches`] answers: how many dispatches it closed and how many remain running.
pub struct Closed {
    pub closed: usize,
    pub still_running: usize,
}

// PROCESS: CHECKS_DECIDE_THEN_FREEZE.silent_check_closed
// `make check-closed`: closes the checks on `subject` still running past [`STALE_S`], or the one named by `agent` that a session stopped
// itself. The caller saves the state.
pub fn close_dispatches(
    state: &mut Value,
    subject: &str,
    reason: &str,
    now: f64,
    agent: &str,
) -> Closed {
    let mut closed = 0;
    if let Some(ds) = state.get_mut("dispatches").and_then(Value::as_object_mut) {
        for d in ds.values_mut() {
            let silent = text(d, "state") == "running" && now - t_of(d) > STALE_S;
            let named =
                !agent.is_empty() && text(d, "aid") == agent && text(d, "state") != "answered";
            if has_subject(d, subject) && (silent || named) {
                d["state"] = json!("answered");
                d["closed"] = json!(reason);
                closed += 1;
            }
        }
    }
    Closed {
        closed,
        still_running: running(state, subject, now).len(),
    }
}
