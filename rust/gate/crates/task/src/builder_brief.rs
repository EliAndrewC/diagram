//! `l7r-gate builder-brief` (feature 451 T334; the GM, 2026-11-26: "is this also part of our checklist-based process for kicking off
//! and managing builders? Or do we not have such a checklist? ... I just want to make sure that we're putting the instructions in the
//! right place"): THE STANDING PART OF A BUILDER'S BRIEF, MADE BY THE TOOLING. The sizing rules of
//! `scripts/container/builder-brief.md` were a file the coordinating session was to load and remember; on 2026-11-26 it broke them
//! five times with nothing refusing (T285, T298, T316, T308, each reaching the 300k cap; T315, "one job" that was seven crates and
//! eight levers, ended at 308k). `make builder-brief T= F= KIND=` sizes the brief FIRST, then takes the task's tree from the pool
//! (`builder_tree`, its refusals this command's) and prints the block for that kind, ready to paste at the head of a brief. Its first
//! line is the marker `builder-brief-hooks` holds a builder's dispatch to (`l7r_shared::builder_brief`).
//!
//! A BUNDLE - `T=a,b`, several tasks one builder builds in one tree - is briefed where `make builder-tree T=a,b` hands a tree out
//! for it (the coordinating session's ruling, 2026-11-26: T299 and T282 were built as one that day, and an escape on every bundle
//! would spend the audit's falsifier). The marker names the tasks joined by commas, each task's line is read, and a tree some of
//! them already hold without the others is refused here, since the guard would refuse the block made on it.
//!
//! REFUSED, each printing the command to run instead, BEFORE any tree is taken:
//! - `JOBS` past three (`JOBS_MAX`);
//! - `KIND=measurement` with no `MEASURES`, or with more than `MEASURES_MAX` things measured (a GUESS knob: 451 T315);
//! - `KIND=fix` for a task whose line names a new mechanism (`l7r_shared::builder_brief::mechanism`, shared with the queue since 451 T313's round 3): two builders, `build-half` then `closing-half`.
//!   `SIZING_OK="<reason>"` passes this one refusal alone, for a line that names a guard or a command it only repairs.
//! - a DEPARTURE FROM THE SCHEDULING POLICY (461 T82, US6, FR-011: "A brief or a Stop that departs from it is refused with the
//!   policy's own pick"): the work asked for ranks below the policy's pick by its class or its feature's form
//!   (`l7r_shared::builder_queue::policy::departs`, the test the pool-idle Stop guard's handout shares), refused naming the pick, why
//!   and its command; never a brief of a repair or fix-up the lane owes (`REPAIR=`, 461 T234), which ranks first of all. `SCHED_OK="<ground>"` - the pick cannot be worked yet for a reason the tool cannot see - passes it, said on
//!   stderr and logged on the brief's line of the pool's log (`sched_ok`), as the Makefile records the escape. A re-brief of tasks a
//!   tree already holds spends no free builder and is never one (a DECISION of T82). A PICK THAT WAITS is quieted by a queue line,
//!   which the refusal names beside `SCHED_OK` ([`waits_line`], 461 T201): 461 T157, the GM's to approve, stood first 08:59Z-12:05Z
//!   on 2026-11-29 and was passed on `SCHED_OK` 22 times with one ground, where one `make queue-add ... WAITS=GM` quiets it for good.
//!
//! A BATCH'S FIX-UP (`KIND=fixup REPAIR=r<n>`, feature 461 T155; US4, FR-004 as amended 2026-11-28, the GM: "6 tasks landed, so
//! let's fix all the coverage issues all at once"): the brief of the ONE builder a batch red only in what one pass fixes is owed
//! (the lane's `runner/run/fixup.rs`; the entry as the queue reads it, `repairs::fixup`). Only with `REPAIR=`, the entry briefed
//! as filed: `T=` its tasks, every task of the batch (`<feature>:<task>` in a batch of several features), which hold the tree - a
//! DECISION, the record being silent on who holds it: no task is the fix-up's own, and the batch's tasks are what it works on. So
//! no task's line is read (another feature's is in no tasks.md of this one). Its tree is handed out AT `refs/l7r/batch/<id>`,
//! the batch as carried (`builder_tree`'s `at=`), and its block says what it owes: every red the entry names fixed - each placed
//! coverage gap, lint and format, each guard message owed its review (464 T142), and each tier review finding, a small behavior
//! fix with its test among them (468 T91, the GM 2026-12-03: "Changing behavior in small ways seems okay if it's small for these
//! kinds of things to me"; what one pass cannot fix said in its Decisions list, filed by the fix-up check's record, never by
//! it), and nothing else, in ONE commit on that base, which its hand-in makes and moves the ref onto (`land/hand_in/fixup.rs`).
//! It is the builder whose job is a red gate's coverage, so its checks are `make crate-checks` - but `make lint-fix` where every red is lint or format (468 T226); it writes no plan section and files nothing against the batch's tasks. It
//! may RESTATE a task line a tier review's finding names (464 T124, constitution XIV: a claim the code does not match, the
//! behavior fine, is fixed by restating the claim): lane-34's f56, a box still claiming a part split to another task, stayed
//! open through its fix-up, whose block forbade any task edit.
//!
//! THE BLOCK IS SHORT ON PURPOSE: `agent-prefix-hooks` refuses a prompt that repeats 2,000 characters of an earlier dispatch of its
//! type, and every builder is one type - so the whole block stays under that, and the rules a prompt cannot show stay in the file
//! it names. It keeps a line opening `STOP POINT`, which `context_cap_hooks/split.rs` knows a code builder by.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_shared::builder_brief::{
    measurement, mechanism, oversize, Marker, Oversize, AGENT, JOBS_MAX, KINDS, MEASURES_MAX,
};
use l7r_shared::builder_pool;
use l7r_shared::builder_queue::policy::{self, unpromoted};
use l7r_shared::builder_queue::repairs::{self, staged, staged::MAIN_KEY, Repair};
use l7r_shared::speckit::{marks, tasks};
use l7r_shared::tiers::Reuse;
use serde_json::json;

use crate::builder_tree::{self, Env};
use crate::reply;

const USAGE: &str = "usage: make builder-brief T=<task(s)> F=<feature> KIND=fix|measurement|build-half|closing-half|fixup [JOBS=<1-3>] [MEASURES=<things measured>] [CRATE=\"<crate dirs>\"] [BLOCKS=\"<feature> T<n>\"] [LOAD=1] [ENTRY=<the queue entry, as make builder-next prints it>] [REPAIR=<the lane's repair entry, as make builder-next prints it>]\n";

/// What a caller says of the brief it is writing.
struct Ask<'a> {
    /// The task, or a bundle's tasks joined by commas.
    task: &'a str,
    /// The feature as given (`451`, its directory's name or path).
    feature: &'a str,
    kind: &'a str,
    jobs: usize,
    measures: &'a str,
    crates: &'a str,
    blocks: &'a str,
    load: bool,
    /// The queue entry it serves, `ENTRY=` as `make builder-next` prints it (451 T313): its ordinal among its first task's lines.
    entry: &'a str,
    /// The lane's repair entry it serves, `REPAIR=` as `make builder-next` prints it (461 T16): `r<n>`, or empty.
    repair: &'a str,
    /// `SWEEP=1` (462 T599): the coordinator's hint that the task reads as a sweep, printed under the SHAPE line.
    sweep: bool,
}

