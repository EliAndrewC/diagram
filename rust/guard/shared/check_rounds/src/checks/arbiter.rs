// The round arbiter's triggers and rulings: which are owed, which hold a dispatch or a gate, and the recording of a trigger. `l7r-gate
// arbiter` records a ruling; here is what that command and the guards share.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Map, Value};

use super::{common_dir, load, map_mut, name_of, text, with_owed, OWED, RULED};
use l7r_os::iso::epoch;
use l7r_os::iso::now;
use l7r_records::features::lookup;
use l7r_text::pyjson::py_text;

// The rulings that close a unit.
const CLOSING: [&str; 2] = ["accept", "process-fault"];
// How many check dispatches a changed line allows before a feature's checks are cascading and, in `CASCADE_MIN`, the fewest dispatches
// before that ratio means anything.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.cascade_tripped
const CASCADE_RATIO: u64 = 1;
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.cascade_tripped
const CASCADE_MIN: u64 = 10;
// The map and building review checks. No page is theirs to freeze: they count toward the cascade, whose threshold was measured with them
// among the checks, and its trip holds them.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.cascade_tripped
pub const REVIEW_CHECKS: [&str; 5] = [
    "glyph-check",
    "settlement-review",
    "fix-check",
    "building-review",
    "size-audit",
];

fn re(pattern: &str) -> Regex {
    l7r_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// An ask's subject naming its feature: `ask:<NNN>-...`, or the number behind words with a task after it, as in the lane's
// `lane-<feature>-<task>`, the session's `spec-463-T028` or `glyph-occasions-emit-449-T351`. The task is what tells a feature from a lane
// batch's own number (`lane-24-fixup`), which reaches three digits too; a word before the number starts with a letter, so a batch's number
// is never read as a word.
static ASK_FEATURE: LazyLock<Regex> =
    LazyLock::new(|| re(r"^ask:(?:(?:[a-z][a-z0-9]*-)+(?=\d{3}-T\d))?(\d{3})-"));
// A plan round's feature: its number, or `standalone` for the standalone tasks' home (`plan:standalone-tasks#S1539`), which has none.
static PLAN_FEATURE: LazyLock<Regex> = LazyLock::new(|| re(r"\|(?:plan|spec):(\d{3}|standalone)-"));
// A spec review's round as the review-round guard writes it, `round:spec-fidelity|<NNN-slug>#<pass>@<n>`: its ruling is filed in that
// feature, so its readers read it there.
static SPEC_ROUND: LazyLock<Regex> =
    LazyLock::new(|| re(r"^round:spec-fidelity\|(\d{3}|standalone)-"));
// A plan review's round as the review-round guard writes it: its feature's directory name, then its task, a repair's id after it
// ([`plan_subject`]).
static PLAN_ROUND: LazyLock<Regex> =
    LazyLock::new(|| re(r"^round:spec-fidelity\|plan:([^#@]+)#([ST]\d+[a-z]?)(?:-r\d+)?@"));
static TASK: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\b([ST]\d+[a-z]?)\b"));
static DISPATCHES: LazyLock<Regex> = LazyLock::new(|| re(r"^(\d+) check dispatches"));
static ISO: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(\d{4})-(\d{2})-(\d{2})(?:[T ](\d{2}):(\d{2})(?::(\d{2})(?:\.(\d{1,6}))?)?)?(Z|[+-]\d{2}(?::?\d{2})?)?$",
    )
});

// A task id a trigger names in either case (`t92`), as tasks.md writes it: `T92`, a lettered one `T12a`.
fn task_id(named: &str) -> String {
    let (letter, rest) = named.split_at(1);
    format!(
        "{}{}",
        letter.to_ascii_uppercase(),
        rest.to_ascii_lowercase()
    )
}

fn group(text_at: &str, pattern: &Regex) -> Option<String> {
    pattern
        .captures(text_at)
        .ok()
        .flatten()
        .and_then(|c| c.get(1).map(|m| m.as_str().to_owned()))
}

