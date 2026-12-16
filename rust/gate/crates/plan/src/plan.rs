// PROCESS: `PLAN_REVIEWED_BEFORE_TICK`
//
// A plan's decisions are reviewed before its tasks are ticked (feature 243; feature 449 T066, from `scripts/gates/plan_gate.py` and
// what it imports). Constitution XVI puts an independent check in front of every exception, and a plan is written after the spec's
// verdict: a plan decision that narrowed the spec reached ticked tasks and main unchecked (feature 239's P2). So `make tick` asks this
// before it ticks, and the push asks it over the features its delta touches. Both take `PLAN_REVIEW_OK="<reason>"`.
// Its rules (483 T40): `PLAN_REVIEWED_BEFORE_TICK.tick_held` and `PLAN_REVIEWED_BEFORE_TICK.escape_when_held` ([`tick_gate_in`]),
// `PLAN_REVIEWED_BEFORE_TICK.push_held` (`push`, for `scripts/gates/plan-gate.sh`), `PLAN_REVIEWED_BEFORE_TICK.tick_scope` and
// `PLAN_REVIEWED_BEFORE_TICK.push_scope` (`status::scope::cited_scope`, `status::scope::push_scope`), `PLAN_REVIEWED_BEFORE_TICK.blocks_judged`
// (`status`), `PLAN_REVIEWED_BEFORE_TICK.reviewer_records` (`record`) and `PLAN_REVIEWED_BEFORE_TICK.builder_tier` ([`tier_review_owed`]).
//
// `make tick` and `make task-start` ask it in process (`l7r-gate tick`, `l7r-gate task-start`, the task gate's crate, feature 449 T131,
// `ask:449-phase3-remainder`), where Python reached it through `scripts/plan_door.py`, deleted with them.

mod approach;
mod bundle;
mod defer;
mod elsewhere;
mod engine_edit;
pub mod folded;
mod history;
mod inside;
pub use inside::{box_suffix, built_inside, built_inside_box, Host};
mod lint;
mod merge;
mod once;
mod procedure;
pub use merge::{merge_carried, merge_files, Carried};
mod record;
pub use record::{feature_task, task_ids, Accepted};
mod sections;
mod show;
mod split;
mod status;
mod task;
pub mod template;

use std::io::Read;
use std::path::{Path, PathBuf};

use l7r_shared::log::{civil, write as log_write, Entry};
use l7r_shared::{escape, sha256};
use serde_json::{json, Value};

use history::History;
use record::Stop;
use sections::{blocks, digest, task_sections, wording_only};
pub use status::Shared;
use status::{owed, RECORD};
use task::resolve;
pub use task::touched_features;

pub use l7r_gate_core::plan::*;

// `l7r-gate claims <words>`, as the binary answers it.
pub type Claims = dyn Fn(&[String]) -> crate::Reply;

const BUNDLES: &str = "/tmp/l7r-check";

fn clock() -> (i64, u32, u32, u64, u64, u64) {
    civil(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
    )
}

pub(super) fn today() -> String {
    let (y, m, d, ..) = clock();
    format!("{y:04}-{m:02}-{d:02}")
}

