// A repeat round's cap: where a unit's rounds are ruled, what restarts the count in a later batch, and the refusal.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use super::super::{arbiter, git_stdout, map_mut, text};
use super::{open_round, subject_of_path, subject_of_unit, Dispatch, ROUND_CAP, UNIT_FP};
use karo_os::work_base;
use karo_text::pyjson::falsy;

// The feature directory a unit's rounds are filed and ruled in: that of the feature its count began in (`round_home`, else the state's),
// so a ruling is read there whatever feature is active. It is looked for in this tree, then in the home tree, where every ruling is
// recorded (`arbiter::home_root`); None where neither has it.
fn home_dir(state: &Value, root: &Path, unit: &str) -> Option<PathBuf> {
    let home = state
        .get("round_home")
        .and_then(|m| m.get(unit))
        .and_then(Value::as_str)
        .unwrap_or_else(|| text(state, "feature"));
    [root.to_path_buf(), arbiter::home_root(root)]
        .into_iter()
        .find_map(|r| karo_records::features::lookup::dir_named(&r, home))
}

// A unit's home directory ([`home_dir`]) and the rulings recorded there; None where no tree has the directory.
#[must_use]
pub fn home_rulings(
    state: &Value,
    root: &Path,
    unit: &str,
) -> Option<(PathBuf, Map<String, Value>)> {
    home_dir(state, root, unit).map(|d| {
        let ruled = arbiter::rulings_at(root, &d);
        (d, ruled)
    })
}

// Every ruling that can speak to a record check's `unit`: the active feature's, `env` its environment, joined with those of the unit's
// home, whose row wins a trigger both hold. Read in the active feature alone, a round ruled `continue` under the home stays refused.
#[must_use]
pub fn unit_rulings(
    state: &Value,
    root: &Path,
    unit: &str,
    env: &dyn Fn(&str) -> Option<String>,
) -> Map<String, Value> {
    let mut out = arbiter::rulings_in(root, "", env);
    if let Some((_, ruled)) = home_rulings(state, root, unit) {
        out.extend(ruled);
    }
    out
}

// The batch a round is counted in: the tip of the branch work is compared with (`karo_os::work_base`).
#[must_use]
pub fn batch_of(root: Option<&Path>) -> String {
    root.map_or_else(String::new, |r| {
        git_stdout(r, &["rev-parse", work_base::of(r)])
    })
}

// Whether a dispatch in `batch` owes `unit` a fresh count: its last round was counted under another tip of that branch, and its subject
// itself has moved upstream since (`moved_upstream`). A move of the branch alone is not enough: several sessions land between two rounds,
// so the cap would seldom fire.
fn new_cause(state: &Value, root: &Path, unit: &str, batch: &str) -> bool {
    let seen = state
        .get("round_batch")
        .and_then(|m| m.get(unit))
        .and_then(Value::as_str)
        .unwrap_or("");
    let subject = unit.split_once('|').map_or("", |(_, s)| s);
    !seen.is_empty()
        && !batch.is_empty()
        && seen != batch
        && moved_upstream(root, subject, seen, batch)
}

// Whether `subject` itself moved upstream between batches `from` and `to`, other than by this tree's own work.
fn moved_upstream(root: &Path, subject: &str, from: &str, to: &str) -> bool {
    if work_base::of(root) == work_base::DEVELOP {
        moved_on_develop(root, subject, from, to)
    } else {
        moved_on_main(root, subject, from, to)
    }
}

// [`moved_upstream`] on `develop`, whose moves say nothing of who made them: whether a commit of `from..to` that this tree did not make
// changed a file of the subject. The tree's own are the commits its HEAD's reflog says were made in it, known on `develop` by their
// author's time and their subject, which a hand-in and a filing keep. A `from` git cannot read moves nothing.
fn moved_on_develop(root: &Path, subject: &str, from: &str, to: &str) -> bool {
    let made = git_stdout(root, &["log", "-g", "--format=%gs%x01%at %s", "HEAD"]);
    let own: HashSet<&str> = made
        .lines()
        .filter_map(|l| l.split_once('\u{1}'))
        .filter(|(how, _)| how.starts_with("commit"))
        .map(|(_, commit)| commit)
        .collect();
    let format = "--format=%x01%at %s";
    let range = format!("{from}..{to}");
    git_stdout(root, &["log", "--no-merges", "--name-only", format, &range])
        .split('\u{1}')
        .filter_map(|c| c.split_once('\n'))
        .any(|(commit, files)| {
            !own.contains(commit) && files.lines().any(|p| subject_of_path(p) == subject)
        })
}

