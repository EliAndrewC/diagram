// `l7r-gate lane segment` (470 T124; the GM 2026-12-05: builders and the lane run as separate processes, so the session cannot see
// at a glance what runs): ONE short line for the status line's project segment (`scripts/statusline-segment`, run by the user-level
// `usage_cap.py` every 15 s in each tree), in the GM's words and shape (470 T127, T129; `docs/process/process-decisions.md`, "The two stages
// are PROMOTION and VALIDATION") - e.g.
// `2 / 3 builders · 3 promoting since 11:55 (checking), 2 queued · 6 validating since 11:50 (gate + review)`. ITS WORDS AND ORDER
// ARE A TEMPLATE (499 T44, 502 T02, [`format`]): `docs/settings/status-line.jinja`, its named fields this file fills with plain
// values - counts, flags, minutes, a state's name -, the words around them the template's; the forms below are the built-in one's.
// No batch id, never "tier", a tier number or "b <n>";
// `, <m> queued` only where m > 0 (the GM: no `0 waiting`; 470 T155, the GM 2026-12-05: "queued", not "waiting"):
//
// - THE BUILDERS FIRST (470 T150; the GM 2026-12-05: "before showing me the promoting stats and the validating stats, I would
//   like to see something like 3 builder slots"; 470 T155, the GM the same day: "build", not "builder", read `<n> build slots`
//   until 477 T417, the GM 2026-12-12: "instead of X build slots, it will say Y / X builders active"; 499 T44, the GM 2026-12-20:
//   "I'd also like the word active removed from builders active please"): `<Y> / <X> builders` ([`head`]) - X the count the system allows as `l7r_queue::builder_queue::builders` reads it (the recorded count,
//   `make builders-set`, lowered to the living sampler's stepped one, `L7R_BUILDERS` over both; the sampler's liveness from its
//   pid file and `/proc`'s `stat`, no `ps`), Y the builders working now ([`active`]): the builders' trees the pool's registry
//   holds whose holder wrote a line of the event log within 15 minutes - a dead builder's tree, still held, is none. A builder
//   outside the count - a lane repair's, a batch fix-up's, a correctness-tier repair's - stands after them, all such summed, `6 + 1fix /
//   6 builders` (489 T72, the GM's form; one sum since 499 T81), the light builders, which compile nothing, as `6 + 2doc / 6` (497 T07, the GM's); and the run list's tasks that will get a builder as one frees (with none, the ranking's ready tasks, 499 T85) follow, `6 / 6
//   builders, 17 queued` (489 T72, `builder_queue::policy::queued`: held work and what waits on it left out);
// - PROMOTION (staging -> develop), the correctness runner's last snapshot: `<n> promoting since HH:MM (<state>), <m> queued`, its
//   state `checking`, `finding bad commit` (a red's placing or bisection), `rechecking` (the snapshot after an ejection),
//   `stuck` (a red no change can be ejected for, waiting for staging to move) or `stopped` (its runner's `stop` line, 470 T126)
//   (`promoting`); once develop moved, or before any snapshot, `promotion queue empty` - or `promotion: <m> queued` while
//   staging holds hand-ins no snapshot froze yet; a stuck snapshot names each cause and where its repair stands, `stuck - <cause>:
//   <repair state>` (470 T130, [`stuck`]), that phrase alone whatever the state (489 T72);
//   and a promotion held for an ejected change's repair says so the same way after its queue (494 T52, [`waits`]). Each stage names
//   the repair that holds it: a conflict the lane declines to form a batch for is validation's to say, `validation: 10 queued (stuck -
//   main conflict: r653 running)` (497 T31); one that holds neither stage, main's change alone kept off `staging`, is a part of its own
//   between them, `main change waiting on r635 (running)` (494 T60);
// - EACH STAGE'S RUN past the first follows its state's word, in the GM's form `(gate run #2)` (470 T130, the GM 2026-12-05: "which
//   iteration are we on"; 470 T131, the GM the same evening: a run after the first must never read as the first) - promotion's
//   each re-check after an ejection since the snapshot first frozen ([`promotion_run`]), `(rechecking run #2)`; validation's every
//   gate run of the batch, the gate beside its review and the re-run after a fix-up included, a landing that takes the gate beside
//   it none (468 T214) ([`validating`]);
// - VALIDATION (develop -> main), the last batch formed while it is open: `<k> validating since HH:MM (<state>), <j> queued`, its
//   state what runs - `gate`, `review`, `gate + review`, `fix-up`, `fix-up check`, `rechecking` (the re-run after a fix-up),
//   `rechecking + fix-up check` - or its end stage, `pushing`, `ejecting` or `splitting` (`validating`); a review or a fix-up check
//   runs until its reply is recorded (470 T131, [`replied`]); else `validation queue empty`, `validation: <j> queued`, or
//   `validation off since <day H:MM AM>[, <j> queued]` under `make lane-hold`, a batch open under it or none (511 T19), and `validation off[, <j> queued]` with the switch `validation` off
//   (489 T08, [`fields`]: an open batch is parked, never read as validating);
// - A RUNNER REBUILDING ITS TOOLS (470 T134, [`rebuild`]): `rebuilding tools since H:MM` in its stage's parentheses - after the
//   state where a snapshot or batch is open (`2 promoting since 3:20 (checking; rebuilding tools since 3:24)`), else after the
//   queue's words (`promotion: 5 queued (rebuilding tools since 3:24)`), and never beside `stuck` (489 T72) - from the runner's
//   own `rebuild` line to its `rebuilt`, `start` or `stop` line; and validation's likewise while any holder has the lane's tree's
//   lock with no batch formed (470 T156, [`tree_hold`]: the lane runner bringing its tree and building its tools before that line,
//   its restart on a new build among them), since the hold's start - `validation: 5 queued (rebuilding tools since 8:22)`.
//
// THE WATCHDOG DOWN (502 T36): `watchdog down since H:MM` ends the line while the coordinator's watchdog has been down over ten minutes
// with a runner of the lane alive (`l7r_lane::lane_wake::watchdog::down`, the stall watchdog's own reading): nothing would say a stuck
// run then. Where a `make watchdog-stop` stands it reads `watchdog stopped on purpose since H:MM`, the stop's own time.
//
// EACH THING IS SAID ONCE (489 T87; the GM 2026-12-18: "I don't want to see the same information represented in two places"): what
// a stage's phrase says is left out of the rest of the line ([`Said`]) - the mark of a repair the stuck phrase reads `r<n> running`
// and of the fix-up the open batch's state names, the mark standing for a builder no phrase names; and the correctness tier's
// runner's rebuild under the lane's tree's lock, which both stages read, said by promotion's phrase alone. And a hand-in is
// queued for one stage at a time (494 T47): on `staging` alone in promotion's count, once `develop` holds it in validation's.
//
// EACH STATE IS READ FROM THE RUNNERS' OWN LOG LINES (the task line: `snapshot`, `run`, `attribute`, `eject`, `batch`, `fixup`,
// `fixed`, `push`, and the review's `owed`, `beside` and `taken` - the log has no `reviewed` event), never `ps`; and a review's or a
// fix-up check's end from its reply's line in the tier review's own log (`l7r-lane/findings.jsonl`, 470 T131: lane-214 read
// `review` for 19 minutes after its reply, the lane's log saying nothing until its `taken` line).
//
// H:MM is the earliest entry standing of a change still in the snapshot or the batch (501 T27, [`entered`]: kept over a re-snapshot,
// reset by an ejection) - a line's `utc` - in the machine's local time, in 12-hour form (`date`'s `%-I:%M`; the GM: "11:55
// should be obvious", and 470 T131, "I would like to see 12-hour time instead of 24-hour time" - `since 1:57`), no date, no am/pm,
// left out where the line has none; so the line changes only when a count or a start changes, never with a clock.
//
// THE COUNTS ARE HAND-INS IN BOTH STAGES (497 T89; until it PROMOTION counted the correctness runner's first-parent chain, every
// commit: on 2026-12-20 at 11:25Z the line read `26 promoting`, of which 2 were finished tasks, 8 filings, 11 merges and carries and
// 5 an ejected change with its revert, and the GM read it as 26 tasks soon on develop). PROMOTION's `<n>` is the hand-ins waiting
// on `staging` alone that the snapshot line's `changes` names, `<m>` the rest of them (`crate::lane::Stages`, the reading
// validation's `<j>` is read from: an ejected hand-in waits for no stage); a snapshot carrying no hand-in reads `filings promoting`
// ([`FILINGS`]). VALIDATION counts hand-ins alone, as the batch does (`lane_snapshot/src/run/snapshot.rs`, step 1): `<k>` the batch line's
// `changes`, `<j>` `make lane`'s `<j> for validation` in every state (470 T162, `crate::lane::stage_queues`: the same reading of
// the pool's log, the hand-in refs, the lane's log, `origin/main` and `develop`) - filings, take-main merges, ejection
// reverts and the batch's review-only integrate repairs are none. WHY: until 470 T162 `<j>` was the hand-in REFS develop held (a deliberate deviation, `make lane`'s
// reading too slow for the redraw), and a promotion that moves develop leaves the hand-ins it carried with no ref - at ~03:45Z
// 2026-12-06 the line read `4 validating since 10:01 (rechecking run #2)` with no count while `make lane` said `12 waiting`, and at
// 03:54Z `validation queue empty` beside `14 waiting`. So `develop` is asked for the hand-in's
// commit, by no ref (494 T47, `crate::lane::Queued`): one still on `staging` alone is promotion's and not in `<j>`.
//
// FROM FILES AND REFS ALONE (no make, no cargo, no network; the coordinator: never `ps`): the registry, the switch record and the
// sampler's step and pid file (470 T150), the event log's recently written ends (477 T417, [`active`]), a hold of the lane's tree's lock (470 T156: the holder's name in `land-alone.lock`, its
// `pid` still under `/proc/<pid>`, the lock file's mtime its start), the lane's log read from its end, `make lane`'s git reads, one
// `git rev-list --count`, and `date` for each start shown. Outside any repository it prints nothing. Neither runner's liveness
// is otherwise read (it is `/proc`'s; `make lane-wait` says a dead runner). THE STATUS LINE NEVER WAITS FOR IT (470 T162,
// [`kept`]): its redraw shows the line a refresh beside it made last.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use l7r_gate_core::Reply;
use l7r_gate_reviews::reviews::tier_review;
use l7r_queue::builder_queue;
use serde_json::Value;

