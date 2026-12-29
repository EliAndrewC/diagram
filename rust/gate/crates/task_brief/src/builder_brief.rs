// `make builder-brief` (`l7r-gate builder-brief`): the standing part of a builder's brief, made by the tooling, because sizing
// rules that stand only in a file the coordinating session must load and remember (`docs/instructions/builder-brief.md`) are broken
// with nothing refusing. It sizes the brief FIRST, then takes the task's tree from the pool (`builder_tree`, whose refusals are
// this command's) and prints the block for the brief's kind, ready to paste at the head of a brief. The block's first line is the
// marker `builder-brief-hooks` holds a builder's dispatch to (`l7r_lane_facts::builder_brief`).
//
// A BUNDLE - `T=a,b`, several tasks one builder builds in one tree - is briefed where `make builder-tree T=a,b` hands a tree out
// for it. The marker names the tasks joined by commas and each task's line is read. A tree that some of them already hold without
// the others is refused here, since the guard would refuse the block made on it.
//
// REFUSED, each printing the command to run instead, BEFORE any tree is taken:
// - `JOBS` past the setting `brief-jobs`, three by default;
// - `KIND=measurement` with no `MEASURES`, or with more than `MEASURES_MAX` things measured (a GUESS knob);
// - `KIND=fix` for a task whose line names a new mechanism (`l7r_lane_facts::builder_brief::mechanism`, shared with the queue): that is
//   two builders, `build-half` then `closing-half`. `SIZING_OK="<reason>"` passes this refusal, for a line that names a
//   guard or a command it only repairs, and the next one;
// - a task that only ticks others (`l7r_lane_facts::builder_brief::tick_only`, shared with the queue): `make tick` is refused in a pool
//   tree, so it is the session's, its command printed. `SIZING_OK` passes it for a line misread so.
// - A DEPARTURE FROM THE SCHEDULING POLICY: the work asked for ranks below the policy's pick by its class or its feature's form
//   (`l7r_queue::builder_queue::policy::departs`, the test the pool-idle Stop guard's handout shares). The refusal names the pick,
//   why it is the pick and its command. A brief of a repair or fix-up the lane owes (`REPAIR=`) is never refused so, since those
//   rank first of all, nor is a re-brief of tasks a tree already holds, which spends no free builder. `SCHED_OK="<ground>"` - the
//   pick cannot be worked yet for a reason the tool cannot see - passes it, said on stderr and logged on the brief's line of the
//   pool's log (`sched_ok`). A PICK THAT WAITS is better quieted by a hold or its file's `waits-on`, which the refusal names beside `SCHED_OK`
//   (`waits_line` in `departure.rs`): one `make pool-hold ... ON=` quiets it for good, where `SCHED_OK` must be given again at
//   every brief.
//
// A BATCH'S FIX-UP (`KIND=fixup REPAIR=r<n>`) is the brief of the ONE builder owed to a batch that is red only in what one pass
// fixes (the lane's `lane_batch/src/run/fixup.rs`; the entry as the queue reads it, `repairs::fixup`), so that a whole batch's
// small faults are mended together. It is given only with `REPAIR=`, the entry briefed as filed: `T=` is every task of the batch
// (`<feature>:<task>` in a batch of several features), and those tasks hold the tree, since none is the fix-up's own and they are
// what it works on. So no task's line is read: another feature's is not in this one's tasks.md. Its tree is handed out AT
// `refs/l7r/batch/<id>`, the batch as carried (`builder_tree`'s `at=`).
//
// Its block says what it owes, and nothing else: every red the entry names fixed - each placed coverage gap, lint and format, each
// guard message owed its review, and each tier review finding, a small behavior fix with its test among them. What one pass cannot
// fix is said in its Decisions list and filed by the fix-up check's record, never by it. It makes ONE commit on that base, which
// its hand-in makes and moves the ref onto (`land/hand_in/fixup.rs`). It is the builder whose job is a red gate's coverage, so its
// checks are `make crate-checks`, or `make lint-fix` where every red is lint or format. It writes no plan section and files nothing
// against the batch's tasks. It may RESTATE a task line that a tier review's finding names (`docs/process/feature-work/part-2.md`:
// a claim the code does not match, the behavior fine, is fixed by restating the claim), since otherwise a box that claims a part
// split to another task would stay open through its fix-up.
//
// THE BLOCK IS SHORT ON PURPOSE: `agent-prefix-hooks` refuses a prompt that repeats 2,000 characters of an earlier dispatch of its
// type, and every builder is one type - so the whole block stays under that, and the rules a prompt cannot show stay in the file it
// names. It keeps a line opening `STOP POINT`, which `context_cap_hooks/split.rs` knows a code builder by.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_lane_facts::knobs::Reuse;
use l7r_lane_facts::{
    builder_brief::large_scratch, builder_brief::measurement, builder_brief::mechanism,
    builder_brief::oversize, builder_brief::scratch, builder_brief::Marker,
    builder_brief::Oversize, builder_brief::AGENT, builder_brief::KINDS,
    builder_brief::MEASURES_MAX,
};
use l7r_queue::builder_queue::policy::{designated, unpromoted};
use l7r_queue::builder_queue::repairs::{self, staged::MAIN_KEY, Repair};
use l7r_queue::builder_queue::tool_wait::ToolWaits;
use l7r_records::features::marks;
use l7r_text::builder_pool;
use serde_json::json;

use crate::builder_tree::{self, Env};
use crate::reply;
use crate::run_held;
use crate::tasks_of::{feature_dir, spec_of, task_line};
use l7r_gate_task_base::project;