// The `ask:` triggers `line` cites, each once in order: `ask:` and its run of letters, digits, `.`, `_`, `-`, a closing `.` or `-` not its
// own. A task whose line cites an open tooling fix's trigger is the one that builds the fix: the builders' queue finds it by this, and the
// builder brief by its own reading of the same form (`rust/gate/crates/task_brief/src/builder_brief/arbiter.rs`).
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

// `(trigger, tooling_fix)` of every arbiter tooling fix open in a feature's rulings, `rows`: a row whose `fix` is `open` and that holds a
// tooling fix, until a `done` or `declined` row names its trigger in `fix_of`. The gate and the builders' queue both read it here, so a
// lane repair waits on the same open fixes the gate counts.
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
        if text(&r, "fix") == "open" && !l7r_text::pyjson::falsy(r.get("tooling_fix")) {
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

// The feature directories under `root`, open or closed, whose name starts with `prefix`, in number order.
#[must_use]
pub fn spec_dirs(root: &Path, prefix: &str) -> Vec<PathBuf> {
    l7r_records::features::feature_dirs(&root.join("specs"))
        .into_iter()
        .filter(|d| l7r_records::features::py_name(d).starts_with(prefix))
        .collect()
}

// The landing lane's feature: a lane batch's own ask is recorded there, and `make task-add F=main` names it.
pub const LANE_FEATURE: &str = "477";

// The number of the feature an ask's subject names ([`ASK_FEATURE`]'s forms), or None: the arbiter's filing and every reader of its rulings
// read it here, so they never disagree on a form.
#[must_use]
pub fn ask_number(trigger: &str) -> Option<String> {
    group(trigger, &ASK_FEATURE)
}

// Whether `trigger` is a lane batch's own ask: `ask:lane-...` naming no feature by [`ask_number`]'s forms (`ask:lane-254-closing`,
// `ask:lane-T301`). It belongs to the lane's record, in [`LANE_FEATURE`]; without this its ruling would go to whatever feature the tree
// happens to point at. The writer and every reader of its rulings ask it here.
#[must_use]
pub fn lane_ask(trigger: &str) -> bool {
    trigger.starts_with("ask:lane-") && ask_number(trigger).is_none()
}

// The directory of the feature `number` that `trigger` names, read where the trigger's task stands now: the standalone tasks' home where it
// is one of theirs or was moved there, else the one directory with that number. No listing of the features
// holds that home, so a search by number alone never finds it.
#[must_use]
pub fn feature_now(root: &Path, number: &str, trigger: &str) -> Option<PathBuf> {
    let number = l7r_records::features::moved::feature_in(root, number, trigger);
    if lookup::is_home(&number) {
        return lookup::dir_named(root, l7r_text::names::STANDALONE);
    }
    let dirs = spec_dirs(root, &format!("{number}-"));
    (dirs.len() == 1).then(|| dirs[0].clone())
}

// The directory of the feature that an ask, a plan round or a spec round names ([`feature_now`]), or the lane's for a lane batch's own ask
// ([`lane_ask`]).
#[must_use]
pub fn asked_feature(root: &Path, trigger: &str) -> Option<PathBuf> {
    let number = ask_number(trigger)
        .or_else(|| lane_ask(trigger).then(|| LANE_FEATURE.to_owned()))
        .or_else(|| group(trigger, &PLAN_FEATURE))
        .or_else(|| group(trigger, &SPEC_ROUND))?;
    feature_now(root, &number, trigger)
}

// The two feature pointers in the environment that `env` reads. `l7r_text::env`, the process's own reader, answers a test build from the
// test thread's own map, so a session's exported `L7R_FEATURE_DIRECTORY` never reaches a test.
fn feature_env(env: Env) -> (String, String) {
    (
        env("L7R_FEATURE_DIRECTORY").unwrap_or_default(),
        env("SPECIFY_FEATURE").unwrap_or_default(),
    )
}

// The environment an `_in` function reads: `l7r_text::env::opt` for the process's, or the reader that a gate crate's root carries
// (`l7r_text::env::Rooted`), so that its tests read their own and never a session's exported pointer.
type Env<'a> = &'a dyn Fn(&str) -> Option<String>;

// The feature `trigger` names, else the active one with the environment's two pointers given: a page session's own first, then the exported
// feature whose directory exists, then `.tooling/feature.json`.
#[must_use]
pub fn feature_dir_from(root: &Path, trigger: &str, own: &str, named: &str) -> Option<PathBuf> {
    if !trigger.is_empty() {
        if let Some(asked) = asked_feature(root, trigger) {
            return Some(asked);
        }
    }
    let own = own.trim().trim_end_matches('/');
    if !own.is_empty() {
        return Some(lookup::dir_at(root, own));
    }
    let named = named.trim().trim_matches('/');
    if let Some(d) = lookup::dir_named(root, named) {
        return Some(d);
    }
    let pointer: Value =
        serde_json::from_str(&std::fs::read_to_string(l7r_os::tooling_home::pointer(root)).ok()?)
            .ok()?;
    let fd = text(&pointer, "feature_directory");
    (!fd.is_empty()).then(|| lookup::dir_at(root, fd.trim_end_matches('/')))
}

// The directory of the feature `trigger` names, else of the active one.
#[must_use]
pub fn feature_dir(root: &Path, trigger: &str) -> Option<PathBuf> {
    feature_dir_in(root, trigger, &l7r_text::env::opt)
}

// [`feature_dir`] with its environment given.
#[must_use]
pub fn feature_dir_in(root: &Path, trigger: &str, env: Env) -> Option<PathBuf> {
    let (own, named) = feature_env(env);
    feature_dir_from(root, trigger, &own, &named)
}

// The triggers owed a ruling, each with its row.
#[must_use]
pub fn owed(root: &Path) -> Map<String, Value> {
    match load(&common_dir(root).join(OWED)) {
        Value::Object(map) => map,
        _ => Map::new(),
    }
}

// The builder's tree in which a plan review's trigger is judged: the pool's tree that holds the task `trigger` names - a plan round's, or
// one named by an ask whose owed `row` says REVIEW=plan - or None for any other trigger, or where no builder's tree holds it. The session's
// own tree may hold only the task's unfilled stub and lack the review's rounds, and an arbiter ruling on those would rule on the wrong
// thing. So the bundle and the ruling (`l7r-gate arbiter`) go to the builder's tree, and the prompt's owed line leaves the trigger to its
// builder.
#[must_use]
pub fn plan_tree(root: &Path, trigger: &str, row: &Value) -> Option<PathBuf> {
    let (feature, tasks) = if let Some(c) = PLAN_ROUND.captures(trigger).ok().flatten() {
        (c[1].to_owned(), vec![c[2].to_owned()])
    } else if trigger.starts_with("ask:") && text(row, "review") == "plan" {
        let ids = TASK.captures_iter(trigger).map_while(Result::ok);
        let ids = ids.map(|c| task_id(&c[1]));
        (text(row, "feature").to_owned(), ids.collect())
    } else {
        return None;
    };
    let common = common_dir(root);
    tasks
        .iter()
        .find_map(|t| l7r_text::builder_pool::holding(&common, &feature, t))
        .filter(|t| t.is_dir())
}

// A record check's round on a page or pop-up (`round:<check>|q:NNNN@N`, `...|modal:<kind>/<name>@N`): its count follows its unit, whatever
// feature is active, so its owed row holds that unit's dispatch under every feature.
#[must_use]
pub fn record_round(v: &Value) -> bool {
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
        || l7r_text::pyjson::falsy(v.get("feature"))
        || d.is_none()
        || d.is_some_and(|d| v.get("feature").and_then(Value::as_str) == Some(name_of(&d).as_str()))
}

// The owed triggers another feature fired, left out of this feature's holds and named so that none vanishes.
#[must_use]
pub fn aside(root: &Path) -> Vec<String> {
    aside_in(root, &l7r_text::env::opt)
}

// [`aside`] with its environment given.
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
    rulings_in(root, trigger, &l7r_text::env::opt)
}

