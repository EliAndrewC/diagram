//! A RED BATCH'S ATTRIBUTION (feature 461 T15, plan D6 step 2 and "By phase"; data-model.md, the `run` line's `red` and the
//! `attribute` line): which of a red attempt's changes the gate's own record names. Pure: the caller hands in the event log's lines,
//! the attempt's span and tree, its output and each change's delta, and gets the red units and the verdict back.
//!
//! THE RED UNITS, read from the record of the attempt alone:
//! - a red `test`, `lint`, `cover-build`, `cover-run`, `build` or `format` Phase line ([`STEPS`]; `format` since 461 T120) whose span lies inside the attempt's and whose
//!   `clone` is the lane's tree (other trees' builders write to the same feature's log at the same time), ONE UNIT A LINE,
//!   `<crate dir> <step>` (data-model.md's form) - a line naming several crates one unit over all of them (`<dir> <dir> <step>`, the
//!   first [`NAMED`] dirs and `(+<k> more)`), which names every change under any of them. WHY a line and not a crate: a `cover-build`
//!   is one compile of a crate family, and its red says only that one of them failed - read a unit a crate, an innocent change under
//!   another crate of the family was placed and ejected beside the culprit. Of the clone's 2,723 `cover-build` lines, 947 named 2 to 28
//!   crates; every `test`, `lint`, `build` and `cover-run` line named one (observed 2026-11-27, method: every `Phase` line of the
//!   clone's `l7r-events/*.jsonl` counted by step and crate count);
//! - a file with lines no test reaches, named in the attempt's output by the cover step's `<path> - lines no test reaches: <lines>`
//!   line, one unit a file, `<file> cover-run` (461 T86: batch 462-3's coverage red was in four files only 462 T545/T555's change
//!   touched, yet both crates' `cover-run` Phase lines were `code` 0, so the record held no unit and the batch of six was ejected
//!   unplaced, `l7r-lane/attempts/462-3-1.log`, 2026-11-28); the path is read from the tree's root, a path outside it kept whole;
//!   a failed cover run names its crate on a red Phase line, never a file, so the two do not meet over one crate;
//! - a failing test, named in the attempt's output by cargo's `thread '<test>' panicked at <path>:<line>:<col>:` line, its path from
//!   the workspace's root (`rust/`), one unit a file, `<file> test` (461 T109, the round arbiter's ruling on `ask:lane-T301`): where a
//!   change's delta holds that file it stands in for its crate's `test` unit, which would name every change under the crate (batch
//!   461-4's bundle test, `l7r-lane/attempts/461-4-1.log`); one no change holds is dropped and the crate's unit stands;
//! - a path a failing test's MESSAGE names - the lines after its `panicked at` line, to the first blank or `note:` line - one unit
//!   a path, `<path> named by <test file> test` (468 T48): a repo-wide check (`file_scale`, `regex_scans`) lives in one crate and
//!   names the file it found wrong anywhere, so its crate's `test` unit named the change touching that crate and not the one that
//!   broke the named file - check-558 (`file_scale` naming `rust/guard/shared/src/tree.rs` at 1005 lines) and check-560
//!   (`regex_scans` naming `rust/guard/src/suite_tools/deps/own/readers.rs:94`) both ejected 463 T043, whose one link was
//!   `rust/gate/crates/checks` (`l7r-lane/attempts/check-558.log`, `check-560.log`, 2026-12-01). Where a change's delta holds the
//!   path, it stands in for the test's crate's `test` unit as a failing test's file does; one no change holds is dropped. A path is
//!   a word of path characters holding a `/` and a dotted last part, its `:<line>` cut off, an absolute one read from the tree's
//!   root; it is matched by file, not by line (the algorithmically easier route: a change is its paths, `Change::files`);
//! - a red hook suite, named in the attempt's output by `make hooks-test`'s `HOOK TESTS FAILED: <job>` line, the job its guard's file
//!   name (`agent-model-hooks.sh`) or a shard of it (`agent-model-hooks.sh.3`; `tests/hooks/hookrun.sh`'s id); D6's spelling
//!   `test-<name>-hooks.sh` read too; one unit `hooks <guard file>`;
//! - a guard message the gate's `guard-messages` check names (`hooks-test`'s phase, `l7r-guard messages check`), by its
//!   `GUARD MESSAGE <why>: <guard> <kind>, key <key>, ...` line, one unit a wording, `guard-message <key> <guard> <kind>: <why>`
//!   (464 T142: batch lane-42's gate named nine no-branch-hooks wordings so and read none, so they were no unit at all - a red the
//!   record does not hold, which halves every change - `l7r-lane/attempts/lane-42-1.log`, 2026-11-30); it names its change as its
//!   guard's suite does. One no review has ruled on yet RIDES ([`Red::rides`]): the batch's ONE fix-up answers it wherever it is
//!   placed (one message-check, its verdicts recorded in `docs/records/guard-messages.tsv`, the fix-up's commit the one road a record takes
//!   onto the batch's candidate); one its review FAILED, or grown past its budget since its PASS, is its change's red, ejected;
//! - a first-pass refusal row, each line under `make land`'s `Every refusal:` (the first pass refused before anything ran) two spaces
//!   in, one unit `first-pass <row>`, with the lines after it indented deeper, which are the same refusal's (461 T76: `land.rs`'s
//!   `rows` indents them so; batch 462-2's first pass, 2026-11-28, refused T278 over five lines - `T278: tick: refused - `, then its
//!   two reasons, the plan gate's block list and its escape - and read a row a line, four named no change and the runner stopped
//!   three times with the batch open, where the one refusal names T278 and ejects its change);
//! - the green-gate stamp's refusal `make land` re-checks once every gate it named ran green (`land/long_runs.rs`, [`STAMP`]), one
//!   unit a stale area its `gate-stamp` lines name two spaces in, `land-stamp <area>: <why>` (`land-stamp` and the line itself where
//!   none is read): THE LANE'S OWN RED, naming no change - the runner stops with the batch open (468 T218: lane-216 attempt 1 read
//!   no unit, was halved and ejected 068f7e80e9 as r259 under `red in  on 468 T210`, the stamp unwritten by the lane's own
//!   hooks-test, which kept 35 suites across fix-up 5871c8ef87; `l7r-lane/attempts/lane-216-1.log`, 2026-12-05);
//! - a markdown file past its size bar, named by `make done`'s preflight refusal ([`PREFLIGHT`]) in its `md-size: <file> is <N>
//!   bytes` lines ([`MD_SIZE`]), one unit a file, `<file> md-size`, READ AS A FIRST-PASS ROW (its text the line whole): a change
//!   whose delta holds the file is named and routed the line, a file no change holds is a row naming no change, which stops the
//!   batch (468 T282, the round arbiter's tooling fix of `ask:lane-370-stuck-on-rows-naming-no-change`: lane-370 attempt 2's five
//!   md-size lines were journaled `red:[]`, so the runner halved the 30 changes and attempt 3 ran a 4-change cut on a staging commit
//!   that predated 477 T285 and 477's plan review, and stopped on rows later changes of the batch already answered,
//!   `l7r-lane/attempts/lane-370-{2,3}.log`, 2026-12-09). Its other lines (`was moved from`, `is not a row`) name no size and are
//!   no unit; the lines with no preflight failure beside them are none either.
//!
//! WHICH CHANGE A UNIT NAMES (D6 step 2): a crate's (each crate's of a several-crate unit) every change whose delta has a path under its directory (`dir/`, the slash kept,
//! so `rust/gate` is no prefix of `rust/gate2`; a crate's dependents are NOT counted - a change to `core` that reddens `lane`'s tests is
//! unplaced, the literal reading of "a crate by its directory", which the halving then places); a file's, every change whose delta
//! holds that path; a suite's, by its own file - the
//! guard's script of that name anywhere, `tests/hooks/test-<stem>.sh` and its shards - and its guard's sources
//! (`rust/guard/src/guards/<snake>*` and the shared crate's `rust/guard/shared/src/guards/<snake>*`, the stem's dashes as
//! underscores); a row's, by a path of the delta the row's text names, or by the tasks the row opens with (`T13, T14: ...`, the first
//! pass's own form for a task's refusal) - but where a change of the batch holds a file the row names as a failing line
//! (`<path>:<line>`), by those files alone (477 T194: lane-328's push-checks row named `eject_revert.rs:622`, a line only 477 T187
//! wrote, and cited `docs/process/process-idents.md`, which 484 T28 only moved, and ejected both as r380 and r381, 2026-12-08).
//!
//! THE VERDICT ([`attribute`]): every red unit names exactly one change - those changes are placed, each with its units, and ejected
//! (`why` `red`); where every unit names a change and some unit several, the changes any unit names are the CANDIDATES (461 T78, D6
//! step 2's "the halving runs over those candidates only, the others riding with the first half"; `crate::halve`'s riders) - a unit
//! naming one change beside one naming several joins the candidates rather than being ejected first (label: the algorithmically
//! easier route, one red read one way; the halving finds that change in its turn); anything else - no unit read (a red the record
//! does not hold) or a unit no change touches - is UNPLACED, and since 461 T24 the runner halves over every change that ran.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use serde_json::Value;

