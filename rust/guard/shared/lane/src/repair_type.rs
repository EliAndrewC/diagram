// A LANE REPAIR ENTRY AS A TYPE (494 T39): the entry the queue offers ([`Repair`], with the head starts its brief names), the words
// its methods read it by, and the repairs' file. Moved here from `builder_queue::repairs`, which builds and offers the entries and
// re-exports these under their old names: the lane's reading (`lane_wake::reading`) keeps the open entries of a Stop, and named the
// whole queue for their type.
// GUARD_EDIT_OK: feature 494 T39 - the repair's type moved to a lower module, no behavior changed

use std::path::Path;

// The repairs' file, in the lane's directory (`l7r_gate_lane_base::repairs::FILE`).
pub const FILE: &str = "repairs.jsonl";
// The steps a red unit's last word names, whose other words are crate directories (the lane's `attribute.rs`, whose list gained
// `format` with 461 T120: a copy, since this crate cannot build on the lane's).
const STEPS: [&str; 6] = [
    "test",
    "lint",
    "cover-build",
    "cover-run",
    "build",
    "format",
];
// The kind of a change the lane could not bring onto main whole - its push failed twice (T19), its carry stopped (T25).
pub const INTEGRATE: &str = "integrate";
// The kind of a red batch's one fix-up entry (the lane's `lane_batch/src/run/fixup.rs`, `KIND`), and its brief's.
pub const FIXUP: &str = crate::builder_brief::FIXUP;
// The conflicting files an integrate entry's reading names before "+k more, in the log" (a GUESS knob: the brief's 2,000 characters).
// PROCESS: GUESS
const NAMED: usize = 5;
// A fix-up entry's key holding its first-pass rows whole ([`Repair::refused`], 462 T627).
pub const REFUSED: &str = "refused";
// The `why`s an alone batch's red files (the lane's `alone.rs`, step 4), less `main`, which `staged` reads.
pub const ALONE_WHYS: [&str; 3] = ["review", "red", "push"];
// The feature word a `why` `main` entry is held under: it has none of its own (the module's doc).
pub const MAIN_KEY: &str = "main";
// The `why` of the correctness tier's repair of a red that is develop's own (468 T156, the lane's `snapshot/red.rs` step 4): filed
// with no `eject` line and no task, held and briefed as a red merge's `why` `main` entry is.
pub const WHY_DEVELOP: &str = "develop";
// The `why` of a snapshot batch's repair of the stopping tier review findings its spent fix-up left on a commit no ejection takes
// out (468 T157, the lane's `lane_snapshot/src/run/snapshot/spent.rs`): filed with no `eject` line and no task, held and briefed as a red
// merge's `why` `main` entry is, open until a done line answers it.
pub const WHY_SPENT: &str = "spent";
// GUARD_EDIT_OK: feature 477 T29 - a new operation, an ended batch's stopped fix-up carry offered as a repair
// The `why` of an ended batch's fix-up whose carry onto `staging` stopped (477 T29, the lane's `lane_batch/src/fixup_carry.rs`): filed with no
// `eject` line and no task, its `ejected` the delta kept at its own ref (the entry's `attempt`), held under `main` as a red merge's
// entry is and handed out at `staging` with that delta picked onto it, its conflict kept for the builder; open until answered.
// WHY: lane-253's r298 was left to the session as a hand carry the coordinator may not make, costing a task and a builder (477 T28).
pub const WHY_ENDED: &str = "ended";
// GUARD_EDIT_OK: feature 477 T79 - a new operation, a red promotion snapshot's hand-ins' red offered as a repair
// The `why` of the correctness tier's repair of a red its bisection left behind a red merge of main (477 T79, the lane's
// `snapshot/red/hand_ins.rs`): the snapshot's red units the merge's own prefix is not red in - the hand-ins' - or the whole red
// where the merge's repair was already handed in; filed with no `eject` line and no task, held under `main` and handed out at
// `staging`'s tip as develop's own red is, open until answered. WHY: at check-1594 (2026-12-07) such a red was said "filed as" a
// repair handed in hours before, nothing open, and develop stood still with nothing naming the red.
pub const WHY_HAND_INS: &str = "hand-ins";
// GUARD_EDIT_OK: feature 477 T587 - a new operation, an eject whose stacked revert reaches past its files fixed on top
// The `why` of an ejection whose stacked revert would reach past its change's own files (477 T587, the land crate's
// `eject_revert.rs`, `on_top`): nothing is reverted - its `eject` line ejects nothing, as a revert that cannot be made's - and the
// change's red is fixed on top of `staging`'s tip, handed out there as develop's own red is. WHY: after 477 T580's comment sweep
// (every `///` and `//!` to `//`, 2,905 files) the stacked revert of r554 (485 T76) would have touched 2,917 files.
pub const WHY_ON_TOP: &str = "on-top";
// GUARD_EDIT_OK: feature 499 T48 - a new operation, a carried batch's red that names no unit filed as one repair
// The `why` of a carried batch's repair of a red that names no unit (499 T48, the lane's `lane_batch/src/run/eject.rs`, `unnamed`):
// every change of the set ejected into ONE integrate entry a feature, held under its own feature as a failed push's is, read from the
// gate's output. WHY: a halving cannot find a fault no change holds alone; lane-628 ran 15 attempts in two hours halving one.
pub const WHY_UNNAMED: &str = "unnamed";
// The `why` of a hold's entry (the lane's `snapshot::WHY_HOLD`: a copy, since this crate cannot build on the lane's).
pub const WHY_HOLD: &str = "hold";

