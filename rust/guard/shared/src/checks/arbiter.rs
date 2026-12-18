// The round arbiter's triggers and rulings (feature 449 T86, from `scripts/hooks/lib/hm_arbiter.py`): which are owed, which hold a dispatch or a gate, and recording one. Only a QUESTION reaches the GM; the
// ruling itself is recorded by `l7r-gate arbiter`, here the reads and `trip` the guards and that command share.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Map, Value};

use super::{common_dir, load, map_mut, name_of, now, text, with_owed, OWED, RULED};

// The rulings a closing verdict is: `accept` and `process-fault` (`hm_arbiter.RULINGS[1:]`).
const CLOSING: [&str; 2] = ["accept", "process-fault"];
// Dispatches past which a feature's checks are cascading, and the fewest before the ratio means anything (`CASCADE_RATIO`, `CASCADE_MIN`).
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.cascade_tripped
const CASCADE_RATIO: u64 = 1;
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.cascade_tripped
const CASCADE_MIN: u64 = 10;

fn re(pattern: &str) -> Regex {
    crate::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// An ask's subject naming its feature: `ask:<NNN>-...`, or behind words with a task after it - the lane's `lane-<feature>-<task>`
// (461 T128), the session's `spec-463-T028` (468 T50: both were filed in the active feature's log), and longer prefixes such as
// `glyph-occasions-emit-449-T351` (tier review lane-84 f132: four such asks naming 449's T351 sit in 451's log). The task is what
// tells a feature from a lane batch's own number (`lane-24-fixup`, `lane-13-t25`), which reaches three digits too; a prefix word
// starts with a letter, so a batch's number is never read as one.
static ASK_FEATURE: LazyLock<Regex> =
    LazyLock::new(|| re(r"^ask:(?:(?:[a-z][a-z0-9]*-)+(?=\d{3}-T\d))?(\d{3})-"));
static PLAN_FEATURE: LazyLock<Regex> = LazyLock::new(|| re(r"\|(?:plan|spec):(\d{3})-"));
// A spec review's round as the review-round guard writes it, `round:spec-fidelity|<NNN-slug>#<pass>@<n>`: its ruling is filed in
// that feature (feature 451 T179), so its readers read it there.
static SPEC_ROUND: LazyLock<Regex> = LazyLock::new(|| re(r"^round:spec-fidelity\|(\d{3})-"));
static DISPATCHES: LazyLock<Regex> = LazyLock::new(|| re(r"^(\d+) check dispatches"));
static EPOCH: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(\d{4})-(\d{1,2})-(\d{1,2})T(\d{1,2}):(\d{1,2}):(\d{1,2})Z$"));
static ISO: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(\d{4})-(\d{2})-(\d{2})(?:[T ](\d{2}):(\d{2})(?::(\d{2})(?:\.(\d{1,6}))?)?)?(Z|[+-]\d{2}(?::?\d{2})?)?$",
    )
});

fn group(text_at: &str, pattern: &Regex) -> Option<String> {
    pattern
        .captures(text_at)
        .ok()
        .flatten()
        .and_then(|c| c.get(1).map(|m| m.as_str().to_owned()))
}

// GUARD_EDIT_OK: feature 477 T643 - the `ask:` triggers a line cites, read by the queue for the task that builds a fix
// The `ask:` triggers `line` cites, each once in order: `ask:` and its run of letters, digits, `.`, `_`, `-`, a closing `.` or `-`
// not its own (the task crate's `builder_brief::arbiter`'s reading, which briefs such a task its `ARBITER_FIX=`).
#[must_use]
pub fn cited(line: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (i, _) in line.match_indices("ask:") {
        let rest = &line[i + 4..];
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')))
            .unwrap_or(rest.len());
        let t = format!("ask:{}", rest[..end].trim_end_matches(['.', '-']));
        if t.len() > 4 && !out.contains(&t) {
            out.push(t);
        }
    }
    out
}

// GUARD_EDIT_OK: feature 468 T163 - the open tooling fixes' reading moved here from the gate's reviews crate, the queue's to read
// `(trigger, tooling_fix)` of every open arbiter tooling fix in an `arbiter.jsonl`'s `rows` (`hm_arbiter.open_fixes`): a `fix` `open`
// row with a tooling fix, until a `done` or `declined` row names it in `fix_of`. Moved from the gate's `reviews::closing` (468 T163),
// which re-exports it, so the builders' queue reads the same rows: a lane repair waits while its feature's fix is open on
// `origin/main` (`builder_queue::repairs::fixed`).
#[must_use]
pub fn open_fixes_in(rows: &str) -> Vec<(String, String)> {
    let text = |r: &Value, k: &str| r.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
    let py = |v: Option<&Value>| match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    };
    let mut fixes: Vec<(String, String)> = Vec::new();
    for line in rows.lines() {
        let Ok(r) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if text(&r, "fix") == "open" && !super::falsy(r.get("tooling_fix")) {
            let t = py(r.get("trigger"));
            let fix = py(r.get("tooling_fix"));
            match fixes.iter_mut().find(|(k, _)| *k == t) {
                Some(slot) => slot.1 = fix,
                None => fixes.push((t, fix)),
            }
        } else if matches!(text(&r, "status").as_str(), "done" | "declined") {
            let of = py(r.get("fix_of"));
            fixes.retain(|(k, _)| *k != of);
        }
    }
    fixes
}