pub(super) fn now_utc() -> String {
    let (y, mo, d, h, mi, s) = clock();
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

fn reply(stdout: String, stderr: String, code: i32) -> crate::Reply {
    crate::Reply {
        stdout,
        stderr,
        code,
    }
}

fn said(text: impl Into<String>) -> crate::Reply {
    reply(text.into(), String::new(), 0)
}

fn fail(text: impl Into<String>, code: i32) -> crate::Reply {
    reply(String::new(), text.into(), code)
}

// One entry in the guard census.
fn guard_log(event: &str, detail: &str, rule: &str) {
    let detail: String = detail.chars().take(400).collect();
    let _ = log_write(&Entry {
        guard: "plan-gate",
        event,
        detail: &detail,
        rule,
        context: None,
        input: &Value::Null,
        session_name: "",
    });
}

// What the plan gate held when an escape was honored, as its record carries it: each feature, its rule and the blocks listed (their
// headings; none where the plan or its record is missing).
fn held_row(feature: &str, rule: &str, blocks: &[String]) -> Value {
    json!({"feature": feature, "rule": rule, "blocks": blocks})
}

// The reason is kept in the run records' store (`l7r_shared::records`, the clone's `l7r-records/bypass-log/`, 462 T595), which
// `make audit` lists and `scripts/state-sync.sh` carries; a tree with no git directory records nothing. `held` is what the plan gate
// listed where `PLAN_REVIEW_OK` was honored ([`held_row`]). WHY (feature 451 T262, measured 2026-11-26 by 451 T261's builder,
// replaying 12 escape records at their commits): the reason is the session's wording, a standing one carried from push to push,
// and 155 of the 160 records of 2026-11-25/26 named a cause the gate never had - so a reader classifies an escape by `held`.
// `task` is the task a tick asked for (none at a push, which asks no one task): WHY (474 T12, from 451 T270) the place names only
// the feature, so `make audit` could not count a tick's escapes by the task that owned what was held.
fn bypass_record(root: &Path, place: &str, why: &str, held: Option<Value>, task: Option<&str>) {
    if !l7r_shared::checks::common_dir(root).is_dir() {
        return;
    }
    let (y, mo, d, h, mi, s) = clock();
    let dir = l7r_shared::records::log_dir(root, l7r_shared::records::BYPASS)
        .join(format!("{y:04}-{mo:02}"));
    let _ = std::fs::create_dir_all(&dir);
    let commit = git_line(root, &["rev-parse", "--short", "HEAD"]);
    let mut entry = json!({"utc": now_utc(), "target": format!("plan-gate {place}"), "commit": commit, "why": why});
    if let Some(held) = held {
        entry["held"] = held;
    }
    if let Some(task) = task {
        entry["task"] = json!(task);
    }
    let mut out = Vec::new();
    let mut writer = serde_json::Serializer::with_formatter(
        &mut out,
        serde_json::ser::PrettyFormatter::with_indent(b"  "),
    );
    let _ = serde::Serialize::serialize(&entry, &mut writer);
    let name = format!(
        "{y:04}{mo:02}{d:02}T{h:02}{mi:02}{s:02}Z-{}.json",
        &sha256::hex(why.as_bytes())[..6]
    );
    let _ = std::fs::write(
        dir.join(name),
        String::from_utf8_lossy(&out).into_owned() + "\n",
    );
}

// FR-001, FR-005 and FR-008 for `make tick` of `task`: (may tick, what to print) - the bypass recorded, with what was held, when
// `escaped` is a reason and the gate holds something, and an escape told to go where it holds nothing (feature 451 T262); the
// plan judged for `task`, the tasks ticked before it and the blocks outside every task's section (feature 451 T84, [`status::owed_for`]). Public since
// feature 449 T131: the tick's port (`l7r-gate tick`, the task gate's crate) asks it in process, where `tick-task.py` asked the door.
#[must_use]
pub fn tick_gate(
    spec_dir: &Path,
    root: &Path,
    escaped: Option<&str>,
    task: &str,
) -> (bool, String) {
    tick_gate_in(spec_dir, root, escaped, task, None)
}

// [`tick_gate`], the plan's task-free judgment kept in `shared` for every task asked through it (451 T464: a landing's first pass
// judges its feature's plan once, not once a task); what each task is told, and what the gate logs and records for it, unchanged.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.tick_held`
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.escape_when_held`
#[must_use]
pub fn tick_gate_in(
    spec_dir: &Path,
    root: &Path,
    escaped: Option<&str>,
    task: &str,
    shared: Option<&Shared>,
) -> (bool, String) {
    let (held, unasked) = status::tick_held(spec_dir, &[task], shared, true);
    let Some((rule, reason, blocks)) = held else {
        // AN ESCAPE THE GATE HAS NOTHING TO HONOR IS DROPPED, NEVER RECORDED (feature 451 T262): the tick proceeds on the gate's own
        // answer, so no reason is asked of it and nothing is written to the guard log or the bypass records
        let mut said: Vec<String> = escaped
            .filter(|e| !e.is_empty())
            .map(|_| "tick: the plan gate owes nothing - drop PLAN_REVIEW_OK".to_owned())
            .into_iter()
            .collect();
        // A TICK ASKS ITS OWN SECTION AND WHAT IT CITES (477 T311): the rest of the plan still owed is named, never refused on
        if !unasked.is_empty() {
            let number = spec_dir.file_name().unwrap_or_default().to_string_lossy();
            let number = number.split('-').next().unwrap_or_default();
            let shown: Vec<String> = unasked
                .iter()
                .take(3)
                .map(|k| k.chars().take(60).collect())
                .collect();
            let more = unasked.len().saturating_sub(3);
            let more = if more > 0 {
                format!(" and {more} more")
            } else {
                String::new()
            };
            said.push(format!("tick: not asked of {task}, which neither owns nor cites them: {} other block(s) of plan.md owe a review ({}{more}) - `make plan-delta F={number}` builds it", unasked.len(), shown.join(", ")));
        }
        return (true, said.join("\n"));
    };
    let name = spec_dir.file_name().unwrap_or_default().to_string_lossy();
    let Some(why) = escaped.filter(|e| !e.is_empty()) else {
        guard_log("blocked", &format!("{name}: {reason}"), rule);
        return (false, format!("tick: refused - {name}'s plan decisions have no current CLEAR review (feature 243).\n  {reason}\n  A case that is genuinely exempt: PLAN_REVIEW_OK=\"<reason>\", which is recorded."));
    };
    if !escape::enough(why.trim()) {
        guard_log("blocked", why, "PLAN_REVIEW_OK-no-reason");
        return (false, "tick: PLAN_REVIEW_OK needs a REASON, not just a value - two words and eight characters.".to_owned());
    }
    guard_log("escaped", &format!("{name}: {why}"), "plan-review-ok");
    let held = json!([held_row(&format!("specs/{name}"), rule, &blocks)]);
    bypass_record(root, &format!("tick {name}"), why, Some(held), Some(task));
    (
        true,
        format!("tick: plan gate BYPASSED - {why} (recorded in the bypass records - `make audit` lists them)"),
    )
}

fn stop_reply(prefix: &str, stop: Stop) -> crate::Reply {
    match stop {
        Stop::Declined(why) => fail(format!("{prefix}: {why}\n"), 2),
        Stop::Refused(why) => fail(format!("{prefix}: refused - {why}\n"), 1),
    }
}

// The line `make decide` and `make plan-delta` end with when the clone owes claims a triage (feature 430 T07, D7).
fn triage_hint(root: &Path, claims: &Claims) -> String {
    let args = ["--root", &root.to_string_lossy(), "triage-owed"].map(str::to_owned);
    hint_of(&claims(&args).stdout)
}

// The hint for `claims triage-owed`'s answer: the count it printed last, when above none.
fn hint_of(out: &str) -> String {
    match out.lines().last().and_then(|l| l.trim().parse::<u64>().ok()) {
        Some(n) if n > 0 => format!("claims owed a triage: {n} - `make claims-triage`, and dispatch it beside this review (impl-drift waits for the verdict)\n"),
        _ => String::new(),
    }
}

// Where a verb's spec directory is, or the refusal saying it is not exactly one.
fn dir_of(feature: &str, root: &Path, prefix: &str) -> Result<PathBuf, crate::Reply> {
    resolve(feature, root).ok_or_else(|| {
        fail(
            format!("{prefix}: no single specs/{feature}* directory\n"),
            2,
        )
    })
}

fn parse_file(path: &str) -> Result<Value, Stop> {
    let text = std::fs::read_to_string(path).map_err(|e| Stop::Refused(e.to_string()))?;
    serde_json::from_str(&text).map_err(|e| Stop::Refused(e.to_string()))
}

fn decide(
    words: &[String],
    root: &Path,
    out_root: &Path,
    claims: &Claims,
    env: defer::Env<'_>,
) -> crate::Reply {
    let verb = words[0].as_str();
    let dir = resolve(&words[1], root);
    let plan = dir
        .as_ref()
        .and_then(|d| once::read(&d.join("plan.md")))
        .unwrap_or_default();
    // a bundle, `T=a,b,c` (451 T141): its first task's section, which every member must share
    let members = bundle_members(&words[2]);
    let lead = members.first().cloned().unwrap_or_default();
    // A TASK WHOSE PROCEDURE REPLACES THE PLAN REVIEW (485 T04, plan D5) owes no section and no `make decide`: its close-out is
    // named, nothing is written, and the run passes
    if let Some(dir) = dir.as_ref().filter(|_| verb == "decide") {
        if let Some(name) = procedure::replacing_in(dir).tasks.get(&lead) {
            return said(format!("decide: {lead} runs procedure {name}, which replaces the plan review - no plan section and no make decide; its close-out is the session's, recorded by make procedure-close F={} T={lead} (docs/process/procedures/{name}.md)\n", words[1]));
        }
    }
    let mut sections = task_sections(&plan);
    let missing = members.iter().find(|t| !sections.contains_key(*t)).cloned();
    let section = sections.remove(&lead).filter(|_| missing.is_none());
    let (Some(dir), Some(section)) = (dir, section) else {
        let named = missing.unwrap_or_else(|| words[2].clone());
        // AT A REVIEW TIER PAST THE BUILDER'S (461 T173) a builder's task owes no plan section and no `make decide`: its commit's
        // Decisions list is what the tier's batched review reads (`tier_review_owed`)
        let tier = l7r_shared::tiers::review_tier_at(root);
        if verb == "decide" && !tier.at_builder() {
            return said(format!("decide: review-tier is {} - {named} owes no plan section and no make decide; commit with a Decisions: list (each choice the task line did not dictate, with its why), which the {} tier's review reads\n", tier.word(), tier.word()));
        }
        return fail(format!("{verb}: no plan section names {named} in specs/{}* - put the task's decisions under a heading that names it\n", words[1]), 2);
    };
    if let Some(why) = bundle_refusal(&members, &section, &sections, &words[1]) {
        return fail(format!("{verb}: refused - {why}\n"), 2);
    }
    if verb == "section-sha" {
        return said(digest(section.as_bytes()) + "\n");
    }
    let top = dir
        .parent()
        .and_then(Path::parent)
        .unwrap_or(root)
        .to_owned();
    // every finding of the lint and the approach gate's refusal in one report (feature 451 T25), where the first stopped the run;
    // the deferral's form taken for a reason, recorded so `make plan-delta` takes it too (feature 451 T17, D15)
    let mut found = lint::decide_findings(&dir, &section, &members);
    let taken = match defer::taken(env, "decide") {
        Err(thin) => return fail(thin, 2),
        Ok(taken) => taken,
    };
    if taken.is_some() {
        found.retain(|f| !f.deferral());
    }
    let mut checklist: Vec<String> = members
        .iter()
        .filter_map(|t| approach::refusal(&dir, &top, t))
        .collect();
    checklist.extend(approach::apart(&plan, &members));
    let why = lint::decide_refusal(
        &dir,
        &plan,
        &section,
        &found,
        (!checklist.is_empty()).then(|| checklist.join("; ")),
    );
    if !why.is_empty() {
        return fail(format!("decide: refused - {why}\n"), 2);
    }
    // recorded once the section is decided, never on a refused run: plan-delta reads it as "decided under the escape" (D15)
    if let Some(reason) = &taken {
        for t in &members {
            defer::record(&top, &dir, t, reason);
        }
    }
    let shown = members.join(", ");
    let prompt = if wording_only(&section) {
        Ok(format!("decide: {shown}'s section is wording only - no plan review is owed and no bundle is built; `make tick` checks its commits against it"))
    } else if members.len() > 1 {
        bundle::task_prompt(&dir, out_root, &lead).map(|p| format!("{p} BUNDLE (451 T141): this one section is the plan of {shown}; judge every task in it - each of its items for each task where they differ, a finding naming the task it is about - and record its one verdict once, under {lead}: the record writes it under every task the section names."))
    } else {
        bundle::task_prompt(&dir, out_root, &lead)
    };
    match prompt {
        Ok(text) => {
            let kept = if wording_only(&section) { "" } else { KEPT };
            reply(
                text + "\n",
                format!("{}{kept}", triage_hint(&top, claims)),
                0,
            )
        }
        Err(why) => fail(why + "\n", 1),
    }
}

// What `make decide` says of the verdict it asks for (feature 451 T308): which later edits void it. WHY: the verdict is recorded
// against the section's digest and kept across a typo alone ([`sections::typo_only`], `status::task_current`) where the reviewed text
// is found (`History::section`: kept by `record_task` since 467 T15, committed or not - pinned by
// `status::tests::a_task_verdict_survives_a_typo_committed_or_not`; before it, only once git held it), which no builder was
// told - of feature 451's 56 later plan review rounds from 2026-11-24 to 26, 16 were owed for a section edited after its CLEAR and 2
// for one edited while its review ran, and 8 of the 135 rounds had their record refused for that (observed 2026-11-26, method:
// `docs/records/measurements/2026-11-26/plan-review-rounds/t308-class.py` over the reviews' transcripts).
const KEPT: &str = "decide: the verdict will stand for THIS text of the section. It is kept across whitespace, re-wrapping, case, punctuation and up to 3 words respelled, none holding a digit; any other edit of the section VOIDS it and owes another round. An edit while the review runs gets its record refused. So write it all first - each figure and its label, item 9's result, each `Filed as T<n>` - dispatch once, and leave the section alone.\n";

// The tasks `T=` names, split at commas and spaces, each once (451 T141; `make land`'s form, 451 T18).
fn bundle_members(words: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in words.split([',', ' ', '\t']).filter(|t| !t.is_empty()) {
        if !out.iter().any(|o| o == t) {
            out.push(t.to_owned());
        }
    }
    out
}

// Why `members` cannot be decided as one bundle (451 T141), or None: a member whose section is not the first's - its own headings, the
// template `make task-add` wrote, standing apart - or a `T=` that is not the list its bundle heading names.
fn bundle_refusal(
    members: &[String],
    section: &str,
    sections: &std::collections::BTreeMap<String, String>,
    feature: &str,
) -> Option<String> {
    if members.len() < 2 {
        return None;
    }
    let shown = members.join(", ");
    for t in &members[1..] {
        if sections.get(t).map(String::as_str) != Some(section) {
            return Some(format!("{t}'s section is not the bundle's: a bundle's tasks share one section - put every task's decisions under `### {shown} (bundle)` and `### {shown} Approach (checklist part A)`, and delete {t}'s own headings (`### {t} (...)`, `### {t} Approach`), the template `make task-add` wrote"));
        }
    }
    let heading = section.lines().next().unwrap_or_default();
    let title = heading.trim_start_matches('#').trim();
    let listed = l7r_shared::plan_text::leading_tasks(title);
    let same =
        listed.len() == members.len() && listed.iter().all(|t| members.iter().any(|m| m == t));
    if !same {
        return Some(format!(
            "the bundle's heading lists {}: make decide F={feature} T={}",
            listed.join(", "),
            listed.join(",")
        ));
    }
    None
}