/// The Phase steps whose red names its crates (D6 step 2; R2), and `format` (461 T120: the plan left it out, so a batch red only in a
/// format was read as no unit and halved; FR-004 as amended names it among the reds one pass fixes, [`Red::one_pass`]).
pub const STEPS: [&str; 6] = [
    "test",
    "lint",
    "cover-build",
    "cover-run",
    "build",
    "format",
];
/// The steps whose crate red one pass of a fix-up builder fixes (FR-004 as amended 2026-11-28).
const ONE_PASS: [&str; 2] = ["lint", "format"];
/// `make hooks-test`'s line for a red suite (the Makefile's `hooks-test` recipe).
const SUITE: &str = "HOOK TESTS FAILED: ";
/// The gate's line for a guard message owed a review or a cut (`l7r-guard messages check`, `suite_tools/messages.rs`'s `owes`).
const MESSAGE: &str = "GUARD MESSAGE ";
/// The `<why>`s of a wording no review has ruled on yet (`owes`): one message-check, its verdict recorded, answers it.
const UNREVIEWED: [&str; 2] = [
    "NEW OR CHANGED, NOT REVIEWED",
    "NEW OR CHANGED AND OVER BUDGET",
];
/// A guard message's unit opens with this, its key after it.
pub const MESSAGE_UNIT: &str = "guard-message ";
/// The cover step's line for a file with lines no test reaches (`rustc.rs`'s `cover_ran`): `<path> - lines no test reaches: <lines>`.
const UNREACHED: &str = " - lines no test reaches: ";
/// cargo's line for a failing test (`thread '<name>' panicked at <path>:<line>:<col>:`), its path from the workspace's root, [`WORKSPACE`].
const PANICKED: &str = "' panicked at ";
const WORKSPACE: &str = "rust/";
/// A file unit's step, as data-model.md's `<dir> <step>` form writes it.
const COVER_RUN: &str = "cover-run";
/// `make land`'s first pass, refused before anything ran: its rows follow, [`ROW_INDENT`] in, and a row's own further lines deeper
/// still (`land.rs`'s `rows`, 461 T76).
const ROWS: &str = "Every refusal:";
/// A first-pass row's indent; a line of the block indented deeper continues the row above it (461 T76).
const ROW_INDENT: &str = "  ";
/// A first-pass hold's row (`land/cheap.rs`: `held by <the mark's task>`), and the clause naming the tasks it holds (461 T109).
const HOLD: &str = "held by ";
const BESIDE: &str = " cannot land beside it";
/// A first-pass row's unit is cut to this many characters (the line `make lane-wait` prints stays one line).
const ROW_CUT: usize = 120;
/// A first-pass row's unit opens with this, the row's text after it.
pub const ROW_UNIT: &str = "first-pass ";
/// A `push-checks` first-pass row's refusing rows, each `sync-with-main: <its refusal>` (`cohort/src/push.rs`'s `CHECKS`).
const PUSH_ROW: &str = "push-checks:";
const REFUSING: &str = "sync-with-main: ";
/// The `push-checks` refusals one fix-up pass fixes (462 T627): spec-lint's, a finding in a spec file the batch's own change
/// wrote (lane-63, 2026-12-01: three unlabeled timings in 358 T05's research.md). A knob: another row's refusal joins it once a
/// fix-up is shown to answer it.
const FIXABLE: [&str; 1] = ["spec-lint found something"];
/// `make land`'s line for the green-gate stamp still refusing after the gates it named ran green (`land/long_runs.rs`, 468 T218), and
/// the stamp's own line opening the stale areas, each [`ROW_INDENT`] in under it (`tree`'s `stamp.rs`).
pub const STAMP: &str =
    "land: the gates it named are green, but the green-gate stamp still refuses";