// The directories under `root/specs` whose name starts with `prefix`, sorted (`sorted(specs.glob("<prefix>*/"))`).
#[must_use]
pub fn spec_dirs(root: &Path, prefix: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(root.join("specs"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(prefix) && e.path().is_dir())
        .map(|e| e.path())
        .collect();
    out.sort();
    out
}

// The landing lane's feature (468 T153; 477, 468's follow-ups, since 468 closed - 477 T02, its FR-006): a lane batch's own ask is
// recorded there, and `make task-add F=main` names it.
pub const LANE_FEATURE: &str = "477";

// The number of the feature an ask's subject names ([`ASK_FEATURE`]'s forms), or None: the arbiter's filing and every reader of
// its rulings read it here, so they never disagree on a form (468 T50).
#[must_use]
pub fn ask_number(trigger: &str) -> Option<String> {
    group(trigger, &ASK_FEATURE)
}

// Whether `trigger` is a lane batch's own ask: `ask:lane-...` naming no feature by [`ask_number`]'s forms (`ask:lane-254-closing`,
// `ask:lane-T301`) - the lane's record's, its [`LANE_FEATURE`] (477 T36: lane-254's ruling went into 479's file, the feature
// `make claim` had pointed the tree at). The writer and every reader of its rulings ask it here.
#[must_use]
pub fn lane_ask(trigger: &str) -> bool {
    trigger.starts_with("ask:lane-") && ask_number(trigger).is_none()
}

// The feature an ask or a plan round names by its number, or the lane's for a lane batch's own ask ([`lane_ask`]), when exactly one
// directory has it (`hm_arbiter.asked_feature`).
#[must_use]
pub fn asked_feature(root: &Path, trigger: &str) -> Option<PathBuf> {
    let number = ask_number(trigger)
        .or_else(|| lane_ask(trigger).then(|| LANE_FEATURE.to_owned()))
        .or_else(|| group(trigger, &PLAN_FEATURE))
        .or_else(|| group(trigger, &SPEC_ROUND))?;
    // GUARD_EDIT_OK: 489 T27 - a new operation: a trigger naming a moved task is read in the feature it moved to (plan D10 (b))
    let number = crate::speckit::moved::feature_in(root, &number, trigger);
    let dirs = spec_dirs(root, &format!("{number}-"));
    (dirs.len() == 1).then(|| dirs[0].clone())
}

// The environment's two feature pointers, read once per call of the public functions - through `shared::env`, which a test
// build reads from the test thread's own map, so a session's exported `L7R_FEATURE_DIRECTORY` never reaches a test (feature 451
// T32: a page session's export turned 17 tests of the check state and its guards, T24's defect in this crate's own tests).
fn feature_env(env: Env) -> (String, String) {
    (
        env("L7R_FEATURE_DIRECTORY").unwrap_or_default(),
        env("SPECIFY_FEATURE").unwrap_or_default(),
    )
}

// The environment an `_in` function reads (feature 451 T38): `shared::env::opt` for the process's, a `Rooted`'s reader for a
// dependent's own.
type Env<'a> = &'a dyn Fn(&str) -> Option<String>;

// `feature_dir` with its environment given: a page session's own first, then the exported feature whose directory exists, then `.specify/feature.json`.
#[must_use]
pub fn feature_dir_from(root: &Path, trigger: &str, own: &str, named: &str) -> Option<PathBuf> {
    if !trigger.is_empty() {
        if let Some(asked) = asked_feature(root, trigger) {
            return Some(asked);
        }
    }
    let own = own.trim().trim_end_matches('/');
    if !own.is_empty() {
        return Some(root.join(own));
    }
    let named = named.trim().trim_matches('/');
    if !named.is_empty() && root.join("specs").join(named).is_dir() {
        return Some(root.join("specs").join(named));
    }
    let pointer: Value =
        serde_json::from_str(&std::fs::read_to_string(root.join(".specify/feature.json")).ok()?)
            .ok()?;
    let fd = text(&pointer, "feature_directory");
    (!fd.is_empty()).then(|| root.join(fd.trim_end_matches('/')))
}

// The active feature (`hm_arbiter.feature_dir`).
#[must_use]
pub fn feature_dir(root: &Path, trigger: &str) -> Option<PathBuf> {
    feature_dir_in(root, trigger, &crate::env::opt)
}

// [`feature_dir`] with its environment given (feature 451 T38: a gate crate passes the reader its root carries,
// `shared::env::Rooted`, so its tests read their own and never a session's exported pointer).
#[must_use]
pub fn feature_dir_in(root: &Path, trigger: &str, env: Env) -> Option<PathBuf> {
    let (own, named) = feature_env(env);
    feature_dir_from(root, trigger, &own, &named)
}

// The owed triggers (`hm_arbiter.owed`).
#[must_use]
pub fn owed(root: &Path) -> Map<String, Value> {
    match load(&common_dir(root).join(OWED)) {
        Value::Object(map) => map,
        _ => Map::new(),
    }
}

// A record check's round on a page or pop-up (`round:<check>|q:NNNN@N`, `...|modal:<kind>/<name>@N`): its count follows its unit,
// whatever feature is active (451 T227: record-format's rounds on 0097 were counted under one feature and unseen under the next),
// so its owed row holds that unit's dispatch and joins the batch under every feature.
fn record_round(v: &Value) -> bool {
    text(v, "kind") == "round"
        && text(v, "unit")
            .split_once('|')
            .is_some_and(|(check, subject)| {
                super::rounds::PAGE_CHECKS.contains(&check)
                    && (subject.starts_with("q:") || subject.starts_with("modal:"))
            })
}

fn mine(root: &Path, v: &Value, env: Env) -> bool {
    let d = feature_dir_in(root, "", env);
    record_round(v)
        || super::falsy(v.get("feature"))
        || d.is_none()
        || d.is_some_and(|d| v.get("feature").and_then(Value::as_str) == Some(name_of(&d).as_str()))
}

// The owed triggers another feature fired, left out of this feature's holds and named so none vanishes (`hm_arbiter.aside`).
#[must_use]
pub fn aside(root: &Path) -> Vec<String> {
    aside_in(root, &crate::env::opt)
}

// [`aside`] with its environment given (feature 451 T38).
#[must_use]
pub fn aside_in(root: &Path, env: Env) -> Vec<String> {
    let mut out: Vec<String> = owed(root)
        .iter()
        .filter(|(_, v)| !mine(root, v, env))
        .map(|(t, v)| {
            let feature = v.get("feature").map_or_else(String::new, py_text);
            format!("{t} (feature {feature})")
        })
        .collect();
    out.sort();
    out
}

// `{trigger: its ruling}` of the active feature, or of the feature `trigger` names.
#[must_use]
pub fn rulings(root: &Path, trigger: &str) -> Map<String, Value> {
    rulings_in(root, trigger, &crate::env::opt)
}

// [`rulings`] with its environment given (feature 451 T38).
#[must_use]
pub fn rulings_in(root: &Path, trigger: &str, env: Env) -> Map<String, Value> {
    feature_dir_in(root, trigger, env).map_or_else(Map::new, |d| rulings_at(root, &d))
}

// The tree a ruling is recorded in (468 T50): the coordinator's, as the layout resolver names it (today the clone, which holds the
// common directory), whatever tree the ask or the ruling ran in; `root` itself where it has no `.git` of its own (the resolver would
// walk up to whatever repository stands above it) or is the coordinator's tree. The writer (`l7r-gate arbiter`) and every reader
// ([`rulings_at`]) ask it here (tier review lane-84 f133: a round cap in a builder's `b<N>` tree read only that tree, so a
// `continue` ruled from it, recorded in the clone, never lifted the refusal).
#[must_use]
pub fn home_root(root: &Path) -> PathBuf {
    let coordinator = root
        .join(".git")
        .exists()
        .then(|| crate::layout::Layout::of(root).map(|l| l.coordinator()))
        .flatten();
    match coordinator {
        Some(c) if super::resolved(&c) != super::resolved(root) => c,
        _ => root.to_path_buf(),
    }
}

// `{trigger: its ruling}` of feature directory `d` as [`rulings_of`] reads it, joined with the same directory of the home tree
// ([`home_root`]) where `d` lies under `root` and the home tree is another: rulings are recorded there whatever tree asked, and a
// tree's own file holds the ones recorded before 468 T50. The home tree's row wins a trigger both hold.
#[must_use]
pub fn rulings_at(root: &Path, d: &Path) -> Map<String, Value> {
    let mut out = rulings_of(d);
    let home = d
        .strip_prefix(root)
        .ok()
        .map(|rel| home_root(root).join(rel))
        .filter(|h| h != d);
    if let Some(h) = home {
        out.extend(rulings_of(&h));
    }
    out
}

// `{trigger: its ruling}` of the feature directory `d`'s `arbiter.jsonl`: a record check's round reads its unit's home feature, the
// one its count began in, whatever feature is active (451 T227).
#[must_use]
pub fn rulings_of(d: &Path) -> Map<String, Value> {
    let mut out = Map::new();
    for line in super::reply::py_lines(
        &std::fs::read_to_string(d.join("arbiter.jsonl")).unwrap_or_default(),
    ) {
        if let Ok(row) = serde_json::from_str::<Value>(line) {
            if let Some(t) = row.get("trigger").map(py_text) {
                out.insert(t, row);
            }
        }
    }
    out
}

// A JSON value as Python's `str()` reads it: text as itself, everything else as JSON.
#[must_use]
pub fn py_text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

// `round:<unit>@7` -> 7; 0 where the trigger names no round (`hm_arbiter._round_no`).
#[must_use]
pub fn round_no(trigger: &str) -> u64 {
    trigger
        .rsplit_once('@')
        .map_or(trigger, |(_, tail)| tail)
        .parse()
        .unwrap_or(0)
}

// How many `continue` rulings the round triggers of one unit carry; with `after`, only those past round `after`. The rulings are
// read where the prefix's own feature files them, as `make arbiter-ruled` does (a plan or spec round, `asked_feature`), else the
// active feature's (451 T240: a plan round's `continue` went unread while another feature was active, so its hold never lifted).
#[must_use]
pub fn continues(root: &Path, prefix: &str, after: u64) -> u64 {
    continues_of(&rulings(root, prefix), prefix, after)
}

// [`continues`] over rulings already read.
#[must_use]
pub fn continues_of(rulings: &Map<String, Value>, prefix: &str, after: u64) -> u64 {
    let n = rulings
        .iter()
        .filter(|(t, r)| {
            t.starts_with(prefix) && text(r, "ruling") == "continue" && round_no(t) > after
        })
        .count();
    u64::try_from(n).unwrap_or(0)
}

fn is_closing(r: &Value) -> bool {
    CLOSING.contains(&text(r, "ruling"))
}

fn lapsed_one(r: &Value, content: Option<&str>) -> bool {
    content.is_some_and(|c| !c.is_empty())
        && !text(r, "content_key").is_empty()
        && Some(text(r, "content_key")) != content
}

// The ruling that closed the unit, or ""; with `content`, a ruling bound to another `content_key` has lapsed.
#[must_use]
pub fn closed(root: &Path, prefix: &str, content: Option<&str>) -> String {
    closed_of(&rulings(root, prefix), prefix, content)
}

// [`closed`] over rulings already read.
#[must_use]
pub fn closed_of(rulings: &Map<String, Value>, prefix: &str, content: Option<&str>) -> String {
    rulings
        .iter()
        .find(|(t, r)| t.starts_with(prefix) && is_closing(r) && !lapsed_one(r, content))
        .map_or_else(String::new, |(_, r)| text(r, "ruling").to_owned())
}

// How many closing rulings on one unit have lapsed against `content`.
#[must_use]
pub fn lapsed(root: &Path, prefix: &str, content: Option<&str>) -> u64 {
    let n = rulings(root, "")
        .iter()
        .filter(|(t, r)| t.starts_with(prefix) && is_closing(r) && lapsed_one(r, content))
        .count();
    u64::try_from(n).unwrap_or(0)
}

// Who made an edit or asks for a dispatch: the hook payload's `session_id` and, for a subagent (a builder), its `agent_id` - ""
// for the main session's own call. The event log writes them as `sid` and `by`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Who<'a> {
    pub sid: &'a str,
    pub by: &'a str,
}