fn plan_delta(dir: &Path, out_root: &Path, claims: &Claims, env: defer::Env<'_>) -> crate::Reply {
    let plan = dir.join("plan.md");
    let text = once::text(&plan);
    if let Some(ahead) = approach::future_refusal(&text, None) {
        return fail(format!("plan-delta: {ahead}\n"), 1);
    }
    let history = History::new(&plan, "HEAD");
    let keys = status::delta_keys(dir, &history);
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    if keys.is_empty() {
        return said(format!(
            "plan-delta: no block of {name}'s plan is owed a review\n"
        ));
    }
    let bodies: Vec<(String, usize)> = blocks(&text)
        .into_iter()
        .filter(|(k, ..)| keys.contains(k))
        .map(|(_, b, at)| (b, at))
        .collect();
    let taken = match defer::taken(env, "plan-delta") {
        Err(thin) => return fail(thin, 2),
        Ok(taken) => taken,
    };
    let top = dir
        .parent()
        .and_then(Path::parent)
        .unwrap_or(Path::new("."));
    // a section decided under DEFER_FORM_OK keeps it when its block changes; the guard log is read only for a block that asks
    let decided = std::cell::OnceCell::new();
    let used = std::cell::Cell::new(false);
    let excused = |task: &str| {
        used.set(taken.is_some());
        taken.is_some()
            || (!task.is_empty()
                && decided
                    .get_or_init(|| defer::decided_under(dir))
                    .contains(task))
    };
    let why = lint::plan_refusal(dir, &text, &bodies, &excused);
    if !why.is_empty() {
        return fail(
            format!("plan-delta: refused, no bundle written - {why}\n"),
            1,
        );
    }
    // recorded only where it excused a finding of a run that writes its bundle
    if let (Some(reason), true) = (&taken, used.get()) {
        defer::record(top, dir, "plan-delta", reason);
    }
    match bundle::delta_prompt(dir, out_root, &keys) {
        Ok(prompt) => reply(prompt + "\n", triage_hint(top, claims), 0),
        Err(why) => fail(why + "\n", 1),
    }
}