const STAMP_LINE: &str = "gate-stamp:";
/// A stamp refusal's unit opens with this, its stale area's line after it.
pub const STAMP_UNIT: &str = "land-stamp";
/// `make done`'s line for a preflight red (the Makefile's `done` recipe: `make quick` failed, nothing expensive run), and the
/// md-size check's line for a file past its bar (`checks`' `md_size.rs`), `md-size: <file> is <N> bytes, ...` (468 T282).
pub const PREFLIGHT: &str = "GATE FAILED: preflight";
pub const MD_SIZE: &str = "md-size: ";
/// An md-size unit's step, after its file.
const MD_SIZE_STEP: &str = "md-size";
/// A several-crate unit names this many of its crates and counts the rest, so the owed line stays one line (GUESS knob, a reading aid).
const NAMED: usize = 3;

/// One red unit and what it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Red {
    /// As the `run` line's `red` and a repair entry's `units` write it.
    pub unit: String,
    kind: Kind,
}

impl Red {
    /// Whether this is a first-pass row (the `first-pass` unit), or a preflight md-size red read as one (468 T282).
    #[must_use]
    pub fn is_row(&self) -> bool {
        matches!(self.kind, Kind::Row(_) | Kind::MdSize { .. })
    }

    /// Whether this is a crate's red Phase line of `step` (464 T150: the correctness tier drops its `lint` lines, whose check it
    /// reports and never ejects, 464 T153).
    #[must_use]
    pub fn of_step(&self, step: &str) -> bool {
        matches!(self.kind, Kind::Crates(_))
            && self
                .unit
                .strip_suffix(step)
                .is_some_and(|u| u.ends_with(' '))
    }

    /// The crates' directories of a red `test` Phase line (464 T103): what the correctness tier runs again on `develop` alone to
    /// ask whether the red is `develop`'s own; none for any other unit.
    #[must_use]
    pub fn tested_crates(&self) -> &[String] {
        match &self.kind {
            Kind::Crates(dirs) if self.unit.ends_with(" test") => dirs,
            _ => &[],
        }
    }

    /// The crates' directories of a red `lint` or `format` Phase line (468 T73): what the lane's lint fix runs over before it asks
    /// the fix-up builder; none for any other unit.
    #[must_use]
    pub fn lint_crates(&self) -> &[String] {
        match &self.kind {
            Kind::Crates(dirs) if ONE_PASS.iter().any(|s| self.of_step(s)) => dirs,
            _ => &[],
        }
    }

    /// Whether one pass of a fix-up builder fixes it (461 T120; US4, FR-004 as amended 2026-11-28: "lines no test reaches, a lint,
    /// a format"): a file the cover step lists, or a crate's red `lint` or `format` line. Read from the KIND, not the unit's words:
    /// a crate's red `cover-run` line is a failed run - a failing test under coverage - and no such red. And a first-pass row a
    /// fix-up fixes ([`fixable`], 462 T627).
    #[must_use]
    pub fn one_pass(&self) -> bool {
        match &self.kind {
            Kind::File(_) => true,
            Kind::Crates(_) => ONE_PASS
                .iter()
                .any(|s| self.unit.strip_suffix(s).is_some_and(|u| u.ends_with(' '))),
            Kind::Row(text) => fixable(text),
            _ => self.rides(),
        }
    }

    /// A first-pass row's whole text (the unit cuts it to [`ROW_CUT`] characters); none for any other unit (462 T627: the fix-up's
    /// brief carries a refusal whole); an md-size red's, its line (468 T282).
    #[must_use]
    pub fn row_text(&self) -> Option<&str> {
        match &self.kind {
            Kind::Row(text) | Kind::MdSize { line: text, .. } => Some(text),
            _ => None,
        }
    }

    /// An md-size red's file (468 T282); none for any other unit (468 T284: the lane's stop line names a file several changes hold).
    #[must_use]
    pub fn md_size_file(&self) -> Option<&str> {
        match &self.kind {
            Kind::MdSize { file, .. } => Some(file),
            _ => None,
        }
    }

    /// Whether it is a guard message no review has ruled on yet (464 T142): one pass's, and the batch's fix-up's wherever the record
    /// places it - a wording no change of the set carries (the base's, lane-42's nine) red in every set, so a halving over it
    /// ejects every change, one by one.
    #[must_use]
    pub fn rides(&self) -> bool {
        matches!(self.kind, Kind::Message { owed: true, .. })
    }

    /// Whether it is a first-pass row - no hold - whose text names a file of `change` (461 T168): read against a batch's fix-up's
    /// delta, a row its engine edit left (an owed claim's `path::qualname#label`, a declaration) is the fix-up's own, whether or not a
    /// change of the batch holds that file too.
    #[must_use]
    pub fn row_naming(&self, change: &Change) -> bool {
        (matches!(&self.kind, Kind::Row(text) if !text.starts_with(HOLD))
            || matches!(self.kind, Kind::MdSize { .. }))
            && touches(self, change, std::slice::from_ref(change))
    }
}