// [`rulings`] with its environment given.
#[must_use]
pub fn rulings_in(root: &Path, trigger: &str, env: Env) -> Map<String, Value> {
    feature_dir_in(root, trigger, env).map_or_else(Map::new, |d| rulings_at(root, &d))
}

// The tree a ruling is recorded in, whatever tree the ask or the ruling ran in: the coordinator's, as the layout resolver names it. The
// writer (`l7r-gate arbiter`) and every reader ([`rulings_at`]) ask it here, so that a `continue` recorded there lifts the refusal in the
// builder's tree that asked. It is `root` itself where that is the coordinator's tree, or has no `.git` of its own (the resolver would walk
// up to whatever repository stands above it). A plan review's trigger is the exception: [`plan_tree`].
#[must_use]
pub fn home_root(root: &Path) -> PathBuf {
    let coordinator = root
        .join(".git")
        .exists()
        .then(|| l7r_text::layout::Layout::of(root).map(|l| l.coordinator()))
        .flatten();
    match coordinator {
        Some(c) if super::resolved(&c) != super::resolved(root) => c,
        _ => root.to_path_buf(),
    }
}

// Where the tree `to` has the feature whose directory `d` stands under `root`, found by the directory's name: a feature open in one tree
// may be closed in the other, so its path in one is not its path in the other. None where `d` is not under `root` or `to` lacks it.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped
#[must_use]
pub fn same_feature(root: &Path, to: &Path, d: &Path) -> Option<PathBuf> {
    d.strip_prefix(root).ok()?;
    lookup::dir_named(to, &name_of(d)).filter(|there| there.is_dir())
}