/// The line of `task` in a feature's tasks, open or archived.
pub(crate) fn task_line(all: &str, task: &str) -> Option<String> {
    all.lines()
        .find(|l| {
            let rest = l.trim_start().strip_prefix("- [");
            rest.and_then(|r| r.get(3..))
                .and_then(|r| r.split_whitespace().next())
                == Some(task)
        })
        .map(str::to_owned)
}

/// The feature's directory under `specs/` of `clone`: the one whose name is `key` or opens `key-`.
pub(crate) fn feature_dir(clone: &Path, key: &str) -> Option<PathBuf> {
    let prefix = format!("{key}-");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(clone.join("specs"))
        .map(|d| d.filter_map(Result::ok).map(|e| e.path()).collect())
        .unwrap_or_default();
    dirs.sort();
    dirs.into_iter().find(|d| {
        let name = d.file_name().unwrap_or_default().to_string_lossy();
        d.is_dir() && (name == key || name.starts_with(&prefix))
    })
}

fn refused(why: String) -> Reply {
    reply(String::new(), why, 2)
}

/// THE LANE'S REPAIR ENTRY `REPAIR=` names (461 T16): none where it names none; refused where no open entry has that id (an
/// answered or superseded one included: its fresh builder was dispatched), or where the entry is not this brief's - its feature,
/// its tasks and its kind as `make builder-next` printed them.
fn repair_of(
    a: &Ask,
    key: &str,
    tasks: &[String],
    common: &Path,
) -> Result<Option<Repair>, String> {
    if a.repair.is_empty() {
        return Ok(None);
    }
    let Some(r) = repairs::open(common).into_iter().find(|r| r.id == a.repair) else {
        return Err(format!("builder-brief: refused - REPAIR={} is no open repair entry of the lane: answered, superseded or never ejected. make builder-next names the open ones\n", a.repair));
    };
    // an integrate entry is a fix's brief (461 T95): `brief_kind`, as its offer's command names it
    if r.key != key || r.tasks != tasks || r.brief_kind() != a.kind {
        return Err(format!("builder-brief: refused - REPAIR={} is {} of kind {}, not this brief's: brief it as filed\n  {}\n", r.id, r.name(), r.kind, r.command()));
    }
    Ok(Some(r))
}

/// The field of a `brief` line of the pool's log marking the lane's runner's own brief (468 T153).
const RUNNER: &str = "runner";

/// ONE REPAIR, ONE BUILDER (468 T153; r213 on 2026-12-04, r197/r198 on 12-03: the session and the lane's runner each briefed one
/// repair into one tree, and both builders resolved its conflict): a hand brief of repair `r` the lane's runner owns
/// (`repairs::runner_owned_why`: its builder started or due, or its lint head start running) is refused, `REPAIR_HAND_OK="<why>"` its escape, said in the note this
/// returns; the runner's own brief (`env.lane_agent`, its marker set by the lane's `dispatch::builder::brief`) of a repair whose
/// pool tree is held where the last brief of it was no runner's is refused - that builder is the session's. The runner's brief
/// of a tree its own brief holds (a restart, 468 T100) passes. 477 T207 (r385, 2026-12-08): a hand brief of a repair whose held
/// tree the runner's own brief holds is refused too, `REPAIR_HAND_OK` its escape - the runner writes its moved `owed` line only
/// after its brief (r385: briefed 17:40:47Z, owed 17:42:09Z), and the hand brief at 17:41:19Z between them passed.
fn one_builder(r: &Repair, common: &Path, env: &Env) -> Result<String, String> {
    let held = held_by(r, common);
    if env.lane_agent {
        let Some((tree, holder, runner)) = held else {
            return Ok(String::new());
        };
        if runner {
            return Ok(String::new());
        }
        return Err(format!("builder-brief: refused - REPAIR={} is held by a hand brief in {} ({holder}): its builder is the session's, so the runner starts none (r213, 2026-12-04)\n", r.id, tree.display()));
    }
    if let Some((tree, holder, true)) = held {
        if l7r_shared::escape::enough(&env.repair_hand) {
            return Ok(format!(
                "builder-brief: REPAIR={} is held by the lane's runner's brief; briefed by hand on REPAIR_HAND_OK: {}\n",
                r.id, env.repair_hand
            ));
        }
        return Err(format!("builder-brief: refused - REPAIR={} is held by the lane's runner's brief in {} ({holder}): its builder is started, so a hand brief would start a second one in its tree (r385, 2026-12-08). Only where that builder is gone: REPAIR_HAND_OK=\"<why, two words or more>\"\n", r.id, tree.display()));
    }
    let owned = repairs::runner_owned_why(common);
    let Some((_, why)) = owned.iter().find(|(o, _)| *o == r.id) else {
        return Ok(String::new());
    };
    if l7r_shared::escape::enough(&env.repair_hand) {
        return Ok(format!(
            "builder-brief: REPAIR={} is the lane's runner's; briefed by hand on REPAIR_HAND_OK: {}\n",
            r.id, env.repair_hand
        ));
    }
    Err(format!("builder-brief: refused - REPAIR={} is the lane's runner's: {why}. A hand brief would start a second builder for it (r213, 2026-12-04). Only where the runner cannot start it: REPAIR_HAND_OK=\"<why, two words or more>\"\n", r.id))
}

/// The pool tree held for repair `r` under `common` - its path, its holder and whether the last brief of `r` in the pool's log
/// was the lane's runner's ([`RUNNER`]); none where no tree is held for it.
fn held_by(r: &Repair, common: &Path) -> Option<(PathBuf, String, bool)> {
    let pool = l7r_shared::builder_pool::read(common);
    let t = pool
        .iter()
        .find(|t| t.feature == r.key && t.tasks.iter().any(|x| r.tasks.contains(x)))?;
    let log =
        std::fs::read_to_string(common.join(l7r_shared::builder_queue::LOG)).unwrap_or_default();
    let runner = log
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|l| l["event"] == "brief" && l["repair"] == r.id.as_str())
        .next_back()
        .is_some_and(|l| l[RUNNER] == true);
    Some((t.tree.clone(), t.holder(), runner))
}

/// The command for one brief of `kind`.
fn command(a: &Ask, key: &str, kind: &str) -> String {
    format!("make builder-brief T={} F={key} KIND={kind}", a.task)
}

/// `ENTRY=` as the queue entry's ordinal; none where it is not given or is no number above 0.
fn entry(a: &Ask) -> Option<u64> {
    a.entry.parse::<u64>().ok().filter(|k| *k > 0)
}

