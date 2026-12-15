//! THE COORDINATOR'S HEARTBEAT (feature 464 T160, T158's part 3): the session is woken only by events - a line the lane or a runner
//! writes - so a stall that writes none goes unseen. Lane-43 held the lane about 12 hours (12:26Z 2026-11-30 to 00:56Z 2026-12-01)
//! with nothing landing, and 464 T159 found a develop of filings only that formed no batch at all; in both the session heard
//! nothing. So: once `origin/main` has not moved for [`HEARTBEAT_S`] while the lane has work - `develop` ahead of it, a batch open
//! or a hand-in waiting - the stall STANDS ([`quiet`], then [`standing`]), and its line names what the lane waits on: the open batch
//! and its state (its owed fix-up or tier review), the hand-ins waiting, `develop`'s lead, a stopped runner, a hold.
//!
//! Two readers, one rule: `l7r-gate lane wait` (the lane crate's `wake.rs`) writes the line to the lane's log as an `owed` line
//! ([`Stall::fields`], `why` [`WHY`]) once a ceiling the stall lasts ([`Quiet::said`]: keyed by main's tip and the ceiling's count),
//! which ends the wait and so wakes the session - and the prompt hook shows it, by the read mark; and `pool-idle-hooks` holds the
//! Stop while the stall stands and no `make lane-wait` of the clone runs, `LANE_WAIT_OK` passing it only on the GM's stop or the
//! soft cap's set-down - never on a claim that the runners will wake the session. A DECISION: the line once a ceiling and not once
//! a stall, so an hourly wake replaces the session's hourly cron (the brief's stopgap); never each poll, which would wake the
//! session 720 times an hour.
//!
//! WHEN MAIN MOVED is the later of the newest reflog entry of `refs/remotes/origin/main` (when this clone saw it move: a fetch or
//! a push) and its tip's committer time; a clone with no such ref says nothing. Two parts read the easier way, each labeled:
//! - a clone that has not fetched reads a main that moved elsewhere as unmoved: a wake too many, never one missed (the lane's own
//!   runner fetches before it lands, and `sync-in` at every prompt);
//! - THE CLOCK (468 T145): the stall counts from the later of main's move and the ARRIVAL of the oldest work the lane holds - an
//!   open batch's `batch` line, a waiting hand-in's `done` line, the oldest committer time of `develop`'s lead (the easier reading:
//!   a commit carried onto `develop` keeps the time it was made, so a lead of old builders' commits reads older - a wake early, never
//!   one missed) - so main idle overnight because nothing was handed in is no stall, and the hand-in that ends the night starts it;
//!   on 2026-12-04 the line woke the session "742 minutes" after main's last move, minutes after 468 T143's hand-in. A work line
//!   whose time does not read counts from main's move. And a batch FORMING - open, carrying, its `batch` line within the ceiling -
//!   wakes no one: the lane is moving; carrying past the ceiling it is stuck, and stands;
//! - a waiting hand-in is one the Stop rule reads waiting (`super::waiting`) whose commit `origin/main` does not contain by plain
//!   ancestry; a hand-in the direct route cherry-picked onto main while its done ref stands still reads waiting - a wake too many.
// GUARD_EDIT_OK: feature 464 T160 - adding an operation, the coordinator's heartbeat over a stalled origin/main

use std::path::Path;
use std::process::Command;

use serde_json::{json, Value};

use crate::lane_log::{Batch, BatchState}; // GUARD_EDIT_OK: feature 477 T257 - batches formed by the Stop's reading

