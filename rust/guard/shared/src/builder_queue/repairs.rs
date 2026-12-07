//! THE LANE'S REPAIR ENTRIES, OFFERED FIRST (feature 461 T16, plan D7; data-model.md, "A repair entry"; closes 451 T308's "repaired by
//! whoever is cheapest"): a change the lane ejects is a line of `l7r-lane/repairs.jsonl` in the git common directory (the lane's
//! `repairs.rs` its one writer, T15), and here it becomes the next dispatch - `make builder-next`, `make queue`, `make builder-done`'s
//! next-dispatch line and the pool-idle Stop guard name an open entry where the scheduling policy ranks it (`policy::ranked`, 461
//! T82: by its own task's class and feature, first within its feature; the knob `LANE_REPAIR_FIRST` that put it before every queue
//! entry is retired, FR-011: no words of the GM's set it), with the command whose brief a FRESH builder needs: `make
//! builder-brief ... REPAIR=<id>`, which names the gate's output (the attempt file) and the change to repair - for an arbiter's
//! repair (`why` `arbiter`, T18), whose `attempt` is its trigger, the ruling's row and the two red attempts ([`Repair::read`], 461
//! T67). The guard cannot reach
//! the lane crate (the lane builds on `l7r_shared`, so the other way is a cycle): the three files are read here, by their names.
//!
//! OPEN, the first that holds decides (each the entry's id `r<n>`):
//! 1. NOT YET EJECTED - no `eject` line of `l7r-lane/lane.jsonl` carries the id: the runner files the entry before its `eject` lines,
//!    and a runner killed between them resumes what the log has not ejected, which may land a change the entry lists (461 T15's
//!    Decision 7). So an entry is offered only once an `eject` line names it, and ITS CHANGES ARE THOSE LINES' `change`s, never the
//!    entry's `ejected` alone; its tasks are those changes' done lines' tasks (the entry's `tasks` where no done line names one).
//! 2. ANSWERED - a `done` line of the pool's log names it in `repair_of` (`make builder-done` copies it from the `brief` line that
//!    `make builder-brief REPAIR=` wrote): built; or a `moot` line does (`make repair-moot`, 464 T97): its change already on main.
//!    An entry a later ejection JOINED (468 T200, [`unanswered`]) is answered task by task: a done line answers the tasks it names,
//!    and the entry stays open, its tasks the ones left.
//! 3. SUPERSEDED - a hand-in (a `done` line with `"handed_in": true`) of its feature sharing one of its tasks, later than its
//!    changes' own hand-ins (their done lines; the last `eject` line where none names them), so one made while the batch was still
//!    open, before the eject, counts (461 T26, plan D14: the later hand-in waits for the open batch, then supersedes the ejected
//!    one; asked against the eject alone, the entry stayed open, offered to a fresh builder beside the work that replaced it): data-model.md's "the earlier one's repair entry then read as closed (`superseded`)", the work handed in again
//!    by a builder briefed without `REPAIR=`.
//! 4. LANDED - every one of its tasks ticked on `origin/main` as the clone last fetched it (461 T79: 462 T278 landed by hand from its
//!    closing half while its first hand-in's batch ran, its first pass refused `T278 is already ticked`, and the lane ejected it as
//!    repair r2 - an entry with nothing to repair, offered first to every free builder). Never of an arbiter's entry (`why`
//!    `arbiter`, T18): its ruling may ask a repair of the process, not of the task's code, which a tick does not answer (461 T79's
//!    plan review). Asked last, of the entries 1-3 leave open alone, so a Stop that reads no open entry runs no git: one `ls-tree`
//!    and a `show` a tasks file a feature (2026-11-28, an entry of 462: three git calls).
//!
//! A BATCH'S FIX-UP ENTRY (kind `fixup`, 461 T120 and T155; [`fixup`]) is never ejected - its batch waits whole - so rules 1, 3 and
//! 4 do not read it (rule 3 would close it at once: with no `eject` line every hand-in of the batch's own tasks is "later"). It is
//! open while no done line answers it (rule 2), its batch reads `awaiting its fix-up` (`lane_log::BatchState::Fixing`) and the
//! batch's ref still stands at its `fixup` line's `base` - no fix-up commit moved onto it yet. Its tasks are the entry's, as the
//! lane filed them (`<feature>:<task>` in a batch of several features), and they hold its builder's tree: a DECISION of T155, the
//! entry briefed as filed, as every repair is. One git read, asked only of a batch in that state.
//!
//! A RED ALONE BATCH'S ENTRY (465 T03, [`alone`]) - `why` `review`, `red` or `push` of a batch of develop's own commits - is filed
//! with no `eject` line too, and is open by its own rule there.
//!
//! THE STAGED SETTING'S `why` `main` AND `why` `hold` ENTRIES (464 T03, T07; [`staged`]) are filed with no `eject` line - nothing is
//! ejected - so rule 1 does not read them: each is open by its own rule there.
//!
//! The lane's own `log::repairs_open` (`make lane`'s status) lists these same entries by id (461 T65); this offers.
//!
//! Of the open ones, [`offer`] passes over these with a line, and the rest are READY:
//! - IN FLIGHT - a pool tree is held for one of its tasks: a handout would hand that tree back to whoever holds it, and a repair is
//!   a fresh builder's;
//! - NOT A BRIEF'S KIND - a kind `make builder-brief` does not take: never offered as a command that refuses. An `integrate` entry
//!   (T19, a push failed twice; T25, a carry stopped in conflict or failed) is briefed as a `fix` ([`Repair::brief_kind`], 461 T95),
//!   read first from its push's output or its carry's log with its conflicting files ([`Repair::read`]), its handout leaving the
//!   conflict in the tree for its builder (`builder_brief.rs`).
//! - WAITING - a `with` entry whose revert is not on `develop` yet, an unmerged snapshot behind an open taking ([`staged::waits`]);
//! - HELD, SET ASIDE OR WAITING ON A TOOLING FIX - `make pool-hold TASKS=r<n>`, a remembered `SCHED_OK` while the entry is
//!   unchanged, or a round-arbiter tooling fix open on `origin/main` in its feature ([`set_aside`], 468 T163);
//! - ITS APPLY EMPTY - at `staged`, every ejected change already on `staging`, so its handout would apply nothing
//!   ([`staged::empty_apply`], 468 T53): named with the `make repair-moot` that closes it.
//!
//! A missing file is no entry, read for nothing: the Stop guard asks this on every turn's end.
// GUARD_EDIT_OK: feature 461 T16 - a new operation, the lane's repair entries offered first by the builders' queue and the pool-idle guard