use crate::lines::gate_runs;
use crate::{hold, log};
use format::{Fields, Value as Field};

// What joins the line's parts in the built-in format.
pub const SEP: &str = " · ";

// `l7r-gate lane segment` from `cwd`: the line, or nothing where `cwd` is in no repository git answers for.
#[must_use]
pub fn cli(cwd: &Path) -> Reply {
    let stdout = match crate::git::common_dir(cwd) {
        Ok(Some(common)) => format!("{}\n", line(&common, cwd)),
        _ => String::new(),
    };
    Reply {
        stdout,
        stderr: String::new(),
        code: 0,
    }
}

// What the stages' phrases say, which no other part of the line says again (489 T87).
#[derive(Default)]
struct Said {
    // The repairs whose builders a phrase names as running, a batch's fix-up among them.
    running: BTreeSet<String>,
    // The runner, by its pid, whose rebuild promotion's phrase says.
    rebuilding: Option<u64>,
    // The taking of main in conflict that validation stands for, which its phrase says and promotion's does not (497 T31).
    holds_validation: Option<stuck::Held>,
    // One that holds neither stage, the line's own part (494 T60), with the repair it waits on where one is named.
    main_waits: Option<MainWaits>,
}

// Main's change waiting with no stage held (494 T60): the repair it waits on, where one is named.
struct MainWaits(Option<stuck::Repair>);