/// GUESS knob (`LANE_HEARTBEAT_S`; `docs/process/audits/lane-heartbeat.md`): how long `origin/main` may stand unmoved while the lane has work
/// before the stall is said - and the period it is said again. WHY an hour: the lane's honest attempts ran 0.3 to 28.5 minutes
/// (`wake::STALL_S`'s reading of 2026-11-28), and a fix-up arrives in 8 to 50 (median 15; `stuck.rs`'s reading of 2026-12-01), so a
/// healthy lane moves main well inside it; it is the session's own stopgap's period (an hourly cron), which it replaces.
pub const HEARTBEAT_S: f64 = 60.0 * 60.0;
/// The knob's variable.
pub const KNOB: &str = "LANE_HEARTBEAT_S";
/// The `why` of the `owed` line the wait writes for a standing stall, the key - with `main` and `period` - of "said once a ceiling".
pub const WHY: &str = "heartbeat";
/// The field of an `owed` line a reader passes over (464 T168): written `true` where the Stop rule's block already showed the line.
pub const SHOWN: &str = "shown";
/// The remote-tracking ref whose moves are the lane's progress.
pub(crate) const MAIN: &str = "refs/remotes/origin/main";
/// The branch the correctness tier moves (461 plan D16), ahead of main while the lane owes a landing.
const DEVELOP: &str = "refs/heads/develop";

/// [`HEARTBEAT_S`], or its knob from the environment; a value that is no positive number is the default's.
#[must_use]
pub fn bound() -> f64 {
    crate::env::opt(KNOB)
        .and_then(|v| v.trim().parse::<f64>().ok())
        .filter(|v| *v > 0.0)
        .unwrap_or(HEARTBEAT_S)
}

/// `git -C common <args>`, run, its start retried (462 T647).
fn run(common: &Path, args: &[&str]) -> Option<std::process::Output> {
    crate::spawn::output(Command::new("git").arg("-C").arg(common).args(args)).ok()
}

/// `git -C common <args>`'s trimmed stdout; none where it fails or says nothing.
fn git(common: &Path, args: &[&str]) -> Option<String> {
    let out = run(common, args)?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    (out.status.success() && !text.is_empty()).then_some(text)
}

/// `origin/main`'s tip and when it last moved (seconds since the epoch): the later of its newest reflog entry and its committer time;
/// none where the clone has no such ref.
#[must_use]
pub fn main_moved(common: &Path) -> Option<(String, f64)> {
    let tip = git(common, &["log", "-1", "--format=%H %ct", MAIN, "--"])?;
    let (sha, committed) = tip.split_once(' ')?;
    let committed: f64 = committed.trim().parse().ok()?;
    // the reflog's selector with --date=unix reads `<ref>@{<seconds>}`
    let logged = git(
        common,
        &["log", "-g", "-1", "--date=unix", "--format=%gd", MAIN, "--"],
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

/// Main unmoved past the ceiling: its tip, how long, which ceiling of the stall this is (1 from the first), and when the stall's
/// clock started (seconds): main's move, or past [`standing`] the later of it and the oldest work's arrival (468 T145).
#[derive(Debug, Clone, PartialEq)]
pub struct Quiet {
    pub main: String,
    pub quiet_s: f64,
    pub period: u64,
    pub since: f64,
    /// The ceiling it was read against (seconds).
    pub bound: f64,
}

impl Quiet {
    /// Whether `lane` (the lane's log) already holds this ceiling's line: an `owed` line of [`WHY`] for this tip, clock start and
    /// period. The start is in the key (468 T145) so a later stall over the same main, its clock started again by new work, is
    /// said from its own first ceiling; a line written before it carried none reads as unsaid - a wake too many, never one missed.
    #[must_use]
    pub fn said(&self, lane: &[Value]) -> bool {
        lane.iter().any(|l| {
            l["event"] == "owed"
                && l["why"] == WHY
                && l["main"] == self.main.as_str()
                && l["period"] == self.period
                && l["since"].as_f64() == Some(self.since)
        })
    }

    /// The stall's clock started at `since` instead, at `now`: none where it has not yet lasted its ceiling.
    fn from(&self, since: f64, now: f64) -> Option<Self> {
        let quiet_s = now - since;
        (quiet_s >= self.bound).then(|| Self {
            main: self.main.clone(),
            quiet_s,
            period: ceilings(quiet_s, self.bound),
            since,
            bound: self.bound,
        })
    }
}

/// The count of whole ceilings `bound` in `quiet_s`, where `quiet_s >= bound > 0`.
fn ceilings(quiet_s: f64, bound: f64) -> u64 {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "quiet_s >= bound > 0 here, so the floored ratio is a small positive count"
    )]
    let period = (quiet_s / bound).floor() as u64;
    period
}

