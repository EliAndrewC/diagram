// `karo-gate lane segment`: one short line that says what runs now, for the status line. Builders and the lane run as processes of
// their own, so a session cannot see them otherwise. `scripts/statusline-segment` prints it, and the user-level `usage_cap.py`
// runs that script every 15 s in each tree. For example:
//
// `2 / 3 builders · 3 promoting since 11:55 (checking), 2 queued · 6 validating since 11:50 (gate + review)`
//
// This file only fills named fields with plain values: counts, flags, minutes, a state's name. The words around them and their
// order are a template's, `.settings/status-line.jinja` ([`format`]). The forms quoted here are those of the built-in
// template.
//
// - The builders ([`head`]): `<Y> / <X> builders`. X is how many the system allows (`karo_queue::builder_queue::builders`: the
//   recorded count, `make builders-set`, lowered to the living sampler's stepped one; no environment variable is over it), Y how
//   many work now ([`active`]). The light builders, which compile nothing, follow as `6 + 2doc / 6 builders`, and those the count
//   does not bound (of a lane repair, a batch's fix-up or a correctness-tier repair) as one sum, `6 + 1fix / 6 builders`. Then
//   come the held trees with no builder in them, by what still runs there (`karo_queue::handout::idle::own_work`), `(handing in: b1;
//   filing: b2; waiting: b9; no builder: S7 in b3 (its builder died); waiting for an answer: light3)`, `waiting` those whose every task `make pool-hold` holds and the
//   last those whose builder's question to the session stands unanswered, and the tasks that wait for a
//   builder, `, 17 queued`, or `, 17 designated queued` while `make designate` stands.
// - Promotion, from `staging` to `develop` ([`promotion`]): the correctness runner's last snapshot, `<n> promoting since H:MM
//   (<state>), <m> queued`. A stuck one names each cause and where its repair stands, `stuck - <cause>: <repair state>`
//   ([`stuck`]). Once `develop` has moved, or before any snapshot, it reads `promotion queue empty`, or `promotion: <m> queued`.
//   Where promotion waits for the repair of an ejected change ([`waits`]), that follows the queue in the same form.
// - Main's change, where its merge into `staging` conflicts and holds neither stage: `main change waiting on r635 (running)`, a
//   part of its own. Where validation waits for it, it is said there, `validation: 10 queued (stuck - main conflict: r653
//   running)`.
// - Validation, from `develop` to `main` ([`validation`]): the last batch formed while it is open, `<k> validating since H:MM
//   (<state>), <j> queued`, its state what runs now ([`validating`]). Else `validation queue empty`, `validation: <j> queued`, or
//   `validation off since <day H:MM AM>, <j> queued` under `make lane-hold`. With the `validation` switch off it reads
//   `validation off, <j> queued`. In both of these an open batch is parked and its hand-ins count as queued.
// - `rebuilding tools since H:MM`, in the parentheses of the stage whose runner builds its tools ([`rebuild`], [`tree_hold`]),
//   and never beside a stuck promotion. Validation says it too while anyone holds the lane's tree with no batch open.
// - `watchdog down since H:MM`, once the coordinator's watchdog has been down for over ten minutes with a runner of the lane
//   alive (`karo_lane::lane_wake::watchdog::down`), because nothing would then report a stuck run. After a `make watchdog-stop` it
//   reads `watchdog stopped on purpose since H:MM`.
//
// A state is followed by its run where that is not the first, `(gate run #2)`, so that a later run never reads as the first
// ([`promotion_run`], [`validating`]).
//
// Each thing is said once. What a stage's phrase says is left out of the rest of the line ([`Said`]): a repair named as
// `running`, or the fix-up an open batch's state names, is not counted again among the builders, and the correctness tier's
// rebuild under the lock of the lane's tree, which both stages can see, is said by promotion alone. A hand-in is counted in one
// queue at a time, promotion's until `develop` holds it and validation's from then on.
//
// Both stages count hand-ins alone, never commits: most commits on `staging` are filings, merges, carries and reverts, and
// counting those would show far more work on its way than there is. A snapshot that carries no hand-in reads `filings promoting`.
// The queues are `make lane`'s own reading (`crate::lane::stage_queues`), which asks `develop` for a hand-in's commit and not for
// its ref, since a promotion leaves the hand-ins it carried with no ref.
//
// `since H:MM` is the earliest entry of a change still in the snapshot or the batch ([`entered`]), in local time and 12-hour
// form, with no date and no am or pm. The built-in line shows no count of minutes, so it changes only when something happens.
//
// Everything is read from files, refs and `/proc`. The states come from the lines the runners write, never from `ps`, no process
// is waited for but `git` and `date`, and nothing is built or fetched. A review's end comes from the tier review's own log,
// because the lane's log says nothing of it until the runner takes the reply. The line does not say that a runner is dead; `make
// lane-wait` does. Outside a repository nothing is printed. The status line does not wait for all this while it has a line to
// show: it shows the one that a refresh beside an earlier redraw made ([`kept`]).