use std::path::Path;

use serde_json::Value;

use crate::builder_pool::Tree;

/// The repairs' file, in the lane's directory (`l7r_gate_lane::repairs::FILE`).
pub const FILE: &str = "repairs.jsonl";
/// The steps a red unit's last word names, whose other words are crate directories (the lane's `attribute.rs`, whose list gained
/// `format` with 461 T120: a copy, since this crate cannot build on the lane's).
const STEPS: [&str; 6] = [
    "test",
    "lint",
    "cover-build",
    "cover-run",
    "build",
    "format",
];
/// The kind of a change the lane could not bring onto main whole - its push failed twice (T19), its carry stopped (T25).
pub const INTEGRATE: &str = "integrate";
/// The kind of a red batch's one fix-up entry (the lane's `runner/run/fixup.rs`, `KIND`), and its brief's.
pub const FIXUP: &str = crate::builder_brief::FIXUP;
/// The conflicting files an integrate entry's reading names before "+k more, in the log" (a GUESS knob: the brief's 2,000 characters).
const NAMED: usize = 5;

/// One line of an integrate repair's REST (461 T102; the task crate's `builder_done/rest.rs` writes them): the change `sha` applied
/// onto the builder's tree uncommitted and stacked, through `make carry-stacked`. Through make because a builder's Bash call of the
/// gate binary itself (`<exe>/l7r-gate land --carry ...`, the lines' first form) is refused by the make-only guard as `bare-binary`
/// (batch lane-23's tier review); here, so the guard's suite pins the very line written (`make_only_hooks/tests.rs`).
#[must_use]
pub fn rest_line(sha: &str) -> String {
    format!("make carry-stacked COMMIT={sha}")
}

/// A repair entry the queue may offer.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Repair {
    /// `r<n>`.
    pub id: String,
    /// The feature's key, `461`, from the entry's spec directory name.
    pub key: String,
    pub tasks: Vec<String>,
    pub kind: String,
    pub batch: String,
    pub why: String,
    pub units: Vec<String>,
    /// The attempt file, the gate's output - but for `why` `arbiter` (T18's `file_ruled`), the trigger its ruling answers.
    pub attempt: String,
    /// The ejected done commits, full shas, as the `eject` lines name them.
    pub changes: Vec<String>,
    /// For `why` `arbiter` (461 T67): its ruling's row, `specs/<spec>/arbiter.jsonl line <n>` under `clone` (the file alone where
    /// no row holds the trigger), and the batch `stop` line's two attempt files; empty for any other.
    pub ruling: String,
    pub attempts: Vec<String>,
    /// The clone, where the ruling is recorded uncommitted (a pool tree has no copy of it).
    pub clone: String,
    /// For a batch's fix-up (kind `fixup`, 461 T155): the batch as carried, the commit its `fixup` line names, and the ref it is
    /// kept at, `refs/l7r/batch/<id>` - where its builder's tree is handed out and its one commit goes; empty for any other.
    pub base: String,
    pub at: String,
    /// For a `why` `main` conflict the taking of main filed (464 T03, `staged.rs`): that tip of main; empty for any other.
    pub main: String,
    /// For a `why` `main` entry the lane's `unmerged` filed (464 T51, `staged.rs`): develop's snapshot that did not merge clean with
    /// [`Repair::main`]; empty for any other.
    pub snapshot: String,
    /// For a `why` `with` entry (464 T03): the revert that ejected its failing change, which must be on `develop` before it is
    /// ready; empty for any other.
    pub revert: String,
    /// For a batch's fix-up owed by a first-pass refusal (462 T627): the refusing rows whole, one a line, which its units cut;
    /// empty for any other.
    pub refused: String,
    /// For a batch's fix-up (468 T60): the superseded fix-ups the lane folded into it, each with the commit its builder takes
    /// first; empty for any other.
    pub folded: Vec<folded::Folded>,
    /// For a batch's fix-up (468 T73): the lane's lint head start, clippy's machine fixes and the format of its red crates committed
    /// on the batch as carried, which its builder takes first; none for any other.
    pub linted: Option<linted::Linted>,
}

/// A fix-up entry's key holding its first-pass rows whole ([`Repair::refused`], 462 T627).
pub const REFUSED: &str = "refused";