// [`moved_upstream`] where main is that branch. The ref's reflog,
// which every worktree of the clone shares, marks this clone's pushes `update by push`. A push is taken to carry this clone's work alone:
// of about 150 looked at, none carried a commit made elsewhere. Any other entry, such as a fetch or a pull, is another session's work,
// and counts where it changed a file of the subject. Where the reflog does not reach back to `from` (expired, or no remote tracking log),
// any change of the subject between the two batches counts, whoever made it. A `from` git cannot read moves nothing, so the cap holds and
// the round arbiter rules.
// NAMES MAIN: main's reflog, where there is no develop
fn moved_on_main(root: &Path, subject: &str, from: &str, to: &str) -> bool {
    let common = git_stdout(root, &["rev-parse", "--git-common-dir"]);
    let log = root
        .join(if common.is_empty() { ".git" } else { &common })
        .join("logs/refs/remotes/origin/main");
    let moves: Vec<(String, String, bool)> = std::fs::read_to_string(log)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let (head, why) = l.split_once('\t')?;
            let mut ids = head.split_whitespace();
            Some((
                ids.next()?.to_owned(),
                ids.next()?.to_owned(),
                why.starts_with("update by push"),
            ))
        })
        .collect();
    let changes = |a: &str, b: &str| {
        git_stdout(root, &["diff", "--name-only", a, b])
            .lines()
            .any(|p| subject_of_path(p) == subject)
    };
    moves
        .iter()
        .rposition(|(_, new, _)| new == from)
        .map_or_else(
            || changes(from, to),
            |at| {
                moves[at + 1..]
                    .iter()
                    .any(|(old, new, ours)| !ours && changes(old, new))
            },
        )
}

// The fingerprint of the first unit the bundle carries on `subject` that the record store does not hold as answered, or the link of one
// answered at its words whose link no answer read; "" where every one is answered.
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.moved_link_owes
fn moved_since_answer(root: &Path, text_of: &str, subject: &str) -> String {
    // Read through `karo_text::env`, so that a test sees its own environment and never a session's export.
    let store = record_store(root, karo_text::env::opt("RECORD_CHECKS_DIR").as_deref());
    UNIT_FP
        .captures_iter(text_of)
        .map_while(Result::ok)
        .find(|c| {
            let slug = &c[1];
            let tail = slug.split_once(':').map_or("", |(_, t)| t);
            subject_of_unit(tail) == subject && !answered(&store, slug, &c[2])
        })
        .map(|c| c[2].to_owned())
        .or_else(|| link_moved(&store, text_of, subject))
        .unwrap_or_default()
}

// The first link the bundle's manifest gives on `subject` (`link: <slug> <words>@<links>`) that the unit's answers read other links beside the
// same words and not it, as the record gate's `pair_unread` (`rust/gate/crates/owed/src/record/owed/answers/stored.rs`) has it.
fn link_moved(store: &Path, text_of: &str, subject: &str) -> Option<String> {
    text_of
        .lines()
        .filter_map(|l| l.strip_prefix("link: ")?.split_once(' '))
        .find(|(slug, pair)| {
            let tail = slug.split_once(':').map_or("", |(_, t)| t);
            let words = pair.split('@').next().unwrap_or("");
            let rec = record_of(store, slug);
            let kept = rec.get("links").and_then(Value::as_array);
            let beside: Vec<&str> = kept
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .filter(|p| p.split('@').next() == Some(words))
                .collect();
            subject_of_unit(tail) == subject && !beside.is_empty() && !beside.contains(pair)
        })
        .map(|(_, pair)| format!("link {pair}"))
}

// Where the answer records live: `RECORD_CHECKS_DIR` (a test's throwaway store), else the clone's git dir.
pub(super) fn record_store(root: &Path, given: Option<&str>) -> std::path::PathBuf {
    if let Some(dir) = given.filter(|d| !d.is_empty()) {
        return dir.into();
    }
    let common = git_stdout(root, &["rev-parse", "--git-common-dir"]);
    let path = Path::new(if common.is_empty() { ".git" } else { &common });
    root.join(path).join("record-checks")
}