// `{trigger: its ruling}` of feature directory `d` as [`rulings_of`] reads it, joined with the same feature's ([`same_feature`]) in the home tree
// ([`home_root`]) where `d` lies under `root` and the home tree is another: rulings are recorded there whatever tree asked, and a tree's
// own file can hold others. The home tree's row wins a trigger both hold.
#[must_use]
pub fn rulings_at(root: &Path, d: &Path) -> Map<String, Value> {
    let mut out = rulings_of(d);
    let home = same_feature(root, &home_root(root), d).filter(|h| h != d);
    if let Some(h) = home {
        out.extend(rulings_of(&h));
    }
    out
}

// `{trigger: its ruling}` of the feature directory `d`'s own rulings ([`l7r_records::features::rulings`]).
#[must_use]
pub fn rulings_of(d: &Path) -> Map<String, Value> {
    let mut out = Map::new();
    for line in l7r_text::py_text::py_lines(&l7r_records::features::rulings::text(d)) {
        if let Ok(row) = serde_json::from_str::<Value>(line) {
            if let Some(t) = row.get("trigger").map(py_text) {
                out.insert(t, row);
            }
        }
    }
    out
}

// `round:<unit>@7` -> 7; 0 where the trigger names no round.
#[must_use]
pub fn round_no(trigger: &str) -> u64 {
    trigger
        .rsplit_once('@')
        .map_or(trigger, |(_, tail)| tail)
        .parse()
        .unwrap_or(0)
}

// How many `continue` rulings the round triggers of one unit carry past round `after` (0 for all of them). The rulings are read in the
// feature the prefix names (a plan or spec round's, [`asked_feature`]), where `make arbiter-ruled` files them, else in the active one: read
// in the active feature alone, a plan round's `continue` would go unseen while another feature is active, and its hold would never lift.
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

// Whether a trigger holds a dispatch asked by `who`. A reversal holds only the session, or the builder, whose own Edit made the put-back
// (its `sid` and `by`, stamped by [`trip_as`]): held against everyone, it would refuse builders that never touched the file. A row that
// names no author holds all, and so does any row where the caller gives no asker.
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
    blocking_in(root, unit, gate, &l7r_text::env::opt)
}

// [`blocking`] for a dispatch asked by `who`: a reversal another session or builder made does not hold it ([`holds_who`]).
#[must_use]
pub fn blocking_for(root: &Path, unit: &str, who: Who) -> Vec<String> {
    blocking_core(root, unit, false, Some(who), &l7r_text::env::opt)
}

// [`blocking`] with its environment given.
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