impl Repair {
    /// As a reader names it: `461 T13 (repair r3)`.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{} {} (repair {})", self.key, self.tasks.join(","), self.id)
    }

    /// The crate directories its red units name (`<dir> [<dir> ...] [(+<k> more)] <step>`); none for a suite, a row or a conflict.
    #[must_use]
    pub fn crates(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        // an arbiter's units are its ruling's words (`continue: fix the test`), and an integrate entry's its conflicting files, its
        // carry's stop lines or its push line (461 T95) - never red units, whatever their last word
        // ... save a red merge that took main (464 T03), a red alone batch's gate (465 T03) and a red of develop's own (468 T156),
        // whose units are the gate's red units
        let red_main = (self.why == "main" && self.main.is_empty())
            || (self.alone() && self.why == "red")
            || self.why == staged::WHY_DEVELOP
            // GUARD_EDIT_OK: feature 477 T79 - the hand-ins' red behind a red merge, its units the gate's red units
            || self.why == staged::WHY_HAND_INS;
        let units = if self.why == "arbiter" || (self.kind == INTEGRATE && !red_main) {
            &[][..]
        } else {
            &self.units[..]
        };
        for u in units {
            let words: Vec<&str> = u.split_whitespace().collect();
            // an empty unit and a unit whose last word is no step (a suite, a row) name no crate alike
            let Some((_, dirs)) = words.split_last().filter(|(s, _)| STEPS.contains(s)) else {
                continue;
            };
            for d in dirs.iter().take_while(|d| !d.starts_with('(')) {
                // a file the cover step lists (`<crate>/src/<file> cover-run`, lines no test reaches) names its crate by the path
                // before `/src/` (461 T155: its path went into `CRATE=` whole, a crate no check knows)
                let d = d.split_once("/src/").map_or(*d, |(c, _)| c);
                if !out.iter().any(|o| o == d) {
                    out.push(d.to_owned());
                }
            }
        }
        out
    }

    /// What its fresh builder reads first, as the brief and the offer name it: the gate's output, or for an arbiter's repair the
    /// ruling's row and the two red attempts (its `attempt` is the trigger, no file).
    #[must_use]
    pub fn read(&self) -> String {
        if self.kind == INTEGRATE {
            return self.integrate_read();
        }
        if self.why != "arbiter" {
            return format!("the gate's output {}", self.attempt);
        }
        // the paths under the clone named from it, and an attempt in the first's directory by its file name: the brief's block
        // stays under the prefix guard's 2,000 characters (2,039 with three whole paths, 2026-11-27)
        let root = format!("{}/", self.clone);
        let dir = |p: &str| Path::new(p).parent().map(Path::to_path_buf);
        let first = self
            .attempts
            .first()
            .map(String::as_str)
            .unwrap_or_default();
        let named: Vec<&str> = self
            .attempts
            .iter()
            .enumerate()
            .map(|(i, a)| match Path::new(a).file_name() {
                Some(f) if i > 0 && dir(a) == dir(first) => f.to_str().unwrap_or(a),
                _ => a.strip_prefix(&root).unwrap_or(a),
            })
            .collect();
        format!(
            "the ruling of {} and the red attempts, in {}: {}, {}",
            self.attempt,
            self.clone,
            self.ruling,
            named.join(" ")
        )
    }

    /// The kind its brief takes (461 T95): an `integrate` entry's builder is a fix's - it brings the change onto main and makes it
    /// green there - and `integrate` is no kind of `KINDS`, which the guard, the queue and the hand-in read; any other, its own.
    #[must_use]
    pub fn brief_kind(&self) -> &str {
        if self.kind == INTEGRATE {
            "fix"
        } else {
            &self.kind
        }
    }

    /// An integrate entry's reading (461 T95): its `attempt` is the push's output (`why` `push`, T19) or the carry's own log (T25),
    /// and a conflict's `units` its conflicting files, the first `NAMED` of them - the rest in the log, so the brief stays under the
    /// prefix guard's 2,000 characters however many conflict.
    fn integrate_read(&self) -> String {
        // 465 T03: a red alone batch's entry, read from its review's findings or its gate's output
        if self.alone() {
            return alone::read(self);
        }
        if self.why == "push" {
            return format!("the push's output {}", self.attempt);
        }
        // 464 T07: a hold is read from the first pass that held it, with its rows and the commands they name (the first `NAMED`)
        if self.why == staged::WHY_HOLD {
            let shown = self.units.iter().take(NAMED).cloned().collect::<Vec<_>>();
            let held = if shown.is_empty() {
                String::new()
            } else {
                format!("; held by: {}", shown.join("; "))
            };
            return format!("the first pass's output {}{held}", self.attempt);
        }
        // 464 T03: a red merge that took main is read from the gate's output; a taking's conflict from its merge, a revert that
        // cannot be made from its revert, each with its stopping paths as a carry's conflict is
        let log = match self.why.as_str() {
            "main" if self.main.is_empty() => return format!("the gate's output {}", self.attempt),
            // 468 T156: a red of develop's own, read from the snapshot's output as a red merge's is
            // 477 T79: the hand-ins' red behind a red merge of main, read from the snapshot's output too
            staged::WHY_DEVELOP | staged::WHY_HAND_INS => {
                return format!("the gate's output {}", self.attempt)
            }
            // 468 T157: a spent fix-up's stopping findings, read from the findings log by their units
            staged::WHY_SPENT => {
                return format!(
                    "the tier review's findings in {}: {}",
                    self.attempt,
                    self.units.join("; ")
                )
            }
            // GUARD_EDIT_OK: feature 477 T29 - an ended batch's stopped carry, read from its kept ref with why it stopped
            staged::WHY_ENDED => {
                let picked = self.changes.first().map_or("", |c| c.get(..10).unwrap_or(c));
                return format!(
                    "the ended batch's fix-up kept at {} ({picked}): {}",
                    self.attempt,
                    self.units.join("; ")
                );
            }
            // 464 T51: develop's snapshot that did not merge clean with main - the lane's tree keeps no conflict, so it is redone
            "main" if !self.snapshot.is_empty() => format!(
                "the merge of origin/main {} into develop's snapshot {}, which did not end clean (no conflict is kept: merge them again in your tree)",
                self.main.get(..10).unwrap_or(&self.main),
                self.snapshot.get(..10).unwrap_or(&self.snapshot)
            ),
            "main" => format!("the merge {}", self.attempt),
            "revert" => format!("the revert {}", self.attempt),
            _ => format!("the carry's log {}", self.attempt),
        };
        if !["conflict", "main", "revert", "with"].contains(&self.why.as_str())
            || self.units.is_empty()
        {
            return log;
        }
        let shown = self.units.iter().take(NAMED).cloned().collect::<Vec<_>>();
        let more = self.units.len().saturating_sub(NAMED);
        let rest = if more == 0 {
            String::new()
        } else {
            format!(" (+{more} more, in the log)")
        };
        format!("{log}; in conflict: {}{rest}", shown.join(" "))
    }

    /// Whether it is a red alone batch's entry (465 T03, [`alone`]): an integrate entry held under `main` whose `why` is a review's,
    /// a gate's or a push's - T19's push entries are held under their own feature.
    #[must_use]
    pub fn alone(&self) -> bool {
        self.kind == INTEGRATE
            && self.key == staged::MAIN_KEY
            && alone::WHYS.contains(&self.why.as_str())
    }

    /// The command that briefs its fresh builder: one held under `main` (no feature of its own) by `REPAIR=` alone, its task,
    /// feature and kind read from the entry (477 T108, the round arbiter's ruling ask:r329-unbriefable).
    #[must_use]
    pub fn command(&self) -> String {
        let crates = self.crates();
        let named = if crates.is_empty() {
            String::new()
        } else {
            format!(" CRATE=\"{}\"", crates.join(" "))
        };
        if self.key == staged::MAIN_KEY {
            return format!("make builder-brief{named} REPAIR={}", self.id);
        }
        format!(
            "make builder-brief T={} F={} KIND={}{named} REPAIR={}",
            self.tasks.join(","),
            self.key,
            self.brief_kind(),
            self.id
        )
    }

    // GUARD_EDIT_OK: feature 470 T158 - a repair's state, which a remembered SCHED_OK stands over (468 T163, in sched-pass.json)
    /// Its state as a `SCHED_OK` remembers it (468 T163, `crate::sched_pass`): its command and its ejected changes - an entry read
    /// otherwise since (another attempt, another change) is a new decision.
    #[must_use]
    pub fn state(&self) -> String {
        format!("{} {}", self.command(), self.changes.join(" "))
    }
}