// `slug` percent-encoded, as the answer records' files are named: every byte but an ASCII letter or digit, `_`, `.`, `-` and `~`.
fn quoted(slug: &str) -> String {
    slug.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"_.-~".contains(&b) {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

fn record_of(store: &Path, slug: &str) -> Value {
    std::fs::read_to_string(store.join(format!("{}.json", quoted(slug))))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(Value::Null)
}

fn answered(store: &Path, slug: &str, fp: &str) -> bool {
    let rec = record_of(store, slug);
    fp == text(&rec, "fingerprint")
        || rec
            .get("answered")
            .and_then(Value::as_array)
            .is_some_and(|a| a.iter().any(|x| x.as_str() == Some(fp)))
}

// The last round a `continue` past round `after` lets run, 0 where none. It is the round the ruling's trigger names, so a ruling on `@6`
// lets round 6 run. Raising the cap by one for each ruling is not enough: where rounds ran past the cap unheld, the raised cap could
// still stand below the round just ruled on.
fn continued_to(rulings: &serde_json::Map<String, Value>, prefix: &str, after: u64) -> u64 {
    rulings
        .iter()
        .filter(|(t, r)| t.starts_with(prefix) && text(r, "ruling") == "continue")
        .map(|(t, _)| arbiter::round_no(t))
        .filter(|&n| n > after)
        .max()
        .unwrap_or(0)
}

pub(super) fn cap_refusal(
    state: &mut Value,
    ask: &Dispatch,
    root: &Path,
    s: &str,
    n: u64,
) -> String {
    let unit = format!("{}|{s}", ask.check);
    let prefix = format!("round:{unit}@");
    let (home, rulings) = home_rulings(state, root, &unit).map_or_else(
        || (None, arbiter::rulings(root, &prefix)),
        |(d, ruled)| (Some(d), ruled),
    );
    let shut = arbiter::closed_of(&rulings, &prefix, None);
    let moved = if shut.is_empty() {
        String::new()
    } else {
        moved_since_answer(root, ask.text, s)
    };
    if !shut.is_empty() && moved.is_empty() {
        return format!("the round arbiter closed {unit} ({shut}) - what is left is filed; the session does not re-ask (FR-011)");
    }
    let base_has_moved = map_mut(state, "rebased")
        .get(&unit)
        .is_some_and(|b| text(b, "fp") == moved);
    if !moved.is_empty() && !base_has_moved {
        map_mut(state, "rebased").insert(unit.clone(), json!({"fp": moved, "n": n}));
    }
    let batch = batch_of(Some(root));
    if open_round(state, s, ask.now).is_empty() && new_cause(state, root, &unit, &batch) {
        map_mut(state, "rebased").insert(unit.clone(), json!({"fp": batch, "n": n, "cause": true}));
        map_mut(state, "round_batch").insert(unit.clone(), json!(batch));
    }
    let rebased = state
        .get("rebased")
        .and_then(|b| b.get(&unit))
        .cloned()
        .unwrap_or(Value::Null);
    let cause = !falsy(rebased.get("cause"));
    let n0 = if !shut.is_empty() || cause {
        rebased.get("n").and_then(Value::as_u64).unwrap_or(0)
    } else {
        0
    };
    let cap = (n0 + ROUND_CAP + arbiter::continues_of(&rulings, &prefix, n0))
        .max(continued_to(&rulings, &prefix, n0));
    // PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped
    if n >= cap {
        let trigger = format!("round:{unit}@{}", n + 1);
        let detail = format!("round {} of {} on {s}", n + 1, ask.check);
        let _ = match home.as_deref() {
            Some(h) => arbiter::trip_under(
                root,
                h,
                &trigger,
                ("round", &unit, &detail),
                &json!(ask.now),
            ),
            None => arbiter::trip(root, &trigger, "round", &unit, &detail, &json!(ask.now), ""),
        };
        return format!(
            "round {} of `{}` on {s} passes its cap of {cap} - {}",
            n + 1,
            ask.check,
            arbiter::refusal(&[format!("round:{unit}@{}", n + 1)], Some(root))
        );
    }
    String::new()
}
