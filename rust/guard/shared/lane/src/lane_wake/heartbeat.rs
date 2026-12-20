// THE COORDINATOR'S HEARTBEAT (feature 464 T160, T158's part 3; measured against `develop` since 477 T744): the session is woken
// only by events - a line the lane or a runner writes - so a stall that writes none goes unseen. Lane-43 held the lane about 12
// hours (12:26Z 2026-11-30 to 00:56Z 2026-12-01) with nothing landing, and 464 T159 found a develop of filings only that formed no
// batch at all; in both the session heard nothing. So: once the lane's work has waited [`HEARTBEAT_S`] to reach `develop` -
// `staging` ahead of it (a promotion not taken), a batch open or a hand-in `develop` lacks - the stall STANDS ([`stall`]), and its
// line names what the lane waits on: the open batch and its state (its owed fix-up or tier review), the hand-ins waiting,
// `staging`'s lead, a stopped runner, a hold.
//
// DEVELOP, NOT MAIN (477 T744; the GM 2026-12-17 ~15:4xZ: "we don't actually care what is on main ... Things only need to reach
// develop in order to unblock further work ... the bottleneck is how long builders are taking and how long promotion is taking"):
// until then the stall counted from `origin/main` unmoved while `develop` stood ahead of it, so the landing tier's pace held the
// Stop and woke the session over work that blocked nothing. `origin/main` unmoved behind a `develop` ahead of it is now a plain
// report line ([`main_report`], `make lane`), never a held Stop or a wake.
//
// Two readers, one rule: `l7r-gate lane wait` (the lane crate's `wake.rs`) writes the line to the lane's log as an `owed` line
// ([`Stall::fields`], `why` [`WHY`]) once a ceiling the stall lasts ([`Quiet::said`]: keyed by its clock's start and the ceiling's
// count), which ends the wait and so wakes the session - and the prompt hook shows it, by the read mark; and `pool-idle-hooks`
// holds the Stop while the stall stands and no `make lane-wait` of the clone runs, `LANE_WAIT_OK` passing it only on the GM's stop
// or the soft cap's set-down - never on a claim that the runners will wake the session. A DECISION: the line once a ceiling and not
// once a stall, so an hourly wake replaces the session's hourly cron (the brief's stopgap); never each poll, which would wake the
// session 720 times an hour.
//
// THE CLOCK (468 T145; 477 T744; 497 T01) is the ARRIVAL of the oldest work bound for `develop` - an open batch's `batch` line
// where the batch lists a change `develop` lacks, a waiting hand-in's `done` line, the oldest committer time of `staging`'s lead
// over `develop` - or `develop`'s last move where that is later: the correctness tier's latest `moved` line, never the ref's own
// move, since a spec-only filing moves `develop` every few minutes (477 T486) while the promotion it does not make stands. So an
// idle night with nothing handed in is no stall, and the hand-in that ends it starts the clock; a promotion that takes `staging`
// starts it again. An open batch whose changes `develop` all holds is no work (497 T01: lane-611's opening, its work promoted,
// held the clock at 121 minutes on 2026-12-19 while `develop` moved at 16:04Z). Parts read the easier way, each labeled:
// - a commit carried keeps the time it was made, so a lead of old builders' commits reads older - a wake early, never one missed;
//   and a work line whose time does not read counts from `develop`'s last move (the later of its newest reflog entry and its tip's
//   committer time), as main's move was counted before;
// - a batch FORMING - open, carrying, its `batch` line within the ceiling - wakes no one: the lane is moving; carrying past the
//   ceiling it is stuck, and stands;
// - a waiting hand-in is one the Stop rule reads waiting (`super::waiting`) whose commit `develop` does not contain by plain
//   ancestry; a hand-in carried onto `develop` by a cherry-pick while its done ref stands still reads waiting - a wake too many.
// GUARD_EDIT_OK: feature 464 T160 - adding an operation, the coordinator's heartbeat over a stalled origin/main

use std::path::Path;
use std::process::Command;

use serde_json::{json, Value};

use crate::lane_log::{Batch, BatchState}; // GUARD_EDIT_OK: feature 477 T257 - batches formed by the Stop's reading