// The fields of what holds promotion's queue and validation's (499 T44): its cause, its repair, the repair's state.
const PROMOTION_HELD: [&str; 3] = [
    "promotion_stuck",
    "promotion_stuck_repair",
    "promotion_stuck_state",
];
const VALIDATION_HELD: [&str; 3] = [
    "validation_stuck",
    "validation_stuck_repair",
    "validation_stuck_state",
];

// The fields of a stage's runner rebuilding its tools: the flag, the start, the minutes since.
const PROMOTION_REBUILD: [&str; 3] = [
    "promotion_rebuilding",
    "promotion_rebuilding_since",
    "promotion_rebuilding_minutes",
];
const VALIDATION_REBUILD: [&str; 3] = [
    "validation_rebuilding",
    "validation_rebuilding_since",
    "validation_rebuilding_minutes",
];

// What holds a stage's queue, `h`, into `f` under `names` ([`PROMOTION_HELD`], [`VALIDATION_HELD`]).
fn held_fields(f: &mut Fields, names: [&'static str; 3], h: stuck::Held) {
    for (name, value) in names.into_iter().zip(h.parts()) {
        f.set(name, value);
    }
}

// A rebuild begun at `at` (a log line's `utc`, where it had one) into `f` under `names` ([`PROMOTION_REBUILD`], [`VALIDATION_REBUILD`]).
fn rebuild_fields(f: &mut Fields, names: [&'static str; 3], at: Option<&str>) {
    f.set(names[0], true);
    times(f, [names[1], names[2]], at);
}

// A time `utc` into `f` under `names`: its H:MM ([`clock`]) and the whole minutes since it, each left empty where there is none or it
// does not read.
fn times(f: &mut Fields, names: [&'static str; 2], utc: Option<&str>) {
    let Some(utc) = utc else { return };
    if let Some(at) = clock(utc, None) {
        f.set(names[0], at);
    }
    // the lane's tree's hold is `@<seconds>` ([`tree_hold`])
    let at = utc
        .strip_prefix('@')
        .map_or_else(|| l7r_base::iso::parse(utc), |s| s.parse().ok());
    if let Some(at) = at {
        f.set(names[1], minutes(at, l7r_base::iso::now()));
    }
}

// The whole minutes from `at` to `now` (seconds since the epoch), none below 0.
#[expect(
    clippy::cast_possible_truncation,
    reason = "minutes between two times of this century"
)]
fn minutes(at: f64, now: f64) -> i64 {
    ((now - at) / 60.0).max(0.0).floor() as i64
}

// The line under `common`, its refs read from `cwd`: its fields ([`fields`]) put into the format the switch home holds (499 T44,
// [`format::line`]), and the note of a format that does not read after it.
#[must_use]
pub fn line(common: &Path, cwd: &Path) -> String {
    let fields = fields(common, cwd);
    let (line, note) = format::line(&l7r_lane::tiers::clone_of(common), common, &fields);
    match note {
        Some(n) => format!("{line}{SEP}{n}"),
        None => line,
    }
}

// The line's fields under `common`, its refs read from `cwd` ([`format::NAMES`]).
fn fields(common: &Path, cwd: &Path) -> Fields {
    let text = std::fs::read_to_string(log::path(common)).unwrap_or_default();
    let lines: Vec<&str> = text.lines().rev().collect();
    let replies = std::fs::read_to_string(tier_review::path(common)).unwrap_or_default();
    let stages = crate::lane::stage_queues(cwd, common);
    let queued = stages.validation;
    let mut said = Said::default();
    let mut f = Fields::default();
    promotion(&lines, (common, cwd), &stages.promotion, &mut said, &mut f);
    // 489 T08: validation switched off reads as off - a parked batch is no validating, the queue no wait on the lane's runner
    if l7r_lane::validation::off(common) {
        f.set("validation_off", true);
        f.count(
            "validation_queued",
            queued + parked(last_batch(&lines, &replies).as_ref()),
        );
    } else {
        let tree = tree_hold::since(common, Path::new("/proc"), std::time::SystemTime::now())
            .filter(|_| said.rebuilding.is_none() || said.rebuilding != tree_hold::pid(common));
        let held = hold::standing(common).map(|h| h.utc);
        validation(
            &lines,
            &replies,
            (queued, held.as_deref()),
            tree.as_deref(),
            &mut said,
            &mut f,
        );
    }
    if let Some(MainWaits(waits)) = said.main_waits.take() {
        f.set("main_waits", true);
        if let Some(r) = waits {
            f.set("main_waits_repair", r.id);
            f.set("main_waits_state", r.state);
        }
    }
    // 502 T36: the coordinator's watchdog down while the lane runs, since when
    let caps = l7r_base::soft_cap::cap_dir(&l7r_base::env::opt);
    let down = l7r_lane::lane_wake::watchdog::down(common, hold::now(), caps.as_deref());
    if let Some(d) = down {
        let (name, t) = d.stop.map_or(("watchdog_down", d.since), |(_, at)| {
            ("watchdog_stopped", at)
        });
        if let Some(at) = clock(&crate::watchdog::stamp(t), None) {
            f.set(name, at);
        }
    }
    // the head last: its marks leave out the builders the phrases name
    head(common, cwd, &said, &mut f);
    f
}

// PROMOTION COUNTS HAND-INS (497 T89, as validation does): of `queue`, the hand-ins waiting on `staging` alone (an ejected one is
// none, [`crate::lane::Stages`]), those a snapshot's `changes` names and those it does not - promoting and queued.
fn hand_ins(changes: &Value, queue: &[String]) -> (usize, usize) {
    let named: Vec<&str> = changes
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let promoting = queue
        .iter()
        .filter(|h| named.iter().any(|c| l7r_lane::lane_log::names(h, c)))
        .count();
    (promoting, queue.len() - promoting)
}

// Staging's changes after `from`, as the correctness runner counts them: its first-parent chain; none where either is missing.
fn staged_after(cwd: &Path, from: &str) -> usize {
    crate::git::git(
        cwd,
        &[
            "rev-list",
            "--first-parent",
            "--count",
            &format!("{from}..staging"),
        ],
    )
    .and_then(|n| n.trim().parse().ok())
    .unwrap_or(0)
}

// `utc`'s 12-hour H:MM, no am/pm (470 T131), in the machine's local time (the standard library reads no time zone, so `date` answers, as `reviews::local_time`
// asks it), or in `zone` where one is given (a test's `TZ`); none where `date` did not read it.
fn clock(utc: &str, zone: Option<&str>) -> Option<String> {
    date(utc, "+%-I:%M", zone)
}

// `utc` as `date` prints it in `format`, in `zone` where one is given ([`clock`]).
fn date(utc: &str, format: &str, zone: Option<&str>) -> Option<String> {
    let mut c = Command::new("date");
    c.args(["-d", utc, format]);
    if let Some(z) = zone {
        c.env("TZ", z);
    }
    let done = l7r_base::spawn::output(&mut c).ok()?;
    let said = String::from_utf8_lossy(&done.stdout).trim().to_owned();
    (done.status.success() && !said.is_empty()).then_some(said)
}

// The line's head's fields (470 T150; 477 T417, 489 T72, 497 T07, the GM's forms): `builders` the active the count bounds, `doc`,
// `fix` (499 T81: `lr`, `fu` and `cr` summed), `lr`, `fu` and `cr` the light and marked builders where there are any, `max` the slots,
// `queued` the run list's tasks waiting for one, `empty` the held trees with no builder in them (501 T68) - the built-in format's
// `6 + 2doc + 1fix / 6 builders, 17 queued` (499 T44, the GM: no word `active`).
fn slots(f: &mut Fields, active: &active::Active, n: usize, queued: usize) {
    f.count("builders", active.counted);
    f.count("doc", active.light);
    // 499 T81 (the GM 2026-12-21, "5 + 3doc + 1fix / 6 builders"): the three marks' counts said as one, their sum
    f.count("fix", active.outside.iter().sum::<usize>());
    for (name, k) in ["lr", "fu", "cr"].into_iter().zip(active.outside) {
        f.count(name, k);
    }
    f.count("max", n);
    // 501 T68: the held trees with no builder in them, by name
    f.set("empty", active.empty.clone());
    f.count("queued", queued);
}

// The head of the line under `common`, the slots read from `cwd`: the builders working now (477 T417, [`active::count`]) and the run
// list's tasks queued for one, or with no run list the ranking's ready tasks (489 T72, 499 T85, `builder_queue::policy::queued`), that read in the coordinator's tree, as the handout is;
// no mark for a builder the phrases `said` name (489 T87).
fn head(common: &Path, cwd: &Path, said: &Said, f: &mut Fields) {
    let logs = l7r_lane::lane_wake::Reading::new(common.to_path_buf());
    let active = active::count(
        &logs,
        Path::new("/proc"),
        std::time::SystemTime::now(),
        &said.running,
    );
    let queued = builder_queue::policy::queued::queued(&crate::git::pool_tree(common), &logs);
    slots(f, &active, builder_queue::builders(Some(cwd)), queued.len());
}

// PROMOTION'S RUN: the snapshot `from[0]` (the tier's lines from it back, newest first) is run 1 plus one for each re-check
// after an ejection - each snapshot, back from it, cut after an ejection of its own snapshot before ([`tier_eject`]) - counted
// back to the snapshot first frozen, the first one cut after no ejection.
fn promotion_run(from: &[Value]) -> usize {
    let mut runs = 1;
    let mut rest = from.get(1..).unwrap_or_default();
    loop {
        let before = rest
            .iter()
            .position(|x| x["event"] == "snapshot")
            .unwrap_or(rest.len());
        if !rest[..before].iter().any(tier_eject) {
            return runs;
        }
        runs += 1;
        rest = rest.get(before + 1..).unwrap_or_default();
    }
}

// Whether `l` is a line of the promotion's: the correctness tier's own, or an `eject` of one of its snapshots (`batch` `check-<n>`,
// written with no `tier`).
fn promotion_line(l: &str) -> bool {
    l.contains("\"tier\":\"check\"")
        || (l.contains("\"event\":\"eject\"") && l.contains("\"batch\":\"check-"))
}

// An `eject` line of a correctness tier's snapshot that took a change out of `staging` - a revert that could not be made, whose
// `eject` line ejected nothing (470 T130), is none.
fn tier_eject(v: &Value) -> bool {
    v["event"] == "eject"
        && v["why"] != stuck::NO_REVERT
        && v["batch"].as_str().is_some_and(|b| b.starts_with("check-"))
}

// PROMOTION (staging -> develop) from the lane's log read from its end (`lines`, newest first), the repairs under `common`. A
// taking of main in conflict ([`stuck`]) holds no promotion and is put in `told` for the part that says it (494 T60), as are the
// repairs read as running and the rebuild it says (489 T87). `queue` the hand-ins on `staging` alone ([`crate::lane::Stages`]). Its
// fields go in `f`.
fn promotion(
    lines: &[&str],
    (common, cwd): (&Path, &Path),
    queue: &[String],
    told: &mut Said,
    f: &mut Fields,
) {
    let mut repairs = stuck::Repairs::new(common);
    match repairs.conflict(lines, cwd) {
        Some(stuck::Conflict::HoldsValidation(c)) => {
            told.holds_validation = Some(c);
        }
        Some(stuck::Conflict::MainWaits(c)) => told.main_waits = Some(MainWaits(c)),
        None => {}
    }
    promotion_phrase(lines, (cwd, queue), &mut repairs, &mut told.rebuilding, f);
    told.running.append(&mut repairs.running);
}

// [`promotion`]'s fields over `repairs` into `f` - an open snapshot's `promoting`, `promoting_since` and `promoting_state`, else
// what holds the queue ([`PROMOTION_HELD`]); `promotion_queued` either way, and a rebuild ([`PROMOTION_REBUILD`]) never beside
// stuck - `rebuild` set to the runner whose rebuild it says; its counts of `queue`, the hand-ins on `staging` alone ([`hand_ins`]).
fn promotion_phrase(
    lines: &[&str],
    (cwd, queue): (&Path, &[String]),
    repairs: &mut stuck::Repairs<'_>,
    rebuild: &mut Option<u64>,
    f: &mut Fields,
) {
    let mut rebuilding = || {
        let (at, pid) = rebuild::rebuilding(lines, true)?;
        *rebuild = Some(pid);
        Some(at)
    };
    let ours: Vec<Value> = lines
        .iter()
        .filter(|l| promotion_line(l))
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect();
    // 494 T52: held for an ejected change's repair, no snapshot runs - the last one's state is over
    let wait = waits::held(ours.iter(), cwd).map(|v| repairs.waited(v));
    let snapshot = ours.iter().position(|v| v["event"] == "snapshot");
    if let Some(at) = snapshot.filter(|_| wait.is_none()) {
        let v = &ours[at];
        // the ejection a snapshot was cut after: between it and the snapshot before
        let mut runs = promotion_run(&ours[at..]);
        let after = runs > 1;
        if let Some(p) = promoting(v, &ours[..at], after) {
            // an ejection of its own: the re-check to come is the next run
            let ejected = ours[..at]
                .iter()
                .any(|x| x["batch"] == v["id"] && tier_eject(x));
            if ejected && matches!(p, Promoting::Is("rechecking")) {
                runs += 1;
            }
            // a stuck promotion says what it is stuck on alone, never the state it was in (489 T72): the state's word and its run,
            // then the causes, a list - `stuck run #2 - develop red: r2 queued`
            let said = match p {
                Promoting::Stuck(owed) => {
                    let mut causes: Vec<stuck::Held> = Vec::new();
                    for x in owed.iter().filter_map(|x| repairs.cause(x)) {
                        if !causes.contains(&x) {
                            causes.push(x);
                        }
                    }
                    let causes: Vec<Field> = causes.into_iter().map(|h| h.value()).collect();
                    f.set("promoting_causes", causes);
                    "stuck"
                }
                Promoting::Is(s) => {
                    if let Some(at) = rebuilding() {
                        rebuild_fields(f, PROMOTION_REBUILD, at.as_deref());
                    }
                    s
                }
            };
            // the run (470 T130; the GM 2026-12-05, "which iteration are we on"), 1 the first
            f.count("promoting_run", runs);
            // 0 promoting beside a state is a round of filings alone (497 T89): the template says so
            let (n, m) = hand_ins(&v["changes"], queue);
            f.count("promoting", n);
            // 501 T27: the earliest change's entry, kept over a red and its re-snapshot
            let since = entered::since(&ours, v, |x| x["event"] == "snapshot", tier_eject);
            times(f, ["promoting_since", "promoting_minutes"], since);
            f.set("promoting_state", said);
            f.count("promotion_queued", m);
            return;
        }
    }
    f.count("promotion_queued", queue.len());
    match wait {
        Some(h) => held_fields(f, PROMOTION_HELD, h),
        None => {
            if let Some(at) = rebuilding() {
                rebuild_fields(f, PROMOTION_REBUILD, at.as_deref());
            }
        }
    }
}

// A snapshot's state as [`promoting`] reads it: a state's words, or stuck with its `owed` lines, oldest first, whose causes
// [`stuck::Repairs::cause`] names.
enum Promoting<'a> {
    Is(&'static str),
    Stuck(Vec<&'a Value>),
}

// The state of snapshot `v` from the tier's lines after it (`newer`, newest first), `after` an ejection or not; none once it moved
// `develop`. Its checks under way `checking` (`rechecking` after an ejection); a red of its own run, or any bisection line of its
// (`attribute`, `probe`, a prefix's run or move), `finding bad commit`; an ejection of its `rechecking`, the snapshot again
// coming; its `owed` line with nothing ejected `stuck` (a red no change can be ejected for: the runner waits for staging to move),
// with every owed line of its since its last ejection (470 T130: each names a cause); and, but where stuck, the runner's own
// `stop` after the newest `start` `stopped` (470 T126; an arbiter's `stop`, which names the snapshot, is none). A revert that
// could not be made writes an `eject` line that ejected nothing ([`tier_eject`]): no recheck (470 T130).
fn promoting<'a>(v: &Value, newer: &'a [Value], after: bool) -> Option<Promoting<'a>> {
    let id = &v["id"];
    let mut state = if after { "rechecking" } else { "checking" };
    let mut owed: Vec<&Value> = Vec::new();
    let mut stopped = false;
    for x in newer.iter().rev() {
        let mine = x["id"] == *id;
        let event = x["event"].as_str().unwrap_or_default();
        match event {
            "moved" if mine && x["prefix"].is_null() => return None,
            "run" if mine && x["prefix"].is_null() && x["code"] != 0 => {
                state = "finding bad commit";
            }
            "run" | "moved" if mine && x["prefix"].is_string() && state != "rechecking" => {
                state = "finding bad commit";
            }
            "attribute" | "probe" if mine && state != "rechecking" => {
                state = "finding bad commit";
            }
            "eject" if x["batch"] == *id && tier_eject(x) => {
                (state, owed) = ("rechecking", Vec::new());
            }
            "owed" if mine && matches!(state, "finding bad commit" | "stuck") => {
                state = "stuck";
                owed.push(x);
            }
            "stop" if x["id"].is_null() && x["batch"].is_null() => stopped = true,
            "start" => stopped = false,
            _ => {}
        }
    }
    Some(match (state, stopped) {
        ("stuck", _) => Promoting::Stuck(owed),
        (_, false) => Promoting::Is(state),
        (_, true) => Promoting::Is("stopped"),
    })
}