// One superseded fix-up folded into a fix-up, and the commit its builder takes first.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Folded {
    // The superseded fix-up's id, `r<n>`.
    pub repair: String,
    // Its batch, the lane ended as superseded.
    pub batch: String,
    // The commit to cherry-pick, full.
    pub commit: String,
}

impl Folded {
    // The command its builder runs first in its tree.
    #[must_use]
    pub fn pick(&self) -> String {
        format!("git cherry-pick -n {}", self.commit)
    }
}

// The lane's lint head start for a fix-up: the commit its builder takes first, and the crates it fixed.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Linted {
    // The commit to cherry-pick, full.
    pub commit: String,
    // The crates `make lint-fix` ran over, by directory.
    pub crates: Vec<String>,
}

impl Linted {
    // The command its builder runs first in its tree.
    #[must_use]
    pub fn pick(&self) -> String {
        format!("git cherry-pick -n {}", self.commit)
    }
}

// A repair entry the queue may offer.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Repair {
    // `r<n>`.
    pub id: String,
    // The feature's key, `461`, from the entry's spec directory name.
    pub key: String,
    pub tasks: Vec<String>,
    pub kind: String,
    pub batch: String,
    pub why: String,
    pub units: Vec<String>,
    // The attempt file, the gate's output - but for `why` `arbiter` (T18's `file_ruled`), the trigger its ruling answers.
    pub attempt: String,
    // The ejected done commits, full shas, as the `eject` lines name them.
    pub changes: Vec<String>,
    // For `why` `arbiter` (461 T67): its ruling's row, `specs/<spec>/arbiter.jsonl line <n>` under `clone` (the file alone where
    // no row holds the trigger), and the batch `stop` line's two attempt files; empty for any other.
    pub ruling: String,
    pub attempts: Vec<String>,
    // The clone, where the ruling is recorded uncommitted (a pool tree has no copy of it).
    pub clone: String,
    // For a batch's fix-up (kind `fixup`, 461 T155): the batch as carried, the commit its `fixup` line names, and the ref it is
    // kept at, `refs/l7r/batch/<id>` - where its builder's tree is handed out and its one commit goes; empty for any other.
    pub base: String,
    pub at: String,
    // For a `why` `main` conflict the taking of main filed (464 T03, `staged.rs`): that tip of main; empty for any other.
    pub main: String,
    // For a `why` `main` entry the lane's `unmerged` filed (464 T51, `staged.rs`): develop's snapshot that did not merge clean with
    // [`Repair::main`]; empty for any other.
    pub snapshot: String,
    // For a `why` `with` entry (464 T03): the revert that ejected its failing change, which must be on `develop` before it is
    // ready; empty for any other.
    pub revert: String,
    // For a batch's fix-up owed by a first-pass refusal (462 T627): the refusing rows whole, one a line, which its units cut;
    // empty for any other.
    pub refused: String,
    // For a batch's fix-up (468 T60): the superseded fix-ups the lane folded into it, each with the commit its builder takes
    // first; empty for any other.
    pub folded: Vec<Folded>,
    // For a batch's fix-up (468 T73): the lane's lint head start, clippy's machine fixes and the format of its red crates committed
    // on the batch as carried, which its builder takes first; none for any other.
    pub linted: Option<Linted>,
}