use std::collections::BTreeSet;
use std::path::Path;

use karo_gate_core::Reply;
use karo_gate_reviews::reviews::tier_review;
use karo_lane::repair_type::ON_TOP;
use karo_queue::builder_queue;
use serde_json::Value;

use crate::asks::{Asks, Programs};
use crate::lines::gate_runs;
use crate::{hold, log, turns};
use format::{Fields, Value as Field};

// What joins the line's parts in the built-in format.
pub const SEP: &str = " · ";

// `karo-gate lane segment` from `cwd`: the line, or nothing where `cwd` is in no repository git answers for.
#[must_use]
pub(crate) fn cli(cwd: &Path, asks: &dyn Asks) -> Reply {
    let stdout = match asks.clone_dir() {
        Ok(Some(common)) => format!("{}\n", line(&common, cwd, asks)),
        _ => String::new(),
    };
    Reply {
        stdout,
        stderr: String::new(),
        code: 0,
    }
}

// PROCESS: STATUS_LINE_SAYS_EACH_ONCE.said_once
// What the stages' phrases say, which no other part of the line says again.
#[derive(Default)]
struct Said {
    // The repairs whose builders a phrase names as running, a batch's fix-up among them.
    running: BTreeSet<String>,
    // The runner, by its pid, whose rebuild promotion's phrase says.
    rebuilding: Option<u64>,
    // The conflict of main's merge that validation waits for, which its phrase says and promotion's does not.
    holds_validation: Option<stuck::Held>,
    // A conflict that holds neither stage, said as a part of its own.
    main_waits: Option<MainWaits>,
}

// Main's change waiting with no stage held: the repair it waits on, where one is named.
struct MainWaits(Option<stuck::Repair>);