// VALIDATION (develop -> main): the last batch formed, from the lane's log read from its end (`lines`, newest first), the tier
// review's log (`replies`, its text) and `queued`, `make lane`'s `<m> for validation` (470 T162, 494 T47), `held` under `make
// lane-hold` since that time; its fields into `f`, an open batch's `validating`, `validating_since` and `validating_state`, else, and under a hold always, `validation_held`;
// `validation_queued`, what holds the queue ([`VALIDATION_HELD`]) and a rebuild ([`VALIDATION_REBUILD`]) either way; `tree` the lane's tree's hold's start
// where any holder has it ([`tree_hold`]), read where no batch is open and no `rebuild` line says it. The fix-up its state names is
// put in `told` (489 T87), and the conflict `told` holds for it is said in place of a rebuild (497 T31).
fn validation(
    lines: &[&str],
    replies: &str,
    (queued, held): (usize, Option<&str>),
    tree: Option<&str>,
    told: &mut Said,
    f: &mut Fields,
) {
    let rebuilding = rebuild::rebuilding(lines, false).map(|(at, _)| at);
    let mut open = last_batch(lines, replies);
    if let Some(b) = &mut open {
        told.running.extend(b.fixup.take());
    }
    let parked = parked(open.as_ref());
    // a hold over an open batch (511 T19): the batch waits for the release with the rest of the queue
    if let Some(b) = open.filter(|_| held.is_none()) {
        let changes: Vec<&str> = b.line["changes"]
            .as_array()
            .map(|a| a.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        if let Some(h) = told.holds_validation.take() {
            held_fields(f, VALIDATION_HELD, h);
        }
        if let Some(at) = rebuilding {
            rebuild_fields(f, VALIDATION_REBUILD, at.as_deref());
        }
        f.count("validating", changes.len());
        let since = validating_since(lines, &b.line);
        times(
            f,
            ["validating_since", "validating_minutes"],
            since.as_deref(),
        );
        b.state.fields(f);
        f.count("validation_queued", queued);
        return;
    }
    f.count("validation_queued", queued + parked);
    if let Some(at) = held {
        f.set("validation_held", true);
        if let Some(at) = date(at, "+%a %-I:%M %p", None) {
            f.set("validation_held_since", at);
        }
    }
    // a hold of the lane's tree with no batch formed (470 T156): the runner bringing the tree and building its tools before its
    // `rebuild` line, or another holder building the tree's tool
    let rebuilding = rebuilding.or_else(|| tree.map(|t| Some(t.to_owned())));
    match (told.holds_validation.take(), rebuilding) {
        (Some(h), _) => held_fields(f, VALIDATION_HELD, h),
        (None, Some(at)) => rebuild_fields(f, VALIDATION_REBUILD, at.as_deref()),
        (None, None) => {}
    }
}

// The hand-ins of a batch left open while validation is off or held (511 T19; the GM 2026-12-23: "show both the 118 and the 247 added
// together as being queued when validation is off"): they wait as the queue does, which leaves out a batch's own.
fn parked(open: Option<&LastBatch>) -> usize {
    open.and_then(|b| b.line["changes"].as_array())
        .map_or(0, Vec::len)
}

// An open batch's start, a line's `utc` (501 T27, [`entered`]): the earliest entry standing of its hand-ins into a batch, from the lane's log `lines`
// (newest first) - a batch formed again on the same hand-ins keeps it, an ejection of one resets that one's.
fn validating_since(lines: &[&str], batch: &Value) -> Option<String> {
    let ours: Vec<Value> = lines
        .iter()
        .filter(|l| l.contains("\"batch\":") && !l.contains("\"batch\":\"check-"))
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect();
    let set = |x: &Value| x["event"] == "batch" && x["tier"].is_null();
    let eject = |x: &Value| x["event"] == "eject" && x["why"] != stuck::NO_REVERT;
    entered::since(&ours, batch, set, eject).map(str::to_owned)
}

// The last batch formed, while it is open: its `batch` line, its state and the repair of the fix-up that names ([`validating`]).
struct LastBatch {
    line: Value,
    state: BatchState,
    fixup: Option<String>,
}

// An open batch's state as fields (499 T44), each name a plain value the template words (502 T02): its gate's word (`gate`, `rechecking`) or end stage's, with its run, and the steps that
// run beside it, a list - `review`, `fix-up`, `fix-up check`.
pub(crate) struct BatchState {
    pub(crate) lead: Option<&'static str>,
    run: usize,
    rest: Vec<&'static str>,
}

impl BatchState {
    // The state into `f`: `validating_state`, `validating_run` (none with no state to count), `validating_also`.
    fn fields(self, f: &mut Fields) {
        if let Some(lead) = self.lead {
            f.set("validating_state", lead);
            f.count("validating_run", self.run);
        }
        f.set("validating_also", self.rest);
    }

    // The state as `make lane-stop` says it (`in_flight.rs`), the status line's built-in words: `gate run #2 + review`.
    pub(crate) fn words(&self) -> String {
        let lead = self.lead.map(|l| match self.run {
            k if k > 1 => format!("{l} run #{k}"),
            _ => l.to_owned(),
        });
        let parts: Vec<String> = lead
            .into_iter()
            .chain(self.rest.iter().map(|w| (*w).to_owned()))
            .collect();
        parts.join(" + ")
    }
}

// The last batch of `lines` (the lane's log, newest first) with the tier review's log `replies`; none where it ended or none was formed.
fn last_batch(lines: &[&str], replies: &str) -> Option<LastBatch> {
    let mut seen: Vec<Value> = Vec::new();
    for l in lines.iter().filter(|l| l.contains("\"batch\":")) {
        let Ok(line) = serde_json::from_str::<Value>(l) else {
            continue;
        };
        if line["event"] != "batch" || !line["tier"].is_null() {
            seen.push(line);
            continue;
        }
        let id = line["batch"].as_str().unwrap_or_default();
        let mut own: Vec<Value> = seen.into_iter().filter(|x| x["batch"] == id).collect();
        own.reverse();
        let answers: Vec<Value> = replies
            .lines()
            .filter(|l| l.contains(id))
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .filter(|x| x["batch"] == id)
            .collect();
        let (state, fixup) = validating(id, &own, &answers, lines)?;
        return Some(LastBatch { line, state, fixup });
    }
    None
}

// What of an open batch runs at once, read from its lines in order.
#[derive(Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the gate, the re-check, the review, the fix-up and its check run independently of one another, each read alone"
)]
struct Running {
    gate: bool,
    recheck: bool,
    review: bool,
    fixup: bool,
    check: bool,
    // An end stage that stands alone: `pushing`, `splitting` or `ejecting`.
    end: Option<&'static str>,
}