/// What the repair entries offer.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Offer {
    /// The open entries a fresh builder can take now, in the order filed.
    pub ready: Vec<Repair>,
    /// Each open entry passed over, with why.
    pub passed: Vec<(Repair, String)>,
}

/// A JSON-lines file's objects: none for a missing file, a torn line skipped.
fn lines(file: &Path) -> Vec<Value> {
    crate::lane_log::lines_of(file)
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

/// A done line's feature key and tasks.
fn done_of(l: &Value) -> Option<(&str, Vec<String>)> {
    let (feature, tasks) = l["detail"].as_str()?.split_once(' ')?;
    Some((feature, tasks.split(',').map(str::to_owned).collect()))
}

/// An arbiter's repair's reading (461 T67): its ruling's row in the clone's `specs/<feature>/arbiter.jsonl` - the last row holding
/// `trigger`, as `checks::arbiter::rulings_of` reads it, named by its line (the file alone where none holds it) - and the attempt
/// files of the batch's `stop` line for that trigger (T18's `trip` writes them space-joined), set on `r`.
fn ruled(r: &mut Repair, common: &Path, lane: &[Value], feature: &str) {
    // the coordinator's tree, where the ruling is recorded (463 T010): today's clone, in the new layout the registry's entry
    let clone = crate::layout::Layout::from_common(common).coordinator();
    let file = format!("specs/{feature}/arbiter.jsonl");
    let text = std::fs::read_to_string(clone.join(&file)).unwrap_or_default();
    let trigger = Some(r.attempt.as_str());
    let row = crate::checks::reply::py_lines(&text).iter().rposition(|l| {
        serde_json::from_str::<Value>(l).is_ok_and(|v| {
            v.get("trigger")
                .map(crate::checks::arbiter::py_text)
                .as_deref()
                == trigger
        })
    });
    r.ruling = row.map_or(file.clone(), |i| format!("{file} line {}", i + 1));
    r.clone = clone.display().to_string();
    r.attempts = lane
        .iter()
        .find(|l| {
            l["event"] == "stop"
                && l["why"] == "arbiter"
                && l["batch"] == r.batch.as_str()
                && l["trigger"] == r.attempt.as_str()
        })
        .and_then(|l| l["attempts"].as_str())
        .unwrap_or_default()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
}

/// A BATCH'S FIX-UP ENTRY `e`, where it is open (the module's doc): unanswered, its batch awaiting its fix-up, the batch's ref
/// still at the `fixup` line's base. Its changes are the batch's as carried.
/// `batches` are the lane's lines by their batch, in the log's order ([`by_batch`]).
// GUARD_EDIT_OK: feature 470 T135 - a fix-up's batch read from the lines gathered by batch once, not a pass of the lane an entry
fn fixup(
    common: &Path,
    e: &Value,
    lane: &[Value],
    batches: &std::collections::BTreeMap<&str, Vec<&Value>>,
    dones: &[&Value],
) -> Option<Repair> {
    let id = e["repair"].as_str().filter(|i| !i.is_empty())?;
    let batch = e["batch"].as_str()?;
    let own: Vec<Value> = batches
        .get(batch)
        .into_iter()
        .flatten()
        .map(|l| (*l).clone())
        .collect();
    if crate::lane_log::state_of(&own) != crate::lane_log::BatchState::Fixing {
        return None;
    }
    let asking = |l: &&Value| l["event"] == FIXUP && l["repair"] == id;
    let ask = own.iter().rev().find(asking)?;
    let (base, at) = (ask["base"].as_str()?, ask["ref"].as_str()?);
    // a done line answers the ask whose base its commit is not: a fix-up owed again on its own commit (468 T40, the lane's
    // `fixup/late.rs`) stays open though that commit's done line names the entry
    if dones
        .iter()
        .any(|d| d["repair_of"] == id && d["commit"] != base)
    {
        return None;
    }
    // its start retried (462 T647)
    let tip = crate::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(common)
            .args(["rev-parse", "-q", "--verify", at]),
    )
    .ok()?;
    if String::from_utf8_lossy(&tip.stdout).trim() != base {
        return None;
    }
    let feature = e["feature"].as_str().unwrap_or_default();
    let text = |k: &str| e[k].as_str().unwrap_or_default().to_owned();
    Some(Repair {
        id: id.to_owned(),
        key: feature.chars().take_while(char::is_ascii_digit).collect(),
        tasks: strings(&e["tasks"]),
        kind: FIXUP.to_owned(),
        batch: batch.to_owned(),
        why: text("why"),
        units: strings(&e["units"]),
        attempt: text("attempt"),
        changes: strings(&ask["carried"]),
        base: base.to_owned(),
        at: at.to_owned(),
        refused: text(REFUSED),
        folded: folded::into(common, lane, id),
        linted: linted::of(common, lane, id),
        ..Repair::default()
    })
}

/// The tasks an entry's ejected `changes` hand in, by their done lines, once each in order; the entry's own `tasks` where no done
/// line names them (moved out of `open` at clippy's 100-line bar, 2026-11-29). A change whose done line is of a feature other than
/// the entry's, `key`, names its tasks `<feature>:<task>` (464 T111): the entry is filed under its first change's feature, and a bare
/// id there named another feature's task as this one's (T90's case: 462 T621 and 464 T82, briefed `T=T621,T82 F=462`).
fn tasks_of(changes: &[String], dones: &[&Value], e: &Value, key: &str) -> Vec<String> {
    let mut tasks: Vec<String> = Vec::new();
    for c in changes {
        let Some((feature, named)) = dones
            .iter()
            .find(|d| d["commit"] == c.as_str())
            .and_then(|d| done_of(d))
        else {
            continue;
        };
        let feature = key_of(feature);
        for t in named {
            let t = if feature == key {
                t
            } else {
                format!("{feature}:{t}")
            };
            if !tasks.contains(&t) {
                tasks.push(t);
            }
        }
    }
    if tasks.is_empty() {
        tasks = strings(&e["tasks"]);
    }
    tasks
}