// GUESS knob (`LANE_HEARTBEAT_S`; `docs/process/audits/lane-heartbeat.md`): how long the lane's work may wait to reach `develop`
// (477 T744; `origin/main` before it) before the stall is said - and the period it is said again. WHY an hour: the lane's honest attempts ran 0.3 to 28.5 minutes
// (`wake::STALL_S`'s reading of 2026-11-28), and a fix-up arrives in 8 to 50 (median 15; `stuck.rs`'s reading of 2026-12-01), so a
// healthy lane moves main well inside it; it is the session's own stopgap's period (an hourly cron), which it replaces.
pub const HEARTBEAT_S: f64 = 60.0 * 60.0;
// The knob's variable.
pub const KNOB: &str = "LANE_HEARTBEAT_S";
// The `why` of the `owed` line the wait writes for a standing stall, the key - with `since` and `period` - of "said once a ceiling".
pub const WHY: &str = "heartbeat";
// The field of an `owed` line a reader passes over (464 T168): written `true` where the Stop rule's block already showed the line.
pub const SHOWN: &str = "shown";
// The remote-tracking ref the landing tier moves: its stand is a report line ([`main_report`], 477 T744), no stall.
pub(crate) const MAIN: &str = "refs/remotes/origin/main";
// The branch the correctness tier moves (461 plan D16): the lane's work reaching it is the lane's progress (477 T744).
pub(crate) const DEVELOP: &str = "refs/heads/develop";
// The branch validation moves, ahead of `develop` while a promotion is owed.
const STAGING: &str = "refs/heads/staging";

// [`HEARTBEAT_S`], or its knob from the environment; a value that is no positive number is the default's.
#[must_use]
pub fn bound() -> f64 {
    l7r_base::env::opt(KNOB)
        .and_then(|v| v.trim().parse::<f64>().ok())
        .filter(|v| *v > 0.0)
        .unwrap_or(HEARTBEAT_S)
}

// `git -C common <args>`, run, its start retried (462 T647).
fn run(common: &Path, args: &[&str]) -> Option<std::process::Output> {
    l7r_base::spawn::output(Command::new("git").arg("-C").arg(common).args(args)).ok()
}

// `git -C common <args>`'s trimmed stdout; none where it fails or says nothing.
fn git(common: &Path, args: &[&str]) -> Option<String> {
    let out = run(common, args)?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    (out.status.success() && !text.is_empty()).then_some(text)
}

// `origin/main`'s tip and when it last moved (seconds since the epoch): the later of its newest reflog entry and its committer time;
// none where the clone has no such ref.
#[must_use]
pub fn main_moved(common: &Path) -> Option<(String, f64)> {
    moved(common, MAIN)
}

// `develop`'s tip and when it last moved, as [`main_moved`] reads main's (477 T744).
#[must_use]
pub fn develop_moved(common: &Path) -> Option<(String, f64)> {
    moved(common, DEVELOP)
}

// The ref `name`'s tip and when it last moved: the later of its newest reflog entry and its committer time; none where it is not.
fn moved(common: &Path, name: &str) -> Option<(String, f64)> {
    let tip = git(common, &["log", "-1", "--format=%H %ct", name, "--"])?;
    let (sha, committed) = tip.split_once(' ')?;
    let committed: f64 = committed.trim().parse().ok()?;
    // the reflog's selector with --date=unix reads `<ref>@{<seconds>}`
    let logged = git(
        common,
        &["log", "-g", "-1", "--date=unix", "--format=%gd", name, "--"],
    )
    .and_then(|s| {
        s.rsplit_once("@{")?
            .1
            .strip_suffix('}')?
            .parse::<f64>()
            .ok()
    })
    .unwrap_or(f64::MIN);
    Some((sha.to_owned(), committed.max(logged)))
}

// The lane's work kept from `develop` past the ceiling: `develop`'s tip, how long, which ceiling of the stall this is (1 from the
// first), and when the stall's clock started (seconds): the oldest work's arrival (468 T145, 477 T744).
#[derive(Debug, Clone, PartialEq)]
pub struct Quiet {
    pub develop: String,
    pub quiet_s: f64,
    pub period: u64,
    pub since: f64,
    // The ceiling it was read against (seconds).
    pub bound: f64,
}

impl Quiet {
    // Whether `lane` (the lane's log) already holds this ceiling's line: an `owed` line of [`WHY`] for this clock start and period.
    // The start is in the key (468 T145) so a later stall, its clock started again by new work, is said from its own first ceiling;
    // `develop`'s tip is not (477 T744, as the frozen tier's 477 T486): a filing moves it under one stall. A line written before the
    // start was keyed reads as unsaid - a wake too many, never one missed.
    #[must_use]
    pub fn said(&self, lane: &[Value]) -> bool {
        lane.iter().any(|l| {
            l["event"] == "owed"
                && l["why"] == WHY
                && l["period"] == self.period
                && l["since"].as_f64() == Some(self.since)
        })
    }