// An open batch's state in the GM's words (470 T129) from its lines after its `batch` line (`own`, oldest first) and the whole lane's
// log `log` (newest first, read for ejections, [`fates`]), with the repair of the fix-up it names (489 T87); none for one
// ended (`landed`, `stop`; a `stop` marked open no end, 477 T248). What runs at once joined by ` + ` in one order - `gate` or `rechecking`, `review`, `fix-up`,
// `fix-up check` - else the end stage alone. Read from the runner's own lines (`run::snapshot::review`, `fixup`):
// - the gate runs from the `batch` line (and `carry`, `again`, a `flaky` run again, and a `taken` line, the landing's gate after a
//   reply, but where it takes the gate beside it, 468 T214), beside an owed review until its `beside` line, and ends at a `run`;
// - the review from its `owed` line with `review`, the fix-up check from one with `fixup` too, both to their reply recorded
//   (`replies`, the batch's lines of the tier review's log, [`replied`]; 470 T131) or a `taken` `review`;
// - the fix-up from its `fixup` line to its `fixed` line, then `rechecking` (468 T203's re-run after a fix-up, read as the
//   `fixed` line and the run after it) to the next `beside` or `run`;
// - a green `run` or a `push` `pushing`; a red `run`, an `attribute` or a prefix's `run` (`halve.rs`) `splitting`; an `eject`
//   `ejecting`, each until a line of the others.
//
// A batch whose lines say nothing runs (none of the above standing) reads `gate`: the runner is between its steps.
//
// Its RUN past the first follows the gate's word, or the end stage's - `gate run #3` (470 T130, in the GM's form since 470 T131) -
// counting EVERY gate run of the batch: each `beside` (the gate run beside a review or a fix-up check) and each `run` line but one
// that took the gate beside it ([`gate_runs`], 468 T214), one more while a gate is under way (or the runner is between its steps,
// the next a gate - never a landing that takes the gate beside it). WHY: the runner's attempt number (`attempts/
// <batch>-<k>.log`'s `k`) counts `run` lines alone, so lane-214's re-run after its fix-up, a `beside`, read as the first - a bare
// `(gate)` - and it landed as `1 run(s)`. A re-run after a fix-up is never the first: run #2 at least. A state with no gate or end
// stage in it (`review + fix-up`) says no run.
fn validating(
    id: &str,
    own: &[Value],
    replies: &[Value],
    log: &[&str],
) -> Option<(BatchState, Option<String>)> {
    // the repair of the batch's newest `fixup` line
    let mut fixer: Option<String> = None;
    let mut r = Running {
        gate: true,
        ..Running::default()
    };
    for x in own {
        let event = x["event"].as_str().unwrap_or_default();
        match event {
            // 477 T248: a stop marked open (`lane_log::OPEN_FIELD`) holds a change, not the batch: the rest gates again, as
            // `state_of` reads it
            "stop" if x[l7r_lane::lane_log::OPEN_FIELD] == true => (r.gate, r.end) = (true, None),
            "landed" | "stop" => return None,
            "carry" | "again" => (r.gate, r.end) = (true, None),
            "flaky" if x["again"] == true => (r.gate, r.end) = (true, None),
            "taken" if x["why"] == "fixup" => r.fixup = false,
            "taken" => (r.review, r.check, r.gate, r.end) = (false, false, !r.recheck, None),
            "owed" if x[l7r_lane::lane_log::REVIEW_FIELD].is_string() => {
                let open = !replied(x, replies);
                if x["fixup"].is_string() {
                    r.check = open;
                } else {
                    r.review = open;
                }
                r.end = None;
            }
            "beside" => (r.gate, r.recheck) = (false, false),
            "fixup" => {
                (r.fixup, r.end) = (true, None);
                fixer = x["repair"].as_str().map(str::to_owned);
            }
            "fixed" => (r.fixup, r.recheck, r.gate) = (false, true, false),
            "run" if x["prefix"].is_string() => r.end = Some("splitting"),
            "run" => {
                (r.gate, r.recheck) = (false, false);
                r.end = Some(if x["code"] == 0 {
                    "pushing"
                } else {
                    "splitting"
                });
            }
            "push" => r.end = Some("pushing"),
            "attribute" => r.end = Some("splitting"),
            "eject" => r.end = Some("ejecting"),
            _ => {}
        }
    }
    let (ran, unread) = gate_runs(own);
    // THE LANDING THAT TAKES THE GATE BESIDE IT (468 T214): an unread `beside` is what the next step reads - `review::gated` its
    // output, or `make land` its green stamp and the push checks alone - so no gate is under way after it (a `taken` line's gate
    // with it): with nothing else running, the fix-up a red reply owes, else `pushing` on a green gate or `splitting` on a red one,
    // as its `run` line will read
    r.gate &= unread.is_none();
    let mut idle = !(r.gate || r.recheck || r.review || r.fixup || r.check);
    if let Some(done) = unread.filter(|_| idle && r.end.is_none()) {
        if reply_red(id, &fates(log), replies) {
            (r.fixup, idle) = (true, false);
        } else {
            r.end = Some(if done == 0 { "pushing" } else { "splitting" });
        }
    }
    let under_way = r.end.is_none() && (r.gate || r.recheck || idle);
    let k = ran + usize::from(under_way);
    let k = if r.recheck && r.end.is_none() {
        k.max(2)
    } else {
        k
    };
    let gate = if r.recheck { "rechecking" } else { "gate" };
    let rest = [
        (r.review, "review"),
        (r.fixup, "fix-up"),
        (r.check, "fix-up check"),
    ]
    .into_iter()
    .filter_map(|(on, word)| on.then_some(word))
    .collect();
    Some(match r.end {
        Some(end) => (
            BatchState {
                lead: Some(end),
                run: k,
                rest: Vec::new(),
            },
            None,
        ),
        None => (
            BatchState {
                lead: (r.recheck || r.gate || idle).then_some(gate),
                run: k,
                rest,
            },
            fixer.filter(|_| r.fixup),
        ),
    })
}