/// Whether a first-pass row is one a fix-up's one pass fixes (462 T627): a `push-checks` row whose every refusing row is of
/// [`FIXABLE`] - read by those rows, which `push-checks` writes whole after its cut output, never by the paths the cut may lose.
fn fixable(text: &str) -> bool {
    let mut refusing = text.split(REFUSING).skip(1).peekable();
    text.starts_with(PUSH_ROW)
        && refusing.peek().is_some()
        && refusing.all(|r| FIXABLE.iter().any(|f| r.starts_with(f)))
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Kind {
    /// The crates' directories one Phase line names, from the tree's root.
    Crates(Vec<String>),
    /// A file the cover step names, from the tree's root (461 T86).
    File(String),
    /// A failing test's file, from the tree's root (461 T109).
    Test(String),
    /// A path a failing test's message names, and that test's file, each from the tree's root (468 T48).
    Named { file: String, test: String },
    /// A guard's file name.
    Suite(String),
    /// A guard message's guard (`no-branch-hooks`), and whether no review has ruled on its wording yet (464 T142).
    Message { guard: String, owed: bool },
    /// A first-pass row, whole.
    Row(String),
    /// A stale area of the green-gate stamp `make land` re-checked after green gates (468 T218): no change's.
    Stamp,
    /// A file past its md-size bar in a preflight red, from the tree's root, and its md-size line whole (468 T282): read as a row.
    MdSize { file: String, line: String },
}

/// A change as attribution reads it: the paths its delta touches and its tasks, each as the landing's `T=` named it - `T12`, or
/// `461:T12` in a landing of several features (461 T101), the form its first-pass rows name it back in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub files: Vec<String>,
    pub tasks: Vec<String>,
}

/// The verdict on a red attempt (the module's doc).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Each placed change, by its index among the changes, with its units, in the changes' order.
    Placed(Vec<(usize, Vec<String>)>),
    /// Every unit names a change and some unit several (461 T78): the changes any unit names, by their indices, in order - the
    /// candidates a halving runs over, the others riding (`crate::halve`).
    Candidates(Vec<usize>),
    Unplaced,
}

/// The text with its ANSI color sequences (`ESC [ ... m`) taken out.
pub(crate) fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            chars.by_ref().find(char::is_ascii_alphabetic);
        } else {
            out.push(c);
        }
    }
    out
}