    // The stall over `develop`'s tip `develop` whose clock started at `since`, at `now` against the ceiling `bound`: none where it
    // has not yet lasted it.
    fn from(develop: &str, since: f64, now: f64, bound: f64) -> Option<Self> {
        let quiet_s = now - since;
        (quiet_s >= bound).then(|| Self {
            develop: develop.to_owned(),
            quiet_s,
            period: ceilings(quiet_s, bound),
            since,
            bound,
        })
    }
}

// The count of whole ceilings `bound` in `quiet_s`, where `quiet_s >= bound > 0`.
fn ceilings(quiet_s: f64, bound: f64) -> u64 {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "quiet_s >= bound > 0 here, so the floored ratio is a small positive count"
    )]
    let period = (quiet_s / bound).floor() as u64;
    period
}

// A standing stall: the lane's work kept from `develop` past the ceiling and what it waits on, each said in a few words.
#[derive(Debug, Clone, PartialEq)]
pub struct Stall {
    pub quiet: Quiet,
    pub waits_on: Vec<String>,
}

impl Stall {
    // The wake line.
    #[must_use]
    pub fn line(&self) -> String {
        let short = self.quiet.develop.get(..10).unwrap_or(&self.quiet.develop);
        format!(
            "lane: work has waited {:.0} minutes to reach develop ({short}) - it waits on: {} - make lane shows its state; this line comes again each {:.0} minutes the stall lasts (464 T160, 477 T744)",
            self.quiet.quiet_s / 60.0,
            self.waits_on.join("; "),
            bound() / 60.0
        )
    }

    // The fields of its `owed` line: [`WHY`], the clock's start and the ceiling's count (the key of "said once a ceiling"),
    // `develop`'s tip, the line.
    #[must_use]
    pub fn fields(&self) -> Value {
        json!({"why": WHY, "develop": self.quiet.develop, "period": self.quiet.period, "since": self.quiet.since, "line": self.line()})
    }
}

impl Stall {
    // RECORDED AS SHOWN (464 T168, lane-45's f78): the Stop rule's block shows this line itself, so it writes this ceiling's `owed`
    // line marked [`SHOWN`] - keyed as the wait's, by the clock's start and the ceiling's count ([`Quiet::said`]) - and the `make lane-wait`
    // the block asks for finds the ceiling said and stays quiet until the next one, where it wrote the line, returned at once and
    // left the next Stop held again: two extra wakes a stall. A [`SHOWN`] line is never taken by a reader (`super::take_unread`),
    // so neither the wait nor the prompt hook shows again what the block showed. Written once a ceiling; `now` in seconds.
    //
    // # Errors
    //
    // The lane's log that cannot be written, as a line naming it.
    pub fn record_shown(&self, common: &Path, now: f64) -> Result<(), String> {
        self.record_shown_in(&super::Reading::new(common.to_path_buf()), now)
    }

    // GUARD_EDIT_OK: feature 470 T141 - the stall recorded as shown against the Stop's one reading of the lane
    // [`Self::record_shown`] against the reading `r` (470 T141): the ceiling said or not as the Stop read the lane.
    //
    // # Errors
    //
    // The lane's log that cannot be written, as a line naming it.
    pub fn record_shown_in(&self, r: &super::Reading, now: f64) -> Result<(), String> {
        let common = r.common();
        if self.quiet.said(r.lane_read()) {
            // GUARD_EDIT_OK: 477 T356 - a said line is a rule's line ("heartbeat")
            return Ok(());
        }
        let mut fields = self.fields();
        fields[SHOWN] = json!(true);
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the clock's seconds past the epoch, positive and far inside u64"
        )]
        let (year, month, day, hour, minute, second) = l7r_base::log::civil(now.max(0.0) as u64);
        let utc = format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z");
        crate::lane_log::write::append(common, &utc, "owed", &fields)
    }
}

// The open batch said: its id and state, and an owed fix-up's repair entry.
fn batch_said(b: &Batch) -> String {
    let repair = b
        .lines
        .iter()
        .rev()
        .find(|l| l["event"] == "fixup")
        .and_then(|l| l["repair"].as_str())
        .filter(|_| b.state == BatchState::Fixing)
        .map(|r| format!(", repair {r}"))
        .unwrap_or_default();
    format!("batch {} {}{repair}", b.id, b.state)
}

// A work line's `utc` as epoch seconds; none where it does not read.
fn arrived(utc: Option<&str>) -> Option<f64> {
    Some(l7r_base::iso::epoch(utc?)).filter(|s| *s > 0.0)
}