// Whether batch `id`'s review, its lines of the tier review's log `replies`, leaves a finding open that owes a fix-up (468 T217):
// red as the runner reads it (`tier_review::state`, `review::reply_units`), each finding on a change the lane's log ejects
// (`lane_log::ejected` over `fates`, [`fates`]) answered; no reply yet, nothing open. WHY (review f264): read from the last reply
// line alone - a `reviewed` verdict not `CLEAR`, a `fixed` line with a finding - an `edge` finding carried to a filed task (468
// T165) read red, though its `deferred` line answers it and the runner takes the gate beside it and pushes: the segment said
// `fix-up` where none was owed. WHY the whole log (468 T234, review f276): read over the batch's own `eject` lines alone, a change
// another batch ejected and carried again under the same hash read red here and answered in the runner (`review::unejected`).
fn reply_red(id: &str, fates: &[Value], replies: &[Value]) -> bool {
    let ejected: Vec<String> = replies
        .iter()
        .filter(|x| x["event"] == "finding" && x["batch"] == id)
        .filter_map(|x| x["commit"].as_str())
        .filter(|c| l7r_lane::lane_log::ejected(c, fates))
        .map(str::to_owned)
        .collect();
    matches!(
        tier_review::state_less(replies, id, &ejected),
        tier_review::State::Red(_)
    )
}