/// A path's canonical form where it has one, else itself.
fn canon(p: &Path) -> std::path::PathBuf {
    std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

/// A `make static` step's Phase line's step (468 T29, `scripts/gates/static-run.sh`: one line a step, written as it ends).
pub const STATIC: &str = "static";

/// Whether the event `e` lies inside `span` and ran in the tree whose canonical form is `tree` (the readers' common test).
fn ours(e: &Value, span: (&str, &str), tree: &Path) -> bool {
    let (t0, t1) = (
        e["t0"].as_str().unwrap_or_default(),
        e["t1"].as_str().unwrap_or_default(),
    );
    t0 >= span.0
        && !t1.is_empty()
        && t1 <= span.1
        && e["clone"]
            .as_str()
            .is_some_and(|c| canon(Path::new(c)) == tree)
}

/// THE RED `make static` STEPS OF AN ATTEMPT SO FAR (468 T29; the GM 2026-12-01: "is it better than having them report in
/// parallel?"): each red `static` Phase line among `events` inside `span` and in `tree`, as its kept `log` (relative to the common git
/// directory; empty where the step kept none) and its first `findings`, in the order written. The step's printed output reaches the
/// attempt's file only when make done shows it (at rust-only after the tests), so a reader of the running gate reads each red step's
/// own text from here, each step its own unit of the output - [`reds`] reads the cover files and the rest in it as in the output.
#[must_use]
pub fn static_reds(
    events: &[Value],
    span: (&str, &str),
    tree: &Path,
) -> Vec<(String, Vec<String>)> {
    let tree = canon(tree);
    events
        .iter()
        .filter(|e| {
            e["ev"] == "Phase" && e["step"] == STATIC && e["code"] != 0 && ours(e, span, &tree)
        })
        .map(|e| {
            let findings = e["findings"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect();
            (e["log"].as_str().unwrap_or_default().to_owned(), findings)
        })
        .collect()
}

/// The red units of an attempt: its red Phase lines among `events`, inside `span` (`t0` and `t1` as the event log stamps them) and in
/// `tree`, and its red suites and first-pass rows in `output`; each unit once, in the order read.
#[must_use]
pub fn reds(events: &[Value], span: (&str, &str), tree: &Path, output: &str) -> Vec<Red> {
    let roots = [tree.to_path_buf(), canon(tree)];
    let tree = canon(tree);
    let mut out: Vec<Red> = Vec::new();
    let mut add = |r: Red| {
        if !out.contains(&r) {
            out.push(r);
        }
    };
    for e in events {
        let step = e["step"].as_str().unwrap_or_default();
        if e["ev"] != "Phase" || !STEPS.contains(&step) || e["code"] == 0 || !ours(e, span, &tree) {
            continue;
        }
        let crates: Vec<&str> = e["crates"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        if crates.is_empty() {
            continue;
        }
        let mut shown = crates[..crates.len().min(NAMED)].join(" ");
        if crates.len() > NAMED {
            let _ = write!(shown, " (+{} more)", crates.len() - NAMED);
        }
        add(Red {
            unit: format!("{shown} {step}"),
            kind: Kind::Crates(
                crates
                    .iter()
                    .map(|c| c.trim_end_matches('/').to_owned())
                    .collect(),
            ),
        });
    }
    let text = plain(output);
    let mut in_rows = false;
    // the row being read, its continuation lines joined on (461 T76)
    let mut open: Option<String> = None;
    let row = |text: String| Red {
        unit: format!(
            "{ROW_UNIT}{}",
            text.chars().take(ROW_CUT).collect::<String>()
        ),
        kind: Kind::Row(text),
    };
    // the failing test whose message is being read, its file (468 T48)
    let mut panic: Option<String> = None;
    for line in text.lines() {
        line_units(line, &roots, &mut add);
        panic = named_units(line, panic, &roots, &mut add);
        if line.contains(ROWS) {
            in_rows = true;
            continue;
        }
        let body = line.strip_prefix(ROW_INDENT).filter(|_| in_rows);
        match (body, open.as_mut()) {
            (Some(more), Some(text)) if more.starts_with(' ') && !more.trim().is_empty() => {
                text.push(' ');
                text.push_str(more.trim());
            }
            (Some(first), _) if !first.trim().is_empty() => {
                if let Some(done) = open.replace(first.trim().to_owned()) {
                    add(row(done));
                }
            }
            _ => {
                if let Some(done) = open.take() {
                    add(row(done));
                }
                in_rows = false;
            }
        }
    }
    if let Some(done) = open {
        add(row(done));
    }
    stamp_units(&text, &mut add);
    md_size_units(&text, &roots, &mut add);
    out
}

/// A preflight red's md-size lines (468 T282, [`PREFLIGHT`], [`MD_SIZE`]): a unit each file whose line names its size.
fn md_size_units(text: &str, roots: &[std::path::PathBuf], add: &mut impl FnMut(Red)) {
    if !text.contains(PREFLIGHT) {
        return;
    }
    for line in text.lines().map(str::trim) {
        let Some((path, size)) = line
            .strip_prefix(MD_SIZE)
            .and_then(|rest| rest.split_once(" is "))
        else {
            continue;
        };
        if !size.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        let file = under(path, roots);
        add(Red {
            unit: format!("{file} {MD_SIZE_STEP}"),
            kind: Kind::MdSize {
                file,
                line: line.to_owned(),
            },
        });
    }
}

/// The green-gate stamp's refusal after green gates (468 T218, [`STAMP`]): a unit each stale area its `gate-stamp` lines name, the
/// refusal's own line where they name none.
fn stamp_units(text: &str, add: &mut impl FnMut(Red)) {
    let mut lines = text.lines().skip_while(|x| !x.contains(STAMP));
    let Some(head) = lines.next() else {
        return;
    };
    let stamp = |text: &str| Red {
        unit: format!(
            "{STAMP_UNIT} {}",
            text.chars().take(ROW_CUT).collect::<String>()
        ),
        kind: Kind::Stamp,
    };
    let areas: Vec<&str> = lines
        .take_while(|x| x.starts_with(STAMP_LINE) || x.starts_with(ROW_INDENT))
        .filter_map(|x| x.strip_prefix(ROW_INDENT))
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .collect();
    if areas.is_empty() {
        add(stamp(head.trim()));
    }
    for area in areas {
        add(stamp(area));
    }
}

/// The units one line of the output names: a file no test reaches, a failing test's file, a red suite (the module's doc).
fn line_units(line: &str, roots: &[std::path::PathBuf], add: &mut impl FnMut(Red)) {
    if let Some((path, _)) = line.split_once(UNREACHED) {
        let file = under(path.trim(), roots);
        add(Red {
            unit: format!("{file} {COVER_RUN}"),
            kind: Kind::File(file),
        });
    }
    if let Some((_, at)) = line.split_once(PANICKED) {
        let path = at.split(':').next().unwrap_or_default().trim();
        let file = format!("{WORKSPACE}{path}");
        add(Red {
            unit: format!("{file} test"),
            kind: Kind::Test(file),
        });
    }
    if let Some(red) = message(line) {
        add(red);
    }
    if let Some(job) = line.split_once(SUITE).map(|(_, j)| j) {
        let guard = suite_of(job.split_whitespace().next().unwrap_or_default());
        add(Red {
            unit: format!("hooks {guard}"),
            kind: Kind::Suite(guard),
        });
    }
}

/// The paths a failing test's message names (468 T48, the module's doc), read on the lines after its `panicked at` line: `panic` the
/// test's file while its message is read; returns it for the next line, none once the message ends.
fn named_units(
    line: &str,
    panic: Option<String>,
    roots: &[std::path::PathBuf],
    add: &mut impl FnMut(Red),
) -> Option<String> {
    if let Some((_, at)) = line.split_once(PANICKED) {
        let path = at.split(':').next().unwrap_or_default().trim();
        return Some(format!("{WORKSPACE}{path}"));
    }
    let test = panic?;
    if line.trim().is_empty() || line.starts_with("note:") {
        return None;
    }
    let is_path = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/');
    for word in line.split(|c: char| !is_path(c)) {
        let word = word.trim_end_matches('.');
        let dotted = word
            .rsplit('/')
            .next()
            .and_then(|last| last.rsplit_once('.'))
            .is_some_and(|(stem, ext)| !stem.is_empty() && !ext.is_empty());
        if !word.contains('/') || word.starts_with("//") || !dotted {
            continue;
        }
        let file = under(word, roots);
        let file = file.strip_prefix("./").unwrap_or(&file).to_owned();
        add(Red {
            unit: format!("{file} named by {test} test"),
            kind: Kind::Named {
                file,
                test: test.clone(),
            },
        });
    }
    Some(test)
}

/// A guard message's unit from its `GUARD MESSAGE <why>: <guard> <kind>, key <key>, ...` line (the module's doc); none for another.
fn message(line: &str) -> Option<Red> {
    let (why, rest) = line.strip_prefix(MESSAGE)?.split_once(": ")?;
    let (head, tail) = rest.split_once(", key ")?;
    let key = tail.split(',').next()?.trim();
    let mut words = head.split_whitespace();
    let (guard, kind) = (words.next()?, words.next()?);
    Some(Red {
        unit: format!("{MESSAGE_UNIT}{key} {guard} {kind}: {why}"),
        kind: Kind::Message {
            guard: guard.to_owned(),
            owed: UNREVIEWED.contains(&why),
        },
    })
}

/// `path` from the tree's root where one of `roots` holds it, else whole.
fn under(path: &str, roots: &[std::path::PathBuf]) -> String {
    roots
        .iter()
        .find_map(|r| Path::new(path).strip_prefix(r).ok())
        .map_or_else(|| path.to_owned(), |p| p.to_string_lossy().into_owned())
}

/// A suite job's guard file: a shard's `.<k>` and D6's `test-` spelling taken off.
fn suite_of(job: &str) -> String {
    let job = job.strip_prefix("test-").unwrap_or(job);
    match job.rsplit_once('.') {
        Some((head, k)) if !k.is_empty() && k.chars().all(|c| c.is_ascii_digit()) => {
            head.to_owned()
        }
        _ => job.to_owned(),
    }
}

/// Whether `red` names a change of `files` and `tasks` (the module's doc), `batch` the changes it is read over (a row's failing
/// lines, [`failing_lines`]).
fn touches(red: &Red, change: &Change, batch: &[Change]) -> bool {
    match &red.kind {
        Kind::Crates(dirs) => dirs.iter().any(|d| {
            let dir = format!("{d}/");
            change.files.iter().any(|f| f.starts_with(&dir))
        }),
        Kind::File(file)
        | Kind::Test(file)
        | Kind::Named { file, .. }
        | Kind::MdSize { file, .. } => change.files.iter().any(|f| f == file),
        Kind::Suite(guard) | Kind::Message { guard, .. } => {
            let stem = guard.strip_suffix(".sh").unwrap_or(guard);
            let test = format!("tests/hooks/test-{stem}.");
            let snake = stem.replace('-', "_");
            let sources = [
                format!("rust/guard/src/guards/{snake}"),
                format!("rust/guard/shared/src/guards/{snake}"),
            ];
            change.files.iter().any(|f| {
                Path::new(f)
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy() == *guard)
                    || f.starts_with(&test)
                    || (stem.ends_with("-hooks")
                        && sources.iter().any(|s| f.starts_with(s.as_str())))
            })
        }
        Kind::Row(row) => {
            let named = row.split_once(": ").map_or(Vec::new(), |(head, _)| {
                head.split(", ").map(str::trim).collect::<Vec<_>>()
            });
            let by_task = !named.is_empty()
                && named.iter().all(|t| {
                    // a task as the landing's `T=` wrote it: `T12`, or `461:T12` in a landing of several features (461 T101)
                    let digits = |d: &str| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit());
                    let id = t
                        .split_once(':')
                        .map_or(*t, |(f, id)| if digits(f) { id } else { "" });
                    id.strip_prefix('T').is_some_and(digits)
                })
                && named.iter().any(|t| change.tasks.iter().any(|c| c == t));
            let failing = failing_lines(row);
            let held = |c: &Change| c.files.iter().any(|f| failing.contains(f));
            let by_file = if batch.iter().any(held) {
                held(change)
            } else {
                change.files.iter().any(|f| row.contains(f.as_str()))
            };
            by_task || by_file
        }
        Kind::Stamp => false,
    }
}

/// The files of a row's failing lines (477 T194): each `<path>:<line>` of its text, a word of path characters holding a `/` with
/// a `:` and a digit after it - the place a check found wrong, beside the documents its message cites.
fn failing_lines(row: &str) -> BTreeSet<String> {
    let is_path = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/');
    let mut out = BTreeSet::new();
    let mut rest = row;
    while let Some(at) = rest.find(|c: char| is_path(c)) {
        let word_len = rest[at..]
            .find(|c: char| !is_path(c))
            .unwrap_or(rest.len() - at);
        let (word, after) = rest[at..].split_at(word_len);
        if word.contains('/')
            && after
                .strip_prefix(':')
                .is_some_and(|a| a.starts_with(|c: char| c.is_ascii_digit()))
        {
            out.insert(word.to_owned());
        }
        rest = after;
    }
    out
}

/// What a first pass's refusal names (461 T15's plan review, rounds 1 and 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// No first-pass row among the units: the first pass did not refuse.
    None,
    /// The rows naming no change of the batch (a hold naming none of its tasks, never read by the paths it names; a lock; a round
    /// no task of it owes): the runner stops, nothing ejected.
    Unnamed(Vec<String>),
    /// A HOLD (461 T109): a started task's mark holds the landing of the changes its rows name by task, until that task lands - a
    /// wait, no change's red; or a FILING's wait (462 T636, [`filing`]): a change every row naming which a filing clears, held until
    /// the filing reaches the base. The rows' units, the commands they name (`make land`, or the filing's), and the changes held, by
    /// their indices, in order.
    Held {
        rows: Vec<String>,
        commands: Vec<String>,
        waiting: Vec<usize>,
    },
    /// Every row names one change or more: the changes any row names, by their indices, in order, each with the rows naming it,
    /// whole - a refusal is routed to its builder with its own command, never read as a red (461 T109).
    Named(Vec<(usize, Vec<String>)>),
}

