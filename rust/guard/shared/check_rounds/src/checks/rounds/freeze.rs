// The freeze on a page while its checks run, the reversal test and what a cascade counts (from `hm_checks.py`, split from `rounds.rs` at the file-scale bar).

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{json, Value};

use super::super::{load, save};
use super::reply;
use super::text;
use super::{
    dispatches, falsy, git_stdout, has_subject, open_round, running, subject_of_path, t_of, APPLY,
    GEN, SIMILAR, STALE_S, WORD,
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

// Why an Edit to `path` is refused now (FR-003(b)), or "".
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
        // Feature 375 FR-003b, here and in the returned-edits refusal below; both citations left the messages at 451 T170
        // (message-check: a feature number is the code's).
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

// Why `make apply-edits FROM=<reply>` is refused now, or "".
#[must_use]
pub fn apply_refusal(state: &Value, command: &str, now: f64) -> String {
    // a call `l7r_base::make::invoked` reads, never a mention (467 T03: 37 commands of the transcripts to 2026-12-01 - a heredoc, a task
    // title, a perl substitution - were read as one); its `FROM=` read past the heredocs, whose words are no call's
    if !l7r_base::make::invoked(command)
        .iter()
        .any(|t| t == "apply-edits")
    {
        return String::new();
    }
    let unheredoc = l7r_base::shape::strip_heredocs(command);
    let Ok(Some(m)) = APPLY.captures(&unheredoc) else {
        return String::new();
    };
    let from = m[1].trim_matches(|c| c == '\'' || c == '"').to_owned();
    for (path, old, new) in reply::blocks(&reply::reply_file(&from)) {
        let s = subject_of_path(&path);
        if s.is_empty() || open_round(state, &s, now).is_empty() {
            continue;
        }
        if !running(state, &s, now).is_empty() {
            return edit_refusal(state, &path, &old, &new, now);
        }
        let listed = edits_of(state, &s)
            .iter()
            .any(|e| *e == (path.clone(), old.clone(), new.clone()));
        if !listed && !proposed(state, &s, &old, &new) {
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

// The cascade's window: the clone's `origin/main` merge base and its commit time (`hm_checks.window_start`); HEAD and 0 where there
// is no such base.
#[must_use]
pub fn window(root: &Path) -> (String, f64) {
    let base = git_stdout(root, &["merge-base", "HEAD", "origin/main"]);
    if base.is_empty() {
        return (git_stdout(root, &["rev-parse", "HEAD"]), 0.0);
    }
    let since = git_stdout(root, &["show", "-s", "--format=%ct", &base])
        .parse()
        .unwrap_or(0.0);
    (base, since)
}

// When each check dispatch was made, for [`dispatches_since`]; a pre-write source-reader read is not counted.
#[must_use]
pub fn dispatch_times(state: &Value) -> Vec<f64> {
    dispatches(state)
        .into_iter()
        .filter(|d| d.get("prewrite").is_none_or(|p| falsy(Some(p))))
        .map(t_of)
        .collect()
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

// How many times this thread has counted changed lines ([`changed_lines`], its work-tree diff), for the tests (451 T492).
#[cfg(test)]
pub(crate) fn counted() -> usize {
    COUNTED.with(std::cell::Cell::get)
}

// The tree's last count of changed lines, in its own git directory: `{"base": <merge base>, "lines": <count>}`.
const LINES_KEPT: &str = "cascade-lines.json";
// PROCESS: NONE - how far past the dispatches a kept count must stand to be used unasked: a tree's lines fall below twice the
// dispatches only by undoing work, so nearer than this it is counted again
const KEPT_OVER: u64 = 2;
// PROCESS: NONE - how long a check waits for another's count: past the instant a process being started holds a copy of the lock, never
// for a count itself
const COUNT_WAIT_S: f64 = 0.05;

// [`changed_lines`] for a cascade of `dispatches`, the tree's kept count where one of the same base settles it; None where another
// call is counting this tree now, whose answer serves both. WHY (502 T40): `origin/main` moves once a promotion, so a tree on develop
// stood 2,900 files and 145,000 lines past it on 2026-12-22, and the diff took 1.2 to 1.8 s warm and 4.6 to 22 s cold (`git diff
// --numstat`, ten runs over four trees), at every record-check dispatch.
#[must_use]
pub fn changed_lines_for(root: &Path, base: &str, dispatches: u64) -> Option<u64> {
    let file = l7r_base::layout::own_git_dir(root).join(LINES_KEPT);
    let kept = load(&file);
    let lines = kept.get("lines").and_then(Value::as_u64).unwrap_or(0);
    if text(&kept, "base") == base && lines >= dispatches.saturating_mul(KEPT_OVER) {
        return Some(lines);
    }
    let lock = file.with_extension("lock");
    let _counting = l7r_base::tool::flock_within(&lock, COUNT_WAIT_S).ok()??;
    let lines = changed_lines(root, base);
    let _ = save(&file, &json!({"base": base, "lines": lines}));
    Some(lines)
}

// Hand-written lines the clone's delta changed against `base`, the window's; the cascade ratio's base (FR-010).
#[must_use]
pub fn changed_lines(root: &Path, base: &str) -> u64 {
    #[cfg(test)]
    COUNTED.with(|n| n.set(n.get() + 1));
    let mut total = 0;
    // no refresh written back: a work-tree diff takes the clone's index lock where an entry is stale, and a commit there dies on
    // it; the count is the same, since a file whose content is unchanged adds 0 lines either way (451 T446)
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

// The `Close` answer: how many dispatches `close` closed and how many remain running.
pub struct Closed {
    pub closed: usize,
    pub still_running: usize,
}

// `make check-closed`: close the checks on `subject` that went silent, or the one a session stopped itself. The state is saved by the caller.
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