/// The brief's line of the pool's log, beside the take: the entry it serves, for `make builder-done`'s done line (451 T313); a
/// brief with none names none. Its `reuse` is the builder-reuse it was briefed under (462 T588), which `make task-time` counts
/// each task's figures under: a line before T588 has none and was fresh.
fn logged(
    a: &Ask,
    common: &Path,
    env: &Env,
    (tree, holder): (&Path, &str),
    departed: bool,
    reuse: Reuse,
) {
    let mut line =
        json!({"utc": env.now, "event": "brief", "tree": tree, "detail": holder, "kind": a.kind});
    if let Some(k) = entry(a) {
        line["entry"] = json!(k);
    }
    if !a.repair.is_empty() {
        line["repair"] = json!(a.repair);
    }
    if departed {
        line["sched_ok"] = json!(env.sched);
    }
    // 468 T153: the runner's own brief, so its next brief of the same repair (a restart) reads the tree as its own
    if env.lane_agent {
        line[RUNNER] = json!(true);
    }
    line["reuse"] = json!(reuse.word());
    // 477 T309: the review tier the brief's block was written under, which the tick's plan asks read (`tick/briefed.rs`) so a later
    // switch is never applied to this task; a line before T309 has none and reads as develop-to-main
    line["tier"] = json!(l7r_shared::tiers::review_tier_at(tree).word());
    builder_tree::log_in(common, &line);
}

/// The sizing refusal `a` earns from its own words, before any file is read; none where it is sized.
fn sizing(a: &Ask, key: &str) -> Option<String> {
    if !a.entry.is_empty() && entry(a).is_none() {
        return Some(format!("builder-brief: refused - ENTRY={} is no entry's number: give it as make builder-next prints it (ENTRY=1 is the task's first line of the queue), or leave it out\n{USAGE}", a.entry));
    }
    if a.kind == repairs::INTEGRATE {
        return Some(format!("builder-brief: refused - KIND=integrate is a lane repair's kind, briefed only for its entry: give REPAIR=<r<n>> as make builder-next prints the command whole (an integrate entry is briefed KIND=fix)\n{USAGE}"));
    }
    if !KINDS.contains(&a.kind) {
        return Some(format!(
            "builder-brief: refused - KIND={} is none of {}\n{USAGE}",
            a.kind,
            KINDS.join(", ")
        ));
    }
    if a.kind == repairs::FIXUP && a.repair.is_empty() {
        return Some(format!("builder-brief: refused - KIND={} is a red batch's one fix-up, briefed only for the lane's entry: give REPAIR=<r<n>> as make builder-next (and the lane's owed line) prints the command whole\n{USAGE}", a.kind));
    }
    // the decision is the shared rule the scheduling policy's ranking asks too (461 T200); the messages are the brief's
    match oversize(a.kind, a.jobs, a.measures)? {
        Oversize::Jobs(0) => Some(format!(
            "builder-brief: refused - JOBS is a count from 1 to {JOBS_MAX}\n{USAGE}"
        )),
        Oversize::Jobs(_) => Some(format!(
            "builder-brief: refused - JOBS={}: a brief holds at most {JOBS_MAX} jobs (4 or more handed off 52% of the time, against 16-22%). Split it, the first builder's report the next one's brief:\n  {} JOBS={JOBS_MAX}\n  {} JOBS={}   (after the first reports; split again past {JOBS_MAX})\n",
            a.jobs,
            command(a, key, a.kind),
            command(a, key, a.kind),
            a.jobs - JOBS_MAX
        )),
        Oversize::Unmeasured => Some(format!(
            "builder-brief: refused - a measurement is sized by the THINGS MEASURED as well as its jobs (451 T315: one job, seven crates and eight levers, 308k). Count them - each crate, lever or case timed is one - and run:\n  {} MEASURES=<n>   (at most {MEASURES_MAX})\n",
            command(a, key, a.kind)
        )),
        Oversize::Measures(things) => Some(format!(
            "builder-brief: refused - MEASURES={things}: a measurement brief measures at most {MEASURES_MAX} things (a GUESS knob; 451 T315's seven crates and eight levers ended at 308k). Split it, a brief each:\n  {} MEASURES={MEASURES_MAX}\n  {} MEASURES={}   (the rest; split again past {MEASURES_MAX})\n",
            command(a, key, a.kind),
            command(a, key, a.kind),
            things - MEASURES_MAX
        )),
    }
}

/// THE LINE THAT QUIETS A PICK THAT WAITS (461 T201), for the refusal's end: an unlisted pick's `make queue-add` (its brief's
/// command, `ENTRY=` none, with `WAITS=`), a listed one's `waits=` on its line of its feature's `queue.txt`, before any `note=` (the
/// rest of the line is the note, so a `waits=` after it quiets nothing: lane-39's review f68); none for a lane repair,
/// which waits on nothing.
fn waits_line(clone: &Path, pick: &policy::Work) -> Option<String> {
    let lead = "; where it waits on a task or on the GM, quiet it for every later brief instead:";
    match pick.source {
        policy::Source::Unlisted(_) => {
            let rest = pick.command.strip_prefix("make builder-brief ")?;
            Some(format!(
                "{lead}\n  make queue-add {rest} WAITS=\"<T<n> GM alone>\""
            ))
        }
        policy::Source::Entry(line) => {
            let prefix = format!("{}-", pick.key);
            let dir = std::fs::read_dir(clone.join("specs"))
                .ok()?
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.starts_with(&prefix))
                .min()?;
            Some(format!(
                "{lead} add ` waits=<T<n>,GM,alone>` to line {line} of specs/{dir}/{}, before any ` note=` (a note is the rest of its line)",
                l7r_shared::builder_queue::FILE
            ))
        }
        policy::Source::Repair(_) => None,
    }
}

/// THE DEPARTURE REFUSAL (the module's doc; 461 T82): `tasks` of the feature keyed `key`, in the clone at `clone` whose git common
/// directory is `common`, against the policy's pick: the pick's name where it departs and `ground` (`SCHED_OK`) passes it, none where
/// it is no departure, and the refusal where it departs with no ground of two words or more.
fn departure(
    clone: &Path,
    common: &Path,
    key: &str,
    tasks: &[String],
    ground: &str,
) -> Result<Option<String>, String> {
    let holds = |t: &builder_pool::Tree| {
        !t.free() && t.feature == key && tasks.iter().all(|x| t.tasks.contains(x))
    };
    if builder_pool::read(common).iter().any(holds) {
        return Ok(None);
    }
    let r = policy::ranked(clone, "");
    let name = format!("{key} {}", tasks.join(","));
    // a bundle asked member by member (461 T114): the refusal names the member below the pick
    let Some((pick, me)) = policy::departs(&r, clone, key, tasks) else {
        return Ok(None);
    };
    if l7r_shared::escape::enough(ground) {
        return Ok(Some(pick.work.name()));
    }
    // an unlisted pick's command is its own brief (461 T178), so every pick is briefed instead
    Err(format!(
        "builder-brief: refused - {name} departs from the scheduling policy ({}, FR-011): its pick is {} ({}), and {} ranks below it ({}). Brief it instead:\n  {}\nOr, where the pick cannot be worked yet for a reason the tool cannot see: SCHED_OK=\"<why, two words or more>\"{}\n",
        policy::FILE,
        pick.work.name(),
        pick.why,
        me.work.name(),
        me.why,
        pick.work.command,
        waits_line(clone, &pick.work).unwrap_or_default()
    ))
}