// A list of triggers as a refusal says it: the first few and, where there are more and `root` is known, the `cat` of a file holding them
// all, so that a long list does not swell the refusal.
// PROCESS: GUARD_MESSAGE_TERSE.list_capped
fn named(triggers: &[String], root: Option<&Path>) -> String {
    let rest = root
        .filter(|_| triggers.len() > l7r_base::listed::SHOWN)
        .map(|r| l7r_base::listed::kept(&common_dir(r), triggers))
        .unwrap_or_default();
    l7r_base::listed::inline(triggers, &rest)
}

// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds
fn said(triggers: &[String], batch_root: Option<&Path>, list_root: Option<&Path>) -> String {
    let Some(t) = triggers.first() else {
        return String::new();
    };
    let batched = batch_root.map_or_else(Vec::new, |r| batch_triggers(r, triggers));
    if batched.len() > 1 && batched.contains(t) {
        return format!(
            "{} round triggers are owed together ({}; feature 375 FR-017): ONE ruling for the batch - make arbiter-bundle BATCH=1 TRIGGERS=\"{t}\", dispatch `round-arbiter` on the MANIFEST it prints, then make arbiter-ruled BATCH=1 FILE=<its JSON> AS=round-arbiter. A round you mean to ask about ahead of its cap joins TRIGGERS. The feature goes on elsewhere meanwhile.",
            batched.len(),
            named(&batched, list_root)
        );
    }
    // The refusal does not say why its escape is rarely needed: Claude Code picks up a new agent file in the middle of a session, so
    // `round-arbiter` is seldom missing. The command names a single trigger itself, so only a list is said before it.
    let list = if triggers.len() > 1 {
        format!(" ({})", named(triggers, list_root))
    } else {
        String::new()
    };
    format!(
        "a tripwire is owed its ruling first{list}: make arbiter-bundle TRIGGER=\"{t}\", dispatch `round-arbiter` on the MANIFEST it prints, then make arbiter-ruled TRIGGER=\"{t}\" FILE=<its JSON> AS=round-arbiter. Several units at their cap together (a batch of pop-ups or pages)? `make arbiter-bundle BATCH=1` puts your feature's owed round triggers to ONE ruling. Escape (only if `round-arbiter` is missing from the agent list): ARBITER_OK=\"<reason: 2+ words, 8+ characters>\" on the gate or in the check's prompt - logged."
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

// At least `CASCADE_MIN` dispatches since the last cascade ruling: the half of [`cascade`] that needs no count of changed lines, asked
// first so that a check under it runs no work-tree diff.
#[must_use]
pub fn cascade_can_trip(dispatches: u64, last: u64) -> bool {
    dispatches.saturating_sub(last) >= CASCADE_MIN
}

// An ISO stamp's epoch seconds, 0 where it reads as none.
#[must_use]
pub fn epoch_iso(utc: &str) -> f64 {
    iso_seconds(&utc.replace('Z', "+00:00")).unwrap_or(0.0)
}

// An ISO stamp's epoch seconds, a stamp with no zone taken as UTC, or None where it reads as none.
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

// The next cascade trigger id, and when the last cascade ruling was made, 0 where none was. The time and not the ruling's own count: it
// may have been tripped in another tree of the feature, whose dispatches are none of the asking tree's.
#[must_use]
pub fn cascade_state(root: &Path) -> (String, f64) {
    let ruled: Vec<Value> = rulings(root, "")
        .iter()
        .filter(|(t, _)| t.starts_with("cascade@"))
        .map(|(_, r)| r.clone())
        .collect();
    let last = ruled
        .iter()
        .map(|r| epoch(text(r, "utc")))
        .fold(0.0, f64::max);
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

// Records a trigger for a guard, which never fails its call over a bookkeeping write: true where it is new, false where it is not or could
// not be recorded.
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
        &l7r_text::env::opt,
    )
}

// [`trip`] with its environment given.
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

// Records a trigger once: true when it is new, false where it is owed or ruled already, which changes nothing. `when` is the epoch time
// written, null for the clock's; `review` names the spec or plan review an ask is about; `env` is the environment its feature is read with.
//
// # Errors
//
// No feature resolves to file it under, or the lock or the owed file cannot be had.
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

// [`trip`] for a reversal. Its row names the session and builder whose Edit made the put-back (`sid`, `by`), so it holds only their
// dispatches ([`holds_who`]). Its feature is the root's or, where the root names none, `filed`: the feature the event log filed the Edit
// under. False where it is not new, no feature resolves, or it could not be recorded.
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
        &l7r_text::env::opt,
    )
    .unwrap_or(false)
}