impl Repair {
    // As a reader names it: `461 T13 (repair r3)`.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{} {} (repair {})", self.key, self.tasks.join(","), self.id)
    }

    // The crate directories its red units name (`<dir> [<dir> ...] [(+<k> more)] <step>`); none for a suite, a row or a conflict.
    #[must_use]
    pub fn crates(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        // an arbiter's units are its ruling's words (`continue: fix the test`), and an integrate entry's its conflicting files, its
        // carry's stop lines or its push line (461 T95) - never red units, whatever their last word
        // ... save a red merge that took main (464 T03), a red alone batch's gate (465 T03) and a red of develop's own (468 T156),
        // whose units are the gate's red units
        let red_main = (self.why == "main" && self.main.is_empty())
            || (self.alone() && self.why == "red")
            || self.why == WHY_DEVELOP
            // GUARD_EDIT_OK: feature 477 T79 - the hand-ins' red behind a red merge, its units the gate's red units
            || self.why == WHY_HAND_INS;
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
            // GUARD_EDIT_OK: feature 477 T206 - fixing a repair's offered CRATE=, which carried a named unit's words and paths
            // a path a failing test names (`<path> named by <test file> test`, 468 T48) names the test's crate, then the path's
            // where a crate's source holds it - never its words (477 T206: r385's `CRATE=` carried `named by` and every doc path)
            let dirs: Vec<&str> = match dirs {
                [path, named, by, test] if (*named, *by) == ("named", "by") => vec![*test, *path],
                _ => dirs
                    .iter()
                    .copied()
                    .take_while(|d| !d.starts_with('('))
                    .collect(),
            };
            for d in dirs.into_iter().filter_map(crate_of) {
                if !out.iter().any(|o| o == d) {
                    out.push(d.to_owned());
                }
            }
        }
        out
    }

    // What its fresh builder reads first, as the brief and the offer name it: the gate's output, or for an arbiter's repair the
    // ruling's row and the two red attempts (its `attempt` is the trigger, no file).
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

    // The kind its brief takes (461 T95): an `integrate` entry's builder is a fix's - it brings the change onto main and makes it
    // green there - and `integrate` is no kind of `KINDS`, which the guard, the queue and the hand-in read; any other, its own.
    #[must_use]
    pub fn brief_kind(&self) -> &str {
        if self.kind == INTEGRATE {
            "fix"
        } else {
            &self.kind
        }
    }

    // An integrate entry's reading (461 T95): its `attempt` is the push's output (`why` `push`, T19) or the carry's own log (T25),
    // and a conflict's `units` its conflicting files, the first `NAMED` of them - the rest in the log, so the brief stays under the
    // prefix guard's 2,000 characters however many conflict.
    fn integrate_read(&self) -> String {
        // 465 T03: a red alone batch's entry, read from its review's findings or its gate's output
        if self.alone() {
            return alone_read(self);
        }
        if self.why == "push" {
            return format!("the push's output {}", self.attempt);
        }
        // 464 T07: a hold is read from the first pass that held it, with its rows and the commands they name (the first `NAMED`)
        if self.why == WHY_HOLD {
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
            // 477 T587: a fix on top where the revert reached past its files, its attempt opening with the red's output
            // GUARD_EDIT_OK: feature 499 T48 - a carried batch's red that names no unit, read from the gate's output
            WHY_DEVELOP | WHY_HAND_INS | WHY_ON_TOP | WHY_UNNAMED => {
                return format!("the gate's output {}", self.attempt)
            }
            // 468 T157: a spent fix-up's stopping findings, read from the findings log by their units
            WHY_SPENT => {
                return format!(
                    "the tier review's findings in {}: {}",
                    self.attempt,
                    self.units.join("; ")
                )
            }
            // GUARD_EDIT_OK: feature 477 T29 - an ended batch's stopped carry, read from its kept ref with why it stopped
            WHY_ENDED => {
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

    // Whether it is a red alone batch's entry (465 T03, `builder_queue::repairs::alone`): an integrate entry held under `main` whose `why` is a review's,
    // a gate's or a push's - T19's push entries are held under their own feature.
    #[must_use]
    pub fn alone(&self) -> bool {
        self.kind == INTEGRATE && self.key == MAIN_KEY && ALONE_WHYS.contains(&self.why.as_str())
    }

    // The command that briefs its fresh builder: one held under `main` (no feature of its own) by `REPAIR=` alone, its task,
    // feature and kind read from the entry (477 T108, the round arbiter's ruling ask:r329-unbriefable).
    #[must_use]
    pub fn command(&self) -> String {
        let crates = self.crates();
        let named = if crates.is_empty() {
            String::new()
        } else {
            format!(" CRATE=\"{}\"", crates.join(" "))
        };
        if self.key == MAIN_KEY {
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
    // Its state as a `SCHED_OK` remembers it (468 T163, `l7r_queue::sched_pass`): its command and its ejected changes - an entry read
    // otherwise since (another attempt, another change) is a new decision.
    #[must_use]
    pub fn state(&self) -> String {
        format!("{} {}", self.command(), self.changes.join(" "))
    }
}

// A JSON-lines file's objects: none for a missing file, a torn line skipped.
// GUARD_EDIT_OK: feature 477 T206 - the crate a red unit's word names, so no file path reaches a repair's CRATE=
// The crate a red unit's word names: a crate directory itself, or the path before `/src/` of a file a crate's source holds (461
// T155: a file the cover step lists, `<crate>/src/<file> cover-run`, went into `CRATE=` whole, a crate no check knows); none for
// any other file, its last part dotted (477 T206: `docs/a.md`, `rust/gate/crates/downloads/CLAUDE.md`).
fn crate_of(word: &str) -> Option<&str> {
    if let Some((c, _)) = word.split_once("/src/") {
        return Some(c);
    }
    let last = word.rsplit('/').next().unwrap_or(word);
    (!last.contains('.')).then_some(word)
}

// An alone entry's reading: a red review's findings where its log holds them, a red gate's output, a push's output.
fn alone_read(r: &Repair) -> String {
    match r.why.as_str() {
        "review" => format!(
            "the tier review's findings in {}: {}",
            r.attempt,
            r.units.join("; ")
        ),
        "push" => format!("the push's output {}", r.attempt),
        _ => format!("the gate's output {}", r.attempt),
    }
}

#[cfg(test)]
mod tests;
