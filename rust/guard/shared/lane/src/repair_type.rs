// The lane's repair entry as a type: the entry the queue offers ([`Repair`], with the head starts its brief names), the words its
// methods read it by, and the repairs' file. `builder_queue::repairs` in the queue crate builds and offers the entries and
// re-exports these names. The type stands in this lower crate so that the lane's own readings, which `builder_queue` builds on,
// can name it.

use std::path::Path;

// The repairs' file, in the lane's directory (`karo_gate_lane_base::repairs::FILE`).
pub const FILE: &str = "repairs.jsonl";
// The steps a red unit's last word names, whose other words are crate directories. A copy of `STEPS` in
// `rust/gate/crates/lane_base/src/attribute.rs`, since a guard's crate cannot build on the lane's.
const STEPS: &[&str] = &[
    "test",
    "lint",
    "cover-build",
    "cover-run",
    "build",
    "format",
];
// The kind of a repair of what the lane's tools could not merge, revert or land by themselves; its `why` says which.
pub const INTEGRATE: &str = "integrate";
// The kind of a red batch's one fix-up entry (`KIND` in `rust/gate/crates/lane_batch/src/run/fixup.rs`), and its brief's.
pub const FIXUP: &str = karo_lane_facts::builder_brief::FIXUP;
// How many conflicting files an integrate entry's reading names before "+k more, in the log", so that the brief stays under its
// 2,000 characters.
// PROCESS: GUESS
const NAMED: usize = 5;
// A fix-up entry's key holding its first-pass rows whole ([`Repair::refused`]).
pub const REFUSED: &str = "refused";
// The `why`s of an entry that a red alone batch files, without `main`, which the queue's `staged` reads. An alone batch holds
// commits of develop's own and no hand-in (`rust/gate/crates/lane_snapshot/src/run/snapshot/alone.rs`).
pub const ALONE_WHYS: [&str; 3] = ["review", "red", "push"];
// The feature word an entry is held under where it is no feature's work, as a `why` `main` entry is.
pub const MAIN_KEY: &str = "main";
// The `why` of a red repaired as develop's own: the correctness tier's (`rust/gate/crates/lane_tier/src/snapshot/red.rs`), and a
// snapshot batch's red that names no unit (`whole` in `rust/gate/crates/lane_snapshot/src/run/snapshot/red.rs`). Filed with no
// `eject` line and no task, held and briefed as a red merge's `why` `main` entry is.
pub const WHY_DEVELOP: &str = "develop";
// The opening of a [`WHY_DEVELOP`] entry's batch where `develop`'s shared tools do not build, the failing tip after it
// (`rust/gate/crates/lane_dispatch/src/dispatch/run/tools_red.rs`). Its reading names its units, so its brief says what failed.
pub const TOOLS_BATCH: &str = "tools-";
// The `why` of a snapshot batch's repair of the stopping tier-review findings that its spent fix-up left on a commit no ejection
// takes out (`rust/gate/crates/lane_snapshot/src/run/snapshot/spent.rs`): filed with no `eject` line and no task, held and
// briefed as a red merge's `why` `main` entry is, open until a done line answers it.
pub const WHY_SPENT: &str = "spent";
// The `why` of an ended batch's fix-up whose carry onto `staging` stopped (`rust/gate/crates/lane_batch/src/fixup_carry.rs`):
// filed with no `eject` line and no task, its `ejected` the delta kept at its own ref (the entry's `attempt`). It is held under
// `main` as a red merge's entry is, and handed out at `staging` with that delta picked onto it, the conflict kept for the
// builder; open until answered. Without it the carry would be left to the coordinating session, which may not make one.
pub const WHY_ENDED: &str = "ended";
// The `why` of the correctness tier's repair of a red its bisection left behind a red merge of main
// (`rust/gate/crates/lane_tier/src/snapshot/red/hand_ins.rs`): the units red in the snapshot and not in the merge's own prefix,
// so the hand-ins', or the whole red where the merge's repair was already handed in. Filed with no `eject` line and no task, held
// under `main` and handed out at `staging`'s tip as develop's own red is, open until answered. Without it such a red would be
// taken as the answered repair's, and develop would stand still with nothing naming it.
pub const WHY_HAND_INS: &str = "hand-ins";
// The `why` of an ejection that reverts nothing, because the stacked revert, of the change with those that rest on it, would
// reach past the change's own files, or because `develop` holds the change already (`on_top` in
// `rust/gate/crates/land_carry/src/eject_revert.rs`). Its `eject` line ejects nothing, as that of a revert that cannot be made
// does, and the change's red is mended on top of `staging`'s tip, handed out there as develop's own red is. Without it a change
// lying under a sweep of the whole code would be reverted together with thousands of files.
pub const WHY_ON_TOP: &str = "on-top";