/// The holder of the tree `tree` the pool handed out, or the refusal where it does not hold every task of `bundle`: the pool hands
/// a tree to a bundle that ONE of its tasks already holds, and the guard holds the marker to every task it names.
fn holder_of(
    a: &Ask,
    key: &str,
    bundle: &[String],
    common: &Path,
    tree: &Path,
) -> Result<String, String> {
    let pool = builder_pool::read(common);
    let held = pool.iter().find(|t| t.tree == tree);
    let holder = held.map(builder_pool::Tree::holder).unwrap_or_default();
    let has = |t: &String| held.is_some_and(|h| h.tasks.contains(t));
    match bundle.iter().find(|t| !has(t)) {
        Some(out) => Err(format!(
            "builder-brief: refused - {} is held by {holder}, which does not hold {out}: a bundle is one hold, taken whole. Brief what holds it, and {out} in a tree of its own:\n  make builder-brief T={} F={key} KIND={}\n  make builder-brief T={out} F={key} KIND={}\n",
            tree.display(),
            held.map_or_else(String::new, |h| h.tasks.join(",")),
            a.kind,
            a.kind
        )),
        None => Ok(holder),
    }
}

/// The block's line naming the plan read (451 T502): `make plan-section` (T501) prints a task's sections, where builders read
/// 3.68 MB of plan text by grep and sed in two days (T499), and a builder reads the rules file's line on it only if it opens that file.
fn plan_read(task: &str) -> String {
    format!("Read plan sections by `make plan-section T={task}` only, never grep, sed or Read plan.md or plan-done.md.\n")
}

/// The words that take the brief's tree: an integrate repair's handout leaves its conflict in the tree, resolving it that builder's
/// job (461 T95), and so does any brief that is no repair, over its task's own done commit (470 T85).
fn take(a: &Ask, key: &str, repair: Option<&Repair>, staged: bool) -> Vec<String> {
    let mut words = vec!["take".to_owned(), a.task.to_owned(), key.to_owned()];
    // a measurement's warm tree takes a small share past the memory line (470 T47)
    if repair.is_none() && a.kind == "measurement" {
        words.push(builder_tree::MEASUREMENT.to_owned());
    }
    // the staged setting's integrate repairs stand at `staging` (464 T03): main merged in, or the change reverted, its conflict kept
    if let Some(keep) = repair.and_then(staged_keep) {
        words.push(format!("{}{STAGING}", builder_tree::AT));
        words.extend(keep);
        return words;
    }
    // ...and its other repairs too, their ejected changes applied there uncommitted (464 T139: r77 stood at develop's tip, which held
    // the change committed while staging held it reverted, so its hand-in carried only the fix)
    if let Some(pick) = repair.filter(|_| staged).and_then(staged_pick) {
        words.push(format!("{}{STAGING}", builder_tree::AT));
        words.push(pick);
        return words;
    }
    // ...and a brief that is no repair keeps its task's own done commit's conflict too (470 T85): a build half kept off `staging`
    // meets the work that landed since by its closing half's handout, whose builder is the one to resolve it - refused, the tree was
    // put back and no builder could be given it (470 T73 and T59, 2026-12-03)
    if repair.is_none() || repair.is_some_and(|r| r.kind == repairs::INTEGRATE) {
        words.push(builder_tree::CONFLICT_KEPT.to_owned());
    }
    // a batch's fix-up starts at the batch as carried, building on no done commit (461 T155)
    if let Some(r) = repair.filter(|r| r.kind == repairs::FIXUP) {
        words.push(format!("{}{}", builder_tree::AT, r.at));
    }
    words
}

/// The branch a staged integrate repair's handout stands at (464 T03).
pub(super) const STAGING: &str = "refs/heads/staging";

/// The handout's keep for a `why` `main` or `revert` entry - none more for a red merge, the merge already on `staging` - or none
/// where `r` is neither, which builds on its done commits as any repair's handout does (a `with` entry's among them: its base is
/// the handout's start, `develop`'s tip in the staged setting).
fn staged_keep(r: &Repair) -> Option<Vec<String>> {
    if r.kind != repairs::INTEGRATE {
        return None;
    }
    match r.why.as_str() {
        "main" if r.main.is_empty() => Some(Vec::new()),
        "main" => Some(vec![format!("{}merge:{}", builder_tree::KEEP, r.main)]),
        "revert" => Some(
            r.changes
                .first()
                .map(|c| format!("{}revert:{c}", builder_tree::KEEP))
                .into_iter()
                .collect(),
        ),
        // a red alone batch's (465 T03): develop's own commits already on `staging`, the fix made on top - and develop's own red or a
        // spent fix-up's findings (468 T247: at develop's tip with main merged as its base, r266's handout was refused while main
        // would not merge onto develop, and develop could not move until r266 was fixed)
        // ... and the hand-ins' red behind a red merge of main (477 T79): the code it mends is on `staging` alone
        _ if r.alone()
            || [staged::WHY_DEVELOP, staged::WHY_SPENT, staged::WHY_HAND_INS]
                .contains(&r.why.as_str()) =>
        {
            Some(Vec::new())
        }
        // 477 T29: an ended batch's stopped carry - the kept delta picked onto `staging`, its conflict kept for the builder
        staged::WHY_ENDED => Some(vec![format!(
            "{}{}:{}",
            builder_tree::KEEP,
            builder_tree::keep::PICK,
            r.changes.join(",")
        )]),
        _ => None,
    }
}

/// The keep of a repair's ejected changes at `staged` (464 T139): `keep=pick:<sha>,...`, none for an integrate entry (its own keep or
/// its conflict-kept build), a fix-up (at its batch) or an entry ejecting nothing.
fn staged_pick(r: &Repair) -> Option<String> {
    (r.kind != repairs::INTEGRATE && r.kind != repairs::FIXUP && !r.changes.is_empty()).then(|| {
        format!(
            "{}{}:{}",
            builder_tree::KEEP,
            builder_tree::keep::PICK,
            r.changes.join(",")
        )
    })
}

/// Where a saved measurement's decision entry goes (474 T31): the push refuses a record under docs/records/measurements/ that no entry of
/// docs/process/process-decisions.md or docs/process/audits/ names (474 T15, `audit_register/measured.rs`; replayed, 95 of 143 past landings would
/// have been). Folded into a measurement's STOP POINT and a measuring line's SHAPE, not a line of its own: the blocks stand near
/// the prefix guard's 2,000 characters (a develop-to-main fix with SWEEP=1 at 1,982 before it, the test's count, 2026-12-02).
const NAMED: &str =
    "its path named in docs/process/process-decisions.md or docs/process/audits/ (the push checks)";