// Whether a trigger holds a dispatch asked by `who`. A reversal is owed only by the session, or the builder, whose own Edit made the
// put-back (its `sid` and `by`, stamped by [`trip_as`]): WHY - on 2026-11-22 a put-back by feature 451's builder on
// `rust/guard/shared/src/speckit.rs` refused every check dispatch of 449 T302's builder, which never touched the file (the round
// arbiter's rulings on `reversal:<file>` in 451's arbiter.jsonl). A row that names no author (one written before this) holds all,
// as before; so does a dispatch whose asker is unknown.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.reversal_tripped
fn holds_who(v: &Value, who: Option<Who>) -> bool {
    let (sid, by) = (text(v, "sid"), text(v, "by"));
    match who {
        Some(w) if text(v, "kind") == "reversal" && !(sid.is_empty() && by.is_empty()) => {
            sid == w.sid && by == w.by
        }
        _ => true,
    }
}

// The unruled triggers that hold the next dispatch on `unit`, or with `gate` the next `make done`.
#[must_use]
pub fn blocking(root: &Path, unit: &str, gate: bool) -> Vec<String> {
    blocking_in(root, unit, gate, &crate::env::opt)
}

// [`blocking`] for a dispatch asked by `who`: a reversal another session or builder made does not hold it ([`holds_who`]).
#[must_use]
pub fn blocking_for(root: &Path, unit: &str, who: Who) -> Vec<String> {
    blocking_core(root, unit, false, Some(who), &crate::env::opt)
}