/// Main unmoved for `bound` seconds or more at `now` (two git spawns): none where it moved within it, or there is no `origin/main`.
#[must_use]
pub fn quiet(common: &Path, now: f64, bound: f64) -> Option<Quiet> {
    let (main, at) = main_moved(common)?;
    let quiet_s = now - at;
    if quiet_s < bound {
        return None;
    }
    // the count of whole ceilings, at least one past the test above
    Some(Quiet {
        main,
        quiet_s,
        period: ceilings(quiet_s, bound),
        since: at,
        bound,
    })
}

/// A standing stall: main unmoved past the ceiling and what the lane waits on, each said in a few words.
#[derive(Debug, Clone, PartialEq)]
pub struct Stall {
    pub quiet: Quiet,
    pub waits_on: Vec<String>,
}

impl Stall {
    /// The wake line.
    #[must_use]
    pub fn line(&self) -> String {
        let short = self.quiet.main.get(..10).unwrap_or(&self.quiet.main);
        format!(
            "lane: origin/main ({short}) has not moved for {:.0} minutes while the lane has work - it waits on: {} - make lane shows its state; this line comes again each {:.0} minutes the stall lasts (464 T160)",
            self.quiet.quiet_s / 60.0,
            self.waits_on.join("; "),
            bound() / 60.0
        )
    }

    /// The fields of its `owed` line: [`WHY`], main's tip and the ceiling's count (the key of "said once a ceiling"), the line.
    #[must_use]
    pub fn fields(&self) -> Value {
        json!({"why": WHY, "main": self.quiet.main, "period": self.quiet.period, "since": self.quiet.since, "line": self.line()})
    }
}

impl Stall {
    /// RECORDED AS SHOWN (464 T168, lane-45's f78): the Stop rule's block shows this line itself, so it writes this ceiling's `owed`
    /// line marked [`SHOWN`] - keyed as the wait's, by main's tip and the ceiling's count ([`Quiet::said`]) - and the `make lane-wait`
    /// the block asks for finds the ceiling said and stays quiet until the next one, where it wrote the line, returned at once and
    /// left the next Stop held again: two extra wakes a stall. A [`SHOWN`] line is never taken by a reader (`super::take_unread`),
    /// so neither the wait nor the prompt hook shows again what the block showed. Written once a ceiling; `now` in seconds.
    ///
    /// # Errors
    ///
    /// The lane's log that cannot be written, as a line naming it.
    pub fn record_shown(&self, common: &Path, now: f64) -> Result<(), String> {
        self.record_shown_in(&super::Reading::new(common.to_path_buf()), now)
    }

    // GUARD_EDIT_OK: feature 470 T141 - the stall recorded as shown against the Stop's one reading of the lane
    /// [`Self::record_shown`] against the reading `r` (470 T141): the ceiling said or not as the Stop read the lane.
    ///
    /// # Errors
    ///
    /// The lane's log that cannot be written, as a line naming it.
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
        let (year, month, day, hour, minute, second) = crate::log::civil(now.max(0.0) as u64);
        let utc = format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z");
        crate::lane_log::write::append(common, &utc, "owed", &fields)
    }
}

/// The open batch said: its id and state, and an owed fix-up's repair entry.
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

/// A work line's `utc` as epoch seconds; none where it does not read.
fn arrived(utc: Option<&str>) -> Option<f64> {
    Some(crate::checks::arbiter::epoch(utc?)).filter(|s| *s > 0.0)
}

/// The stall `q` stands where the lane under `common` has work at `now`: a batch open, a hand-in waiting that `origin/main` does not
/// contain, or `develop` ahead of `origin/main`; its words name each, a stopped runner and a standing hold beside them. None where the
/// lane has no work: an idle lane's main may stand still for days. Its clock is counted again from the oldest work's arrival where
/// that is later than main's move (468 T145, the module's doc), against `q`'s ceiling: none where the work has not waited it, or a
/// batch is forming.
#[must_use]
pub fn standing(common: &Path, q: &Quiet, now: f64) -> Option<Stall> {
    standing_in(&super::Reading::new(common.to_path_buf()), q, now)
}