/// The block for `a`, in `tree`, of the feature directory named `name`, its handoff at `handoff`.
#[expect(
    clippy::too_many_lines,
    reason = "one brief's standing block, its kinds' lines in the order printed"
)]
fn block(
    a: &Ask,
    (key, name): (&str, &str),
    tree: &Path,
    handoff: &Path,
    (fixing, tools, measures, asks): (Option<&Repair>, &str, bool, &[String]),
) -> String {
    // a bundle's scratch files carry its first task's prefix, and the feature's (473 T05, 470 T24: `t01-` alone put 471 T01's and
    // 473 T01's builders, briefed side by side on 2026-12-02, into one t01-*.log, and left the landing's scratchpad sweep unable to
    // tell whose a `t<N>-` entry was) - a repair's task names its feature already (`464:T169` -> `464-t169-`)
    let first = a.task.split(',').next().unwrap_or(a.task);
    let scratch = if first.contains(':') {
        first.to_owned()
    } else {
        format!("{key}-{first}")
    };
    let marker = Marker {
        feature: key.to_owned(),
        task: a.task.to_owned(),
        kind: a.kind.to_owned(),
        jobs: a.jobs,
        tree: tree.to_path_buf(),
    };
    let crates = if a.crates.is_empty() {
        "<the crates you changed>"
    } else {
        a.crates
    };
    // THE REVIEW TIER (461 T173, FR-012 as amended 2026-11-28): past the builder's, a builder edits, runs the first tier and commits
    // with a Decisions list - no plan section, `make decide` or plan review, the tier's batched review reading the list instead
    let tier = l7r_shared::tiers::review_tier_at(tree);
    let listed = format!("a `Decisions:` list in MSG's body (the shape chosen first, then each choice the task line and plan left open, with its why). No plan section, `make decide`, plan review or claims step (review-tier {}).", tier.word());
    let closes = if tier.at_builder() {
        format!("the plan section, `make decide`, the plan review (`make plan-delta F={key}`) and `make claims-triage`; you dispatch no claims-triage or impl-drift agent.")
    } else {
        listed.clone()
    };
    // TWO TIERS (451 T308; the GM 2026-11-26, docs/process/process-decisions.md "Two tiers of checking"): every kind that changes source runs
    // the first tier and no coverage - the closing half too, which ran `make crate-checks` until the GM's ruling that coverage is the
    // second tier's alone. The one builder that runs coverage is the one whose job is the repair of a batch gate red on it.
    // ...its one exception named in a fix's block alone, since a batch gate's coverage repair is briefed as a fix (461 T44: a build
    // half's block with every option given ran past the 2,000-character cap once it carried the hand-in line)
    // ...and in a repair's own brief only where a red it names is coverage (464 T86, for the cap: its REPAIR line says what it mends)
    let covers = fixing.is_none_or(|r| r.units.iter().any(|u| u.contains("cover")));
    let repair = if a.kind == "fix" && covers {
        " (a batch gate's coverage repair: `make crate-checks`)"
    } else {
        ""
    };
    // 464 T153: lint is NOT the builder's - BUILDER_LINT=1 is named only on a lint-repair brief, whose REPAIR line names a lint red
    // (464 T123's default reversed). The GM for feature 462 (request.md): "any amount of time that we spend fixing lint errors in the
    // builders affects our task throughput ..."; 2026-11-30: "every time we do linting in the builders it ends up being a bad idea".
    // The correctness tier reports a lint red without ejecting it (lane's snapshot::REPORTED) and the develop-to-main batch's one
    // fix-up mends it; docs/process/audits/check-tier-checks.md (the why stays here, not in the line: the block sits at its 2,000-character cap)
    let lint = if fixing.is_some_and(|r| r.units.iter().any(|u| u.ends_with(" lint"))) {
        "BUILDER_LINT=1 "
    } else {
        ""
    };
    // 464 T86: the wait a check run is given, in both CHECKS lines that run one. A subagent's foreground Bash call is moved to the
    // background at 180 s whatever its timeout (93 moves in 400 transcripts on 2026-11-29, all at 180 s, 79 asked 600000 ms), so a
    // long run is waited on in 170 s blocks repeated, as builder_stop_hooks's background rule (464 T83) tells a held builder
    let wait =
        " Long runs: repeat `timeout 170 tail --pid=<pid> -f /dev/null`, not ending your turn.";
    let first_tier = format!("CHECKS, first tier only: `{lint}make builder-checks CRATE=\"{crates}\"` and `make guard-messages SUITE=<guard changed>`; closing-checks, static, hooks-test, coverage: the landing tier's{repair}.{wait}");
    let (stop, checks) = match a.kind {
        // 461 T75: the tick at the landing asks every task's section, a measurement's too (462 T278's batch stopped there on its stub,
        // 2026-11-28), so the measurement writes it and has it reviewed, as 461 T10's builder did - one rule for every kind's landing
        "measurement" => (
            if tier.at_builder() {
                format!("STOP POINT (measurement, {} things): change NO source. Write the record (commands, figures, units) in docs/records/measurements/, {NAMED}, and file each priced lever; then the plan section (the record's figures its Approach), `make decide` and the plan review (`make plan-delta F={key}`).", a.measures)
            } else {
                format!("STOP POINT (measurement, {} things): change NO source. Write the record (commands, figures, units) in docs/records/measurements/, {NAMED}, and file each priced lever; then {listed}", a.measures)
            },
            // "none." alone: the STOP POINT already says it changes no source (464 T69 took the words for its account, at the cap)
            "CHECKS: none.".to_owned(),
        ),
        "build-half" => (
            format!("STOP POINT (build half): build and test red-first; END by about 200k at a handoff, {}: what is built, each decision and why, the red-first counts, what is not done or tested. No plan section, `make decide`, plan review or claims step.", handoff.display()),
            first_tier,
        ),
        "closing-half" => (
            format!("STOP POINT (closing half): read {} first. Then the tests it lists as owed, {closes}", handoff.display()),
            first_tier,
        ),
        // 468 T230: crate-checks' own order - `make lint-fix`'s step, then the tests, then coverage, ending at the first red - said
        // in no more words than the line it replaced (this block stood at 1,999 of its 2,000 characters)
        repairs::FIXUP => (
            FIXUP_STOP.to_owned(),
            repair_lines::fixup_checks(fixing, crates, wait),
        ),
        // 462 T600: red-first as the SHAPE line asks it (a bug or behavior), not of a sweep, which proves nothing red first; the
        // block's lines were trimmed so the longest kind's stays under 2,000 characters on a real pool tree's path (1,972 in the test)
        _ => (
            format!("STOP POINT (fix): the work as SHAPE says - red-first for a bug or behavior, the old code's failing counts reported - then {closes}"),
            first_tier,
        ),
    };
    let mut out = format!(
        "{}\nBlocks: {}\nTree (held for {}): {} - `cd` into it in every command, work ONLY there, make or remove no worktree.{}\nRead first: scripts/container/builder/common.md, {}.md. Prefix scratch files `{}-`.\n{}",
        marker.line(),
        if a.blocks.is_empty() { "none" } else { a.blocks },
        a.task,
        tree.display(),
        // a `why` `main` repair has no feature directory to export (464 T03)
        if key == MAIN_KEY {
            String::new()
        } else {
            format!(" `export SPECIFY_FEATURE={name} SPECIFY_FEATURE_DIRECTORY=specs/{name}`")
        },
        // 472 T22: the rules every builder holds and its own kind's part, never the session's whole rules file (on 2026-12-01 247
        // of 249 builders read its 29,736 bytes; docs/records/measurements/2026-12-01/472-t05-plan-reads/results.md). Worded no longer than the
        // line it replaced: the closing half's block stood at 1,994 of its 2,000 characters
        a.kind,
        scratch.to_lowercase().replace(':', "-"),
        // a fix-up writes no plan section, nor does a `why` `main` repair: none to read
        if a.kind == repairs::FIXUP || key == MAIN_KEY { String::new() } else { plan_read(a.task) }
    );
    if a.jobs > 1 {
        let _ = writeln!(
            out,
            "ORDER: the {} jobs in order; short of room, finish one, stop, report the rest.",
            a.jobs
        );
    }
    if a.load {
        out.push_str("This task LOADS the machine: it runs ALONE in its batch, bounded.\n");
    }
    // 461 T16 (D7, 451 T308): a repair's builder is FRESH and given what it needs whole - the gate's output and the change
    if let Some(r) = fixing {
        let _ = writeln!(out, "{}", repair_line(r, tree));
    }
    let _ = writeln!(out, "{stop}\n{checks}");
    // 461 T210: a measurement starts from the measure subcommands and the earlier records' scripts for its question
    out.push_str(tools);
    // 462 T599 (the GM 2026-11-29): the criterion a builder picks its work's shape by, not a rule - T595's builder ran its checks 46
    // times over a 40-site path change, 26.6 min against about 8-10 batched; a measurement changes no source, a repair's shape is its line's
    // ...and a line that measures first (474 T31; the shared `measurement` rule, which a line only citing a record does not meet)
    // is told where its record's entry goes in its SHAPE's place: a measurement then a fix, never a sweep, so no hint either
    if fixing.is_none() && a.kind != "measurement" && measures {
        let _ = writeln!(out, "SHAPE: its line measures first: the record under docs/records/measurements/, {NAMED}; then red-first for the fix.");
    } else if fixing.is_none() && a.kind != "measurement" {
        out.push_str("SHAPE: one edit in many places (a rename, a moved path): one search for every site, every edit, one check run; a bug or new behavior: red-first, then test as you go; both: settle the uncertain part, then sweep.\n");
        if a.sweep {
            out.push_str("Hint: this task reads as a sweep (the code may overrule it).\n");
        }
    }
    // 462 T589: a consult cost a small task a median 1.7 builder minutes (0.7 to 4.5) and its reply cannot be read back
    // (docs/records/measurements/2026-11-28/small-task-floor); coverage is the landing tier's, its reds the batch's fix-up's (461 T120, T155)
    out.push_str("Make no advisor (consult) call.\n");
    // 461 T43 (US2: "A refusal a builder can answer is answered by the builder that has the context"): every builder hands in itself,
    // last, so a conflict or a first-pass refusal reaches the builder that holds the context - a fix and a closing half once their
    // review is CLEAR, a build half once its handoff is written (its section's asks put off at its hand-in, 461 T44: `land/hand_in.rs`'s
    // `section_of`, the kind read from this brief's line of the pool's log) and a measurement once its record is written and its
    // section's review CLEAR (461 T75)
    let after = match (a.kind, tier.at_builder()) {
        ("build-half", _) => "the handoff written",
        ("measurement", true) => "the record written and review CLEAR",
        ("measurement", false) => "the record written",
        (_, true) => "review CLEAR",
        (_, false) => "the checks clean",
    };
    if let Some(r) = fixing.filter(|r| r.kind == repairs::FIXUP) {
        // the hand-in makes the ONE commit on the batch's base and moves the ref onto it (`land/hand_in/fixup.rs`)
        let _ = writeln!(out, "HAND IN last, every check clean: `make builder-done T={} F={key} MSG=\"<subject>\"` [GUARD=\"<why>\"] makes your ONE commit, its parent the batch's base, and moves {} onto it. A refusal: answer, rerun; an owed claim's or declaration's, report verbatim. No hand `git commit` or second commit.", a.task, r.at);
    } else {
        // 464 T69 (3): a measurement's landing ticks every task of T=, so its MSG accounts for each (`land/hand_in/completes.rs`)
        let account = if a.kind == "measurement" {
            " MSG: each task on `Completes: T<n>` or `Leaves open: T<n> -> T<filed>`."
        } else {
            ""
        };
        // 468 T160: a task building the round arbiter's open tooling fix hands it in with it (461 T144), its ask cited in its line
        let fix = if asks.is_empty() {
            String::new()
        } else {
            format!(
                " ARBITER_FIX=\"{}\" NOTE=\"<what was built>\" TEST=<its test>",
                asks.join(" ")
            )
        };
        let _ = writeln!(out, "HAND IN last, {after}, your one commit: `make builder-done T={} F={key} MSG=\"<subject>\"{fix}` [GUARD=\"<why>\"].{account} A conflict: resolve, `git add`, rerun; a refusal: answer, rerun, or report a claims one verbatim.", a.task);
    }
    // 464 T104 (the GM 2026-11-30: "I still see a ton of chatter in this main session, even though it's supposed to be for
    // orchestration"): the full report goes to a file beside the handoffs, the final message a three-line headline
    let _ = writeln!(out, "FILE what you find and leave: `make task-add F={key} TITLE=\"<title, paths, figures>\"`.\nREPORT to <git common dir>/l7r-reports/{key}-{first}.md as scripts/container/builder-report-format.md says; final message its 3-line headline. Never land or push; never rewrite history.");
    out
}