// GUARD_EDIT_OK: feature 468 T200 - one hand-in a task of a joined promotion repair
/// ONE HAND-IN A TASK (468 T200; the GM 2026-12-05, `docs/process-decisions.md`, "One repair builder for promotion's ejected
/// commits"): the tasks of entry `id` (under `key`) no hand-in answers - none where it is answered whole. A done line naming it in
/// `repair_of` answers the tasks its own detail names; a `moot` line, a done line naming no task, or one naming none of the
/// entry's tasks answers it whole (the last as before T200: check-1211 found a hand-in under another task id). WHY: the
/// correctness tier's later ejection JOINS the open repair (the lane's `snapshot/red.rs`), so an entry's tasks can grow after its
/// builder was briefed; that builder's hand-in answers what it was briefed for and the entry stays open for the rest, never closed
/// over a change no one repaired. An entry that never grew is answered whole by its one hand-in, as before: its brief's `T=` is
/// its tasks.
/// `answers` are the done and moot lines naming the entry in `repair_of`, in the log's order (470 T135: gathered once by
/// [`by_repair`], not a pass of the pool's log an entry).
fn unanswered(tasks: Vec<String>, answers: &[&Value], key: &str) -> Option<Vec<String>> {
    if answers.is_empty() {
        return Some(tasks);
    }
    let named: Vec<(&str, Vec<String>)> = answers
        .iter()
        .filter(|d| d["event"] == "done")
        .filter_map(|d| done_of(d))
        .collect();
    let hits = |(f, ts): &(&str, Vec<String>)| ts.iter().any(|x| names(&tasks, key, f, x));
    // a hand-in naming none of the entry's tasks answers it whole, as before 468 T200 (check-1211): never an entry left open for good
    if named.len() < answers.len() || !named.iter().all(hits) {
        return None;
    }
    let left: Vec<String> = tasks
        .iter()
        .filter(|t| {
            !named
                .iter()
                .any(|(f, ts)| ts.iter().any(|x| names(std::slice::from_ref(t), key, f, x)))
        })
        .cloned()
        .collect();
    (!left.is_empty()).then_some(left)
}

// GUARD_EDIT_OK: feature 470 T135 - the lines answering each repair gathered in one pass
/// The lines of `dones` answering each repair (their `repair_of`), in the log's order, gathered in one pass (470 T135).
fn by_repair<'a>(dones: &[&'a Value]) -> std::collections::BTreeMap<&'a str, Vec<&'a Value>> {
    let mut by: std::collections::BTreeMap<&str, Vec<&Value>> = std::collections::BTreeMap::new();
    for d in dones {
        if let Some(r) = d["repair_of"].as_str() {
            by.entry(r).or_default().push(d);
        }
    }
    by
}

/// The lane's lines by their `batch`, in the log's order, gathered in one pass (470 T135: [`fixup`] read the whole lane an entry).
fn by_batch(lane: &[Value]) -> std::collections::BTreeMap<&str, Vec<&Value>> {
    let mut by: std::collections::BTreeMap<&str, Vec<&Value>> = std::collections::BTreeMap::new();
    for l in lane {
        if let Some(b) = l["batch"].as_str() {
            by.entry(b).or_default().push(l);
        }
    }
    by
}

/// A feature's key, the digits its spec directory or `F=` opens with: `464` of `464-develop-to-main-tier`.
fn key_of(feature: &str) -> String {
    feature.chars().take_while(char::is_ascii_digit).collect()
}

/// Whether task `t` of the feature `feature` is one of an entry's `tasks` under the entry's `key` (464 T111): a bare id of the
/// entry's feature, `<feature>:<task>` of another.
fn names(tasks: &[String], key: &str, feature: &str, t: &str) -> bool {
    let feature = key_of(feature);
    if feature == key {
        tasks.iter().any(|x| x == t)
    } else {
        tasks.iter().any(|x| *x == format!("{feature}:{t}"))
    }
}

/// Each repair's `eject` lines of the lane's log `lane`, in the log's order, gathered in one pass, not a scan of the log an entry
/// (470 T95).
fn ejects_by_repair(lane: &[Value]) -> std::collections::BTreeMap<&str, Vec<&Value>> {
    let mut ejects_of: std::collections::BTreeMap<&str, Vec<&Value>> =
        std::collections::BTreeMap::new();
    for l in lane.iter().filter(|l| l["event"] == "eject") {
        if let Some(r) = l["repair"].as_str() {
            ejects_of.entry(r).or_default().push(l);
        }
    }
    ejects_of
}

/// The open repair entries under the git common directory `common`, every one: ejected, unanswered and not superseded (the
/// module's 1-3), in the order filed.
#[must_use]
pub fn open(common: &Path) -> Vec<Repair> {
    open_with(
        common,
        &mut crate::speckit::tasks::TextsAt::new(common, "origin/main"),
    )
}

/// [`open`], rule 4 reading `origin/main`'s tasks from `ticks` (a reader of that rev under the same repository): `make lane`'s, whose
/// own landed reading has already read most of the features this asks (470 T97: one `ls-tree` and the `cat-file`s a feature each
/// asked twice, 2026-12-04).
#[must_use]
pub fn open_with(common: &Path, ticks: &mut crate::speckit::tasks::TextsAt) -> Vec<Repair> {
    let dir = common.join(crate::lane_wake::DIR);
    let entries = lines(&dir.join(FILE));
    if entries.is_empty() {
        return Vec::new();
    }
    let lane = lines(&dir.join(crate::lane_wake::FILE));
    let pool = lines(&common.join(super::LOG));
    open_in(common, ticks, entries, &lane, &pool)
}