fn slim(dir: &Path) -> crate::Reply {
    let path = dir.join(RECORD);
    let Ok(before) = std::fs::read_to_string(&path) else {
        return said("");
    };
    let slimmed = pretty(&record::slim_record(
        &serde_json::from_str(&before).unwrap_or(json!({})),
    ));
    let _ = std::fs::write(&path, &slimmed);
    said(format!(
        "slim: {}/{RECORD} {} KB -> {} KB, its verdicts kept\n",
        dir.file_name().unwrap_or_default().to_string_lossy(),
        before.len() / 1024,
        slimmed.len() / 1024
    ))
}

fn record_verb(words: &[String], root: &Path) -> crate::Reply {
    let dir = match dir_of(&words[1], root, "plan-verdict") {
        Ok(d) => d,
        Err(r) => return r,
    };
    let name = dir
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let count = |v: &Value| v["decisions"].as_array().map_or(0, Vec::len);
    let done = match words[0].as_str() {
        "record" => parse_file(&words[2])
            .and_then(|r| record::record(&dir, &r, &words[4], None))
            .map(|out| {
                format!(
                    "plan-verdict: {} recorded in {name}/{RECORD} ({} decision(s))\n",
                    out["verdict"].as_str().unwrap_or(""),
                    count(&out)
                )
            }),
        "record-task" => parse_file(&words[3])
            .and_then(|r| record::record_task(&dir, &words[2], &r, &words[5], None))
            .map(|out| {
                format!(
                    "plan-verdict: {} recorded for {name} {} ({} decision(s))\n",
                    out["verdict"].as_str().unwrap_or(""),
                    words[2],
                    count(&out)
                )
            }),
        _ => parse_file(&words[2])
            .and_then(|r| record::record_blocks(&dir, &r, &words[4], None))
            .map(|got| {
                let mut text = format!(
                    "plan-verdict: {} recorded for {} block(s) of {name}'s plan ({} decision(s))\n",
                    got["verdict"].as_str().unwrap_or(""),
                    got["blocks"].as_array().map_or(0, Vec::len),
                    count(&got)
                );
                for line in got["approach_owed"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                {
                    text += line;
                    text.push('\n');
                }
                text
            }),
    };
    done.map_or_else(|stop| stop_reply("plan-verdict", stop), said)
}

// `plan approach withdraw <feature> <task> <trigger>` (`make approach-withdraw`, 461 T87): the owing withdrawn, its reason
// `APPROACH_WHY` recorded by the tool as `DEFER_FORM_OK` is (the guard log and the bypass records), or the refusal.
fn approach_withdraw(words: &[String], root: &Path, env: defer::Env<'_>) -> crate::Reply {
    let why = env("APPROACH_WHY").unwrap_or_default().trim().to_owned();
    if !escape::enough(&why) {
        guard_log("blocked", &why, "APPROACH_WHY-no-reason");
        return fail("approach-withdraw: APPROACH_WHY needs a REASON, not just a value - two words and eight characters: why this owing was charged in error (461 T87)\n", 2);
    }
    let Some(dir) = resolve(&words[1], root) else {
        return fail(
            format!("approach-withdraw: no spec directory for {}\n", words[1]),
            1,
        );
    };
    match approach::withdraw(root, &dir, &words[2], &words[3]) {
        Ok(said_) => {
            let what = format!("{} {}", words[2], words[3]);
            defer::record_as(root, &dir, &what, &why, "approach-withdraw");
            said(said_ + "\n")
        }
        Err(why) => fail(format!("approach-withdraw: refused - {why}\n"), 1),
    }
}

fn approach_verb(words: &[String], root: &Path, env: defer::Env<'_>) -> crate::Reply {
    if words.first().map(String::as_str) == Some("withdraw") && words.len() == 4 {
        return approach_withdraw(words, root, env);
    }
    let answer = match (words.first().map(String::as_str), words.len()) {
        (Some("owed"), 3) => {
            let why = resolve(&words[1], root).and_then(|d| approach::refusal(&d, root, &words[2]));
            let code = i32::from(why.is_some());
            crate::stamp::record_for(root, approach::USAGE_LOG_TOOL, if code == 0 { "passed" } else { "refused" });
            return reply(why.map_or(String::new(), |w| w + "\n"), String::new(), code);
        }
        (Some("ruled"), 2) => approach::ruled(root, &words[1], None),
        (Some("owe-in-flight"), 3) => approach::owe_in_flight(root, &words[1], &words[2], None),
        _ => return fail("usage: l7r-gate plan approach owed <feature> <task> | ruled <trigger> | owe-in-flight <trigger> <part> | withdraw <feature> <task> <trigger> (APPROACH_WHY=\"<reason>\")\n", 2),
    };
    crate::stamp::record_for(root, approach::USAGE_LOG_TOOL, "passed");
    said(answer.map_or(String::new(), |m| m + "\n"))
}

// The cohort's trigger for part B of the active task (`approach::owe_in_flight`).
#[must_use]
pub fn owe_in_flight(root: &Path, trigger: &str, part: &str) -> Option<String> {
    approach::owe_in_flight(root, trigger, part, None)
}

// `l7r-gate plan door bypass-record <root> <place> <why> [range]` (`plan-gate.sh`'s record of a push's `PLAN_REVIEW_OK`, with what
// the gate holds over `range` - feature 451 T262) and `plan door
// active-task <root>` (the review-round guard's question, `review_round_hooks.rs`): the two verbs left of the door `scripts/plan_door.py`
// called. Its other verbs left with that file and its last callers, `make tick` and `make task-start`, which ask the plan gate in
// process since feature 449 T131 (`ask:449-phase3-remainder`, `ask:449-T066-scope`: the door goes with its last caller).
fn door(words: &[String]) -> crate::Reply {
    let word = |i: usize| words.get(i).map_or("", String::as_str);
    match word(0) {
        "bypass-record" => {
            let root = Path::new(word(1));
            let held = words
                .get(4)
                .map(|range| Value::from(push_holds(root, range, environment("L7R_LANE_BATCH").as_deref())));
            bypass_record(root, word(2), word(3), held, None);
            said("")
        }
        "active-task" => {
            let (dir, task) = task::active_task(Path::new(word(1)));
            said(format!(
                "{}\n",
                json!([dir.map(|d| d.display().to_string()), task])
            ))
        }
        _ => fail(
            "usage: l7r-gate plan door bypass-record <root> <place> <why> [range] | active-task <root>\n",
            2,
        ),
    }
}

// Why `make tick` may not tick `task` for its approach (feature 385 D8, D9), or None (feature 449 T131).
#[must_use]
pub fn approach_refusal(spec_dir: &Path, root: &Path, task: &str) -> Option<String> {
    approach::refusal(spec_dir, root, task)
}

// The plan's finished sections moved to plan-done.md; the task ids moved (feature 449 T131: the tick's archive, in process).
#[must_use]
pub fn archive_finished(dir: &Path) -> Vec<String> {
    task::archive(dir, None)
}

// Does a task section declare wording only (feature 385 D137)? The tick's wording check asks it (feature 449 T131).
#[must_use]
pub fn section_wording_only(section: &str) -> bool {
    wording_only(section)
}

// What a push over `range` holds at the review tier in force, as the bypass record carries it ([`held_row`]): the push verb's own
// choice - at `builder` [`task::push_held`]'s rows with their blocks, past it the tier review's rows for the lane's `batch`
// ([`tier_review_owed_for`]), none of a block. WHY (485 T78, 485 T57's close-out): the record always read `push_held`, so past
// `builder` an honored `PLAN_REVIEW_OK` was recorded against holds the gate never applied, and `make audit` listed the wrong ones.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_held`
fn push_holds(root: &Path, range: &str, batch: Option<&str>) -> Vec<Value> {
    let tier = l7r_shared::tiers::review_tier_at(root);
    if tier.at_builder() {
        return task::push_held(root, range, "HEAD")
            .iter()
            .map(|(feature, rule, _, blocks)| held_row(feature, rule, blocks))
            .collect();
    }
    tier_review_owed_for(root, tier, batch)
        .iter()
        .map(|(row, rule, _)| held_row(row, rule, &[]))
        .collect()
}

// The verbs `answer` takes.
pub(super) const USAGE: &str = "usage: l7r-gate plan owed <dir> | push [range] | merge-record <base> <ours> <theirs> | record | record-task | record-blocks | delta | archive | slim | decide | decided | section-sha | split <feature> | plan-split <feature> | section <feature> <task[,task]> [--cited] (or a heading's opening text in place of the tasks) | arbiter-accept | approach | door | engine-edit | procedure-close <feature> <task> <format> <quiz>|unsampled <triage> | procedure-take <feature> <task>\n";

#[expect(
    clippy::too_many_lines,
    reason = "one arm a verb, each delegating; it stood at the limit before 451 T501 added `section`"
)]
fn answer(
    words: &[String],
    root: &Path,
    out_root: &Path,
    stdin: &mut dyn Read,
    claims: &Claims,
    env: defer::Env<'_>,
) -> crate::Reply {
    let verb = words.first().map_or("", String::as_str);
    let n = words.len();
    match (verb, n) {
        ("door", _) => door(&words[1..]),
        ("approach", _) => approach_verb(&words[1..], root, env),
        ("engine-edit", 1) => engine_edit::cli(stdin),
        ("arbiter-accept", 3) => match dir_of(&words[1], root, "arbiter-accept") {
            Err(r) => r,
            Ok(dir) => match record::arbiter_accept(&dir, &words[2], None) {
                Ok(named) => said(format!(
                    "arbiter-accept: {} block(s) of {}'s plan recorded CLEAR on {}\n",
                    named.blocks.len(),
                    dir.file_name().unwrap_or_default().to_string_lossy(),
                    words[2]
                )),
                Err(stop) => stop_reply("arbiter-accept", stop),
            },
        },
        ("decided", 4) => {
            let why = task::task_refusal(Path::new(&words[1]), &words[2], &words[3]);
            reply(
                if why.is_empty() {
                    why.clone()
                } else {
                    format!("{why}\n")
                },
                String::new(),
                i32::from(!why.is_empty()),
            )
        }
        ("decided", 1 | 2) => {
            let why = task::decision_refusal(Path::new(words.get(1).map_or(".", String::as_str)));
            reply(
                if why.is_empty() {
                    why.clone()
                } else {
                    format!("{why}\n")
                },
                String::new(),
                i32::from(!why.is_empty()),
            )
        }
        // each file read once a call (462 T547): decide writes none of the files it reads - its bundle goes under the bundles root,
        // its escape to the guard log
        ("decide" | "section-sha", 3) => once::held(|| decide(words, root, out_root, claims, env)),
        ("record" | "record-blocks", 5) if words[3] == "--as" => record_verb(words, root),
        ("record-task", 6) if words[4] == "--as" => record_verb(words, root),
        ("section", 3 | 4) => show::cli(words, root),
        // A PROCEDURE TASK'S CLOSE-OUT (485 T04, plan D6): its evidence checked, its row written as the plan review's verdict is
        ("procedure-close", _) => {
            let (code, text) = procedure::close::run(root, &words[1..], &now_utc());
            reply(text, String::new(), code)
        }
        // THE CLOSE-OUT'S TREE TAKES ITS TASK (485 T76): staging's tip taken in where the tree lacks the task's hand-in
        ("procedure-take", _) => {
            let (code, text) = procedure::take::run(root, &words[1..]);
            reply(text, String::new(), code)
        }
        // THE REQUEST'S SPLIT (477 T294): request.md past the md-size bar cut into request/ parts, whole dated sections each
        ("request-split", 2) => {
            let Some(dir) = resolve(&words[1], root).filter(|d| d.join("request.md").is_file())
            else {
                return fail(
                    format!(
                        "request-split: no single specs/{}* directory with a request.md\n",
                        words[1]
                    ),
                    2,
                );
            };
            split::request(&dir)
        }
        // THE OPEN PLAN'S ROLL-OVER (477 T238): plan.md past the md-size bar, its oldest open sections moved into plan/ parts
        ("plan-split", 2) => {
            let Some(dir) = resolve(&words[1], root).filter(|d| d.join("plan.md").is_file()) else {
                return fail(
                    format!(
                        "plan-split: no single specs/{}* directory with a plan.md\n",
                        words[1]
                    ),
                    2,
                );
            };
            split::open_plan(&dir)
        }
        ("slim" | "archive" | "delta" | "split", 2) => {
            let Some(dir) = resolve(&words[1], root).filter(|d| d.join("plan.md").is_file()) else {
                return fail(
                    format!(
                        "{verb}: no single specs/{}* directory with a plan.md\n",
                        words[1]
                    ),
                    2,
                );
            };
            match verb {
                "slim" => slim(&dir),
                // THE SPLIT (451 T537): the feature's plan-done.md and tasks-done.md cut into parts under archive/, rerunnable - a
                // flat tail written since is folded in after the parts
                "split" => split::split(&dir),
                "archive" => {
                    let ids = task::archive(&dir, None);
                    let list = if ids.is_empty() {
                        "none finished".to_owned()
                    } else {
                        ids.join(", ")
                    };
                    let name = dir.file_name().unwrap_or_default().to_string_lossy();
                    // ...AND THE TICKED TASKS (feature 449 T142): `make plan-archive` is the one-time archive of a feature's tasks
                    // ticked before the tick moved them, the tick's own step run by hand
                    let moved = match l7r_shared::speckit::tasks::archive(&dir) {
                        Ok(moved) => moved,
                        Err(why) => return fail(format!("plan-archive: {why}\n"), 1),
                    };
                    // folded into parts as the tick folds (451 T537)
                    // ...and staged, as the tick stages them (464 T81)
                    if let Err(why) = l7r_shared::speckit::archive::fold(&dir, false)
                        .and_then(|_| l7r_shared::speckit::archive::stage(&dir))
                    {
                        return fail(format!("plan-archive: {why}\n"), 1);
                    }
                    let tasks = if moved.is_empty() {
                        "none ticked".to_owned()
                    } else {
                        moved.join(", ")
                    };
                    said(format!("plan-archive: {} task section(s) moved to {name}/plan-done.md: {list}\nplan-archive: {} ticked task(s) moved to {name}/tasks-done.md: {tasks}\n", ids.len(), moved.len()))
                }
                // each file read once a call (462 T543): plan-delta writes none of the files it reads
                _ => once::held(|| plan_delta(&dir, out_root, claims, env)),
            }
        }
        // GIT'S MERGE DRIVER FOR THE RECORD (451 T256): `%O %A %B`, the merge written to `%A`
        ("merge-record", 4) => merge::merge_files(
            Path::new(&words[1]),
            Path::new(&words[2]),
            Path::new(&words[3]),
            None,
        ),
        ("owed", 2) => match owed(Path::new(&words[1])) {
            Some((rule, reason)) => reply(format!("{rule}\t{reason}\n"), String::new(), 1),
            None => said(""),
        },
        ("push", 1 | 2) => {
            // PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_held`
            let range = words.get(1).map_or("origin/main...HEAD", String::as_str);
            // at a review tier past the builder's (461 T173), no builder's plan review is owed at the push: the tier's own
            // batched review is asked in its place, `tier_review_owed` - but a procedure task's close-out is no builder's review and
            // is held at every tier: the push's `procedure-close-owed` rows are asked beside it (485 T82)
            let tier = l7r_shared::tiers::review_tier_at(root);
            let found = if tier.at_builder() {
                task::push_owed(root, range, "HEAD")
            } else {
                let mut rows: Vec<_> = task::push_owed(root, range, "HEAD")
                    .into_iter()
                    .filter(|(_, rule, _)| *rule == "procedure-close-owed")
                    .collect();
                rows.extend(tier_review_owed(root, range, tier));
                rows
            };
            let lines: Vec<String> = found
                .iter()
                .map(|(f, rule, reason)| format!("{f}\t{rule}\t{reason}\n"))
                .collect();
            let lines = lines.concat();
            reply(lines, String::new(), i32::from(!found.is_empty()))
        }
        _ => fail(USAGE, 2),
    }
}