/// `l7r-gate builder-brief <task(s)> <feature> <kind> [jobs] [measures] [crates] [blocks] [load]` from `cwd`, `SIZING_OK` its escape.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    let ok = std::env::var("SIZING_OK").unwrap_or_default();
    // 462 T599: `SWEEP=1`, the coordinator's hint that the task reads as a sweep, read from the environment as builder-done reads MSG
    let sweep = !std::env::var("SWEEP").unwrap_or_default().trim().is_empty();
    hinted(args, cwd, &Env::live(), &ok, sweep)
}

/// The tree's start at `staged`, where a task's line is no longer read (464 T144): it is read at [`STAGING`], where the coordinator
/// files it (`make file-staged`), so a filing is briefable at once. 464 T61 read `develop`, the tree's start, and on 2026-11-30 every brief of a new filing waited ~10-25 min for the
/// correctness tier's promotion, ~40 min (10:40Z-11:20Z) while `develop` stood red on a fixture 464 T124 broke. `staging` holds
/// `develop` (the tier moves `develop` only to a snapshot of it) and an ejection's revert keeps `specs/`, so it holds every line
/// `develop` does. Why not the filing put onto `develop` itself: the tier is `develop`'s one writer - its green swap of a snapshot S
/// is forward only from the `develop` it froze (a filing's move loses it, an error) and S must hold `develop` (a merged filing is in
/// no snapshot), and a red's prefix move needs the same - so the tree still starts here, and a task whose line it lacks yet is told
/// where to read it ([`unpromoted`]).
pub(super) const DEVELOP: &str = "refs/heads/develop";