// GUARD_EDIT_OK: feature 477 T744 - the stall's work is what has not reached develop, its clock that work's arrival
// The stall standing in the lane under `common` at `now`, the ceiling `bound`: the lane's work not yet on `develop` - a batch open
// listing a change `develop` lacks, a hand-in waiting that `develop` does not contain, or `staging` ahead of `develop` - waited
// `bound` or more, its clock the oldest work's arrival or `develop`'s last move where that is later (468 T145, 477 T744, 497 T01;
// the module's doc); its words name each, a stopped runner and a standing hold beside them.
// None where the lane has no such work (an idle lane's `develop` may stand still for days), where it has not waited the ceiling,
// where a batch is forming, or where there is no `develop`.
#[must_use]
pub fn stall(common: &Path, now: f64, bound: f64) -> Option<Stall> {
    stall_in(&super::Reading::new(common.to_path_buf()), now, bound)
}

// GUARD_EDIT_OK: feature 470 T141 - the stall asked of the Stop's one reading of the lane
// [`stall`] asked of the reading `r` (470 T141: the Stop's one reading of the lane).
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running`
pub fn stall_in(r: &super::Reading, now: f64, bound: f64) -> Option<Stall> {
    let common = r.common();
    let (develop, moved) = develop_moved(common)?;
    // GUARD_EDIT_OK: feature 489 T08 - a batch parked under validation off is no work owed (`crate::validation`)
    let parked = crate::validation::off(common);
    // GUARD_EDIT_OK: feature 477 T257 - the batches as the Stop's reading formed them once
    let open: Vec<Batch> = r
        .batches()
        .iter()
        .filter(|b| b.open() && !parked)
        .cloned()
        .collect(); // GUARD_EDIT_OK: 477 T257 - as before, owned
    let open = holding(common, open);
    let opened = |b: &Batch| arrived(b.lines.first().and_then(|l| l["utc"].as_str()));
    // a batch forming wakes no one: the lane is moving
    if open
        .iter()
        .any(|b| b.state == BatchState::Carrying && opened(b).is_some_and(|t| now - t < bound))
    {
        return None;
    }
    let mut arrivals: Vec<f64> = open.iter().filter_map(opened).collect();
    let mut work: Vec<String> = open.iter().map(batch_said).collect();
    // 477 T249: develop's ancestry asked of every waiting hand-in at once, in the reading - not one `merge-base` a hand-in
    let waiting: Vec<String> = r
        .waiting()
        .iter()
        .filter(|h| !r.on_develop(&h.commit))
        .inspect(|h| arrivals.extend(arrived(Some(&h.at))))
        .map(|h| {
            let short = h.commit.get(..10).unwrap_or(&h.commit);
            format!("{} {} ({short})", h.feature, h.tasks.join(","))
        })
        .collect();
    if !waiting.is_empty() {
        work.push(format!(
            "{} hand-in(s) waiting ({})",
            waiting.len(),
            waiting.join(", ")
        ));
    }
    let range = format!("{DEVELOP}..{STAGING}");
    let ahead = lead(common, &range);
    if ahead > 0 {
        work.push(format!("staging {ahead} commit(s) ahead of develop"));
        arrivals.extend(
            git(common, &["log", "--format=%ct", &range, "--"]).and_then(|t| {
                t.lines()
                    .filter_map(|l| l.parse::<f64>().ok())
                    .reduce(f64::min)
            }),
        );
    }
    if work.is_empty() {
        return None;
    }
    let oldest = arrivals.into_iter().reduce(f64::min).unwrap_or(moved);
    let since = last_move(common).map_or(oldest, |m| oldest.max(m));
    let q = Quiet::from(&develop, since, now, bound)?;
    // GUARD_EDIT_OK: feature 477 T515 - the stall line names each runner's builder whose transcript stands silent
    work.extend(silent_said(
        (r.lane_read(), r.batches()),
        Path::new("/proc"),
        now,
    ));
    // GUARD_EDIT_OK: feature 486 T23 - a runner its supervisor restarts said as restarting, not as not running
    if super::runner_restarting(common) {
        work.push("the runner is restarting under its supervisor".to_owned());
    } else if !super::runner_lives(common) {
        work.push("the runner is not running".to_owned());
    }
    if let Some(h) = crate::lane_hold::standing_in(r, now) {
        work.push(format!("the lane is HELD ({})", h.said));
    }
    // GUARD_EDIT_OK: feature 489 T08 - the switch said beside the promotion's work it waits on
    work.extend(crate::validation::said(common, now));
    Some(Stall {
        quiet: q,
        waits_on: work,
    })
}

// GUARD_EDIT_OK: feature 497 T01 - an open batch whose work develop holds is no work promotion waits on
// THE BATCHES PROMOTION WAITS ON (497 T01): of the open batches `open`, those listing a change `develop` does not hold by ancestry. A
// validation batch gates a snapshot of `staging` that promotion may already have taken: lane-611 (opened 2026-12-19T14:10:45Z) had
// its snapshot and all 19 changes on `develop` by 16:04Z, yet its opening started the clock and its words were the line's whole
// cause, 121 minutes at 16:11Z. A batch listing no change holds no work either. One ancestry walk for every batch's changes.
fn holding(common: &Path, open: Vec<Batch>) -> Vec<Batch> {
    let changes = open
        .iter()
        .flat_map(|b| b.changes.iter().map(String::as_str));
    let held = super::ancestry::contained(common, changes, DEVELOP);
    open.into_iter()
        .filter(|b| b.changes.iter().any(|c| !held.contains(c)))
        .collect()
}

// The `moved` line's event and tier: the correctness tier moved `develop` to a snapshot it ran green (`lane_log::write`).
const MOVED: (&str, &str) = ("moved", "check");

// GUARD_EDIT_OK: feature 497 T01 - the clock starts no earlier than develop's last move
// DEVELOP'S LAST MOVE (497 T01): the time of the lane's latest `moved` line of the correctness tier, seconds; none where it holds
// none. A DECISION: the promotion's line, not the ref's own move - a spec-only filing moves the ref every few minutes (477 T486)
// with no work taken, where a green snapshot takes all `staging` held when it was frozen. Work older than it and still not on
// `develop` was left out of it (ejected, reverted), so its wait counts from the move. The Stop's reading keeps no `moved` line
// (`super::reading::LANE_READ`), so the log is read here, from its end, and only where work stands.
fn last_move(common: &Path) -> Option<f64> {
    let text =
        std::fs::read_to_string(l7r_base::names::lane_dir(common).join(l7r_base::names::LANE_LOG))
            .ok()?;
    text.lines()
        .rev()
        .filter(|l| l.contains(MOVED.0))
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find(|l| l["event"] == MOVED.0 && l["tier"] == MOVED.1)
        .and_then(|l| arrived(l["utc"].as_str()))
}

// The count of commits in `range`; 0 where git says none or fails.
fn lead(common: &Path, range: &str) -> u64 {
    git(common, &["rev-list", "--count", range, "--"])
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

// GUARD_EDIT_OK: feature 477 T744 - main unmoved behind develop said as a report line, never a stall
// MAIN'S STAND, A REPORT (477 T744): where `develop` stands ahead of `origin/main` under `common`, one line saying how long main has
// not moved and how far `develop` leads it, at `now` - for `make lane` to print; none where `develop` does not lead it or either
// ref is missing. No hold and no wake reads it: work on `develop` blocks nothing.
#[must_use]
pub fn main_report(common: &Path, now: f64) -> Option<String> {
    let (main, at) = main_moved(common)?;
    develop_moved(common)?;
    let ahead = lead(common, &format!("{MAIN}..{DEVELOP}"));
    let short = main.get(..10).unwrap_or(&main);
    (ahead > 0).then(|| {
        format!(
            "main: origin/main ({short}) has not moved for {:.0} minutes, develop {ahead} commit(s) ahead of it - a report, no stall: work need only reach develop (477 T744)",
            ((now - at).max(0.0) / 60.0).floor()
        )
    })
}

// GUARD_EDIT_OK: feature 477 T515 - the silent builders a stall line names
// THE SILENT BUILDER NAMED (477 T515): each builder the runner started that lives (`proc`) and whose transcript under `$HOME` has
// stood unwritten past `super::silent::bound` at `now`, said in a few words - lane-469 owed its fix-up 320 minutes on 2026-12-14
// and its stall line named the batch alone, its builder hung since ~04:10Z on a DNS outage. With no `HOME` no transcript is found,
// so silence counts from the dispatch.
#[must_use]
pub fn silent_said(lane: (&[Value], &[Batch]), proc: &Path, now: f64) -> Vec<String> {
    // GUARD_EDIT_OK: feature 477 T515 - HOME read as text, an unset one finding no transcript
    let home = l7r_base::env::var("HOME");
    let bound = super::silent::bound(&l7r_base::env::opt);
    super::silent::silent(lane, proc, Path::new(&home), now, bound)
        .iter()
        .map(|s| s.said(now))
        .collect()
}

#[cfg(test)]
mod tests;