/// A closing tick's row (`task`'s `tick.rs`, `closing_said`): its reasons follow.
const CLOSING: &str = "tick: refused - this tick would close the feature, and:";
/// The closing check's report reason (`reviews`' `closing.rs`, `first_reasons`): `<spec> has no report.md - `make feature-report
/// F=<f> WRITE=1` writes it (FR-009)`, read by its command and its end.
const REPORT: (&str, &str) = (
    " has no report.md - `make feature-report F=",
    " WRITE=1` writes it",
);
const REPORT_END: &str = "(FR-009)";
/// The claims refusal a check's filing answers (`land`'s `claims_wait.rs`, `claims_cure`): owed, none in flight.
const CLAIMS_OWED: &str = "claims-gate.sh: a claim is owed a check and none is in flight - ";

/// Whether a first-pass row is a FILING (462 T636): what clears it is a record the session files - `make feature-report` for a
/// closing tick whose every reason is the missing report, `make claims-checked` for a claim owed its check with none in flight -
/// never a change to the code, so a fresh builder handed it can only hand the same commit in again (lane-65's repair r101). A
/// closing tick owing anything else (a carried measurement, the implementation check, an arbiter fix) is no filing. A knob: another
/// row joins it once a filing alone is shown to clear it.
fn filing(text: &str) -> bool {
    if text.starts_with(CLAIMS_OWED) {
        return true;
    }
    let Some((_, reasons)) = text.split_once(CLOSING) else {
        return false;
    };
    let parts: Vec<&str> = reasons.split(REPORT_END).map(str::trim).collect();
    let (last, each) = parts.split_last().unwrap_or((&"x", &[]));
    last.is_empty()
        && !each.is_empty()
        && each.iter().all(|p| {
            p.split_once(REPORT.0)
                .is_some_and(|(spec, rest)| !spec.is_empty() && rest.ends_with(REPORT.1))
        })
}