/// The feature directory's name and its tasks' text (`tasks.md` and `tasks-done.md`) - at `staged` as `staging` holds them (464
/// T144), else the clone's own files; a `why` `main` repair's, `main` and none.
pub(crate) fn spec_of(
    clone: &Path,
    key: &str,
    main: bool,
    staged: bool,
) -> Result<(String, String), String> {
    if main {
        return Ok((MAIN_KEY.to_owned(), String::new()));
    }
    let Some(dir) = feature_dir(clone, key) else {
        return Err(format!(
            "builder-brief: refused - no specs/{key}-* in {}\n",
            clone.display()
        ));
    };
    let name = dir
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    if staged {
        return Ok((name, tasks::all_text_at(clone, STAGING, key)));
    }
    Ok((name, tasks::all_text(&dir).unwrap_or_default()))
}

/// [`hinted`] with no sweep hint, as the crate's tests ask it.
#[cfg(test)]
pub(crate) fn run(args: &[String], cwd: &Path, env: &Env, sizing_ok: &str) -> Reply {
    hinted(args, cwd, env, sizing_ok, false)
}

/// [`run`] with the coordinator's sweep hint (462 T599).
#[expect(
    clippy::too_many_lines,
    reason = "the brief's sizing, its tree and its block, one step each, in the order the command asks them"
)]
pub(crate) fn hinted(
    args: &[String],
    cwd: &Path,
    env: &Env,
    sizing_ok: &str,
    sweep: bool,
) -> Reply {
    let args = match by_repair::filled(args, cwd) {
        Ok(filled) => filled,
        Err(why) => return refused(why),
    };
    let arg = |i: usize| args.get(i).map_or("", |s| s.trim());
    let bundle = builder_tree::task_list(arg(0));
    let joined = bundle.join(",");
    let a = Ask {
        task: &joined,
        feature: arg(1),
        // 468 T54 (r122): `KIND=integrate`, the entry's own kind, names its brief - a fix - where `REPAIR=` names the entry
        kind: if arg(2) == repairs::INTEGRATE && !arg(9).is_empty() {
            "fix"
        } else {
            arg(2)
        },
        jobs: Some(arg(3))
            .filter(|j| !j.is_empty())
            .map_or(1, |j| j.parse().unwrap_or(0)),
        measures: arg(4),
        crates: arg(5),
        blocks: arg(6),
        load: !arg(7).is_empty(),
        entry: arg(8),
        repair: arg(9),
        sweep,
    };
    let key = builder_tree::feature_key(a.feature);
    if a.task.is_empty() || key.is_empty() || a.kind.is_empty() {
        return refused(USAGE.to_owned());
    }
    // 470 T70: under `F=main` the task IS the entry (a taskless repair's holder, 464 T03), so a brief naming no `REPAIR=` is briefed
    // for the entry its task names - on 2026-12-02 r152 was asked with builder-next's `REPAIR=r152` cut off and refused
    // `no specs/main-*`, a directory no `main` entry has
    let a = if key == MAIN_KEY && a.repair.is_empty() {
        let id = a.task.strip_prefix('r').unwrap_or_default();
        if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
            return refused("builder-brief: refused - F=main holds a lane repair with no feature of its own: T is its entry's id, REPAIR=r<n> alone as make builder-next prints it (or T=r<n> F=main KIND=fix REPAIR=r<n>)\n".to_owned());
        }
        Ask {
            repair: a.task,
            ..a
        }
    } else {
        a
    };
    if let Some(why) = sizing(&a, &key) {
        return refused(why);
    }
    let (common, _) = match builder_tree::places(cwd) {
        Ok(at) => at,
        Err(no) => return refused(format!("builder-brief: {no}\n")),
    };
    let clone = marks::main_top(&common);
    let repair = match repair_of(&a, &key, &bundle, &common) {
        Ok(r) => r,
        Err(why) => return refused(why),
    };
    let mut notes = String::new();
    if let Some(r) = &repair {
        match one_builder(r, &common, env) {
            Ok(note) => notes.push_str(&note),
            Err(why) => return refused(why),
        }
    }
    // A `why` `main` repair (464 T03) is held under the word `main` with its own id as its task: no feature directory, no task line
    let main = repair.as_ref().is_some_and(|r| r.key == MAIN_KEY);
    let (name, all) = match spec_of(&clone, &key, main, env.staged) {
        Ok(read) => read,
        Err(why) => return refused(why),
    };
    let mut lines = Vec::new();
    // a batch's fix-up reads no task's line: its tasks are the batch's, another feature's among them (the module's doc)
    let read = if a.kind == repairs::FIXUP || main {
        &[][..]
    } else {
        &bundle[..]
    };
    for t in read {
        // another feature's task of a repair spanning features (464 T111): `<feature>:<task>`, its line read in its own feature
        let (f, id) = t.split_once(':').unwrap_or((key.as_str(), t.as_str()));
        let line = if f == key {
            task_line(&all, id).ok_or_else(|| unlined(&clone, &name, &key, id, env.staged))
        } else {
            spec_of(&clone, f, false, env.staged).and_then(|(other, text)| {
                task_line(&text, id).ok_or_else(|| unlined(&clone, &other, f, id, env.staged))
            })
        };
        match line {
            Ok(line) => lines.push((t, line)),
            Err(why) => return refused(why),
        }
    }
    // 470 T26: a ticked task holds no tree - the pool frees a tree held only by ticked tasks at its next handout - so it is refused
    // before any is taken; a lane repair is briefed for its entry, which `repair_of` found open
    if repair.is_none() {
        if let Some(why) = ticked(&key, &lines) {
            return refused(why);
        }
        // 477 T159: ...and one whose line names its standing evidence of being built, the withdrawal named, BUILT_OK its escape
        match built::refusal(&clone, &common, &key, &lines, env.staged, &env.built) {
            Some(Err(why)) => return refused(why),
            Some(Ok(note)) => notes.push_str(&note),
            None => {}
        }
    }
    // 461 T210: a measurement's tools line, its earlier scripts matched to its tasks' lines
    let mut tools = if a.kind == "measurement" {
        let said: Vec<String> = lines.iter().map(|(_, l)| l.clone()).collect();
        tools::line(&clone, &said)
    } else {
        String::new()
    };
    // 464 T144: a line read from `staging` that the tree's start, `develop`, lacks yet - the builder told where to read it; none
    // where the tree starts at `staging`'s tip, which holds it (468 T49)
    let at_staging = env.develop
        && builder_tree::staging_start_waiting(&clone, &key, &bundle, &env.waits).is_some();
    // 468 T186: ...and a task, no repair, whose tree would start at `develop` lacking its line is refused, its wait named, as the
    // ranking passes it over - on 2026-12-05 468 T184 and 463 T163 were briefed so and released by hand; 477 T155: so is one whose
    // line names a target only staging holds, its wait that hand-in's promotion (a target handed in is no new mechanism)
    if env.develop && !main && repair.is_none() && !at_staging {
        let staged = || {
            unpromoted::Staged::read(&clone).first(&clone, &key, &bundle, &lines).map(|(t, w)| format!("builder-brief: refused - {t}: {w}. At start-base develop a tree starts at develop's tip, so a task is briefed once develop holds the targets its line names; make builder-next offers the work it holds\n"))
        };
        if let Some(why) = unpromoted_wait(&clone, &key, &lines).or_else(staged) {
            return refused(why);
        }
    }
    if env.staged && !main && !at_staging {
        tools.push_str(&unpromoted(&clone, &key, &name, &lines));
    }
    let known = unpromoted::known(&clone, env.develop);
    let named = lines
        .iter()
        .find_map(|(t, line)| mechanism(line, &known).map(|what| (*t, what)));
    // a repair is briefed as the lane filed it: its task's line already built once, so no split is owed
    if let Some((task, what)) = named.filter(|_| a.kind == "fix" && repair.is_none()) {
        if !l7r_shared::escape::enough(sizing_ok) {
            return refused(format!(
                "builder-brief: refused - {task}'s line names a new mechanism ({what}), which is TWO builders from the start (three of three such tasks briefed as one reached the cap, 2026-11-26):\n  {}   (builds and tests, ends at a handoff)\n  {}   (after it reports: the owed tests, the plan section, the review)\nIf the line only names a mechanism this task repairs: SIZING_OK=\"<reason, two words or more>\"\n",
                command(&a, &key, "build-half"),
                command(&a, &key, "closing-half")
            ));
        }
        let _ = writeln!(notes, "builder-brief: {task}'s line names a new mechanism ({what}); briefed as one fix on SIZING_OK: {sizing_ok}");
    }
    // the policy asked before the tree is taken, so a refused departure holds no tree (461 T82)
    // ...and no departure: no task's class or feature ranks it, and until it is answered no hand-in reaches staging whole (a
    // DECISION of 464 T03)
    // ...nor for any repair or fix-up the lane owes (461 T234): `repair_of` found it open, and an owed entry is its batch's critical
    // path, first of all - lane-34's fix-up r66 was refused as departing from the blocking pick 462 T614 (2026-11-30)
    let departed = if main || repair.is_some() {
        None
    } else {
        match departure(&clone, &common, &key, &bundle, &env.sched) {
            Ok(d) => d,
            Err(why) => return refused(why),
        }
    };
    if let Some(pick) = &departed {
        let _ = writeln!(notes, "builder-brief: {key} {joined} departs from the scheduling policy's pick, {pick}, on SCHED_OK: {}", env.sched);
    }
    let took = builder_tree::run(&take(&a, &key, repair.as_ref(), env.staged), cwd, env);
    if took.code != 0 {
        return took;
    }
    let tree = PathBuf::from(took.stdout.trim());
    let holder = match holder_of(&a, &key, &bundle, &common, &tree) {
        Ok(h) => h,
        Err(why) => return refused(why),
    };
    // 462 T588: the knob's builder reuse, but a repair's builder is FRESH whatever it says (461 T16, D7: given what it needs whole)
    let reuse = if repair.is_some() {
        Reuse::Fresh
    } else {
        l7r_shared::tiers::builder_reuse_at(&tree)
    };
    logged(
        &a,
        &common,
        env,
        (&tree, &holder),
        departed.is_some(),
        reuse,
    );
    // 470 T35: the brief's crates kept on its tree's entry, which the overlap rule reads where the task's line names no path
    notes.push_str(&builder_tree::record_crates(&common, env, &tree, a.crates));
    // 470 T103: the builder's defined agent, whose file omits the root CLAUDE.md (8,284 bytes, 470 T101); an ad-hoc type loads it
    let _ = writeln!(notes, "builder-brief: dispatch it as subagent_type \"{AGENT}\" (.claude/agents/{AGENT}.md: no root CLAUDE.md loaded), no model");
    if reuse == Reuse::Warm {
        let _ = writeln!(notes, "builder-brief: builder-reuse is warm (make tiers): this block may go whole by SendMessage to a builder that has reported and holds no tree, its cached context kept; a fresh dispatch where none has");
    }
    let handoff = handoff_of(&common, &key, &bundle);
    if a.kind == "closing-half" && !handoff.is_file() {
        let _ = writeln!(notes, "builder-brief: NOTE - the build half's handoff {} is not written yet; the closing half reads it first", handoff.display());
    }
    reply(
        block(
            &a,
            (&key, &name),
            &tree,
            &handoff,
            (
                repair.as_ref(),
                &tools,
                lines.iter().any(|(_, l)| measurement(l).is_some()),
                &arbiter::open_asks(
                    &clone,
                    env.staged.then_some(STAGING),
                    lines.iter().map(|(_, l)| l.as_str()),
                    // 477 T190: a pending entry is ours where it names one of these tasks, `<feature>:<task>` in its own feature
                    &|feature: &str, task: &str| {
                        lines.iter().any(|(t, _)| {
                            let (f, id) = t.split_once(':').unwrap_or((key.as_str(), t.as_str()));
                            id == task && (feature == f || feature.starts_with(&format!("{f}-")))
                        })
                    },
                ),
            ),
        ),
        format!("{}{notes}", took.stderr),
        0,
    )
}