// GUARD_EDIT_OK: feature 470 T135 - the repairs read over a ranking's own parsed logs
// GUARD_EDIT_OK: feature 468 T234 (r267) - open_in's own empty check removed, unreachable: both callers answer no entries first
/// [`open_with`] over the repair `entries` (never empty: each caller answers none before it reads a log), the lane's log `lane` and the pool's log `pool` as the caller parsed
/// them: a ranking's [`super::facts::Reads`] (470 T135: the offer parsed both again, twice the lane's).
fn open_in(
    common: &Path,
    ticks: &mut crate::speckit::tasks::TextsAt,
    entries: Vec<Value>,
    lane: &[Value],
    pool: &[Value],
) -> Vec<Repair> {
    // GUARD_EDIT_OK: feature 468 T234 (r267) - no empty check here: both callers make it before they read the logs
    // a `moot` line (464 T97, `make repair-moot`) answers its entry as a done line's `repair_of` does, every kind alike (rule 2)
    let dones: Vec<&Value> = pool
        .iter()
        .filter(|l| l["event"] == "done" || l["event"] == crate::lane_log::MOOT)
        .collect();
    let answers_of = by_repair(&dones);
    // 472 T13: every commit the entries below ask of a branch, answered in one read a branch
    let mut asks = Vec::new();
    for e in &entries {
        staged::asks(e, lane, &|id| answers_of.contains_key(id), &mut asks);
        if alone::is(e, lane) && !dones.iter().any(|d| d["repair_of"] == e["repair"]) {
            asks.extend(alone::ask(e, lane));
        }
    }
    let known = staged::Ancestry::of(common, &asks);
    let mut out = Vec::new();
    let ejects_of = ejects_by_repair(lane);
    let batches = by_batch(lane);
    for e in entries {
        if e["kind"] == FIXUP {
            out.extend(fixup(common, &e, lane, &batches, &dones));
            continue;
        }
        // a `why` `main` entry is filed with no eject line and no task (464 T03, `staged.rs`)
        if staged::is_main(&e) {
            out.extend(staged::main_open(&known, &e, lane, &dones));
            continue;
        }
        // a red alone batch's entry is filed with no eject line: nothing is ejected (465 T03, `alone.rs`)
        if alone::is(&e, lane) {
            out.extend(alone::open(&known, &e, lane, &dones));
            continue;
        }
        // a `why` `hold` entry is filed with no eject line by design (464 T07, `staged.rs`)
        if staged::is_hold(&e) {
            out.extend(staged::hold_open(&known, &e, &dones));
            continue;
        }
        let id = e["repair"].as_str().unwrap_or_default();
        let ejects: Vec<&Value> = ejects_of.get(id).cloned().unwrap_or_default();
        let changes: Vec<String> = ejects
            .iter()
            .filter_map(|l| l["change"].as_str().map(str::to_owned))
            .collect();
        if id.is_empty() || changes.is_empty() {
            continue;
        }
        let feature = e["feature"].as_str().unwrap_or_default();
        let key = key_of(feature);
        // GUARD_EDIT_OK: feature 468 T200 - a joined entry answered task by task, the tasks its hand-ins left its tasks now
        let answers = answers_of.get(id).map_or(&[][..], Vec::as_slice);
        let Some(tasks) = unanswered(tasks_of(&changes, &dones, &e, &key), answers, &key) else {
            continue;
        };
        // later than the ejected changes' own hand-ins, else than the last `eject` line where no done line names them (461 T26, D14):
        // a hand-in of the task made while the batch was still open, before the eject, supersedes it as one made after does
        let own = changes
            .iter()
            .filter_map(|c| dones.iter().find(|d| d["commit"] == c.as_str()))
            .filter_map(|d| d["utc"].as_str())
            .max();
        let last = own.or_else(|| ejects.iter().filter_map(|l| l["utc"].as_str()).max());
        let later = |d: &&&Value| {
            d["handed_in"] == true
                && d["utc"].as_str() > last
                && !d["commit"]
                    .as_str()
                    .is_some_and(|c| changes.iter().any(|x| x == c))
                && done_of(d).is_some_and(|(f, ts)| ts.iter().any(|t| names(&tasks, &key, f, t)))
        };
        if dones.iter().any(|d| later(&d)) {
            continue;
        }
        // 4. LANDED (461 T79): every task ticked on `origin/main`, asked only of an entry rules 1-3 left open and no arbiter's, one
        // git read a feature; a `<feature>:<task>` (464 T111) asked of its own feature's tasks
        if e["why"] != "arbiter" && landed(ticks, &tasks, &key) {
            continue;
        }
        // 468 T54 (r121, 2026-12-02): a TASKLESS entry - its change a session's hand carry, no done line naming it, the entry naming
        // no task - is held as a `why` `main` entry is (`staged.rs`), its id its task and `main` its feature: its command printed
        // `T= F=`, which cannot run, so every handout passed it on SCHED_OK
        // 477 T108, T109 (r329): ...and any with no feature, its tasks a `main` repair's hand-in's - `F=` empty, no brief took it
        let (key, tasks) = if key.is_empty() {
            (staged::MAIN_KEY.to_owned(), vec![id.to_owned()])
        } else {
            (key, tasks)
        };
        let text = |k: &str| e[k].as_str().unwrap_or_default().to_owned();
        let mut r = Repair {
            id: id.to_owned(),
            tasks,
            kind: e["kind"].as_str().unwrap_or("fix").to_owned(),
            batch: text("batch"),
            why: text("why"),
            units: strings(&e["units"]),
            attempt: text("attempt"),
            changes,
            key,
            ..Repair::default()
        };
        if r.why == "arbiter" {
            ruled(&mut r, common, lane, feature);
        }
        r.revert = staged::revert_of(&r, lane);
        out.push(r);
    }
    out
}

/// Whether every one of `tasks` (a bare id of the feature `key`, or `<feature>:<task>`) is ticked on `origin/main` - [`open`]'s rule
/// 4, each feature's tasks text read once into `ticks` (out of [`open`] for its length, 468 T65). No task is not landed.
fn landed(ticks: &mut crate::speckit::tasks::TextsAt, tasks: &[String], key: &str) -> bool {
    !tasks.is_empty()
        && tasks.iter().all(|t| {
            let (k, id) = t.split_once(':').unwrap_or((key, t.as_str()));
            crate::speckit::tasks::archived(ticks.get(k), id)
        })
}

/// The open entries sorted into what a fresh builder can take and what is passed over (the module's last two), `held` the pool's
/// held trees.
#[must_use]
pub fn offer(common: &Path, held: &[Tree]) -> Offer {
    offer_in(held, &crate::lane_wake::Reading::new(common.to_path_buf()))
}