// [`trip`] for a record check's round, filed under its unit's home feature `home` (a directory under `specs/`), where its rulings are read,
// whatever feature is active. False where it is not new or could not be recorded.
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
        &l7r_text::env::opt,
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
    // A trigger is filed under a feature or not at all: a row with no feature is every feature's to [`mine`], so it would hold every
    // builder's check dispatches.
    let feature = filer.home.map_or_else(
        || {
            feature_dir_in(root, trigger, env)
                .map_or_else(|| filer.filed.to_owned(), |d| name_of(&d))
        },
        name_of,
    );
    if feature.is_empty() {
        return Err(format!("{trigger}: no feature to file it under - none is active here (.tooling/feature.json) and the trigger names none"));
    }
    let common = common_dir(root);
    let mut new = false;
    with_owed(&common, &mut |state| {
        // Read under the lock its ruling's pop takes, so a ruling recorded meanwhile in any tree is seen.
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
        let queue = queue_of(root);
        if !queue.is_empty() {
            row.insert("queue".to_owned(), json!(queue));
        }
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

// Whether `trigger` was ruled in `feature` in any tree: a row of the common directory's [`RULED`]. A tree behind the one that ruled holds
// its own rulings alone, and by those it would write the trigger owed again.
#[must_use]
pub fn ruled_anywhere(common: &Path, feature: &str, trigger: &str) -> bool {
    l7r_text::py_text::py_lines(&std::fs::read_to_string(common.join(RULED)).unwrap_or_default())
        .iter()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .any(|row| text(&row, "trigger") == trigger && text(&row, "feature") == feature)
}

// Whether `trigger` is ruled, as the round arbiter's dispatch asks: in its own feature's rulings (the one it names, else the active one) or
// in any tree ([`ruled_anywhere`]).
#[must_use]
pub fn ruled(root: &Path, trigger: &str) -> bool {
    rulings(root, trigger).contains_key(trigger)
        || feature_dir(root, trigger)
            .is_some_and(|d| ruled_anywhere(&common_dir(root), &name_of(&d), trigger))
}

// A ruling's last step: `trigger`, ruled in `feature`, noted in the common directory's [`RULED`] where it is not yet, and its owed row
// popped, both under the owed lock. It is called also where a second ruling is refused, so a row written owed again from a tree that lacked
// the ruling is cleared by the command that finds it.
//
// # Errors
//
// The lock or a file cannot be had.
pub fn pop_ruled(common: &Path, feature: &str, trigger: &str) -> Result<(), String> {
    let mut wrote = Ok(());
    with_owed(common, &mut |state| {
        if !ruled_anywhere(common, feature, trigger) {
            let line = l7r_text::pyjson::dumps(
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

// Pops `trigger`'s owed row under the owed lock, the file written back only where the row was there.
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

// Removes, under the owed lock, every reversal row a builder made (`by` set, [`trip_as`]) whose author is `who`, at its hand-in, where its
// dispatches end. Such a row holds only its builder's dispatches ([`holds_who`]), so once the builder ends nothing would rule on it, and
// only [`sweep_ended`] would clear it, hours later. The session's own rows (no `by`) and an authorless row stay. Writes only where a row
// went.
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

mod batch;
pub use batch::{batch_triggers, batch_triggers_in, queue_of, rounds_left_in};
mod plan_subject;
pub use plan_subject::{plan_subject, subject_parts};
mod queues;
pub use queues::Queues;
mod ended;
pub use ended::{sweep_ended, ENDED_S};
mod ruled;
pub use ruled::ruled_tasks;
mod to_rule;
pub use to_rule::to_rule;

#[cfg(test)]
mod tests;