// GUARD_EDIT_OK: feature 470 T141 - the stall asked of the Stop's one reading of the lane
/// [`standing`] asked of the reading `r` (470 T141: the Stop's one reading of the lane).
#[must_use]
pub fn standing_in(r: &super::Reading, q: &Quiet, now: f64) -> Option<Stall> {
    let common = r.common();
    // GUARD_EDIT_OK: feature 477 T257 - the batches as the Stop's reading formed them once
    let open: Vec<Batch> = r.batches().iter().filter(|b| b.open()).cloned().collect(); // GUARD_EDIT_OK: 477 T257 - as before, owned
    let opened = |b: &Batch| arrived(b.lines.first().and_then(|l| l["utc"].as_str()));
    // a batch forming wakes no one: the lane is moving
    if open
        .iter()
        .any(|b| b.state == BatchState::Carrying && opened(b).is_some_and(|t| now - t < q.bound))
    {
        return None;
    }
    let mut arrivals: Vec<f64> = open.iter().filter_map(opened).collect();
    let mut work: Vec<String> = open.iter().map(batch_said).collect();
    // 477 T249: main's ancestry asked of every waiting hand-in at once, in the reading - not one `merge-base` a hand-in
    let waiting: Vec<String> = r
        .waiting()
        .iter()
        .filter(|h| !r.on_main(&h.commit))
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
    let range = format!("{MAIN}..{DEVELOP}");
    let ahead: u64 = git(common, &["rev-list", "--count", &range, "--"])
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    if ahead > 0 {
        work.push(format!("develop {ahead} commit(s) ahead of origin/main"));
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
    // GUARD_EDIT_OK: feature 477 T515 - the stall line names each runner's builder whose transcript stands silent
    work.extend(silent_said(
        (r.lane_read(), r.batches()),
        Path::new("/proc"),
        now,
    ));
    let since = arrivals
        .into_iter()
        .reduce(f64::min)
        .map_or(q.since, |a| a.max(q.since));
    let q = q.from(since, now)?;
    if !super::runner_lives(common) {
        work.push("the runner is not running".to_owned());
    }
    if let Some(h) = crate::lane_hold::standing_in(r, now) {
        work.push(format!("the lane is HELD ({})", h.said));
    }
    Some(Stall {
        quiet: q,
        waits_on: work,
    })
}

// GUARD_EDIT_OK: feature 477 T515 - the silent builders a stall line names
/// THE SILENT BUILDER NAMED (477 T515): each builder the runner started that lives (`proc`) and whose transcript under `$HOME` has
/// stood unwritten past `super::silent::bound` at `now`, said in a few words - lane-469 owed its fix-up 320 minutes on 2026-12-14
/// and its stall line named the batch alone, its builder hung since ~04:10Z on a DNS outage. With no `HOME` no transcript is found,
/// so silence counts from the dispatch.
#[must_use]
pub fn silent_said(lane: (&[Value], &[Batch]), proc: &Path, now: f64) -> Vec<String> {
    // GUARD_EDIT_OK: feature 477 T515 - HOME read as text, an unset one finding no transcript
    let home = crate::env::var("HOME");
    let bound = super::silent::bound(&crate::env::opt);
    super::silent::silent(lane, proc, Path::new(&home), now, bound)
        .iter()
        .map(|s| s.said(now))
        .collect()
}

/// The stall standing in the lane under `common` at `now`, the ceiling `bound`: [`quiet`], then [`standing`].
#[must_use]
pub fn stall(common: &Path, now: f64, bound: f64) -> Option<Stall> {
    stall_in(&super::Reading::new(common.to_path_buf()), now, bound)
}

/// [`stall`] asked of the reading `r` (470 T141): the lane read only where main stood still past the ceiling.
#[must_use]
/// PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running` - The coordinating session never ends a turn with work owed and nothing set to wake it
pub fn stall_in(r: &super::Reading, now: f64, bound: f64) -> Option<Stall> {
    standing_in(r, &quiet(r.common(), now, bound)?, now)
}

#[cfg(test)]
mod tests;