// The fields of what holds a stage's queue: its cause, the repair it waits on and that repair's state.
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
fn rebuild_fields(f: &mut Fields, names: [&'static str; 3], at: Option<&str>, asks: &dyn Asks) {
    f.set(names[0], true);
    times(asks, f, [names[1], names[2]], at);
}

// A time `utc` into `f` under `names`: its H:MM ([`clock`]) and the whole minutes since it, each left empty where there is none or it
// does not read.
fn times(asks: &dyn Asks, f: &mut Fields, names: [&'static str; 2], utc: Option<&str>) {
    let Some(utc) = utc else { return };
    if let Some(at) = clock(asks, utc) {
        f.set(names[0], at);
    }
    // [`tree_hold`] gives its time as `@<seconds>`
    let at = utc
        .strip_prefix('@')
        .map_or_else(|| karo_os::iso::parse(utc), |s| s.parse().ok());
    if let Some(at) = at {
        f.set(names[1], minutes(at, karo_os::iso::now()));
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

// The line under `common`, read from `cwd` with what `asks` says of its refs: the [`fields`] put into the template ([`format::line`]), and after it the
// note that says the template's file does not read.
#[must_use]
pub(crate) fn line(common: &Path, cwd: &Path, asks: &dyn Asks) -> String {
    let mut fields = fields(common, cwd, asks);
    // PROCESS: STATUS_LINE_SAYS_EACH_ONCE.empty_while_scheduled
    // with the scheduler off, held trees stand empty by design. Only the line drops them: the watchdog's reading ([`shown`]) keeps them
    if !karo_lane::tiers::run_dispatches(common) {
        fields.set("empty", Vec::<String>::new());
        fields.set("empty_why", Vec::<String>::new());
    }
    let (line, note) = format::line(&karo_lane_facts::knobs::clone_of(common), common, &fields);
    match note {
        Some(n) => format!("{line}{SEP}{n}"),
        None => line,
    }
}

// What the line shows under `common`, as the coordinator's watchdog compares it with what was asked for (511 T21,
// `lane_watch`'s `watchdog/line.rs`): the line's own fields, read from the coordinator's tree.
#[must_use]
pub fn shown(common: &Path) -> crate::watchdog::line::Shown {
    let tree = crate::git::pool_tree(common);
    shown_of(&fields(common, &tree, &Programs(&tree)))
}

// [`shown`]'s reading of the fields `f`.
fn shown_of(f: &Fields) -> crate::watchdog::line::Shown {
    // a stage stuck, stopped or with none open is not at work
    let promoting = f
        .text("promoting_state")
        .filter(|s| ["checking", "rechecking", "finding bad commit"].contains(&s.as_str()));
    let steps: Vec<String> = f
        .text("validating_state")
        .into_iter()
        .chain(f.list("validating_also"))
        .collect();
    crate::watchdog::line::Shown {
        builders: f.number("builders"),
        light: f.number("doc"),
        waiting: f.list("waiting"),
        asking: [f.list("asking"), f.list("asked")].concat(),
        empty: f.list("empty"),
        promoting,
        validating: (f.number("validating") > 0).then(|| steps.join(" + ")),
    }
}

// The line's fields under `common`, read from `cwd` with what `asks` says of its refs ([`format::NAMES`]).
fn fields(common: &Path, cwd: &Path, asks: &dyn Asks) -> Fields {
    // one reading of the logs for the queues and the head; what its parse freed is given back before the text is read beside it
    let logs = karo_lane::lane_wake::Reading::slim(common.to_path_buf());
    let stages = crate::lane::stage_queues(asks, &logs);
    karo_os::arena::settle();
    let text = recent::text(&log::path(common), recent::LOG_END);
    let lines: Vec<&str> = text.lines().rev().collect();
    let replies = std::fs::read_to_string(tier_review::path(common)).unwrap_or_default();
    let queued = stages.validation;
    let mut said = Said::default();
    let mut f = Fields::default();
    promotion(&lines, (common, asks), &stages.promotion, &mut said, &mut f);
    // switched off, an open batch is parked and not validating, and the queue does not wait for the lane's runner
    if karo_lane::validation::off(common) {
        f.set("validation_off", true);
        f.count(
            "validation_queued",
            queued + parked(last_batch(&lines, &replies).as_ref()),
        );
    } else {
        let tree = tree_hold::since(common, &asks.proc(), std::time::SystemTime::now())
            .filter(|_| said.rebuilding.is_none() || said.rebuilding != tree_hold::pid(common));
        let held = hold::standing(common).map(|h| h.utc);
        validation(
            &lines,
            &replies,
            (queued, held.as_deref()),
            tree.as_deref(),
            asks,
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
    let caps = karo_base::soft_cap::cap_dir(&karo_text::env::opt);
    let down = karo_lane::lane_wake::watchdog::down(common, hold::now(), caps.as_deref());
    if let Some(d) = down {
        let (name, t) = d.stop.map_or(("watchdog_down", d.since), |(_, at)| {
            ("watchdog_stopped", at)
        });
        if let Some(at) = clock(asks, &crate::watchdog::stamp(t)) {
            f.set(name, at);
        }
    }
    let today = asks.date(&crate::watchdog::stamp(hold::now()), "+%F");
    if let Some(b) = today.and_then(|day| turns::busy(common, &day)) {
        f.set("turns_today", b.turns);
        f.set("turns_bar", turns::BAR);
        f.set("turns_causes", b.causes);
    }
    // the head comes last, because it leaves out the builders that the phrases name
    head((&logs, asks), cwd, &said, &mut f);
    f
}

// Of the hand-ins in `queue`, which wait on `staging` alone: how many a snapshot's `changes` name (promoting), and how many they
// do not (queued).
fn hand_ins(changes: &Value, queue: &[String]) -> (usize, usize) {
    let named: Vec<&str> = changes
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let promoting = queue
        .iter()
        .filter(|h| named.iter().any(|c| karo_lane::lane_log::names(h, c)))
        .count();
    (promoting, queue.len() - promoting)
}

// `utc` as a 12-hour H:MM without am or pm, in the machine's local time; none where `date` does not read it.
fn clock(asks: &dyn Asks, utc: &str) -> Option<String> {
    asks.date(utc, "+%-I:%M")
}

// PROCESS: STATUS_LINE_SAYS_EACH_ONCE.at_work_over_allowed
// PROCESS: STATUS_LINE_SAYS_EACH_ONCE.outside_count_apart
// The fields of the line's head, of which the built-in template makes `6 + 2doc + 1fix / 6 builders, 17 queued`: `n` the builders
// allowed, `queued` the tasks that wait for one. `fix` is the sum of `lr`, `fu` and `cr`, the kinds of builder outside the count,
// each of which is a field too.
fn slots(f: &mut Fields, active: &active::Active, n: usize, queued: usize) {
    f.count("builders", active.counted);
    f.count("doc", active.light);
    f.count("fix", active.outside.iter().sum::<usize>());
    for (name, k) in ["lr", "fu", "cr"].into_iter().zip(active.outside) {
        f.count(name, k);
    }
    f.count("max", n);
    f.set("handing_in", active.handing_in.clone());
    f.set("filing", active.filing.clone());
    f.set("waiting", active.waiting.clone());
    f.set("empty", active.empty.clone());
    f.set("empty_why", active.empty_why.clone());
    f.set("asking", active.asking.clone());
    f.set("asked", active.asked.clone());
    f.count("queued", queued);
}

// The head of the line over the logs' reading `logs`, how many builders are allowed read from `cwd`. The queued tasks are read in the
// coordinator's tree, as the handout reads them. The builders that the phrases in `said` name are not counted again.
fn head(
    (logs, asks): (&karo_lane::lane_wake::Reading, &dyn Asks),
    cwd: &Path,
    said: &Said,
    f: &mut Fields,
) {
    let active = active::count(
        logs,
        &asks.proc(),
        std::time::SystemTime::now(),
        &said.running,
    );
    let queued = asks.queued(logs.common(), logs);
    slots(f, &active, builder_queue::builders(Some(cwd)), queued);
    let designated = karo_lane::pool_hold::designated::read(logs.common());
    f.set("designated", designated.is_some());
    f.set("on_hold", on_hold(logs.common()));
}

// PROCESS: BUILDER_SCHEDULING_POLICY.category_held
// Each category of tasks on hold with how many wait: `97 research`.
fn on_hold(common: &Path) -> Vec<String> {
    let all = karo_lane::pool_hold::category::waiting(common);
    all.into_iter().map(|(c, n)| format!("{n} {c}")).collect()
}

// Which run of promotion the snapshot `from[0]` is, `from` being the tier's lines from it back, newest first: the first, plus one
// for each snapshot in the chain that was cut again after an ejection ([`tier_eject`]). The chain ends at the snapshot that no
// ejection came before.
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

// Whether `l` is a line of promotion's: the correctness tier's own, or an `eject` of one of its snapshots, which carries no
// `tier` and is known by its `batch`, `check-<n>`.
fn promotion_line(l: &str) -> bool {
    l.contains("\"tier\":\"check\"")
        || (l.contains("\"event\":\"eject\"") && l.contains("\"batch\":\"check-"))
}

// Whether `v` is an `eject` line that took a change out of `staging` for a snapshot of the correctness tier. A change that could
// not be reverted, or is fixed on top with nothing reverted ([`ON_TOP`]), has such a line too, but nothing was ejected.
// PROCESS: STATUS_LINE_SAYS_EACH_ONCE.stuck_means_idle
fn tier_eject(v: &Value) -> bool {
    v["event"] == "eject"
        && v["why"] != stuck::NO_REVERT
        && v[ON_TOP] != true
        && v["batch"].as_str().is_some_and(|b| b.starts_with("check-"))
}

// Promotion's fields into `f`, from the lane's log `lines` (newest first) and `queue`, the hand-ins on `staging` alone. A
// conflict of main's merge holds no promotion, so it goes into `told` for the part of the line that says it, as do the repairs
// read as running and the runner whose rebuild is said here.
fn promotion(
    lines: &[&str],
    (common, asks): (&Path, &dyn Asks),
    queue: &[String],
    told: &mut Said,
    f: &mut Fields,
) {
    let mut repairs = stuck::Repairs::new(common);
    match repairs.conflict(lines, asks) {
        Some(stuck::Conflict::HoldsValidation(c)) => {
            told.holds_validation = Some(c);
        }
        Some(stuck::Conflict::MainWaits(c)) => told.main_waits = Some(MainWaits(c)),
        None => {}
    }
    promotion_phrase(lines, (asks, queue), &mut repairs, &mut told.rebuilding, f);
    told.running.append(&mut repairs.running);
}

// [`promotion`]'s own phrase: an open snapshot's fields, or what holds the queue. A rebuild is not said beside a stuck snapshot;
// where it is said, `rebuild` is set to that runner's pid.
fn promotion_phrase(
    lines: &[&str],
    (asks, queue): (&dyn Asks, &[String]),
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
    // while promotion waits for an ejected change's repair no snapshot runs, so the last one's state is over
    let wait = waits::held(ours.iter(), asks).map(|v| repairs.waited(v));
    let snapshot = ours.iter().position(|v| v["event"] == "snapshot");
    if let Some(at) = snapshot.filter(|_| wait.is_none()) {
        let v = &ours[at];
        let mut runs = promotion_run(&ours[at..]);
        let after = runs > 1;
        if let Some(p) = promoting(v, &ours[..at], after) {
            // it ejected a change itself, so the re-check to come is the next run
            let ejected = ours[..at]
                .iter()
                .any(|x| x["batch"] == v["id"] && tier_eject(x));
            if ejected && matches!(p, Promoting::Is("rechecking")) {
                runs += 1;
            }
            // a stuck promotion says only what it is stuck on, each cause once
            let said = match p {
                Promoting::Stuck(_) if at_work::checks(&ours, &asks.proc()) => "finding bad commit",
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
                        rebuild_fields(f, PROMOTION_REBUILD, at.as_deref(), asks);
                    }
                    s
                }
            };
            f.count("promoting_run", runs);
            // 0 beside a state means that the snapshot carries filings alone, which the template words
            let (n, m) = hand_ins(&v["changes"], queue);
            f.count("promoting", n);
            let since = entered::since(&ours, v, |x| x["event"] == "snapshot", tier_eject);
            times(asks, f, ["promoting_since", "promoting_minutes"], since);
            // a prefix that moved `develop` is a landing too, of the changes it held
            let landed = ours.iter().find(|x| x["event"] == "moved");
            let landed = landed.and_then(|x| x["utc"].as_str());
            times(asks, f, ["landed_at", "landed_minutes"], landed);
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
                rebuild_fields(f, PROMOTION_REBUILD, at.as_deref(), asks);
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

// The state of snapshot `v` from the tier's lines after it (`newer`, newest first); none once it has moved `develop`. `after`
// says that an ejection came before it.
//
// - `checking`, or `rechecking` after an ejection: its checks run.
// - `finding bad commit`: its own run was red, or a line of its bisection stands (`attribute`, `probe`, a prefix's run or move).
//   An `owed` line marked `unnamed` says that a bisection begins (`lane_tier/src/snapshot/red/unnamed.rs`), so it is this state too.
// - `rechecking` also once it has ejected a change, the next snapshot being on its way.
// - `stuck`: an `owed` line with nothing ejected since. No change can be ejected for the red, and the runner waits for `staging`
//   to move. Every owed line since the last ejection is kept, because each names a cause. The line says it only while the
//   runner has no check running ([`at_work::checks`]).
// - `stopped`: the runner's own `stop` came after its newest `start`. An arbiter's `stop` names the snapshot and does not count,
//   and a stuck snapshot stays `stuck`.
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
            "owed" if mine && x["unnamed"] == true && state != "rechecking" => {
                state = "finding bad commit";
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

// Validation's fields into `f`, from the lane's log `lines` (newest first) and the text of the tier review's log, `replies`.
// `queued` is `make lane`'s own count and `held` is the time since when `make lane-hold` stands; under it an open batch is not
// shown and its hand-ins count as queued. `tree` is the start of a hold of the lane's tree ([`tree_hold`]), used only where no
// batch is shown and no `rebuild` line says a rebuild. The repair of the fix-up that the state names goes into `told`. The
// conflict that `told` holds for validation is said here; with no batch shown it takes the place of a rebuild.
fn validation(
    lines: &[&str],
    replies: &str,
    (queued, held): (usize, Option<&str>),
    tree: Option<&str>,
    asks: &dyn Asks,
    told: &mut Said,
    f: &mut Fields,
) {
    let rebuilding = rebuild::rebuilding(lines, false).map(|(at, _)| at);
    let mut open = last_batch(lines, replies);
    if let Some(b) = &mut open {
        told.running.extend(b.fixup.take());
    }
    let parked = parked(open.as_ref());
    // a hold over an open batch: the batch waits for the release with the rest of the queue
    if let Some(b) = open.filter(|_| held.is_none()) {
        let changes: Vec<&str> = b.line["changes"]
            .as_array()
            .map(|a| a.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        if let Some(h) = told.holds_validation.take() {
            held_fields(f, VALIDATION_HELD, h);
        }
        if let Some(at) = rebuilding {
            rebuild_fields(f, VALIDATION_REBUILD, at.as_deref(), asks);
        }
        f.count("validating", changes.len());
        let since = validating_since(lines, &b.line);
        times(
            asks,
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
        if let Some(at) = asks.date(at, "+%a %-I:%M %p") {
            f.set("validation_held_since", at);
        }
    }
    // with no batch formed, a hold of the lane's tree is its runner bringing the tree and building its tools before it writes its
    // `rebuild` line, or another holder building the tree's tool
    let rebuilding = rebuilding.or_else(|| tree.map(|t| Some(t.to_owned())));
    match (told.holds_validation.take(), rebuilding) {
        (Some(h), _) => held_fields(f, VALIDATION_HELD, h),
        (None, Some(at)) => rebuild_fields(f, VALIDATION_REBUILD, at.as_deref(), asks),
        (None, None) => {}
    }
}

// How many hand-ins a batch holds that was left open while validation is off or held. They wait as the queue does, whose own count
// leaves them out.
fn parked(open: Option<&LastBatch>) -> usize {
    open.and_then(|b| b.line["changes"].as_array())
        .map_or(0, Vec::len)
}

// PROCESS: STATUS_LINE_SAYS_EACH_ONCE.since_first_entry
// When the open batch `batch` started: the earliest entry of its hand-ins into a batch ([`entered`]), from the lane's log `lines`
// (newest first).
fn validating_since(lines: &[&str], batch: &Value) -> Option<String> {
    let ours: Vec<Value> = lines
        .iter()
        .filter(|l| l.contains("\"batch\":") && !l.contains("\"batch\":\"check-"))
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect();
    let set = |x: &Value| x["event"] == "batch" && x["tier"].is_null();
    // a change fixed on top is held out of its batch, which runs again without it, so its line counts here
    let eject = |x: &Value| x["event"] == "eject" && x["why"] != stuck::NO_REVERT;
    entered::since(&ours, batch, set, eject).map(str::to_owned)
}

// The last batch formed, while it is open: its `batch` line, its state, and the repair of the fix-up that the state names.
struct LastBatch {
    line: Value,
    state: BatchState,
    fixup: Option<String>,
}

// An open batch's state: the word of its gate or of its end stage, with the number of the run, and the steps that run beside it
// (`review`, `fix-up`, `fix-up check`).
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

    // The state as `make lane-stop` says it ([`in_flight`]), in the words of the built-in template: `gate run #2 + review`.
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

// Batch `id`'s state from its lines after its `batch` line (`own`, oldest first), its lines of the tier review's log (`replies`)
// and the whole lane's log (`log`, newest first, read for ejections), with the repair of the fix-up it names; none for a batch
// that has ended. The steps that run at once are all named, in one order: the gate, the review, the fix-up, its check. An end
// stage stands alone.
//
// - The gate runs from the `batch`, `carry` or `again` line, from a `flaky` line that runs it again, from a `stop` marked open,
//   and from the `taken` line of a review's reply where no re-check runs and no gate beside it waits to be read. It ends at its
//   `run` line, or at the `beside` line where it ran beside a review.
// - The review runs from its `owed` line, and the fix-up's check from an `owed` line that names a `fixup`, until the reply is
//   recorded ([`replied`]) or taken.
// - The fix-up runs from its `fixup` line, or from a red reply beside a gate that has ended, until it is `taken` or `fixed`. From
//   the `fixed` line the gate is `rechecking`, to the next `beside` or `run`.
// - `pushing` follows a green `run` or a `push`, `splitting` a red `run`, an `attribute` or a prefix's `run`, and `ejecting` an
//   `eject`.
//
// Where nothing of this runs, the runner is between two steps and the state reads `gate`.
//
// The number of the run counts every gate run: each `beside` and each `run`, but not the `run` line of a landing that took the
// gate beside it ([`gate_runs`]), and one more while a gate is under way. The runner's own attempt number is not used, because it
// counts `run` lines alone: a gate run beside the check of a fix-up would read as the first. A re-run after a fix-up is given as
// the second at least, even where the log holds no gate run before it. A state with neither a gate nor an end stage in it gives
// no number.
fn validating(
    id: &str,
    own: &[Value],
    replies: &[Value],
    log: &[&str],
) -> Option<(BatchState, Option<String>)> {
    // ended or not as the lane reads it: a line after a plain stop can open the batch again
    if matches!(
        log::state_of(own),
        log::BatchState::Landed | log::BatchState::Stopped
    ) {
        return None;
    }
    // the repair of the batch's newest `fixup` line
    let mut fixer: Option<String> = None;
    let mut r = Running {
        gate: true,
        ..Running::default()
    };
    for x in own {
        let event = x["event"].as_str().unwrap_or_default();
        match event {
            // the batch is open, so no stop here ended it: it held one change, and the rest is gated again
            "landed" | "stop" | "carry" | "again" => (r.gate, r.end) = (true, None),
            "flaky" if x["again"] == true => (r.gate, r.end) = (true, None),
            "taken" if x["why"] == "fixup" => r.fixup = false,
            "taken" => (r.review, r.check, r.gate, r.end) = (false, false, !r.recheck, None),
            "owed" if x[karo_lane::lane_log::REVIEW_FIELD].is_string() => {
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
    // A `beside` line that no `run` has read yet is what the runner's next step reads, so no gate is under way after it. With
    // nothing else running, what comes next is the fix-up that a red reply asks for, else `pushing` on a green gate or
    // `splitting` on a red one, which is what the `run` line will then say.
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

// Whether batch `id`'s review leaves a finding open that needs a fix-up, by the same reading as the runner's
// (`tier_review::state_less`). The last reply line alone would not do: a finding answered by a later line, as one carried to a
// task is, would still read red. A finding on an ejected change is answered too, and `fates` must come from the whole log, since
// another batch may have ejected that change.
fn reply_red(id: &str, fates: &[Value], replies: &[Value]) -> bool {
    let ejected: Vec<String> = replies
        .iter()
        .filter(|x| x["event"] == "finding" && x["batch"] == id)
        .filter_map(|x| x["commit"].as_str())
        .filter(|c| karo_lane::lane_log::ejected(c, fates))
        .map(str::to_owned)
        .collect();
    matches!(
        tier_review::state_less(replies, id, &ejected),
        tier_review::State::Red(_)
    )
}

// The `eject` and `landed` lines of the lane's log `log` (newest first), oldest first: all that `lane_log::ejected` reads. They
// are parsed only where a reply is asked about.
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

// Whether the reply that owed line `x` asks for is recorded in `replies`, the batch's lines of the tier review's log: a review's
// by a `reviewed` line no older than `x`, a fix-up check's by the `fixed` or `voided` line of that fix-up's commit. Where a line
// has no time to compare, any `reviewed` line counts.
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
mod at_work;
pub(crate) mod draft;
mod entered;
mod format;
pub(crate) mod in_flight;
pub(crate) mod kept;
mod rebuild;
mod recent;
mod stuck;
mod tree_hold;
pub mod waits;
mod why;

#[cfg(test)]
mod tests;