/// A tick refused for an open tooling fix alone (`reviews`' `closing::fix_hold`, feature 379's ordering guard), after its tasks.
const ORDERING: &str = ": tick: refused - the round arbiter's tooling fix is open";

/// Whether a first-pass row is an ORDERING wait (468 T164): its tasks' tick refused for the round arbiter's tooling fix alone, open
/// and not yet on main - no judgment of the change's code, which a builder handed it could only hand in again, and which clears once
/// the fix lands. Lane-170 (2026-12-05 04:05Z) ejected 463 T151 on such a row, its revert failed, and none of its 24 changes landed.
fn ordering(text: &str) -> bool {
    text.split_once('\n')
        .map_or(text, |(head, _)| head)
        .contains(ORDERING)
}

/// The commands a filing row names in backquotes (`make feature-report F=358 WRITE=1`, `make claims-checked`), each once.
fn filed(row: &str, out: &mut Vec<String>) {
    for cmd in row.split('`').skip(1).step_by(2) {
        if cmd.starts_with("make ") && !out.iter().any(|c| c == cmd) {
            out.push(cmd.to_owned());
        }
    }
}

/// The tasks a hold row holds: those its ` - and <tasks> cannot land beside it` names (`land/ready.rs`'s `hold`, which names every
/// task of the landing); none where the row is no hold or names none.
fn held_tasks(row: &str) -> Vec<&str> {
    row.strip_prefix(HOLD)
        .and_then(|r| r.split_once(BESIDE))
        .and_then(|(head, _)| head.rsplit_once(" - and "))
        .map_or(Vec::new(), |(_, tasks)| tasks.split_whitespace().collect())
}

/// The `make land` commands a row names in parentheses (`land them together (make land F=461 T="T36 T107")`), each once.
fn commands(row: &str, out: &mut Vec<String>) {
    for (_, rest) in row
        .match_indices("(make land ")
        .map(|(i, _)| row.split_at(i + 1))
    {
        let cmd = rest.split_once(')').map_or(rest, |(c, _)| c).to_owned();
        if !out.contains(&cmd) {
            out.push(cmd);
        }
    }
}

/// THE BATCH'S OWN TIER-REVIEW ROW (464 T113, T127): the plan gate's row owing the review of batch `batch` (`l7r_gate_plan`'s
/// `tier_review_owed_for`, its entry `lane batch <batch> (tier-review-red)`) is the review the gated attempt already carries as its
/// units - never a row naming no change, which stopped the runner on batches lane-28, lane-31 and lane-32 (2026-11-30) with their
/// one fix-up never asked. The caller asks it only while the batch's review is red (`tier_review::state`). It is read by the BATCH
/// ID the row names ([`names_batch`]), not its head: the first pass shows a refusal's last 600 characters, so lane-36's seven
/// findings cut the head to `ew-red)` and T113's reading by the whole head stopped its runner (2026-11-30). Each such row is dropped
/// from `reds`; true where one was. A plan-gate row whose readable heads owe another entry stays (the algorithmically easier route:
/// it is read as before).
pub fn drop_own_review_row(reds: &mut Vec<Red>, batch: &str) -> bool {
    let own = format!("lane batch {batch}");
    let before = reds.len();
    reds.retain(|r| match &r.kind {
        Kind::Row(text) => {
            let others = text
                .split(" | ")
                .filter(|s| entry_head(s))
                .any(|s| !own_head(s, &own));
            !(text.starts_with("plan-gate.sh:") && names_batch(text, batch) && !others)
        }
        _ => true,
    });
    reds.len() != before
}

/// Whether a plan-gate row names batch `batch`'s open review findings by its id: the entry's reason (`batch <id> has tier review
/// findings open`) or the command it names (`BATCH=<id> `), whichever the cut left.
fn names_batch(text: &str, batch: &str) -> bool {
    text.contains(&format!("batch {batch} has tier review findings open"))
        || text.contains(&format!("BATCH={batch} "))
}

/// Whether an entry head is the batch's own `<own> (tier-review-red)`, whole or cut from the front (its `what` a suffix of `own`).
fn own_head(segment: &str, own: &str) -> bool {
    let what = segment
        .split_once("plan-gate.sh: ")
        .map_or(segment, |(_, w)| w);
    what.strip_suffix(" (tier-review-red)")
        .is_some_and(|w| !w.is_empty() && own.ends_with(w))
}

/// Whether a plan-gate row's segment is an owed entry's head, `<what> (<rule>)` with the rule lower-case words and hyphens (the
/// gate's `printf "  %s (%s)"`) - a reason's closing `(464 T28)` or `(FR-004)` is not.
fn entry_head(segment: &str) -> bool {
    segment
        .strip_suffix(')')
        .and_then(|s| s.rsplit_once(" ("))
        .is_some_and(|(what, rule)| {
            !what.is_empty()
                && !rule.is_empty()
                && rule.chars().all(|c| c.is_ascii_lowercase() || c == '-')
        })
}