// The mark, `true`, on the `eject` line of a change fixed on top, or held for the round arbiter where its revert cannot be made: nothing
// was reverted, whatever the line's `why`.
pub const ON_TOP: &str = "on_top";
// The `why` of a carried batch's repair of a red that names no unit (`unnamed` in
// `rust/gate/crates/lane_batch/src/run/eject.rs`): every change of the set is ejected into one integrate entry a feature, held
// under its own feature as a failed push's is and read from the gate's output. The set is not halved, since a halving cannot find
// a fault that no change holds alone.
pub const WHY_UNNAMED: &str = "unnamed";
// The `why` of a hold's entry: a copy of `WHY_HOLD` in `rust/gate/crates/lane_snapshot/src/run/snapshot.rs`, since a guard's
// crate cannot build on the lane's.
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
    // What the entry is read from, as its `why` says ([`Repair::read`]): most often the gate's output; for `arbiter`, the trigger
    // its ruling answers.
    pub attempt: String,
    // The ejected done commits, full shas, as the `eject` lines name them.
    pub changes: Vec<String>,
    // For `why` `arbiter`: its ruling's row, `<its file> line <n>` under `clone` (the feature's directory where no row
    // holds the trigger), and the batch `stop` line's two attempt files; empty for any other.
    pub ruling: String,
    pub attempts: Vec<String>,
    // The clone, where the ruling is recorded uncommitted (a pool tree has no copy of it).
    pub clone: String,
    // For a batch's fix-up (kind `fixup`): the batch as carried, the commit its `fixup` line names, and the ref it is kept at,
    // `refs/karo/batch/<id>`, where its builder's tree is handed out and its one commit goes; empty for any other.
    pub base: String,
    pub at: String,
    // For a `why` `main` entry of a taking of main, an unmerged snapshot or a stalled taking: that tip of main; empty for any
    // other.
    pub main: String,
    // For an unmerged snapshot's or a stalled taking's entry: develop's snapshot that goes with [`Repair::main`]. For an alone
    // batch's: the snapshot it was formed over. Empty for any other.
    pub snapshot: String,
    // For a `why` `with` entry: the revert that ejected its failing change, which must be on `develop` before the entry is ready;
    // empty for any other.
    pub revert: String,
    // For a batch's fix-up owed by a first-pass refusal: the refusing rows whole, one a line, which its units cut short; empty
    // for any other.
    pub refused: String,
    // For a batch's fix-up: the superseded fix-ups the lane folded into it, each with the commit its builder takes first; empty
    // for any other.
    pub folded: Vec<Folded>,
    // For a batch's fix-up: the lane's lint head start, clippy's machine fixes and the format of its red crates committed on the
    // batch as carried, which its builder takes first; none for any other.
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
        // Only a gate's red units name crates. An arbiter's units are its ruling's words (`continue: fix the test`), and an
        // integrate entry's are its conflicting files, its carry's stop lines or its push line, whatever their last word. The
        // integrate entries below are the exceptions, their units the gate's: a red merge that took main, a red alone batch's
        // gate, develop's own red and the hand-ins'. An `on-top` entry's units are a red's too, and name no crate here.
        let red_main = (self.why == "main" && self.main.is_empty())
            || (self.alone() && self.why == "red")
            || self.why == WHY_DEVELOP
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
            // a path a failing test names (`<path> named by <test file> test`) names the test's crate, then the path's own where
            // a crate's source holds it, and never its words: `CRATE=` would otherwise carry `named`, `by` and the paths of
            // documents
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

    // Whether it is the repair that the round arbiter's ruling asks of a change nothing reverted (`file_ruled` in
    // `rust/gate/crates/lane_batch/src/run/eject.rs`): the change stands on `staging`, so its handout applies nothing and the ruling is
    // carried out on top, as a [`WHY_ON_TOP`] entry's red is.
    #[must_use]
    pub fn ruled_on_top(&self) -> bool {
        self.kind == INTEGRATE && self.why == "arbiter"
    }

    // What its fresh builder reads first, as the brief and the offer name it: the gate's output, or for an arbiter's repair the
    // ruling's row and the two red attempts (its `attempt` is the trigger, no file).
    #[must_use]
    pub fn read(&self) -> String {
        if self.kind == INTEGRATE && !self.ruled_on_top() {
            return self.integrate_read();
        }
        if self.why != "arbiter" {
            return format!("the gate's output {}", self.attempt);
        }
        // the paths under the clone are named from it, and an attempt in the first's directory by its file name: with whole paths
        // the brief's block runs past the prefix guard's 2,000 characters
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

    // The kind its brief takes. An `integrate` entry's builder is a fix's, since it brings the change onto main and makes it
    // green there, and `integrate` is none of `KINDS`, which the guard, the queue and the hand-in read. Any other entry has its
    // own kind.
    #[must_use]
    pub fn brief_kind(&self) -> &str {
        if self.kind == INTEGRATE {
            "fix"
        } else {
            &self.kind
        }
    }

    // An integrate entry's reading. Its `attempt` is the push's output (`why` `push`), the carry's own log, or what its `why`
    // below says; a conflict's `units` are its conflicting files, of which the first `NAMED` are shown and the rest are in the
    // log, so that the brief stays under the prefix guard's 2,000 characters however many conflict.
    fn integrate_read(&self) -> String {
        // a red alone batch's entry is read from its review's findings or its gate's output
        if self.alone() {
            return alone_read(self);
        }
        if self.why == "push" {
            return format!("the push's output {}", self.attempt);
        }
        // a hold is read from the first pass that held it, with the first `NAMED` of its rows and the commands they name
        if self.why == WHY_HOLD {
            let shown = self.units.iter().take(NAMED).cloned().collect::<Vec<_>>();
            let held = if shown.is_empty() {
                String::new()
            } else {
                format!("; held by: {}", shown.join("; "))
            };
            return format!("the first pass's output {}{held}", self.attempt);
        }
        // a red merge that took main is read from the gate's output; a taking's conflict from its merge, and a revert that cannot
        // be made from its revert, each with its stopping paths as a carry's conflict is
        let log = match self.why.as_str() {
            "main" if self.main.is_empty() => return format!("the gate's output {}", self.attempt),
            WHY_DEVELOP if self.batch.starts_with(TOOLS_BATCH) => {
                let shown = self.units.iter().take(NAMED).cloned().collect::<Vec<_>>();
                return format!(
                    "develop's shared tools' failed build {}: {}",
                    self.attempt,
                    shown.join("; ")
                );
            }
            // each of these is a red, so its attempt is, or opens with, the output of the gate that found it
            WHY_DEVELOP | WHY_HAND_INS | WHY_ON_TOP | WHY_UNNAMED => {
                return format!("the gate's output {}", self.attempt)
            }
            // a spent fix-up's stopping findings, read from the findings log by their units
            WHY_SPENT => {
                return format!(
                    "the tier review's findings in {}: {}",
                    self.attempt,
                    self.units.join("; ")
                )
            }
            // an ended batch's stopped carry, read from its kept ref with why it stopped
            WHY_ENDED => {
                let picked = self.changes.first().map_or("", |c| c.get(..10).unwrap_or(c));
                return format!(
                    "the ended batch's fix-up kept at {} ({picked}): {}",
                    self.attempt,
                    self.units.join("; ")
                );
            }
            // develop's snapshot that did not merge clean with main: the lane's tree keeps no conflict, so the merge is made
            // again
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

    // Whether it is a red alone batch's entry (`builder_queue::repairs::alone`): an integrate entry held under `main` whose `why`
    // is a review's, a gate's or a push's. A carried batch's push entries are held under their own feature.
    #[must_use]
    pub fn alone(&self) -> bool {
        self.kind == INTEGRATE && self.key == MAIN_KEY && ALONE_WHYS.contains(&self.why.as_str())
    }

    // The command that briefs its fresh builder. One held under `main`, which is no feature, is briefed by `REPAIR=` alone, its
    // task, feature and kind read from the entry.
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

    // Its state as a `SCHED_OK` remembers it (`karo_queue::sched_pass`): its command and its ejected changes, so that an entry
    // read otherwise since (another command, another change) is a new decision.
    #[must_use]
    pub fn state(&self) -> String {
        format!("{} {}", self.command(), self.changes.join(" "))
    }
}

// The crate a red unit's word names. A file's path never reaches `CRATE=`, since no check knows a crate by it. The crate is the
// word itself, a crate directory, or the path before `/src/` of a file a crate's source holds (the cover step lists
// `<crate>/src/<file> cover-run`). None for any other file, which is known by a dot in its last part (`docs/a.md`,
// `rust/gate/crates/downloads/CLAUDE.md`).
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