// [`blocking`] with its environment given (feature 451 T38).
#[must_use]
pub fn blocking_in(root: &Path, unit: &str, gate: bool, env: Env) -> Vec<String> {
    blocking_core(root, unit, gate, None, env)
}

fn blocking_core(root: &Path, unit: &str, gate: bool, who: Option<Who>, env: Env) -> Vec<String> {
    let mut out: Vec<String> = owed(root)
        .iter()
        .filter(|(_, v)| mine(root, v, env))
        .filter(|(_, v)| {
            let kind = text(v, "kind");
            if gate {
                kind == "red-gate"
            } else {
                (matches!(kind, "reversal" | "cascade") && holds_who(v, who))
                    || (kind == "round" && text(v, "unit") == unit)
            }
        })
        .map(|(t, _)| t.clone())
        .collect();
    out.sort();
    out
}

// Every round trigger owed now but a spec review's own, plus any round the session names (`hm_arbiter.batch_triggers`).
#[must_use]
pub fn batch_triggers(root: &Path, extra: &[String]) -> Vec<String> {
    batch_triggers_in(root, extra, &crate::env::opt)
}

// [`batch_triggers`] with its environment given (feature 451 T38).
#[must_use]
pub fn batch_triggers_in(root: &Path, extra: &[String], env: Env) -> Vec<String> {
    let own = owed(root)
        .into_iter()
        .filter(|(t, v)| {
            text(v, "kind") == "round"
                && !t.starts_with("round:spec-fidelity|")
                && mine(root, v, env)
        })
        .map(|(t, _)| t);
    let mut out: Vec<String> = own
        .chain(
            extra
                .iter()
                .filter(|t| t.starts_with("round:") && !t.starts_with("round:spec-fidelity|"))
                .cloned(),
        )
        .collect();
    out.sort();
    out.dedup();
    out
}