// GUARD_EDIT_OK: feature 470 T135 - the offer over a ranking's own parsed logs
// GUARD_EDIT_OK: feature 470 T149 - the offer over the reading's open repairs, which the runners' count built already
/// [`offer`] over the reading `read` a ranking shares ([`super::facts::Reads`], 470 T135): its logs, and since 470 T149 its open
/// repairs ([`open_read`]), which the Stop's count of the runners' trees has built already.
#[must_use]
pub(super) fn offer_in(held: &[Tree], read: &crate::lane_wake::Reading) -> Offer {
    let mut o = Offer::default();
    let (common, lane) = (read.common(), read.lane());
    let open = open_read(read).to_vec();
    // 472 T13: each `with` entry's revert asked of `develop` in one read
    let asks: Vec<_> = open.iter().filter_map(staged::waits_ask).collect();
    let known = staged::Ancestry::of(common, &asks);
    // GUARD_EDIT_OK: feature 468 T141 - a repair the lane's runner owns passed over, never handed to the session
    let owned = runner_owned_in(common, lane);
    // GUARD_EDIT_OK: feature 468 T163 - a repair held, set aside by a SCHED_OK or waiting on a tooling fix passed over
    let mut aside = set_aside::Reader::new(common);
    for r in open {
        let owns = owned.iter().find(|(o, _)| *o == r.id).map(|(_, w)| *w);
        let holds = |t: &&Tree| t.feature == r.key && t.tasks.iter().any(|x| r.tasks.contains(x));
        let why = if let Some(t) = held.iter().find(holds) {
            Some(format!(
                "in flight ({} holds {})",
                t.holder(),
                t.tree.display()
            ))
        } else if let Some(w) = owns {
            Some(w.to_owned())
        } else if let Some(w) = aside.why(&r) {
            Some(w)
        } else if crate::builder_brief::KINDS.contains(&r.brief_kind()) {
            // a `with` entry waits on its revert on `develop` (464 T03), an unmerged snapshot on an open taking (477 T136); one whose
            // handout would apply nothing is passed over naming make repair-moot (468 T53)
            staged::waits(&known, &r, open_read(read)).or_else(|| staged::empty_apply(common, &r))
        } else {
            Some(format!(
                "kind {} is no kind make builder-brief takes: brief its builder by hand",
                r.kind
            ))
        };
        match why {
            Some(w) => o.passed.push((r, w)),
            None => o.ready.push(r),
        }
    }
    o
}

// GUARD_EDIT_OK: feature 468 T141 - a repair the lane's runner owns is passed over by the queue and the pool-idle guard
/// Why [`offer`] passes over an entry the lane's runner owns ([`runner_owned`]).
pub const RUNNER_OWNS: &str = "the lane's runner owns it (lane-dispatch=runner): its builder started or due, or its lint head start running - it wakes the session if that builder hands in nothing";

/// THE REPAIRS THE LANE'S RUNNER OWNS under `common` (468 T141): at `lane-dispatch` `runner` (`tiers::runner_dispatches`), each
/// entry whose LAST `owed` line naming it (`repair`) is moved - its builder started by the runner, or due at its gate's end (a
/// deferred fix-up) - so a hand brief would start a second builder for it. A line naming it written unmoved after (the runner's wake:
/// its builder ended with nothing handed in, or its brief refused) gives it back to the session. 468 T238 (f283) adds a third rule:
/// a fix-up whose lint head start the runner is running, from its `fixup` line until a `linted` or `owed` line names it - while the lane's runner lives and until an UNBUILT `owed` line of its batch (468 T248, f285). WHY: on 2026-12-03 pool-idle offered
/// the deferred fix-ups r187 and r188 while the runner was to brief them at their gate's end, and main r198 twice (15:57Z, 15:58Z);
/// its tree held, a started builder was already passed over as in flight, but a deferred one holds no tree yet. None at the
/// session's dispatch, read for nothing.
#[must_use]
pub fn runner_owned(common: &Path) -> Vec<String> {
    runner_owned_why(common)
        .into_iter()
        .map(|(r, _)| r)
        .collect()
}

// GUARD_EDIT_OK: feature 468 T153 - a taking of main's conflict the correctness tier's runner will start is passed over too
/// Why [`offer`] passes over a taking of main's conflict the correctness tier's runner has not owed yet ([`runner_owned_why`]).
pub const RUNNER_DUE: &str = "the correctness tier's runner owns it (lane-dispatch=runner): it starts its builder at its next step, where its taking of main meets this conflict again - it wakes the session if that builder hands in nothing";

/// [`runner_owned`], each id with why ([`RUNNER_OWNS`], [`RUNNER_DUE`]). 468 T153 adds the second rule: a TAKING OF MAIN'S CONFLICT
/// (a `take-main` line naming the entry with its `conflict`) that no `owed` line names yet, while the correctness tier's runner lives
/// (its lock, `lane_wake::CHECK_LOCK`) - that runner owes and starts it at its next step (the lane's `snapshot.rs`, `conflict`), so
/// the entry is its from the filing, not from its `owed` line. WHY: on 2026-12-04 r213 was filed 13:06:29Z by a taking outside that
/// runner, whose next step owed and started it at 13:12:05Z; between them pool-idle named it READY, the session briefed it into b2
/// and the runner's builder came to the same tree. Where that runner does not live no step comes: the entry is the session's.
#[must_use]
pub fn runner_owned_why(common: &Path) -> Vec<(String, &'static str)> {
    runner_owned_read(&crate::lane_wake::Reading::new(common.to_path_buf()))
}

// GUARD_EDIT_OK: feature 470 T135 - the runner's repairs read over the offer's lane log
// GUARD_EDIT_OK: feature 470 T143 - the lane's log parsed only where the runner dispatches, from the caller's one reading
/// [`runner_owned_why`] over the caller's reading `read` (470 T143), its lane's log parsed only where the runner dispatches.
fn runner_owned_read(read: &crate::lane_wake::Reading) -> Vec<(String, &'static str)> {
    let common = read.common();
    if !crate::tiers::runner_dispatches(common) {
        return Vec::new();
    }
    runner_owned_in(common, read.lane())
}

// GUARD_EDIT_OK: feature 468 T248 (f285) - the UNBUILT `owed` line's `why`, read here and written by the lane's runner
/// The `why` of the lane runner's `owed` line for a fix-up owed past its ceiling with no commit (the lane crate's
/// `runner::run::fixup::stuck::UNBUILT`, which is this): it names the batch, never the repair, and gives the batch's head start back
/// to the session ([`runner_owned_in`]).
pub const FIXUP_UNBUILT: &str = "fixup-unbuilt";

