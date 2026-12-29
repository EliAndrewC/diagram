// One hook event against the check state.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Value};

use super::arbiter;
use super::passes;
use super::planhold;
use super::project::{subject_blocks, Blocks};
use super::rounds::{self, Dispatch, PAGE_CHECKS};
use super::store::page_lists::take_lists;
use super::store::{self, holds_path, readings::take_readings, save_state};
use super::{clone_root, common_dir, load, locked, map_mut, name_of, save, state_path, text};
use karo_base::escape;
use karo_os::iso::now;
use karo_text::pyjson::falsy;

fn parent_of(p: &Path) -> &Path {
    p.parent().map_or(Path::new("."), |d| d)
}
use karo_os::log;

mod part;
use part::Row;
mod verb;
pub use verb::write_refusal;

// Every check a dispatch is counted for: the page checks freeze their subject; `impl-drift` and the review checks count toward the
// cascade alone.
pub fn is_check_kind(check: &str) -> bool {
    PAGE_CHECKS.contains(&check) || arbiter::REVIEW_CHECKS.contains(&check) || check == "impl-drift"
}

const MANIFEST_REASON_TOKENS: [&str; 2] = ["FREEZE_OK", "ARBITER_OK"];
// How the refusal of an arbiter's second dispatch on one trigger ends. A ruling is final, so no escape passes it (375 FR-011).
const RULED_END: &str = "one ruling per trigger, binding";
// The name a restored plan section is recorded under in the usage log (`usage_log`'s registry, which `check tool-signals` reads).
const USAGE_LOG_TOOL: &str = "planhold-restore";

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static MANIFEST_PATH: LazyLock<Regex> = LazyLock::new(|| re(r#"(/[^\s`"'<>)]*MANIFEST\.md)"#));
static TRIGGER_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^trigger: (.+)$"));
static UNIT_UID: LazyLock<Regex> = LazyLock::new(|| re(r"^unit: (\S+)"));

// The bundle that `prompt` names, its `MANIFEST.md`'s path and text; both empty where it names none.
#[must_use]
pub fn manifest_of(prompt: &str) -> (String, String) {
    let Some(path) = MANIFEST_PATH
        .captures(prompt)
        .ok()
        .flatten()
        .and_then(|c| c.get(1).map(|g| g.as_str().to_owned()))
    else {
        return (String::new(), String::new());
    };
    let body = std::fs::read_to_string(&path).unwrap_or_default();
    (path, body)
}

// PROCESS: GUARD_ESCAPE_STATES_REASON.reason_floor
// PROCESS: GUARD_ESCAPE_STATES_REASON.escape_recorded
// Whether `body` holds the escape `token` with a reason of at least two words and eight characters, which is recorded in the guard census;
// a bare token is no escape.
#[must_use]
pub fn escaped(token: &str, body: &str) -> bool {
    let pattern = re(&format!(r#"\b{token}="([^"]*)""#));
    escape::given(&pattern, body).is_some_and(|why| cleared(token, &why))
}

// PROCESS: GUARD_ESCAPE_STATES_REASON.used_not_mentioned
// `escaped` of a Bash command, where a token searched for, quoted or written in a heredoc is a mention and passes nothing.
fn escaped_by(token: &str, command: &str) -> bool {
    let whys = escape::reasons_used(command, token);
    whys.iter().any(|why| cleared(token, why))
}

// Whether `reason` clears the floor; one that does is recorded.
fn cleared(token: &str, reason: &str) -> bool {
    if !escape::enough(reason) {
        return false;
    }
    let shown: String = reason.chars().take(200).collect();
    let _ = log::write(&log::Entry {
        guard: "checks",
        // ESCAPE RECORDED HERE: ARBITER_OK, BATCH_OK, FREEZE_OK
        event: "escaped",
        detail: &shown,
        rule: &token.to_lowercase().replace('_', "-"),
        context: None,
        input: &Value::Null,
        session_name: "",
    });
    true
}

// The directory a call with no `cwd` ran in (Claude Code sends one with every hook; a test's call may not): the process's working
// directory. In a test (`karo_text::env::real`), the test thread's own `PWD`, or no tree where the test names none: by the process's
// directory, a test's call with no `cwd` would reach a live clone's check state and could write a held plan section back.
fn here() -> String {
    if karo_text::env::real() {
        return std::env::current_dir()
            .map(|d| d.to_string_lossy().into_owned())
            .unwrap_or_default();
    }
    karo_text::env::opt("PWD").unwrap_or_else(|| "/nonexistent-karo-test-cwd".to_owned())
}

// The tree a call's work is in, which the plan hold snapshots, judges and writes back. A Bash call's is where its command lands as the walk
// reads its `cd`s and `-C`s: its first write's tree, else the tree it ends in. A builder's `cd <worktree> && sed -i ... plan.md` runs with
// the session's clone as its cwd, and judged there it would be neither refused nor written back. A command naming no `cd` or `-C` lands in
// its cwd and is not walked; any other tool's call is its cwd's tree.
pub(crate) fn call_root(payload: &Value) -> Option<std::path::PathBuf> {
    let cwd = cwd_of(payload);
    let input = tool_input(payload);
    let command = text(&input, "command");
    if text(payload, "tool_name") == "Bash" && (command.contains("cd ") || command.contains("-C "))
    {
        let home = karo_text::env::var("HOME");
        let walk = karo_tree_walk::tree::walk_judged(command, Some(&cwd), "", &home);
        let landed = walk
            .targets
            .iter()
            .find_map(|t| t.path.as_deref())
            .or(walk.final_dir.as_deref());
        if let Some(root) = landed.and_then(clone_root) {
            return Some(root);
        }
    }
    clone_root(&cwd)
}

// The directory of the call `payload` describes: its `cwd`, else [`here`].
#[must_use]
pub fn cwd_of(payload: &Value) -> String {
    let cwd = text(payload, "cwd");
    if cwd.is_empty() {
        here()
    } else {
        cwd.to_owned()
    }
}

// One hook event: a refusal message (the hook exits 2 with it) or "". A lock is taken only where the event changes what it guards; a read
// needs none, since `save` renames a whole file into place.
pub fn handle(mode: &str, payload: &Value, at: Option<f64>) -> String {
    let Some(path) = state_path(&cwd_of(payload)) else {
        return String::new();
    };
    let t = at.unwrap_or_else(now);
    let tool = text(payload, "tool_name");
    match (mode, tool) {
        ("dispatch", "Agent") => dispatch_call(payload, &path, t),
        ("passed", "Agent") => {
            passed_call(payload, &path, t);
            String::new()
        }
        ("launched", "Agent" | "TaskStop") | ("returned", _) => {
            book_call(mode, tool, payload, &path, t);
            String::new()
        }
        ("after", _) => after_call(payload, &holds_path(&path)),
        ("edit", _) => edit_call(payload, tool, &path, t),
        _ => String::new(),
    }
}

// The holds' file at `path` put through `change`: asked first on a copy, and only where that changes it done again under the holds' lock
// and saved, so a call that changes no hold waits for none.
fn change_holds(path: &Path, change: &dyn Fn(&mut Value)) {
    let changed = |mut state: Value| {
        let was = state.clone();
        change(&mut state);
        (state != was).then_some(state)
    };
    if changed(load(path)).is_none() {
        return;
    }
    let held = locked(path);
    if let Some(state) = changed(load(path)) {
        let _ = save(path, &state);
    }
    drop(held);
}

// The end of a call: a held text it changed written back, and the refusal that says so. The lock is taken only where a text kept for
// the call's tree differs from what stands there now.
fn after_call(payload: &Value, path: &Path) -> String {
    let root = call_root(payload);
    let tid = text(payload, "tool_use_id");
    if !planhold::owes_restore(&load(path), root.as_deref(), tid) {
        return String::new();
    }
    let held = locked(path);
    let mut state = load(path);
    let was = state.clone();
    let msg = planhold::restore(&mut state, root.as_deref(), tid);
    if state != was {
        let _ = save(path, &state);
    }
    drop(held);
    if let Some(r) = root.filter(|_| !msg.is_empty()) {
        karo_base::usage::append(&common_dir(&r), USAGE_LOG_TOOL, "step", "changed");
    }
    msg
}

// The feature a state counts under, its root read off where the state file sits.
fn current_feature(path: &Path, payload: &Value) -> String {
    let parent = parent_of(path);
    let owner = if name_of(parent) == ".git" {
        parent_of(parent).to_path_buf()
    } else {
        std::path::PathBuf::from(cwd_of(payload))
    };
    arbiter::feature_dir(&owner, "").map_or_else(String::new, |d| name_of(&d))
}

fn tool_input(payload: &Value) -> Value {
    payload
        .get("tool_input")
        .filter(|v| v.is_object())
        .cloned()
        .unwrap_or_else(|| json!({}))
}

fn str_values(ti: &Value) -> String {
    ti.as_object()
        .into_iter()
        .flatten()
        .map(|(_, v)| karo_text::pyjson::py_text(v))
        .collect::<Vec<_>>()
        .join(" ")
}

// An Agent call's response, and whether its agent runs in the background.
fn response_of(payload: &Value) -> (Value, bool) {
    let resp = payload
        .get("tool_response")
        .filter(|v| v.is_object())
        .cloned()
        .unwrap_or(json!({}));
    let background = text(&resp, "status") == "async_launched";
    (resp, background)
}

// The agent a `TaskStop` stopped, or "" where it names none.
fn stopped_by(payload: &Value) -> String {
    let ti = tool_input(payload);
    let task = text(&ti, "task_id");
    let id = if task.is_empty() {
        text(&ti, "shell_id")
    } else {
        task
    };
    id.to_owned()
}

// A launch or a return: its hold, then its check's row. One that no hold or row names takes no lock and writes nothing, since this runs at
// the end of every Agent call.
fn book_call(mode: &str, tool: &str, payload: &Value, path: &Path, t: f64) {
    passes::log_pass(parent_of(path), mode, payload, t);
    change_holds(&holds_path(path), &|holds| match (mode, tool) {
        ("launched", "Agent") => {
            let (resp, background) = response_of(payload);
            let (tid, aid) = (text(payload, "tool_use_id"), text(&resp, "agentId"));
            planhold::launched(holds, tid, aid, background, &launched_at(payload, aid));
        }
        ("launched", _) => planhold::returned(holds, &stopped_by(payload)),
        _ => planhold::returned(holds, text(payload, "agent_id")),
    });
    if !concerns(mode, tool, &part::rows_at(path), payload, t) {
        return;
    }
    let feature = current_feature(path, payload);
    let held = locked(path);
    let mut state = load(path);
    switch_feature(&mut state, &feature);
    book_keep(mode, tool, &mut state, payload, path, t);
    let _ = save_state(path, &mut state, t);
    drop(held);
}

// Where a launched agent's transcript is: beside its session's own (`transcript_path`, `<session>.jsonl`), at
// `<session>/subagents/agent-<id>.jsonl`; "" where the payload names no session.
fn launched_at(payload: &Value, agent_id: &str) -> String {
    text(payload, "transcript_path")
        .strip_suffix(".jsonl")
        .map_or_else(String::new, |session| {
            format!("{session}/subagents/agent-{agent_id}.jsonl")
        })
}

// The check state of the clone the call `payload` was made in, with its path, as a dispatch made now counts it: under the feature now
// active. It is read with no lock, for a guard of the project's own that judges a dispatch by it and changes nothing of it.
#[must_use]
pub fn state_now(payload: &Value) -> Option<(PathBuf, Value)> {
    let path = state_path(&cwd_of(payload))?;
    let mut state = load(&path);
    switch_feature(&mut state, &current_feature(&path, payload));
    Some((path, state))
}

// A launch's or a return's bookkeeping, the state saved by the caller.
fn book_keep(mode: &str, tool: &str, state: &mut Value, payload: &Value, path: &Path, t: f64) {
    match (mode, tool) {
        ("launched", "Agent") => {
            let (resp, background) = response_of(payload);
            let (tid, aid) = (text(payload, "tool_use_id"), text(&resp, "agentId"));
            let reply_text = super::reply::response_text(&resp);
            take_lists(path, state, &rounds::touched(state, tid, aid));
            take_lists(path, state, &rounds::block_pages(&reply_text));
            rounds::launched(
                state,
                tid,
                aid,
                background,
                &reply_text,
                Some(&rounds::replies(path)),
            );
            rounds::placed(state, aid, &launched_at(payload, aid));
        }
        // PROCESS: CHECKS_DECIDE_THEN_FREEZE.silent_check_closed
        ("launched", "TaskStop") => {
            let stopped = stopped_by(payload);
            for d in map_mut(state, "dispatches").values_mut() {
                if text(d, "aid") == stopped && matches!(text(d, "state"), "running" | "pending") {
                    d["state"] = json!("answered");
                    d["closed"] = json!("stopped by the session (TaskStop)");
                }
            }
        }
        _ => {
            let pages = rounds::touched(state, "", text(payload, "agent_id"));
            take_lists(path, state, &pages);
            rounds::pair_wave(
                state,
                text(payload, "agent_id"),
                text(payload, "agent_transcript_path"),
                t,
            );
            let reply_text = super::reply::reply_of(
                text(payload, "agent_transcript_path"),
                text(payload, "last_assistant_message"),
            );
            take_lists(path, state, &rounds::block_pages(&reply_text));
            rounds::returned(
                state,
                text(payload, "agent_id"),
                &reply_text,
                Some(&rounds::replies(path)),
            );
            rounds::placed(
                state,
                text(payload, "agent_id"),
                text(payload, "agent_transcript_path"),
            );
        }
    }
}

// A state counted under another feature than `feature` switched to it, by the next call that saves the state.
fn switch_feature(state: &mut Value, feature: &str) {
    if state.get("feature").and_then(Value::as_str) != Some(feature) {
        // A record check's count follows its unit, whatever feature is active: wiped at a change of feature, the rounds of one unit spread
        // over several features would never reach the cap. So nothing is wiped, and a unit counted before keeps the feature it was counted
        // in as its home, where its triggers are filed and ruled.
        let old = text(state, "feature").to_owned();
        let units: Vec<String> = state
            .get("rounds")
            .and_then(Value::as_object)
            .map(|m| m.keys().cloned().collect())
            .unwrap_or_default();
        let homes = map_mut(state, "round_home");
        for unit in units.into_iter().filter(|_| !old.is_empty()) {
            homes.entry(unit).or_insert_with(|| json!(old));
        }
        state["feature"] = json!(feature);
    }
}

// Whether a launch or a return books anything: an Agent launch whose call id is a dispatch's; a `TaskStop` or a return whose agent is a
// dispatch's, or a return that a wave dispatch still waiting for its agent at `now` could be paired with (`rounds::pair_wave`, its wait
// bounded by `rounds::wave_waits`).
fn concerns(
    mode: &str,
    tool: &str,
    rows: &HashMap<String, Row>,
    payload: &Value,
    now: f64,
) -> bool {
    if mode == "launched" && tool == "Agent" {
        return rows.contains_key(text(payload, "tool_use_id"));
    }
    if mode == "launched" {
        let stopped = stopped_by(payload);
        return !stopped.is_empty() && rows.values().any(|d| d.aid == stopped);
    }
    let aid = text(payload, "agent_id");
    rows.values()
        .any(|d| d.aid == aid || (d.wave && rounds::wave_waits(&d.state, d.reply, d.t, now)))
}

// The refusal of a page check whose pages' words the project's program did not give, `why`: with none to compare, a repeated round would
// pass for a first look at the words, and a block put back would trip nothing.
fn unread_pages(why: &str) -> String {
    format!("the check's round cannot be judged: {why}. Mend that, then send the check again; one that cannot wait: ARBITER_OK=\"<reason: 2+ words, 8+ characters>\" in its prompt")
}

// An Agent call before it runs: a check's dispatch put in the state, or its refusal. The state and its lock are for a check alone. The
// cascade counts it only once every guard has let it through ([`passed_call`]).
fn dispatch_call(payload: &Value, path: &Path, t: f64) -> String {
    let ti = &tool_input(payload);
    let check = text(ti, "subagent_type").to_owned();
    let root = clone_root(&cwd_of(payload));
    let prompt = text(ti, "prompt").to_owned();
    if check == "round-arbiter" {
        let (_, body) = manifest_of(&prompt);
        let trigger = TRIGGER_LINE
            .captures(&body)
            .ok()
            .flatten()
            .map(|c| c[1].trim().to_owned());
        if let (Some(r), Some(trig)) = (root.as_deref(), trigger) {
            // the rulings of its trigger's own feature, and any tree's; its owed row is cleared with the refusal
            if arbiter::ruled(r, &trig) {
                let d = arbiter::feature_dir(r, &trig).map_or_else(String::new, |d| name_of(&d));
                let _ = arbiter::pop_ruled(&common_dir(r), &d, &trig);
                return format!("{trig} is already ruled - {RULED_END}");
            }
        }
        return String::new();
    }
    if ["plan-review", "spec-fidelity", "rule-check"].contains(&check.as_str()) {
        let tid = text(payload, "tool_use_id");
        let id = if tid.is_empty() {
            karo_text::pyjson::py_float(t)
        } else {
            tid.to_owned()
        };
        change_holds(&holds_path(path), &|holds| {
            planhold::hold(holds, &id, &prompt, t, root.as_deref());
        });
    }
    if !is_check_kind(&check) {
        return String::new();
    }
    let (manifest, body) = manifest_of(&prompt);
    let freeze_ok = escaped("FREEZE_OK", &prompt);
    let arbiter_ok = escaped("ARBITER_OK", &prompt);
    if !escaped("BATCH_OK", &prompt) {
        if let Some(held) = batch_refusal(root.as_deref(), &check, &body, t) {
            return held;
        }
    }
    let tid_given = text(payload, "tool_use_id");
    let tid = if tid_given.is_empty() {
        karo_text::pyjson::py_float(t)
    } else {
        tid_given.to_owned()
    };
    let subjects = match PAGE_CHECKS.contains(&check.as_str()) {
        true => rounds::subjects_of_manifest(&body),
        false => Vec::new(),
    };
    let asked = root.as_deref().map(|r| subject_blocks(r, &subjects));
    let blocks = match asked.unwrap_or_else(|| Ok(Blocks::new())) {
        Ok(blocks) => blocks,
        // the escape that passes a round unjudged passes one that cannot be judged
        Err(_) if arbiter_ok => Blocks::new(),
        // PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said
        Err(why) => return unread_pages(&why),
    };
    let ask = Dispatch {
        blocks: &blocks,
        tid: &tid,
        check: &check,
        manifest: &manifest,
        text: &body,
        now: t,
        root: root.as_deref(),
        freeze_ok,
        arbiter_ok,
        who: arbiter::Who {
            sid: text(payload, "session_id"),
            by: text(payload, "agent_id"),
        },
    };
    let feature = current_feature(path, payload);
    let held = locked(path);
    let mut state = load(path);
    switch_feature(&mut state, &feature);
    let out = count_dispatch(&mut state, &ask, &prompt, path);
    drop(held);
    out
}

// A check's dispatch that every guard let through: its row marked so, and the cascade asked. A call another guard refused never comes
// here, so its row, which no launch will answer, is not counted.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.cascade_tripped
fn passed_call(payload: &Value, path: &Path, t: f64) {
    let held = locked(path);
    let mut state = load(path);
    let Some(row) = map_mut(&mut state, "dispatches").get_mut(text(payload, "tool_use_id")) else {
        return;
    };
    row["passed"] = json!(true);
    let _ = save_state(path, &mut state, t);
    drop(held);
    // The lock is every tree's, so no work-tree diff runs under it: the diff can take many seconds, and every other tree's check
    // dispatches, launches and returns would queue behind it. The cascade's question refuses nothing of this call (its trip holds the
    // next dispatch), so it is asked once the lock is let go.
    if let Some(r) = clone_root(&cwd_of(payload)) {
        cascade_check(&|since| times(&state, path, &r, since, t), &r, t);
    }
}

// A counted check's dispatch put into the state and saved, its lock held by the caller; its refusal, or "".
fn count_dispatch(state: &mut Value, ask: &Dispatch, prompt: &str, path: &Path) -> String {
    let texts = match ask.root {
        Some(r) if PAGE_CHECKS.contains(&ask.check) => versions(state, path, r, ask),
        _ => Vec::new(),
    };
    if PAGE_CHECKS.contains(&ask.check) {
        // these pages' lists and no other's, which the save below puts back in their files
        let pages = rounds::subjects_of_manifest(ask.text);
        take_readings(path, state, &pages);
        take_lists(path, state, &pages);
    }
    let out = rounds::dispatch(state, ask);
    if !out.is_empty() {
        return out;
    }
    if ask.tid.starts_with("wave:") {
        let row = &mut map_mut(state, "dispatches")[ask.tid];
        row["wave"] = json!(rounds::wave_key(prompt));
        row["wave_len"] = json!(collapsed_len(prompt));
    }
    // before the state's save, which moves texts still kept in the state only to a page with no file yet
    for (file, texts) in &texts {
        let _ = save(file, texts);
    }
    let _ = save_state(path, state, ask.now);
    out
}

fn collapsed_len(prompt: &str) -> usize {
    prompt
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .count()
}

// Each of a bundle's pages whose text is not the last kept for it, with its file and texts to write once the dispatch is counted; a
// block an earlier text held and a later one dropped, back again, trips its trigger.
fn versions(state: &Value, path: &Path, root: &Path, ask: &Dispatch) -> Vec<(PathBuf, Value)> {
    let mut out = Vec::new();
    for s in rounds::subjects_of_manifest(ask.text) {
        let cur = ask.blocks.get(&s).map_or(&[][..], Vec::as_slice);
        let mut vs = store::versions_of(path, state, &s);
        let last_is_cur = vs.last().and_then(Value::as_array).is_some_and(|l| {
            l.iter().filter_map(Value::as_str).collect::<Vec<_>>()
                == cur.iter().map(String::as_str).collect::<Vec<_>>()
        });
        if !cur.is_empty() && !last_is_cur {
            vs.push(json!(cur));
            let overflow = vs.len().saturating_sub(12);
            vs.drain(..overflow);
            let history: Vec<Vec<String>> = vs
                .iter()
                .map(|v| {
                    v.as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|x| x.as_str().map(str::to_owned))
                        .collect()
                })
                .collect();
            // PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.reversal_tripped
            let back = rounds::oscillation(&history);
            if !back.is_empty() {
                let trig = format!("reversal:{s}@{}", history.len());
                let detail = format!("{s}: a block dropped earlier is back - \"{back}...\"");
                let _ = arbiter::trip(root, &trig, "reversal", &s, &detail, &json!(ask.now), "");
            }
            out.push((store::versions_path(path, &s), json!(vs)));
        }
    }
    out
}

// When each check dispatch of the tree `root`, in a window opened at `since`, was made. The ended checks' records leave the state for their log after
// [`store::KEPT_S`], their times staying in it for [`store::UNHEARD_S`], so only a window opened before that is counted from the log.
fn times(state: &Value, path: &Path, root: &Path, since: f64, t: f64) -> Vec<f64> {
    if since < t - store::UNHEARD_S {
        rounds::dispatch_times(&store::load_all(path), root)
    } else {
        let mut all = rounds::dispatch_times(state, root);
        all.extend(store::ended_times(state, &root.to_string_lossy()));
        all
    }
}

// The cascade asked of one tree: its own check dispatches since it left `develop`, or since its builder took it where that is later, over
// its own changed lines.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.cascade_tripped
fn cascade_check(times: &dyn Fn(f64) -> Vec<f64>, root: &Path, t: f64) {
    let (base, left) = rounds::window(root);
    let since = left.max(rounds::taken_at(root));
    let made = times(since);
    let n = rounds::dispatches_since(&made, since);
    let (trigger, ruled) = arbiter::cascade_state(root);
    let last = n - rounds::dispatches_since(&made, since.max(ruled));
    // the minimum first: under it the trip cannot fire, so the work-tree diff is not run
    if !arbiter::cascade_can_trip(n, last) {
        return;
    }
    let Some(lines) = rounds::changed_lines_for(root, &base, n) else {
        return;
    };
    if arbiter::cascade(n, lines, last) {
        let _ = arbiter::trip(
            root,
            &trigger,
            "cascade",
            "",
            &format!("{n} check dispatches over {lines} changed lines"),
            &json!(t),
            "",
        );
    }
}

const POPUP_AGENTS: [&str; 3] = ["modal-form", "modal-depiction", "modal-research"];
const BATCHES: &str = "modal-batches.json";
const BATCHES_FRESH_S: f64 = 7200.0;

fn unit_uid(line: &str) -> Option<String> {
    let c = UNIT_UID.captures(line).ok().flatten()?;
    c[1].split_once(':').map(|(_, rest)| rest.to_owned())
}

// A pop-up agent sent on ONE pop-up while `make record-owed` names it in a batch of two or more for the same agent; the refusal, or None.
fn batch_refusal(root: Option<&Path>, check: &str, body: &str, t: f64) -> Option<String> {
    let root = root?;
    if !POPUP_AGENTS.contains(&check) {
        return None;
    }
    let uids: std::collections::BTreeSet<String> = body.lines().filter_map(unit_uid).collect();
    if uids.len() != 1 {
        return None;
    }
    let uid = uids.into_iter().next().unwrap_or_default();
    let gd = super::git_stdout(
        root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    );
    let rec: Value =
        serde_json::from_str(&std::fs::read_to_string(Path::new(&gd).join(BATCHES)).ok()?).ok()?;
    let kinds: Vec<String> = rec
        .get("batches")
        .and_then(|b| b.get(check))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    let utc = rec.get("utc").and_then(Value::as_f64).unwrap_or(0.0);
    if t - utc > BATCHES_FRESH_S
        || kinds.len() < 2
        || !kinds
            .iter()
            .any(|k| uid == *k || uid.ends_with(k.as_str()) || k.ends_with(uid.as_str()))
    {
        return None;
    }
    Some(batch_said(check, &kinds))
}

// The batch refusal's words over its pop-ups: one agent on them all. Its list is its fix command's argument, so it is never capped
// (`karo_base::listed`); `rust/guard/src/suite_tools/messages/worst.rs` judges it at its worst case instead. `, batched` ends it, since
// [`escape_for`] reads its escape, `BATCH_OK`, from that.
#[must_use]
// PROCESS: GUARD_MESSAGE_TERSE.list_capped
pub fn batch_said(check: &str, kinds: &[String]) -> String {
    format!(
        "{} pop-ups owe {check} together - send ONE agent on them all: make modal-bundle KIND=\"{}\" FOR={check}, batched",
        kinds.len(),
        kinds.join(" ")
    )
}

// A call before it runs: the held texts of its tree kept, then its refusal, or "". It changes nothing of the check state, so it reads that
// with no lock, and only where a freeze can be asked: for a page with a subject, edited or named by a reply `apply-edits` puts in.
fn edit_call(payload: &Value, tool: &str, path: &Path, t: f64) -> String {
    let ti = &tool_input(payload);
    let root = clone_root(&cwd_of(payload));
    let tree = call_root(payload);
    let holds = holds_path(path);
    if !falsy(load(&holds).get("plan_holds")) {
        change_holds(&holds, &|h| planhold::snapshot(h, tree.as_deref(), t));
    }
    let held = planhold::refusal(&load(&holds), tree.as_deref(), tool, ti, t);
    if !held.is_empty() {
        return held;
    }
    let pages = match tool {
        "Bash" => rounds::applied_pages(text(ti, "command")),
        "Edit" | "Write" | "MultiEdit" => vec![rounds::subject_of_path(text(ti, "file_path"))],
        _ => Vec::new(),
    };
    let mut state = super::empty();
    let unread = tool == "Bash" && rounds::applies_unread(text(ti, "command"));
    if unread || pages.iter().any(|s| !s.is_empty()) {
        // the state first: a return files its edits before the state says it returned
        state = load(path);
        take_lists(path, &mut state, &pages);
    }
    let state = &state;
    if tool == "Bash" {
        let command = text(ti, "command");
        if let Some(r) = root
            .as_deref()
            // the gate, read by the one make detector, as `record_edit_gate`'s prefilter reads it
            .filter(|_| {
                karo_base::make::invoked(command)
                    .iter()
                    .any(|t| t == "done")
            })
        {
            // PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.red_gate_held
            let blocking = arbiter::blocking(r, "", true);
            if !blocking.is_empty() && !escaped_by("ARBITER_OK", command) {
                return arbiter::refusal_unbatched(&blocking, r);
            }
        }
        return if escaped_by("FREEZE_OK", command) {
            String::new()
        } else {
            rounds::apply_refusal(state, command, t)
        };
    }
    if matches!(tool, "Edit" | "Write" | "MultiEdit") {
        if escaped("FREEZE_OK", &str_values(ti)) {
            return String::new();
        }
        let old = if tool == "Edit" {
            text(ti, "old_string")
        } else {
            ""
        };
        let new_text = if text(ti, "new_string").is_empty() {
            text(ti, "content")
        } else {
            text(ti, "new_string")
        };
        return rounds::edit_refusal(state, text(ti, "file_path"), old, new_text, t);
    }
    String::new()
}

// The escape that reaches the rule which refused.
#[must_use]
pub fn escape_for(msg: &str) -> &'static str {
    if msg.ends_with(", batched") {
        "BATCH_OK"
    } else if msg.contains("arbiter") {
        MANIFEST_REASON_TOKENS[1]
    } else {
        MANIFEST_REASON_TOKENS[0]
    }
}

// PROCESS: CHECKS_DECIDE_THEN_FREEZE.plan_text_held
// PROCESS: CHECKS_DECIDE_THEN_FREEZE.held_text_restored
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds
// Whether no escape passes the rule which refused: a held plan section, one written back, or a trigger already ruled. Each returns before
// any escape is read, so an escape line on it would send its reader to a call refused again. Another such refusal
// is given its ending here too.
fn passes_nothing(msg: &str) -> bool {
    [planhold::HELD_END, planhold::WRITTEN_BACK_END, RULED_END]
        .iter()
        .any(|end| msg.ends_with(end))
}

// The refusal as the hook's stderr writes it: `BLOCKED: <msg>` and the escape line, which a message naming its escape already goes
// without, as does one no escape passes ([`passes_nothing`]).
#[must_use]
pub fn blocked_text(msg: &str) -> String {
    let escape = escape_for(msg);
    if passes_nothing(msg) || msg.contains(&format!("{escape}=")) {
        format!("BLOCKED: {msg}\n")
    } else {
        format!("BLOCKED: {msg}\n(escape {escape}=\"<reason: 2+ words, 8+ characters>\" in the prompt or the edit)\n")
    }
}

// PROCESS: CHECKS_DECIDE_THEN_FREEZE.silent_check_closed
// `make check-closed`: `(exit code, stdout, stderr)`.
#[must_use]
pub fn close(
    root: &Path,
    subject: &str,
    reason: &str,
    at: f64,
    agent: &str,
) -> (i32, String, String) {
    let path = state_path(&root.to_string_lossy());
    let lock = path.as_deref().and_then(locked);
    let mut state = path.as_deref().map_or_else(super::empty, load);
    if !escaped("CHECK_CLOSED", &format!("CHECK_CLOSED=\"{reason}\"")) {
        drop(lock);
        return (2, String::new(), "check-closed: REASON needs two words and eight characters - it is what a later audit reads\n".to_owned());
    }
    let closed = rounds::close_dispatches(&mut state, subject, reason, at, agent);
    if let Some(p) = path.as_deref().filter(|_| closed.closed > 0) {
        let _ = save_state(p, &mut state, at);
    }
    drop(lock);
    let tail = if closed.still_running > 0 {
        format!(
            "; {} still running and not silent: wait for them",
            closed.still_running
        )
    } else {
        String::new()
    };
    (
        0,
        format!(
            "check-closed: {} silent dispatch(es) on {subject} closed - {reason}{tail}\n",
            closed.closed
        ),
        String::new(),
    )
}

#[cfg(test)]
mod cascade_tests;
#[cfg(test)]
mod hold_writes;
#[cfg(test)]
mod tests;

#[cfg(test)]
mod placed_tests;

#[cfg(test)]
mod side_by_side_tests;

#[cfg(test)]
mod verb_tests;