// The refusal a tripwire owes, naming the batch where one is owed together.
#[must_use]
pub fn refusal(triggers: &[String], root: Option<&Path>) -> String {
    said(triggers, root, root)
}

// [`refusal`] with no batch asked of `root`, its list of triggers kept under `root`'s git directory past the first few.
#[must_use]
pub fn refusal_unbatched(triggers: &[String], root: &Path) -> String {
    said(triggers, None, Some(root))
}

// A list of triggers as a refusal says it: the first few and the `cat` of a file holding them all where `root` is known and there
// are more (451 T170: a tripwire refusal's list reached a session at 1,358 characters, 2026-11-23).
// PROCESS: GUARD_MESSAGE_TERSE.list_capped
fn named(triggers: &[String], root: Option<&Path>) -> String {
    let rest = root
        .filter(|_| triggers.len() > crate::listed::SHOWN)
        .map(|r| crate::listed::kept(&common_dir(r), triggers))
        .unwrap_or_default();
    crate::listed::inline(triggers, &rest)
}

// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds
fn said(triggers: &[String], batch_root: Option<&Path>, list_root: Option<&Path>) -> String {
    let Some(t) = triggers.first() else {
        return String::new();
    };
    let batched = batch_root.map_or_else(Vec::new, |r| batch_triggers(r, triggers));
    if batched.len() > 1 && batched.contains(t) {
        return format!(
            "{} round triggers are owed together ({}; feature 375 FR-017): ONE ruling for the batch - make arbiter-bundle BATCH=1, dispatch `round-arbiter` on the MANIFEST it prints, then make arbiter-ruled BATCH=1 FILE=<its JSON> AS=round-arbiter. A round you mean to ask about ahead of its cap joins it with TRIGGERS=\"<trigger> ...\". The feature goes on elsewhere meanwhile.",
            batched.len(),
            named(&batched, list_root)
        );
    }
    // 451 T170, message-check's cut: the rule's sources (feature 375 FR-010/FR-011, amendment 2 for the batch) and why the escape
    // is rare - Claude Code picks up a new agent file mid-session, as this one was on 2026-10-10 - are the code's, not the reader's.
    // 451 T240, message-check's cut: one trigger is named by the command itself, so only a list is said before it
    let list = if triggers.len() > 1 {
        format!(" ({})", named(triggers, list_root))
    } else {
        String::new()
    };
    format!(
        "a tripwire is owed its ruling first{list}: make arbiter-bundle TRIGGER=\"{t}\", dispatch `round-arbiter` on the MANIFEST it prints, then make arbiter-ruled TRIGGER=\"{t}\" FILE=<its JSON> AS=round-arbiter. Several units at their cap together (a batch of pop-ups or pages)? `make arbiter-bundle BATCH=1` puts every owed round trigger to ONE ruling. Escape (only if `round-arbiter` is missing from the agent list): ARBITER_OK=\"<reason, two words or more>\" on the gate or in the check's prompt - logged."
    )
}

// Whether an Edit of `path` (digests `old` -> `new`) puts back text an earlier Edit of that file replaced (A -> B -> A).
#[must_use]
pub fn reversal(events: &[Value], path: &str, old: &str, new: &str) -> bool {
    let replaced: Vec<String> = events
        .iter()
        .filter(|e| {
            text(e, "ev") == "PreToolUse"
                && text(e, "tool") == "Edit"
                && e.get("path").map(py_text).as_deref() == Some(path)
        })
        .map(|e| e.get("old").map_or_else(|| "None".to_owned(), py_text))
        .collect();
    !new.is_empty() && replaced.iter().any(|r| r == new) && new != old
}

// Past the ratio with at least `CASCADE_MIN` dispatches, counted since the last cascade ruling.
#[must_use]
pub fn cascade(dispatches: u64, lines: u64, last: u64) -> bool {
    cascade_can_trip(dispatches, last) && dispatches > CASCADE_RATIO * lines.max(1)
}