// The close-out a task of `spec_dir` owes (485 T04, plan D5): a hold's reason where its procedure replaces the plan review and its
// close-out is unrecorded, else None. The tick asks it at every review tier, where past the builder's it asks no plan gate.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.tick_held`
#[must_use]
pub fn procedure_owed(spec_dir: &Path, task: &str) -> Option<String> {
    procedure::held(spec_dir, task)
}

// Whether `task` of `spec_dir` runs a procedure that replaces the plan review, its close-out recorded or not (485 T04): the
// builder-stop hold, the hand-in and the tier's batched review leave it out.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.tick_held`
#[must_use]
pub fn replaces_plan_review(spec_dir: &Path, task: &str) -> bool {
    procedure::replaces_review(spec_dir, task)
}

// THE SEAM OF THE BATCHED REVIEW (FR-012 as amended 2026-11-28, late evening; 461 T173's seam, wired by 464 T09): what the plan
// gate owes at a review tier past the builder's - each row, its rule and its reason, as [`task::push_owed`]'s rows. A builder's task
// owes no plan section there; the tier's one batched review is owed in its place, and this asks it of the push the lane makes for a
// batch (`L7R_LANE_BATCH`, which the lane's landing is given): [`tier_review_owed_for`].
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.builder_tier`
#[must_use]
pub fn tier_review_owed(
    root: &Path,
    _range: &str,
    tier: l7r_shared::tiers::ReviewTier,
) -> Vec<(String, &'static str, String)> {
    tier_review_owed_for(root, tier, environment("L7R_LANE_BATCH").as_deref())
}

// [`tier_review_owed`] for the lane's `batch`: where `review-tier` is `develop-to-main`, `hand-in-base` is `staged` and the lane's
// log reads `batch` a snapshot batch (`"mode": "snapshot"`, the develop-to-main tier's), ONE row while its review is owed
// (`tier-review-owed`) or has findings open (`tier-review-red`, its units named) - "`main` moves only on a green batch, the review
// included". Nothing otherwise: no batch named (a push by hand, a tooling landing), an `origin` batch, another tier. The lane's runner
// asks the same state before it gates (`runner::run::snapshot::review`), so this refuses only a push that went round it. At
// `staged-to-develop` the review is the correctness tier's snapshot's that moved `develop` to the batch's tip ([`staged_review_owed`], 483 T55).
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.builder_tier`
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_held`
#[must_use]
pub fn tier_review_owed_for(
    root: &Path,
    tier: l7r_shared::tiers::ReviewTier,
    batch: Option<&str>,
) -> Vec<(String, &'static str, String)> {
    use l7r_gate_reviews::reviews::tier_review::{self, State};
    if tier == l7r_shared::tiers::ReviewTier::Builder {
        return Vec::new();
    }
    let (Some(batch), Some(common)) = (batch, l7r_shared::tiers::common_of(root)) else {
        return Vec::new();
    };
    if !matches!(
        l7r_shared::tiers::hand_in_base(&common),
        Ok(l7r_shared::builder_pool::Base::Staged)
    ) {
        return Vec::new();
    }
    let lane = l7r_shared::lane_log::lines_of(&l7r_shared::lane_log::write::path(&common));
    let batches = l7r_shared::lane_log::batches(&lane);
    let Some(first) = batches
        .iter()
        .find(|b| b.id == batch)
        .and_then(|b| b.lines.first())
        .filter(|x| x["mode"] == "snapshot")
    else {
        return Vec::new();
    };
    let row = format!("lane batch {batch}");
    if tier == l7r_shared::tiers::ReviewTier::StagedToDevelop {
        return staged_review_owed(&common, &lane, &first["snapshot"], row);
    }
    match tier_review::standing(&common, batch) {
        State::Green => Vec::new(),
        State::Owed => vec![(row, "tier-review-owed", format!("the develop-to-main tier's review of batch {batch} is owed - make tier-review DO=bundle BATCH={batch}, dispatch the one spec-fidelity agent it names, then make tier-review DO=record BATCH={batch} REPLY=<its reply>"))],
        red @ State::Red(_) => vec![(row, "tier-review-red", format!("batch {batch} has tier review findings open ({}) - the batch's one fix-up builder's (FR-004); its commit then: make tier-review DO=fixed BATCH={batch} COMMIT=<sha>, which bundles the fix-up's check, and its reply with REPLY= (464 T28)", red.units().join("; ")))],
    }
}

// [`tier_review_owed_for`] at `staged-to-develop` (483 T55): the snapshot batch's `develop` tip `snapshot` was moved there by a
// correctness tier `moved` line of the lane's log `lane` that carried a review (its `review`, the snapshot's id, the lane's
// `snapshot/review.rs`) - ONE row `row` while that review is not green, a move made round the tier's own ask. A tip no reviewed move
// names (a move before the switch, a filing) owes nothing.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.builder_tier`
fn staged_review_owed(
    common: &Path,
    lane: &[serde_json::Value],
    snapshot: &serde_json::Value,
    row: String,
) -> Vec<(String, &'static str, String)> {
    use l7r_gate_reviews::reviews::tier_review::{self, State};
    let moved = lane.iter().rev().find(|l| {
        l["event"] == "moved"
            && l["tier"] == "check"
            && (if l["to"].is_string() {
                &l["to"]
            } else {
                &l["snapshot"]
            }) == snapshot
    });
    let Some(id) = moved.and_then(|l| l["review"].as_str()) else {
        return Vec::new();
    };
    match tier_review::standing(common, id) {
        State::Green => Vec::new(),
        State::Owed => vec![(row, "tier-review-owed", format!("develop was moved to this batch's tip by the correctness tier's snapshot {id}, whose tier review is owed (review-tier staged-to-develop, 483 T55) - dispatch the one tier-cycle agent its owed line names, which records it with make tier-review DO=record BATCH={id} REPLY=<its reply>"))],
        red @ State::Red(_) => vec![(row, "tier-review-red", format!("develop was moved to this batch's tip by the correctness tier's snapshot {id}, whose tier review has findings open ({}) - the correctness tier ejects the changes they name at its next step (483 T55)", red.units().join("; ")))],
    }
}