// The lines of the lane's log `log` (newest first, as [`line`] reads it) that settle a change's ejection - each `eject` and
// `landed` line, oldest first, all `lane_log::ejected` reads - parsed only where a reply is asked.
fn fates(log: &[&str]) -> Vec<Value> {
    let mut out: Vec<Value> = log
        .iter()
        .filter(|l| l.contains("eject") || l.contains("landed"))
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v["event"] == "eject" || v["event"] == "landed")
        .collect();
    out.reverse();
    out
}

// Whether the review or fix-up check owed line `x` asks has its reply recorded in `replies` (the batch's lines of the tier review's
// log, `l7r_gate_reviews::reviews::tier_review`'s): a review by a `reviewed` line no older than `x`, a check by the `fixed` or
// `voided` line of its fix-up's commit. A line with no time to compare reads every `reviewed` line as after it.
fn replied(x: &Value, replies: &[Value]) -> bool {
    let after = |l: &Value| match (x["utc"].as_str(), l["utc"].as_str()) {
        (Some(asked), Some(said)) => said >= asked,
        _ => true,
    };
    replies.iter().any(|l| match x["fixup"].as_str() {
        Some(c) => (l["event"] == "fixed" || l["event"] == "voided") && l["commit"] == c,
        None => l["event"] == "reviewed" && after(l),
    })
}

mod active;
pub(crate) mod draft;
mod entered;
mod format;
pub(crate) mod in_flight;
pub(crate) mod kept;
mod rebuild;
mod stuck;
mod tree_hold;
pub mod waits;

#[cfg(test)]
mod tests;