// At least `CASCADE_MIN` dispatches since the last cascade ruling: the half of [`cascade`] that needs no count of changed lines,
// asked first so a check under it runs no work-tree diff (451 T492).
#[must_use]
pub fn cascade_can_trip(dispatches: u64, last: u64) -> bool {
    dispatches.saturating_sub(last) >= CASCADE_MIN
}

const SECONDS_A_DAY: i64 = 86_400;

fn is_leap(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

// Days from 1970-01-01 to a civil date (Howard Hinnant's algorithm).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let of_era = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + of_era - 719_468
}

// A ruling's `utc` (`%Y-%m-%dT%H:%M:%SZ`) as epoch seconds; 0 where it reads as none (`hm_arbiter._epoch`).
#[must_use]
#[expect(clippy::many_single_char_names, reason = "the fields of a date")]
pub fn epoch(utc: &str) -> f64 {
    let Ok(Some(c)) = EPOCH.captures(utc) else {
        return 0.0;
    };
    let field = |i: usize| {
        c.get(i)
            .map_or(0, |m| m.as_str().parse::<i64>().unwrap_or(0))
    };
    let (y, mo, d, h, mi, s) = (field(1), field(2), field(3), field(4), field(5), field(6));
    let month_days: [i64; 12] = [
        31,
        if is_leap(y) { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let days_in = month_days
        .get(usize::try_from(mo - 1).unwrap_or(99))
        .copied();
    let valid = days_in.is_some_and(|max| (1..=max).contains(&d)) && h < 24 && mi < 60 && s <= 61;
    if !valid {
        return 0.0;
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "epoch seconds for centuries around now fit a double exactly"
    )]
    let secs = (days_from_civil(y, mo, d) * SECONDS_A_DAY + h * 3600 + mi * 60 + s) as f64;
    secs
}

// `datetime.fromisoformat(text.replace("Z", "+00:00")).timestamp()`, 0 where it reads as none (`hm_budget_rounds._utc`).
#[must_use]
pub fn epoch_iso(utc: &str) -> f64 {
    iso_seconds(&utc.replace('Z', "+00:00")).unwrap_or(0.0)
}

// An ISO stamp's epoch seconds (`datetime.fromisoformat(...).timestamp()`), None where it reads as none.
#[must_use]
#[expect(clippy::many_single_char_names, reason = "the fields of a date")]
pub fn iso_seconds(stamp: &str) -> Option<f64> {
    let c = ISO.captures(stamp).ok().flatten()?;
    let field = |i: usize| {
        c.get(i)
            .map_or(0, |m| m.as_str().parse::<i64>().unwrap_or(0))
    };
    let (y, mo, d, h, mi, s) = (field(1), field(2), field(3), field(4), field(5), field(6));
    let plain = format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z");
    let at = epoch(&plain);
    if at == 0.0 && plain != "1970-01-01T00:00:00Z" {
        return None;
    }
    let fraction = c
        .get(7)
        .map_or(0.0, |m| format!("0.{}", m.as_str()).parse().unwrap_or(0.0));
    let offset = c.get(8).map_or(0.0, |m| zone_seconds(m.as_str()));
    Some(at + fraction - offset)
}

// An offset's seconds east of UTC, `+05:30`, `-0100` or `Z`.
fn zone_seconds(zone: &str) -> f64 {
    if zone == "Z" {
        return 0.0;
    }
    let digits: String = zone[1..].chars().filter(char::is_ascii_digit).collect();
    let (h, m) = digits.split_at(2.min(digits.len()));
    let (h, m): (f64, f64) = (h.parse().unwrap_or(0.0), m.parse().unwrap_or(0.0));
    let sign = if zone.starts_with('-') { -1.0 } else { 1.0 };
    sign * (h * 3600.0 + m * 60.0)
}

// The next cascade trigger id, and the dispatches at the last cascade ruling inside the window opened at `since`.
#[must_use]
pub fn cascade_state(root: &Path, since: f64) -> (String, u64) {
    let ruled: Vec<Value> = rulings(root, "")
        .iter()
        .filter(|(t, _)| t.starts_with("cascade@"))
        .map(|(_, r)| r.clone())
        .collect();
    let last = ruled
        .iter()
        .filter(|r| epoch(text(r, "utc")) >= since)
        .map(|r| r.get("dispatches").and_then(Value::as_u64).unwrap_or(0))
        .max()
        .unwrap_or(0);
    (format!("cascade@{}", ruled.len() + 1), last)
}

// `round:<check>|<subject>@N` -> `<check>|<subject>`; "" for any other trigger.
#[must_use]
pub fn unit_of(trigger: &str) -> String {
    let Some(body) = trigger.strip_prefix("round:") else {
        return String::new();
    };
    if !trigger.contains('|') {
        return String::new();
    }
    body.rsplit_once('@')
        .map_or(body, |(before, _)| before)
        .to_owned()
}

fn dispatches_in(detail: &str) -> Option<u64> {
    group(detail, &DISPATCHES).and_then(|d| d.parse().ok())
}

// `try_trip` for a guard, which never fails its call over a bookkeeping write: false where the trigger could not be recorded.
#[must_use]
pub fn trip(
    root: &Path,
    trigger: &str,
    kind: &str,
    unit: &str,
    detail: &str,
    when: &Value,
    review: &str,
) -> bool {
    trip_in(
        root,
        trigger,
        kind,
        unit,
        detail,
        when,
        review,
        &crate::env::opt,
    )
}

// [`trip`] with its environment given (feature 451 T38).
#[must_use]
#[allow(
    clippy::too_many_arguments,
    reason = "trip's seven, and the environment it reads"
)]
pub fn trip_in(
    root: &Path,
    trigger: &str,
    kind: &str,
    unit: &str,
    detail: &str,
    when: &Value,
    review: &str,
    env: Env,
) -> bool {
    try_trip_in(root, trigger, kind, unit, detail, when, review, env).unwrap_or(false)
}