/// [`runner_owned_why`] over the lane's log `lane` as the caller parsed it (470 T135).
fn runner_owned_in(common: &Path, lane: &[Value]) -> Vec<(String, &'static str)> {
    if !crate::tiers::runner_dispatches(common) {
        return Vec::new();
    }
    let mut last: std::collections::BTreeMap<&str, bool> = std::collections::BTreeMap::new();
    for l in lane.iter().filter(|l| l["event"] == "owed") {
        if let Some(r) = l["repair"].as_str().filter(|r| !r.is_empty()) {
            last.insert(r, l[crate::lane_wake::agent::MOVED] == true);
        }
    }
    let mut out: Vec<(String, &'static str)> = last
        .iter()
        .filter(|(_, moved)| **moved)
        .map(|(r, _)| ((*r).to_owned(), RUNNER_OWNS))
        .collect();
    // GUARD_EDIT_OK: feature 468 T238 (f283) - a fix-up the runner is making its lint head start for is the runner's from its
    // `fixup` line: no `owed` line names it until the head start ends (its `linted` line), and on 2026-12-05 pool-idle named r264
    // the session's pick in between (fixup 23:48:34Z, briefed into b2 23:50:43Z, linted 23:56:30Z)
    let linted: std::collections::BTreeSet<&str> = lane
        .iter()
        .filter(|l| l["event"] == linted::EVENT)
        .filter_map(|l| l["repair"].as_str())
        .collect();
    // GUARD_EDIT_OK: feature 468 T248 (f285) - and only while the lane's runner lives and until an UNBUILT `owed` line of its batch:
    // a runner dead or stopped (`NOW=1`) mid head start writes neither line naming the repair, and the UNBUILT line names none
    let mut heads: Vec<(&str, &str)> = Vec::new();
    for l in lane {
        if l["event"] == "fixup" {
            if let Some(r) = l["repair"].as_str().filter(|r| !r.is_empty()) {
                heads.push((l["batch"].as_str().unwrap_or_default(), r));
            }
        } else if l["event"] == "owed" && l["why"] == FIXUP_UNBUILT {
            heads.retain(|(b, _)| l["batch"] != *b);
        }
    }
    let mut lane_lives = None;
    for (_, r) in heads {
        if !last.contains_key(r)
            && !linted.contains(r)
            && !out.iter().any(|(o, _)| o == r)
            && *lane_lives.get_or_insert_with(|| crate::lane_wake::runner_lives(common))
        {
            out.push((r.to_owned(), RUNNER_OWNS));
        }
    }
    // the lock asked once, and only where a taking's conflict no owed line names is found
    let mut lives = None;
    for l in lane
        .iter()
        .filter(|l| l["event"] == "take-main" && l.get("conflict").is_some())
    {
        let Some(r) = l["repair"].as_str().filter(|r| !r.is_empty()) else {
            continue;
        };
        if last.contains_key(r) {
            continue;
        }
        if *lives.get_or_insert_with(|| {
            crate::lane_wake::lock_held(common, crate::lane_wake::CHECK_LOCK)
        }) {
            out.push((r.to_owned(), RUNNER_DUE));
        }
    }
    out
}

// GUARD_EDIT_OK: feature 468 T219 - the lane's runners' own builders stand outside the builder count (the GM, 2026-12-05)
/// THE TREES THE LANE'S RUNNERS' OWN BUILDERS HOLD under `common`, of `trees` (468 T219; the GM 2026-12-05: a runner-started fix-up
/// or repair builder is outside the builder count, its start and non-compile work light, its compiles and tests rationed by the
/// build slots and the memory line already): each held tree whose holder is an open repair [`runner_owned`] names - the lane's
/// fix-up builders and the correctness tier's repair builders alike, both writing their `owed` line moved once started. The
/// handout's count and cap, `make builder-next`'s "N of M in flight" and the pool-idle Stop's idle rule pass these over. A repair
/// the runner gives back (its line written unmoved) is the session's again, and its tree counts as any. Matched by holder, never by
/// the tree an `owed` line names: a moved line outlives its repair's hand-in, and the tree it names is handed out again.
#[must_use]
pub fn runner_held<'a>(common: &Path, trees: &'a [Tree]) -> Vec<&'a Tree> {
    runner_held_in(&crate::lane_wake::Reading::new(common.to_path_buf()), trees)
}

// GUARD_EDIT_OK: feature 470 T143 - the runners' trees counted over the Stop's one reading of the lane's and the pool's logs
/// [`runner_held`] over the reading `read` of its git common directory: the pool-idle Stop's, which its full rule, its idle rule
/// and its lane and hold rules share (470 T143: this parsed the lane's log twice and the pool's once a call, 654M of a
/// 913M-instruction Stop on 2026-12-05). The runners' open repairs are kept in the reading, so the idle rule after the full rule
/// asks the repairs and their git reads no second time.
#[must_use]
pub fn runner_held_in<'a>(read: &crate::lane_wake::Reading, trees: &'a [Tree]) -> Vec<&'a Tree> {
    let theirs = read.runners(|| runners_open(read));
    trees
        .iter()
        .filter(|t| {
            !t.free()
                && theirs
                    .iter()
                    .any(|r| t.feature == r.key && t.tasks.iter().any(|x| r.tasks.contains(x)))
        })
        .collect()
}

/// The open repairs the lane's runners own ([`runner_owned`], [`open`]) over the reading `read`: none read where no runner owns one.
fn runners_open(read: &crate::lane_wake::Reading) -> Vec<Repair> {
    let runners: Vec<String> = runner_owned_read(read)
        .into_iter()
        .map(|(r, _)| r)
        .collect();
    if runners.is_empty() {
        return Vec::new();
    }
    open_read(read)
        .iter()
        .filter(|r| runners.contains(&r.id))
        .cloned()
        .collect()
}

/// [`open`] over the reading `read`, built at its first ask and kept in it (470 T149): the runners' count ([`runners_open`]) and the
/// ranking's offer ([`offer_in`]) each built them, the repairs read and their git reads twice a Stop. No entry reads no log.
fn open_read(read: &crate::lane_wake::Reading) -> &[Repair] {
    read.open_repairs(|| {
        let common = read.common();
        let entries = lines(&common.join(crate::lane_wake::DIR).join(FILE));
        if entries.is_empty() {
            return Vec::new();
        }
        let mut ticks = crate::speckit::tasks::TextsAt::new(common, "origin/main");
        open_in(common, &mut ticks, entries, read.lane(), read.pool())
    })
}

pub mod alone;
pub mod folded;
pub mod linted;
// GUARD_EDIT_OK: feature 468 T163 - the repairs passed over as held, set aside or waiting on a tooling fix
mod set_aside;
// GUARD_EDIT_OK: feature 470 T158 - a SCHED_OK remembers a repair in the state the offer reads it in (tier finding f238)
pub(super) use set_aside::Reader as Aside;
pub mod staged;

#[cfg(test)]
mod tests;