const USAGE: &str = "usage: make builder-brief T=<task(s)> F=<feature> KIND=fix|measurement|build-half|closing-half|fixup [JOBS=<1-3>] [MEASURES=<things measured>] [CRATE=\"<crate dirs>\"] [BLOCKS=\"<feature> T<n>\"] [LOAD=1] [REPAIR=<the lane's repair entry, as make builder-next prints it>]\n";

// What a caller says of the brief it is writing.
struct Ask<'a> {
    // The task, or a bundle's tasks joined by commas.
    task: &'a str,
    // The feature as given (`451`, its directory's name or path).
    feature: &'a str,
    kind: &'a str,
    jobs: usize,
    measures: &'a str,
    crates: &'a str,
    blocks: &'a str,
    load: bool,
    // The lane's repair entry it serves, `REPAIR=` as `make builder-next` prints it: `r<n>`, or empty.
    repair: &'a str,
    // `CLOSE_OUT=`, the procedure task whose close-out briefs this fix round (`close_out.rs`), or empty.
    close_out: &'a str,
    // `SWEEP=1`: the coordinator's hint that the task reads as a sweep, printed under the SHAPE line.
    sweep: bool,
    // The procedure its task line's tag names, its opening check passed; none for the default.
    procedure: Option<&'a Procedure>,
    // A `main` repair's plan steps, in the feature its reds trace to (`traced.rs`); none for any other brief.
    plan: Option<&'a str>,
}

// The path from `tree`'s root of the feature directory named `name`, wherever it stands there; the open folder's path where it
// stands nowhere.
fn home_in(tree: &Path, name: &str) -> String {
    l7r_records::features::spec_dir::rel(tree, name)
}

fn refused(why: String) -> Reply {
    reply(String::new(), why, 2)
}

// The command for one brief of `kind`.
fn command(a: &Ask, key: &str, kind: &str) -> String {
    format!("make builder-brief T={} F={key} KIND={kind}", a.task)
}

// The arguments of `a` as `make builder-brief` reads them, beside its task, feature, kind and repair, which the log line has
// as fields: empty for a plain one. A value a shell would read as more than a word in quotes is left out.
fn args_of(a: &Ask) -> String {
    let jobs = if a.jobs == 1 {
        String::new()
    } else {
        a.jobs.to_string()
    };
    let load = if a.load { "1" } else { "" };
    [
        ("MEASURES", a.measures),
        ("JOBS", &jobs),
        ("CRATE", a.crates),
        ("BLOCKS", a.blocks),
        ("LOAD", load),
        ("CLOSE_OUT", a.close_out),
    ]
    .iter()
    .filter(|(_, v)| !v.is_empty() && !v.contains(['"', '$', '`', '\\', '\n']))
    .map(|(k, v)| {
        if v.contains(' ') {
            format!("{k}=\"{v}\"")
        } else {
            format!("{k}={v}")
        }
    })
    .collect::<Vec<_>>()
    .join(" ")
}

// The brief line's mark of a tree outside the builder count: a repair's or a fix-up's, whoever briefed it. The count itself reads
// the repair the line names (`l7r_lane::lane_log::DoneLines::repair_briefed`); this mark says so to a reader of the log.
const OUTSIDE: &str = "outside";

// The brief's line of the pool's log, beside the take. Its `reuse` is the builder reuse it was briefed under, which `make task-time` counts each task's figures
// under: a line with none was fresh.
fn logged(
    a: &Ask,
    common: &Path,
    env: &Env,
    (tree, holder): (&Path, &str),
    (departed, hand): (bool, bool),
    reuse: Reuse,
) {
    let mut line =
        json!({"utc": env.now, "event": "brief", "tree": tree, "detail": holder, "kind": a.kind});
    if !a.repair.is_empty() {
        line["repair"] = json!(a.repair);
        // a repair's or fix-up's tree stands outside the builder count, by hand or by the runner
        line[OUTSIDE] = json!(true);
    }
    if departed {
        line["sched_ok"] = json!(env.sched);
    }
    // the runner's own brief, so its next brief of the same repair (a restart) reads the tree as its own
    if env.lane_agent {
        line[RUNNER] = json!(true);
    }
    if env.close_out {
        line[close_out::FIELD] = json!(a.close_out);
    }
    line["reuse"] = json!(reuse.word());
    // the review tier the brief's block was written under, which the tick's plan asks read (`tick/briefed.rs`) so that a later
    // switch is never applied to this task; a line with none reads as develop-to-main
    line["tier"] = json!(l7r_lane_facts::knobs::review_tier_at(tree).word());
    if hand {
        line[run_held::HAND] = json!(true);
    }
    // while designated work stands, why the task is in it or that it is outside: the set is gone when its log is read
    let tasks: Vec<String> = a.task.split(',').map(str::to_owned).collect();
    if let Some(why) = designated::why(
        tree,
        &builder_tree::feature_key(a.feature),
        &tasks,
        !a.repair.is_empty(),
    ) {
        line["designated"] = json!(why);
    }
    // its other arguments, for the brief again of a builder that stopped (`handout::idle::stopped`'s command)
    let args = args_of(a);
    if !args.is_empty() {
        line["args"] = json!(args);
    }
    builder_tree::log_in(common, &line);
}