// Record a trigger once (a second firing changes nothing); true when it is new; `Err` where the file could not be written (the door's Python caller raises, as `hm_arbiter.trip` did). `now` is the epoch time written, null for the clock's; `review` names the spec or plan review an ask is about; `env` the
// environment its feature is read with (feature 451 T38: its one caller outside [`trip`], the reviews crate's checkpoint, passes the
// reader its root carries, so the environment-reading `try_trip` it replaced is gone).
//
// # Errors
//
// The lock or the owed file cannot be had.
#[allow(
    clippy::too_many_arguments,
    reason = "try_trip's seven, and the environment it reads"
)]
pub fn try_trip_in(
    root: &Path,
    trigger: &str,
    kind: &str,
    unit: &str,
    detail: &str,
    when: &Value,
    review: &str,
    env: Env,
) -> Result<bool, String> {
    try_trip_row(
        root,
        trigger,
        (kind, unit, detail),
        when,
        review,
        Filer::default(),
        env,
    )
}

// [`trip`] for a reversal, its row naming the session and builder whose Edit made the put-back (`sid`, `by`), so it holds only
// their dispatches ([`holds_who`]), and its feature the root's or, where the root names none (the mirror), `filed`: the feature the
// event log filed the Edit under (feature 451 T179). False where it is not new, no feature resolves, or it could not be recorded.
#[must_use]
pub fn trip_as(
    root: &Path,
    trigger: &str,
    kind: &str,
    unit: &str,
    detail: &str,
    who: Who,
    filed: &str,
) -> bool {
    try_trip_row(
        root,
        trigger,
        (kind, unit, detail),
        &Value::Null,
        "",
        Filer {
            who,
            filed,
            home: None,
        },
        &crate::env::opt,
    )
    .unwrap_or(false)
}

// [`trip`] for a record check's round, filed under its unit's home feature `home` (a directory under `specs/`), where its rulings
// are read, whatever feature is active (451 T227). False where it is not new or could not be recorded.
#[must_use]
pub fn trip_under(
    root: &Path,
    home: &Path,
    trigger: &str,
    (kind, unit, detail): (&str, &str, &str),
    when: &Value,
) -> bool {
    let filer = Filer {
        home: Some(home),
        ..Filer::default()
    };
    try_trip_row(
        root,
        trigger,
        (kind, unit, detail),
        when,
        "",
        filer,
        &crate::env::opt,
    )
    .unwrap_or(false)
}

// Who filed a trigger, the feature to file it under where its root names none, and a record round's home feature, filed under first.
#[derive(Clone, Copy, Default)]
struct Filer<'a> {
    who: Who<'a>,
    filed: &'a str,
    home: Option<&'a Path>,
}

fn try_trip_row(
    root: &Path,
    trigger: &str,
    (kind, unit, detail): (&str, &str, &str),
    when: &Value,
    review: &str,
    filer: Filer,
    env: Env,
) -> Result<bool, String> {
    let who = filer.who;
    let ruled = filer
        .home
        .map_or_else(|| rulings_in(root, trigger, env), rulings_of);
    if ruled.contains_key(trigger) {
        return Ok(false);
    }
    // FILED UNDER A FEATURE OR NOT AT ALL (feature 451 T179): a row with feature "" is every feature's to `mine` - the mirror's
    // `reversal:...context_cap_hooks.rs`, filed so on 2026-11-20, held every builder's check dispatch for days (observed 2026-11-23)
    let feature = filer.home.map_or_else(
        || {
            feature_dir_in(root, trigger, env)
                .map_or_else(|| filer.filed.to_owned(), |d| name_of(&d))
        },
        name_of,
    );
    if feature.is_empty() {
        return Err(format!("{trigger}: no feature to file it under - none is active here (.specify/feature.json) and the trigger names none"));
    }
    let common = common_dir(root);
    let mut new = false;
    with_owed(&common, &mut |state| {
        // read under the lock its ruling's pop takes, so a ruling recorded meanwhile in any tree is seen (477 T321)
        if state.get(trigger).is_some() || ruled_anywhere(&common, &feature, trigger) {
            return false;
        }
        let mut row = Map::new();
        row.insert("kind".to_owned(), json!(kind));
        row.insert("unit".to_owned(), json!(unit));
        row.insert("detail".to_owned(), json!(detail));
        row.insert(
            "t".to_owned(),
            if when.is_null() {
                json!(now())
            } else {
                when.clone()
            },
        );
        row.insert("feature".to_owned(), json!(feature));
        if !review.is_empty() {
            row.insert("review".to_owned(), json!(review));
        }
        if let Some(n) = dispatches_in(detail) {
            row.insert("dispatches".to_owned(), json!(n));
        }
        if !who.sid.is_empty() {
            row.insert("sid".to_owned(), json!(who.sid));
        }
        if !who.by.is_empty() {
            row.insert("by".to_owned(), json!(who.by));
        }
        map_mut(state, trigger);
        state[trigger] = Value::Object(row);
        new = true;
        true
    })?;
    Ok(new)
}