/// The build half's handoff for feature `key`'s `bundle`: `<key>-<tasks>-build.md` (477 T171: keyed by task alone, 483 T02's
/// build half wrote over another feature's `T02-build.md`). A handoff written under the old name, `<tasks>-build.md`, is still
/// read where the new one is not written and it names this feature's task (`483 T02`), so a build half briefed before the change
/// reaches its closing half and another feature's same-numbered handoff never does.
fn handoff_of(common: &Path, key: &str, bundle: &[String]) -> PathBuf {
    let dir = common.join("l7r-handoffs");
    let tasks = bundle.join("-");
    let keyed = dir.join(format!("{key}-{tasks}-build.md"));
    let legacy = dir.join(format!("{tasks}-build.md"));
    let ours = bundle.first().is_some_and(|t| {
        std::fs::read_to_string(&legacy).is_ok_and(|text| text.contains(&format!("{key} {t}")))
    });
    if !keyed.is_file() && ours {
        legacy
    } else {
        keyed
    }
}

mod arbiter;
mod by_repair;
// 477 T159: a task whose line names its standing evidence of being built
mod built;
mod repair_lines;
#[cfg(test)]
mod tests;
mod tools;
mod waits;

use repair_lines::{repair_line, FIXUP_STOP};
use waits::{ticked, unlined, unpromoted, unpromoted_wait};