// `l7r-gate plan <verb> ...`.
// What an hour or red-gate ruling owes the active task's part B (`plan_door.approach_ruled`), for `l7r-gate arbiter`.
// The active task's feature directory, as `plan_door.active_task` answered it (the claims carry's, 449 T82).
#[must_use]
pub fn active_feature(root: &Path) -> Option<PathBuf> {
    task::active_task(root).0
}

// A spec directory from a number or a name, as `plan_door.resolve` answered it (the claims carry's, 449 T82).
#[must_use]
pub fn resolve_feature(feature: &str, root: &Path) -> Option<PathBuf> {
    resolve(feature, root)
}

// [`approach_ruled`] for a ruling filed in `home`: a red gate's that names its landing's `tasks` owes part B in `home` by those of
// them still open, never by the clone's active task (461 T84); any other as [`approach_ruled`].
#[must_use]
pub fn approach_ruled_for(
    root: &Path,
    trigger: &str,
    home: &Path,
    tasks: &[String],
) -> Option<String> {
    approach::ruled_for(root, trigger, home, tasks, None)
}

#[must_use]
pub fn approach_ruled(root: &Path, trigger: &str) -> Option<String> {
    approach::ruled(root, trigger, None)
}

// The accept as the plan's verdict: the blocks recorded CLEAR (`plan_door.arbiter_accept`), for `l7r-gate arbiter`, which has just written the ruling it reads.
#[must_use]
pub fn arbiter_accept_listed(dir: &Path, trigger: &str) -> Accepted {
    record::arbiter_accept(dir, trigger, None).unwrap_or_default()
}

// `l7r-gate plan <verb> ...`; `claims` is `l7r-gate claims`, which the binary hands in (the claims crate reads the plan's, so the
// plan cannot name it - feature 449 T92), asked for the triage hint `decide` and `delta` end with.
pub fn cli(words: &[String], root: &Path, claims: &Claims) -> crate::Reply {
    answer(
        words,
        root,
        Path::new(BUNDLES),
        &mut std::io::stdin(),
        claims,
        &environment,
    )
}

// A variable of the process's environment, as `DEFER_FORM_OK` reaches the binary from make's command line (feature 451 T17).
fn environment(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

#[cfg(test)]
mod tests;