// Whether `trigger` was ruled in `feature` in any tree: a row of the common directory's [`RULED`] (477 T321). WHY: on 2026-12-09
// `round:spec-fidelity|plan:483-process-ident-format#T06@4`, ruled `accept` in 483 T07's pool tree at 17:11:10Z, was written owed
// again at 17:21:44Z by a dispatch from a tree behind staging, which read its own rulings alone.
#[must_use]
pub fn ruled_anywhere(common: &Path, feature: &str, trigger: &str) -> bool {
    super::reply::py_lines(&std::fs::read_to_string(common.join(RULED)).unwrap_or_default())
        .iter()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .any(|row| text(&row, "trigger") == trigger && text(&row, "feature") == feature)
}

// Whether `trigger` is ruled, as the round arbiter's dispatch asks: in its own feature's rulings (the one it names, else the active
// one; never the active one alone, 477 T321) or in any tree ([`ruled_anywhere`]).
#[must_use]
pub fn ruled(root: &Path, trigger: &str) -> bool {
    rulings(root, trigger).contains_key(trigger)
        || feature_dir(root, trigger)
            .is_some_and(|d| ruled_anywhere(&common_dir(root), &name_of(&d), trigger))
}

// A ruling's last step (477 T321): `trigger`, ruled in `feature`, noted in the common directory's [`RULED`] where it is not yet,
// and its owed row popped, both under the owed lock - also where a second ruling is refused, so a row written owed again from a
// tree that lacked the ruling is cleared by the command that finds it.
//
// # Errors
//
// The lock or a file cannot be had.
pub fn pop_ruled(common: &Path, feature: &str, trigger: &str) -> Result<(), String> {
    let mut wrote = Ok(());
    with_owed(common, &mut |state| {
        if !ruled_anywhere(common, feature, trigger) {
            let line = crate::pyjson::dumps(
                &json!({"trigger": trigger, "feature": feature, "t": now()}),
                None,
                false,
            ) + "\n";
            wrote = std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open(common.join(RULED))
                .and_then(|mut f| std::io::Write::write_all(&mut f, line.as_bytes()))
                .map_err(|e| format!("{RULED}: {e}"));
        }
        state
            .as_object_mut()
            .and_then(|map| map.shift_remove(trigger))
            .is_some()
    })?;
    wrote
}

// The stored JSON's `state[trigger]`, popped under the owed lock, written back only where it was there (`record_ruling`'s last step).
//
// # Errors
//
// The lock or the file cannot be had.
pub fn pop_owed(common: &Path, trigger: &str) -> Result<(), String> {
    with_owed(common, &mut |state| {
        state
            .as_object_mut()
            .and_then(|map| map.shift_remove(trigger))
            .is_some()
    })
}

// GUARD_EDIT_OK: feature 477 T278 - a builder's own reversals swept at its hand-in; they hold no one else, so no guard is loosened
// Removes, under the owed lock, every reversal row a builder made (`by` set, [`trip_as`]) whose author is `who` - at its hand-in,
// where its dispatches end. Such a row holds only its builder's dispatches ([`holds_who`]), so once the builder ends nothing rules or
// sweeps it: 477 T278 found 43 in arbiter-owed.json, the oldest at t=1795401656, from clones and pool trees long gone. The
// session's own rows (no `by`) and an authorless row stay. Writes only where a row went.
//
// # Errors
//
// The lock or the file cannot be had.
pub fn sweep_own(common: &Path, who: Who) -> Result<(), String> {
    let own = |v: &Value| {
        !who.by.is_empty()
            && text(v, "kind") == "reversal"
            && text(v, "sid") == who.sid
            && text(v, "by") == who.by
    };
    with_owed(common, &mut |state| {
        let before = state.as_object().map_or(0, Map::len);
        if let Some(map) = state.as_object_mut() {
            map.retain(|_, v| !own(v));
        }
        state.as_object().map_or(0, Map::len) != before
    })
}

// GUARD_EDIT_OK: feature 477 T312 - an ended builder's reversal rows swept; they hold only its own dispatches, which have ended
mod ended;
pub use ended::{sweep_ended, ENDED_S};

#[cfg(test)]
mod tests;