// The sizing refusal `a` earns from its own words, before any file is read; none where it is sized.
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.sized_first
fn sizing(a: &Ask, key: &str, most: usize) -> Option<String> {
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
    // the decision is the shared rule the scheduling policy's ranking asks too; the messages are the brief's
    match oversize(a.kind, a.jobs, a.measures, most)? {
        Oversize::Jobs(0, _) => Some(format!(
            "builder-brief: refused - JOBS is a count from 1 to {most}\n{USAGE}"
        )),
        Oversize::Jobs(..) => Some(format!(
            "builder-brief: refused - JOBS={}: a brief holds at most {most} jobs (4 or more handed off 52% of the time, against 16-22%; the setting brief-jobs, make tiers). Split it, the first builder's report the next one's brief:\n  {} JOBS={most}\n  {} JOBS={}   (after the first reports; split again past {most})\n",
            a.jobs,
            command(a, key, a.kind),
            command(a, key, a.kind),
            a.jobs - most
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

// The holder of the tree `tree` the pool handed out, or the refusal where it does not hold every task of `bundle`: the pool hands
// a tree to a bundle that ONE of its tasks already holds, and the guard holds the marker to every task it names.
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.bundle_whole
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

// The block's line naming the plan read: `make plan-section` prints a task's sections, where builders otherwise read megabytes of
// plan text by grep and sed. It stands in the block because a builder reads the rules file's line on it only if it opens that file.
fn plan_read(task: &str) -> String {
    format!("Read plan sections by `make plan-section T={task}` only, never grep, sed or Read plan.md or plan-done.md.\n")
}

// The branch a staged integrate repair's handout stands at.
pub(super) const STAGING: &str = "refs/heads/staging";

// What a light tree's block says of it.
const LIGHT_LINE: &str =
    "LIGHT TREE: nothing compiles here. What to change, and what to do where code is needed: light.md.\n";

// Where a measurement is saved (`l7r_text::measurements`), in fewer words than `PLACES` has: the blocks stand near their cap.
const SAVED: &str = "in its <IDENT>'s/feature's measurements/";

// Where a saved measurement's decision entry goes: the push refuses a saved measurement that no entry of a process
// decision, docs/process/process-decisions.md or docs/process/audits/ names (`audit_register/measured.rs`). It is folded into a measurement's
// STOP POINT and a measuring line's SHAPE, not a line of its own, because the blocks stand near the prefix guard's 2,000
// characters.
const NAMED: &str = "named in its history.md or docs/process/audits/ (push-checked)";

// The block for `a`, in `tree`, of the feature directory named `name`, its handoff at `handoff` and its conversion's source notes
// at `sources`, where written.
#[expect(
    clippy::too_many_lines,
    reason = "one brief's standing block, its kinds' lines in the order printed"
)]
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.block_short
fn block(
    a: &Ask,
    (key, name): (&str, &str),
    tree: &Path,
    (common, handoff, sources): (&Path, &Path, Option<&Path>),
    (fixing, tools, measures, asks): (Option<&Repair>, &str, bool, &[String]),
) -> String {
    // a bundle's scratch files carry its first task's prefix and the feature's, in `/tmp`, where builder-confine opens them.
    // Without the feature, two features' builders of the same task number would share one log, and the landing's scratchpad sweep
    // could not tell whose an entry was. A repair's task names its feature already (`464:T169` -> `464-t169-`).
    let first = a.task.split(',').next().unwrap_or(a.task);
    let scratch = scratch(key, first);
    // the marker holds every task; a repair's other lines name a long list by its entry
    let named = repair_fit::tasks(a.task, fixing);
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
    // THE REVIEW TIER: past the builder's, a builder edits, runs the first tier and commits with a Decisions list - no plan
    // section, `make decide` or plan review, the tier's batched review reading the list instead
    let tier = l7r_lane_facts::knobs::review_tier_at(tree);
    let listed = format!("a `Decisions:` list in MSG's body (the shape chosen first, then each choice the task line and plan left open, with its why). No plan section, `make decide`, plan review or claims step (review-tier {}).", tier.word());
    // At review-tier builder the plan review is named before the work: named after it, the review was sent last and the builder had
    // nothing left to do but wait for it.
    let plan = a.plan.unwrap_or(
        "the plan section, `make decide`, the plan review it dispatches (no `make plan-delta`)",
    );
    let beside = |work: &str| {
        if tier.at_builder() {
            format!("the approach known, {plan}; beside it, {work}. Small change: fix.md. No claims step. Review tier: builder.")
        } else {
            format!("{work} - then {listed}")
        }
    };
    let kind = (a.kind, builder_pool::is_light(tree));
    let (first_tier, wait) = checks_line::first_tier(kind, tier.at_builder(), fixing, crates);
    let (stop, checks) = match a.kind {
        // the tick at the landing asks every task's section, a measurement's too, so the measurement writes it and has it reviewed:
        // one rule for every kind's landing
        "measurement" => (
            if tier.at_builder() {
                format!("STOP POINT (measurement, {} things): change NO source. Write the record (commands, figures, units) {SAVED}, {NAMED}, and file each priced lever; then the plan section (the record's figures its Approach; its Measurement questions its review) and `make decide`.", a.measures)
            } else {
                format!("STOP POINT (measurement, {} things): change NO source. Write the record (commands, figures, units) {SAVED}, {NAMED}, and file each priced lever; then {listed}", a.measures)
            },
            // "none." alone: the STOP POINT already says it changes no source, and the block is near its cap
            "CHECKS: none.".to_owned(),
        ),
        "build-half" => (
            format!("STOP POINT (build half): build it with its tests; END by about 200k at a handoff, {}: what is built, each decision and why, what was shown red, what is not done or tested. No plan section, `make decide`, plan review or claims step.", handoff.display()),
            first_tier,
        ),
        "closing-half" => (
            format!("STOP POINT (closing half): read {} first. Then {}", handoff.display(), beside("the tests it lists as owed")),
            first_tier,
        ),
        // crate-checks' own order - `make lint-fix`'s step, then the tests, then coverage, ending at the first red - said in few
        // words, this block being near its 2,000 characters
        repairs::FIXUP => (
            FIXUP_STOP.to_owned(),
            repair_lines::fixup_checks(fixing, crates, wait),
        ),
        // PROCESS: TESTS_WRITTEN_WITH_CODE.run_with_the_code
        // PROCESS: TESTS_WRITTEN_WITH_CODE.unseen_fault_shown_first
        // the tests run with the code, shown failing first only for a bug nobody has seen happen (`common.md`, Code). The block's
        // lines are kept trimmed so that the longest kind's stays under 2,000 characters on a real pool tree's path. A procedure
        // that replaces the plan review hands in after its checklist, its close-out the session's.
        _ => (
            match a.procedure.filter(|p| p.replaces) {
                Some(p) => p.stop(),
                // a repair's block has no SHAPE line: its REPAIR line says the work, and `common.md` when a test runs first
                None if fixing.is_some() => format!("STOP POINT (fix): {}", beside("the REPAIR line's work, its tests with it")),
                None => format!("STOP POINT (fix): {}", beside("the work as SHAPE says - its tests run with the code, first only for a bug you have not seen happen")),
            },
            first_tier,
        ),
    };
    let replaced = a.procedure.is_some_and(|p| p.replaces);
    // PROCESS: WHO_MAY_WRITE_WHERE.builder_confined
    // PROCESS: BUILDER_TREES_FROM_POOL.made_by_pool
    // PROCESS: BUILDER_TREES_FROM_POOL.removed_by_pool
    // PROCESS: WHO_MAY_WRITE_WHERE.pool_trees
    let mut out = format!(
        "{}\nBlocks: {}\nTree (held for {}): {} - `cd` there each command, work ONLY there, make/remove no worktree.{}\nRead first: docs/instructions/builder/common.md{}{}. Scratch: `{}*`{}.\n{}",
        marker.line(),
        if a.blocks.is_empty() { "none" } else { a.blocks },
        named.held,
        tree.display(),
        // a `why` `main` repair has no feature directory to export
        if key == MAIN_KEY {
            String::new()
        } else {
            format!(" `export SPECIFY_FEATURE={name} SPECIFY_FEATURE_DIRECTORY={}`", home_in(tree, name))
        },
        // the rules every builder holds and its own kind's part, never the session's whole rules file, which nearly every builder
        // would then read. Its words are kept few: the closing half's block is near its 2,000 characters.
        // a measurement has no page of its own: its lines here and its question list say what it needs
        if a.kind == "measurement" { String::new() } else { format!(", {}.md", a.kind) },
        // what only some builders need stands in a page only their brief names
        if builder_pool::is_light(tree) { ", light.md" } else { "" },
        scratch,
        // a replay's trees are a measurement's: `/tmp` is on the smaller disk
        // PROCESS: WHO_MAY_WRITE_WHERE.builder_confined
        if a.kind == "measurement" { format!("; 1 GB+: `{}*`", large_scratch(common, key, first)) } else { String::new() },
        // a fix-up writes no plan section, nor does a `why` `main` repair: none to read; a procedure task's is its procedure;
        // and `common.md` tells a repair's builder how a section is read
        match a.procedure {
            Some(p) if p.replaces => p.line(),
            Some(p) => format!("{}{}", plan_read(a.task), p.line()),
            None if fixing.is_some() || key == MAIN_KEY => String::new(),
            None => plan_read(a.task),
        }
    );
    if builder_pool::is_light(tree) {
        out.push_str(LIGHT_LINE);
    }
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
    // a repair's builder is FRESH and given what it needs whole: the gate's output and the change
    if let Some(r) = fixing {
        let _ = writeln!(out, "{}", repair_line(r, tree));
        out.push_str(&red_beside::line(r).unwrap_or_default());
    }
    let _ = writeln!(out, "{stop}\n{checks}");
    // a measurement starts from the measure subcommands and the earlier records' scripts for its question
    out.push_str(tools);
    // The SHAPE line is the criterion a builder picks its work's shape by, not a rule: without it a builder may run its checks
    // after each of many like edits, several times the cost of one batched run. A measurement changes no source, and a repair's
    // shape is its REPAIR line's, so neither has one. In its place:
    // - a line that measures first (the shared `measurement` rule, which a line only citing a record does not meet) is told where
    //   its record's entry goes: it is a measurement then a fix, never a sweep, so it gets no hint either;
    // - a fix round of a conversion is told its conversion's source notes: its shape is the round's findings fixed, never a sweep,
    //   and taking the line's place keeps the block under its cap.
    if fixing.is_none() && a.kind != "measurement" && measures {
        let _ = writeln!(out, "SHAPE: its line measures first: the record {SAVED}, {NAMED}; then the fix, its tests run with it.");
    } else if let Some(notes) = sources.filter(|_| fixing.is_none() && a.kind != "measurement") {
        let _ = writeln!(out, "SHAPE: a fix round of a conversion: read its source notes, {}, before any source; reread one only for what they lack.", notes.display());
    // a procedure replacing the plan review is shaped by its own Working checklist, not by this line
    } else if fixing.is_none() && a.kind != "measurement" && !replaced {
        // a light tree takes no code, so its block, over the cap with the code half, leaves that half out
        out.push_str("SHAPE: one edit in many places (a rename, a moved path): one search for every site, every edit, one check run");
        out.push_str(if builder_pool::is_light(tree) { ".\n" } else { "; a bug or new behavior: its tests with the code, as you go; both: settle the uncertain part, then sweep.\n" });
        if a.sweep {
            out.push_str("Hint: this task reads as a sweep (the code may overrule it).\n");
        }
    }
    // a consult costs a small task minutes of its builder's time and its reply cannot be read back
    // (F462/measurements/2026-11-28/small-task-floor); coverage is the landing tier's, its reds the batch's fix-up's
    out.push_str("Make no advisor call.\n");
    // Every builder hands in itself, last, so that a conflict or a first-pass refusal reaches the builder that holds the context: a
    // fix and a closing half once their review is CLEAR; a build half once its handoff is written (its section's asks are put off
    // at its hand-in: `land/hand_in.rs`'s `section_of`, the kind read from this brief's line of the pool's log); a measurement once
    // its record is written and its section's filing checklist answered.
    // No refusal of claims is named: a hand-in, a fix-up's too, asks no claims gate, and an owed claim is told in a notice
    // (`land_hand_in/src/hand_in/claims_owed.rs`).
    let after = match (a.kind, tier.at_builder()) {
        _ if replaced => "the checks clean",
        ("build-half", _) => "the handoff written",
        ("measurement", true) => "the record and checklist written",
        ("measurement", false) => "the record written",
        (_, true) => "review CLEAR",
        (_, false) => "the checks clean",
    };
    if let Some(r) = fixing.filter(|r| r.kind == repairs::FIXUP) {
        // the hand-in makes the ONE commit on the batch's base and moves the ref onto it (`land/hand_in/fixup.rs`)
        let _ = writeln!(out, "HAND IN last, every check clean: `make builder-done T={} F={key} MSG=\"<subject>\"` [GUARD=\"<why>\"] makes your ONE commit and moves {} onto it. A refusal: answer, rerun.", named.hand_in, r.at);
    } else {
        // a measurement's landing ticks every task of T=, so its MSG accounts for each (`policy::completes::ticked`)
        let account = if a.kind == "measurement" {
            " MSG: each task on `Completes: T<n>` or `Leaves open: T<n> -> T<filed>`."
        } else {
            ""
        };
        // a task building the round arbiter's open tooling fix hands it in with it, its ask cited in its line
        let fix = if asks.is_empty() {
            String::new()
        } else {
            format!(
                " ARBITER_FIX=\"{}\" NOTE=\"<what was built>\" TEST=<its test>",
                asks.join(" ")
            )
        };
        let _ = writeln!(out, "HAND IN last, {after}, your one commit: `make builder-done T={} F={key} MSG=\"<subject>\"{fix}` [GUARD=\"<why>\"].{account} A conflict: resolve, `git add`, rerun; a refusal: answer, rerun.", named.hand_in);
    }
    // a fix-up files nothing (its STOP POINT)
    if a.kind != repairs::FIXUP {
        let _ = writeln!(out, "FILE what you find and leave: `make task-add F={key} TITLE=\"<title, paths, figures>\"`.");
    }
    // PROCESS: HISTORY_NEVER_REWRITTEN.rewrite_refused
    // the full report goes to a file beside the handoffs and the final message is a three-line headline, so that the coordinating
    // session, which is for orchestration, is not filled with reports
    let _ = writeln!(out, "REPORT to <git common dir>/l7r-reports/{}.md, form printed by green checks; final message its 3-line headline. Never land or push; never rewrite history.", report_name(key, first, a.repair));
    match fixing {
        Some(r) => repair_fit::fitted(out, r),
        None => out,
    }
}

// The report file's name of a brief, read too by what briefs a stopped task again.
pub use l7r_queue::handout::idle::stopped::report_name;

// `l7r-gate builder-brief <task(s)> <feature> <kind> [jobs] [measures] [crates] [blocks] [load]` from `cwd`, `SIZING_OK` its escape.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    // ESCAPE RECORDED ELSEWHERE: SIZING_OK
    let ok = std::env::var("SIZING_OK").unwrap_or_default();
    // `SWEEP=1`, the coordinator's hint that the task reads as a sweep, read from the environment as builder-done reads MSG
    let sweep = !std::env::var("SWEEP").unwrap_or_default().trim().is_empty();
    hinted(args, cwd, &Env::live(), &ok, sweep)
}

// The tree's start. A task's line is not read here but at [`STAGING`], where the coordinator files it (`make
// file-staged`), so a filing can be briefed at once; read here, it would wait for the correctness tier's promotion, and longer
// while `develop` stands red. `staging` holds `develop` (the tier moves `develop` only to a snapshot of it) and an ejection's
// revert keeps `specs/`, so it holds every line `develop` does.
//
// The filing is not put onto `develop` itself because the tier is `develop`'s one writer: its green swap of a snapshot S is forward
// only from the `develop` it froze (a filing's move loses it, an error) and S must hold `develop` (a merged filing is in no
// snapshot), and a red's prefix move needs the same. So the tree still starts here, and a task whose line it lacks yet is told
// where to read it ([`unpromoted`]).
pub(super) const DEVELOP: &str = "refs/heads/develop";

// [`hinted`] with no sweep hint, as the crate's tests ask it.
#[cfg(test)]
#[must_use]
pub fn run(args: &[String], cwd: &Path, env: &Env, sizing_ok: &str) -> Reply {
    hinted(args, cwd, env, sizing_ok, false)
}

// The brief under the environment `env`, with the coordinator's sweep hint; the lane crate's flow test asks it whole.
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "the brief's sizing, its tree and its block, one step each, in the order the command asks them"
)]
pub fn hinted(args: &[String], cwd: &Path, env: &Env, sizing_ok: &str, sweep: bool) -> Reply {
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
        // `KIND=integrate`, the entry's own kind, names its brief - a fix - where `REPAIR=` names the entry
        kind: if arg(2) == repairs::INTEGRATE && !arg(8).is_empty() {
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
        repair: arg(8),
        close_out: arg(9),
        sweep,
        procedure: None,
        plan: None,
    };
    let key = builder_tree::feature_key(a.feature);
    if a.task.is_empty() || key.is_empty() || a.kind.is_empty() {
        return refused(USAGE.to_owned());
    }
    // under `F=main` the task IS the entry (the holder of a repair with no task of its own), so a brief naming no `REPAIR=` is
    // briefed for the entry its task names; otherwise a command with its `REPAIR=` cut off would be refused for a `specs/main-*`
    // directory, which no `main` entry has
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
    if let Some(why) = sizing(&a, &key, l7r_lane_facts::knobs::jobs_max_at(cwd)) {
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
    // a task an open repair names is briefed with it
    if let Some(why) = repair
        .is_none()
        .then(|| unbriefed(&key, &bundle, &common))
        .flatten()
    {
        return refused(why);
    }
    let mut notes = String::new();
    if let Some(r) = &repair {
        match one_builder(r, &common, env) {
            Ok(note) => notes.push_str(&note),
            Err(why) => return refused(why),
        }
    }
    // a task that another brief, or the runner's builder, has in hand is refused before its tree is handed out again; the task's
    // turn is held to this brief's end
    let turn =
        (!env.lane_agent).then(|| run_held::enter(&common, (&env.proc, &env.now), &key, &bundle));
    let (_turn, runs) = match turn.transpose() {
        Ok(t) => t.unzip(),
        Err(why) => return refused(why),
    };
    // so is any hand brief whose tree a live builder of the session holds
    let (held_key, held_tasks) = repair.as_ref().map_or((key.as_str(), &bundle[..]), |r| {
        (r.key.as_str(), &r.tasks[..])
    });
    match alive::holder(held_key, held_tasks, &common, env) {
        Ok(note) => notes.push_str(&note),
        Err(why) => return refused(why),
    }
    // the hold an earlier builder of this work stopped in, read before this brief's own line is logged
    let earlier = handoffs::earlier(held_key, held_tasks, &common);
    // a repair taken up by the builder already at work in that tree
    let own = |t: &l7r_text::builder_pool::Tree| run_held::works_here(&common, &env.proc, &t.tree);
    let taken_up = repair.is_some() && earlier.as_ref().is_some_and(own);
    // A `why` `main` repair is held under the word `main` with its own id as its task: no feature directory, no task line
    let main = repair.as_ref().is_some_and(|r| r.key == MAIN_KEY);
    let (name, mut all) = match spec_of(&clone, &key, main, env.staged) {
        Ok(read) => read,
        Err(why) => return refused(why),
    };
    // a close-out's round filed and committed in its own tree alone is put onto staging, then read there
    let unfiled = |t: &&String| {
        let own = || waits::own_line(cwd, &clone, &key, t);
        task_line(&all, t).is_none() && own().is_some_and(|(_, _, committed)| committed)
    };
    if !a.close_out.is_empty() && bundle.iter().any(|t| unfiled(&t)) {
        match close_out::filed(cwd, &clone, env) {
            Ok(note) => notes.push_str(&note),
            Err(why) => return refused(why),
        }
        all = spec_of(&clone, &key, main, env.staged).map_or(all, |(_, now)| now);
    }
    let mut lines = Vec::new();
    // a batch's fix-up reads no task's line: its tasks are the batch's, another feature's among them (the module's doc)
    let read = if a.kind == repairs::FIXUP || main {
        &[][..]
    } else {
        &bundle[..]
    };
    for t in read {
        // another feature's task of a repair spanning features: `<feature>:<task>`, its line read in its own feature
        let (f, id) = l7r_text::names::own(key.as_str(), t.as_str());
        let line = if f == key {
            task_line(&all, id).ok_or_else(|| unlined((cwd, &clone), &name, &key, id, env.staged))
        } else {
            spec_of(&clone, f, false, env.staged).and_then(|(other, text)| {
                task_line(&text, id)
                    .ok_or_else(|| unlined((cwd, &clone), &other, f, id, env.staged))
            })
        };
        match line {
            Ok(line) => lines.push((t, line)),
            Err(why) => return refused(why),
        }
    }
    // a ticked task is no work to brief, so it is refused before any tree is taken; a lane repair is briefed for its entry, which
    // `repair_of` found open
    if repair.is_none() {
        let waits = || unlanded(&all, &lines).or_else(|| untimely(&lines));
        let ticks = tick_task(&a, &key, &lines);
        let misread = l7r_base::escape::enough(sizing_ok);
        let tick = || ticks.clone().filter(|_| !misread);
        if let Some(why) = ticked(&key, &lines).or_else(tick).or_else(waits) {
            return refused(why);
        }
        if ticks.is_some() {
            let _ = writeln!(
                notes,
                "builder-brief: {joined} reads as a tick of other tasks; briefed on SIZING_OK: {sizing_ok}"
            );
        }
        // so is one whose line names standing evidence of being built, the withdrawal named, `BUILT_OK` its escape
        match built::refusal(&clone, &common, &key, &lines, env.staged, &env.built) {
            Some(Err(why)) => return refused(why),
            Some(Ok(note)) => notes.push_str(&note),
            None => {}
        }
    }
    // a close-out's fix round passes the pick and the count, its tree held for the close-out (`close_out.rs`)
    let closing = match close_out::asked(
        (a.close_out, a.kind, repair.is_some()),
        &key,
        &bundle,
        (&all, &common),
        (&clone, env.staged),
        &mut notes,
    ) {
        Ok(c) => c,
        Err(why) => return refused(why),
    };
    let env = &close_out::env(env, closing);
    // its close-out's own commits are filed onto staging first, where they stand in a tree no handout files
    if closing {
        match close_out::filed(cwd, &clone, env) {
            Ok(note) => notes.push_str(&note),
            Err(why) => return refused(why),
        }
    }
    // the procedure a task line's tag names, its opening check run before the tree is taken
    let ran = if a.kind != repairs::FIXUP && !main {
        let of = procedure::Of {
            clone: &clone,
            staged: env.staged,
            key: &key,
            kind: a.kind,
            task: a.task,
            common: &common,
            projects: &env.config.join("projects"),
            first: repair.is_none() && sources_of(&common, &key, &bundle).is_none(),
            repair: repair.is_some(),
        };
        match procedure::of(&of, &lines, &mut notes) {
            Ok(p) => p,
            Err(why) => return refused(why),
        }
    } else {
        None
    };
    // a `main` repair's plan steps, named in the feature its reds trace to
    let planned = repair
        .as_ref()
        .filter(|_| main)
        .map(|r| traced::plan_steps(r, &clone, &common));
    let a = Ask {
        procedure: ran.as_ref(),
        plan: planned.as_deref(),
        ..a
    };
    // a measurement's tools line, its earlier scripts matched to its tasks' lines
    let mut tools = if a.kind == "measurement" {
        let said: Vec<String> = lines.iter().map(|(_, l)| l.clone()).collect();
        tools::line(&clone, &said)
    } else {
        String::new()
    };
    // Where a line is read from `staging` and the tree's start, `develop`, lacks it yet, the builder is told where to read it; not
    // where the tree starts at `staging`'s tip, which holds it.
    let at_staging =
        closing || builder_tree::staging_start_waiting(&clone, &key, &bundle, &env.waits).is_some();
    // A task, no repair, whose tree would start at a `develop` lacking its line is refused, its wait named, as the ranking passes
    // it over. So is one whose line names a target only staging holds, its wait that hand-in's promotion (a target handed in is no
    // new mechanism).
    // Neither is asked of a task whose tree, held for it, holds its line: that tree does not start again.
    let starting = lines_to_start(&common, &key, &lines);
    if !main && repair.is_none() && !at_staging {
        let staged = || {
            unpromoted::Staged::read(&clone).first(&clone, &key, &bundle, &starting).map(|(t, w)| format!("builder-brief: refused - {t}: {w}. A tree starts at develop's tip, so a task is briefed once develop holds the targets its line names; make builder-next offers the work it holds\n"))
        };
        if let Some(why) = unpromoted_wait(&clone, &key, &starting).or_else(staged) {
            return refused(why);
        }
    }
    // Light work that waits on a command the tools' build lacks is refused wherever its tree starts, as the ranking passes it over.
    if !main && repair.is_none() {
        let waits = ToolWaits::new(&clone, &common);
        let staged = unpromoted::Staged::read(&clone);
        if let Some((t, w)) = waits.first(&staged, &key, &bundle, &env.waits) {
            return refused(format!("builder-brief: refused - {t}: {w}. Brief it once that build is made; a wait that no longer holds is taken out of its line first; make builder-next offers other work\n"));
        }
    }
    if env.staged && !main && !at_staging {
        tools.push_str(&unpromoted(&clone, &key, &name, &starting));
    }
    // a batch's fix-up names each procedure its tasks run
    if a.kind == repairs::FIXUP {
        tools.push_str(&procedure::fixup_line(&clone, env.staged, &key, &bundle));
        // and the fix-ups already carried onto staging that its batch lacks, taken first
        if let Some(r) = repair.as_ref() {
            tools.push_str(&repair_lines::carried_first(&clone, r));
        }
    }
    let known = unpromoted::known(&clone);
    let named = lines
        .iter()
        .find_map(|(t, line)| mechanism(line, &known).map(|what| (*t, what)));
    // No split is owed for a repair, briefed as the lane filed it, its task's line already built once; nor for a brief again in the
    // tree it holds, sized when it was first briefed.
    let first = repair.is_none() && earlier.is_none();
    // PROCESS: BUILDER_BRIEF_FROM_TOOLING.mechanism_split
    if let Some((task, what)) = named.filter(|_| a.kind == "fix" && first) {
        if !l7r_base::escape::enough(sizing_ok) {
            return refused(format!(
                "builder-brief: refused - {task}'s line names a new mechanism ({what}), which is TWO builders from the start (three of three such tasks briefed as one reached the cap, 2026-11-26):\n  {}   (builds and tests, ends at a handoff)\n  {}   (after it reports: the owed tests, the plan section, the review)\nIf the line only names a mechanism this task repairs: SIZING_OK=\"<reason, two words or more>\"\n",
                command(&a, &key, "build-half"),
                command(&a, &key, "closing-half")
            ));
        }
        let _ = writeln!(notes, "builder-brief: {task}'s line names a new mechanism ({what}); briefed as one fix on SIZING_OK: {sizing_ok}");
    }
    // PROCESS: BUILDER_SCHEDULING_POLICY.departure_refused
    // The policy is asked before the tree is taken, so a refused departure holds no tree. It is not asked for a `main` repair,
    // which no task's class or feature ranks and until whose answer no hand-in reaches staging whole; nor for any repair or fix-up
    // the lane owes, which `repair_of` found open and which is its batch's critical path, first of all; nor for a close-out's
    // round.
    let departed = if main || repair.is_some() || closing {
        None
    } else {
        // the runner's own brief: under its marker, or a process of its that holds the task's turn (`run_held::enter`)
        let own = env.lane_agent || runs == Some(true);
        match departure(&clone, &common, (&key, &bundle), own, env) {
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
    // the knob's builder reuse, but a repair's builder is FRESH whatever the knob says, given what it needs whole
    let reuse = if repair.is_some() {
        Reuse::Fresh
    } else {
        l7r_lane_facts::knobs::builder_reuse_at(&tree)
    };
    logged(
        &a,
        &common,
        env,
        (&tree, &holder),
        (departed.is_some(), runs == Some(false)),
        reuse,
    );
    // the brief's crates kept on its tree's entry, which the overlap rule reads where the task's line names no path
    notes.push_str(&builder_tree::record_crates(&common, env, &tree, a.crates));
    // the builder's defined agent, whose file omits the root CLAUDE.md; an ad-hoc type loads it
    let _ = writeln!(notes, "builder-brief: dispatch it as subagent_type \"{AGENT}\" (.claude/agents/{AGENT}.md: no root CLAUDE.md loaded), no model");
    if reuse == Reuse::Warm {
        let _ = writeln!(notes, "builder-brief: builder-reuse is warm (make tiers): this block may go whole by SendMessage to a builder that has reported and holds no tree, its cached context kept; a fresh dispatch where none has");
    }
    let handoff = handoff_of(&common, &key, &bundle);
    if a.kind == "closing-half" && !handoff.is_file() {
        let _ = writeln!(notes, "builder-brief: NOTE - the build half's handoff {} is not written yet; the closing half reads it first", handoff.display());
    }
    let sources = sources_of(&common, &key, &bundle);
    // a repair's builder mends a red, and a close-out's round what its reviewer found: neither chooses a rule
    let ruled = if repair.is_some() || closing {
        String::new()
    } else {
        rule::line((&tree, &common), (&key, &bundle), &lines)
    };
    let asked: Vec<(String, String)> = lines
        .iter()
        .map(|(t, l)| (t.to_string(), l.clone()))
        .collect();
    // what the project tells the builder of these tasks, by its list
    // PROCESS: RESEARCH_WAITS_ON_SWITCH.open_is_silent
    // a batch's fix-up reads no task, and is told nothing
    let said = if asked.is_empty() {
        Ok(String::new())
    } else {
        project::ask(&tree, "briefed", &key, &asked).and_then(|said| said)
    };
    let switch = match said {
        Ok(said) => said,
        Err(why) => return refused(format!("builder-brief: {}\n", why.trim_end())),
    };
    // the block's first line stays its marker
    let resumed = |block: String| {
        let block = if repair.is_some() {
            repair_fit::stamped(block, &env.now)
        } else {
            block
        };
        let went = if taken_up {
            Some(handoffs::TAKEN_UP.to_owned())
        } else {
            earlier.as_ref().map(|t| handoffs::go_on(&common, t))
        };
        let went = went.unwrap_or_default();
        let left = handoffs::notes(&common, held_key, held_tasks, &went);
        let after = went + &left + &ruled + &switch;
        block.replacen('\n', &format!("\n{after}"), 1)
    };
    reply(
        resumed(block(
            &a,
            (&key, &name),
            &tree,
            (&common, &handoff, sources.as_deref()),
            (
                repair.as_ref(),
                &tools,
                lines.iter().any(|(_, l)| measurement(l).is_some()),
                &arbiter::open_asks(
                    &clone,
                    env.staged.then_some(STAGING),
                    lines.iter().map(|(_, l)| l.as_str()),
                    // a pending entry is ours where it names one of these tasks, `<feature>:<task>` in its own feature
                    &|feature: &str, task: &str| {
                        lines.iter().any(|(t, _)| {
                            let (f, id) = l7r_text::names::own(key.as_str(), t.as_str());
                            id == task && (feature == f || feature.starts_with(&format!("{f}-")))
                        })
                    },
                ),
            ),
        )),
        format!("{}{notes}", took.stderr),
        0,
    )
}

// a hand brief into a tree a live builder of the session holds is refused
mod alive;
mod arbiter;
mod by_repair;
// the first tier's CHECKS line and its waits
mod checks_line;
// the build half's handoff, a conversion's source notes and what an earlier builder left
mod handoffs;
// the work a brief will take, the offer's and the departure test's one reading
pub mod offered;
// a task whose line names its standing evidence of being built
mod built;
// a close-out's fix round briefed by the close-out
mod close_out;
mod departure;
// a task's procedure, its tag, file and opening check; its ident rule is read by task-add too
pub mod procedure;
mod red_beside;
mod repair_fit;
mod repair_lines;
pub(crate) mod repair_of;
mod rule;
mod taking;
#[cfg(test)]
mod tests;
mod tools;
// a `main` repair's plan steps in the feature its reds trace to
mod traced;
mod waits;

use departure::departure;
use handoffs::{handoff_of, sources_of};
use procedure::Procedure;
use repair_lines::{repair_line, FIXUP_STOP};
use repair_of::{one_builder, repair_of, unbriefed, RUNNER};
use taking::take;
use waits::{
    lines_to_start, tick_task, ticked, unlanded, unlined, unpromoted, unpromoted_wait, untimely,
};