/// Whether `red` is a preflight md-size row on a file several of `changes` hold (468 T284): its growth is theirs together, so no one
/// builder's answer - each handed it back hands the same growth in again, and its route is the file's roll-over, the session's - so
/// it is read as a row naming no change, the session's stop (the algorithmically easier route: one rule beside the no-change one,
/// against a split of the growth among the changes).
fn shared(red: &Red, changes: &[Change]) -> bool {
    matches!(red.kind, Kind::MdSize { .. })
        && changes.iter().filter(|c| touches(red, c, changes)).count() > 1
}

/// The first pass's refusal among `reds` over `changes` (the [`Refusal`] cases): a row naming no change stops the batch, though
/// another names one - nothing lands while it stands, and its named change is ejected on the resume once it clears; else a hold
/// naming changes by task leaves them waiting (461 T109: batch 461-5 ejected T36 and T87 on a hold that ended when T107 landed,
/// read by the paths its text names), whatever the other rows name - the rest runs again and meets its own refusal afresh. A
/// change every row naming which is a filing waits the same way (462 T636: lane-65 ejected 358 T15 for its feature's report and an
/// owed claim check, both filed within minutes, and repair r101 owed a fresh builder only to hand the same commit in again).
#[must_use]
pub fn refusal(reds: &[Red], changes: &[Change]) -> Refusal {
    let rows: Vec<(&Red, &String)> = reds
        .iter()
        .filter_map(|r| match &r.kind {
            Kind::Row(text) | Kind::MdSize { line: text, .. } => Some((r, text)),
            _ => None,
        })
        .collect();
    if rows.is_empty() {
        return Refusal::None;
    }
    let (mut unnamed, mut held, mut cmds) = (Vec::new(), Vec::new(), Vec::new());
    let mut waiting: BTreeSet<usize> = BTreeSet::new();
    for &(r, text) in &rows {
        let tasks = held_tasks(text);
        let holds: Vec<usize> = (0..changes.len())
            .filter(|&i| changes[i].tasks.iter().any(|t| tasks.contains(&t.as_str())))
            .collect();
        if !holds.is_empty() {
            waiting.extend(holds);
            held.push(r.unit.clone());
            commands(text, &mut cmds);
        } else if text.starts_with(HOLD)
            || !changes.iter().any(|c| touches(r, c, changes))
            || shared(r, changes)
        {
            unnamed.push(r.unit.clone());
        }
    }
    if !unnamed.is_empty() {
        return Refusal::Unnamed(unnamed);
    }
    // A FILING'S WAIT (462 T636): a change every row naming which is a filing waits, the rows' commands named, never ejected; and an
    // ORDERING WAIT the same (468 T164) - a snapshot batch holds each kind out alike, the rest landing past it (468 T176)
    for (i, change) in changes.iter().enumerate() {
        let naming: Vec<&(&Red, &String)> = rows
            .iter()
            .filter(|(r, _)| touches(r, change, changes))
            .collect();
        if naming.is_empty() || !naming.iter().all(|(_, t)| filing(t) || ordering(t)) {
            continue;
        }
        waiting.insert(i);
        for (r, text) in naming {
            if !held.contains(&r.unit) {
                held.push(r.unit.clone());
                filed(text, &mut cmds);
            }
        }
    }
    if !waiting.is_empty() {
        return Refusal::Held {
            rows: held,
            commands: cmds,
            waiting: waiting.into_iter().collect(),
        };
    }
    Refusal::Named(
        (0..changes.len())
            .filter_map(|i| {
                let texts: Vec<String> = rows
                    .iter()
                    .filter(|(r, _)| touches(r, &changes[i], changes))
                    .map(|(_, t)| (*t).clone())
                    .collect();
                (!texts.is_empty()).then_some((i, texts))
            })
            .collect(),
    )
}

/// The verdict on `reds` over `changes` (the module's doc).
#[must_use]
pub fn attribute(reds: &[Red], changes: &[Change]) -> Verdict {
    let mut placed: Vec<(usize, Vec<String>)> = Vec::new();
    let mut several: BTreeSet<usize> = BTreeSet::new();
    // a failing test's file, or a path its message names (468 T48), a change holds stands for its crate's `test` red; one no change
    // holds is dropped, its crate's standing
    let held = |r: &Red| changes.iter().any(|c| touches(r, c, changes));
    let tests: Vec<&String> = reds
        .iter()
        .filter_map(|r| match &r.kind {
            Kind::Test(f) | Kind::Named { test: f, .. } if held(r) => Some(f),
            _ => None,
        })
        .collect();
    let stands = |r: &&Red| match &r.kind {
        Kind::Test(_) | Kind::Named { .. } => held(r),
        Kind::Crates(dirs) if r.unit.ends_with(" test") => !tests
            .iter()
            .any(|f| dirs.iter().any(|d| f.starts_with(&format!("{d}/")))),
        _ => true,
    };
    for red in reds.iter().filter(stands) {
        let names: Vec<usize> = (0..changes.len())
            .filter(|&i| touches(red, &changes[i], changes))
            .collect();
        if names.is_empty() {
            return Verdict::Unplaced;
        }
        let [one] = names[..] else {
            several.extend(names);
            continue;
        };
        match placed.iter_mut().find(|(i, _)| *i == one) {
            Some((_, units)) => units.push(red.unit.clone()),
            None => placed.push((one, vec![red.unit.clone()])),
        }
    }
    if !several.is_empty() {
        several.extend(placed.iter().map(|(i, _)| *i));
        return Verdict::Candidates(several.into_iter().collect());
    }
    if placed.is_empty() {
        return Verdict::Unplaced;
    }
    placed.sort_by_key(|(i, _)| *i);
    Verdict::Placed(placed)
}

#[cfg(test)]
mod tests;
