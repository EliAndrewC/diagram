// What a red batch's attempt is red in, and which of its changes the gate's own record names for it. It makes no file call: the
// caller hands in the event log's lines, the attempt's span, its tree and the lines' clones ([`Place`]), its output and each
// change's delta, and gets the red units and the verdict back.
//
// The red units, read from the record of the attempt alone:
//
// - A red Phase line of a step of [`STEPS`] whose span lies inside the attempt's and whose `clone` is the lane's tree, since
//   builders in other trees write to the same log at the same time. One unit a line, `<crate dir> <step>`; a line naming several
//   crates is one unit over all of them (`<dir> <dir> <step>`, the first [`NAMED`] dirs and `(+<k> more)`) and names every change
//   under any of them. It is a unit a line and not a unit a crate because a `cover-build` compiles a whole crate family, and its
//   red says only that one of them failed: with a unit a crate, an innocent change under another crate of the family would be
//   ejected beside the culprit. A `build` line naming several crates is no unit at all: it is the test builds joined ahead of
//   each crate's own (`rust/gate/crates/rustc/src/rustc/kept/joined.rs`), and the crate that does not compile has a red line of
//   its own after it.
// - A file with lines no test reaches, from the cover step's `<path> - lines no test reaches: <lines>` line in the output, one
//   unit a file, `<file> cover-run`. The crate's `cover-run` Phase line is green then, so without this the record would hold no
//   unit. The path is read from the tree's root, and one outside the tree is kept whole. A failed cover run names its crate on a
//   red Phase line and never a file, so the two do not meet over one crate.
// - A failing test, from cargo's `thread '<test>' panicked at
//   <path>:<line>:<col>:` line, its path from the workspace's root (`rust/`), one unit a file, `<file> test`. Where a change's
//   delta holds that file, it stands in for its crate's `test` unit, which would name every change under the crate. One that no
//   change holds is dropped, and the crate's unit stands.
// - A path that a failing test's message names, on the lines after its `panicked at` line up to the first blank or `note:` line,
//   one unit a path, `<path> named by <test file> test`. A check of the whole repository lives in one crate and names the file it
//   found wrong anywhere, so its crate's `test` unit would name whoever changed that crate and not whoever broke the file. It
//   stands in for the crate's unit, or is dropped, as a failing test's file is. A path is a word of path characters holding a `/`
//   and a dotted last part, its `:<line>` cut off, an absolute one read from the tree's root. It is matched by file and not by
//   line, the easier route, since a change is known by its paths ([`Change::files`]).
// - A file found wrong by a check of `make hooks-test` that is no guard's suite (`findings.rs`), one unit a file,
//   `<file> named by <check>`, read as a failing test's message is.
// - A red hook suite, from `make hooks-test`'s `HOOK TESTS FAILED: <job>` line, one unit `hooks <guard file>`. The job is its
//   guard's file name (`agent-model-hooks.sh`) or a shard of it (`agent-model-hooks.sh.3`), and `test-<name>-hooks.sh` is read
//   too.
// - A guard message that the `guard-messages` check names, from its `GUARD MESSAGE <why>: <guard> <kind>, key <key>,
//   ...` line, one unit a wording, `guard-message <key> <guard> <kind>: <why>`. It names its change as its guard's suite does.
//   One that no review has ruled on yet rides ([`Red::rides`]): the batch's fix-up answers it, wherever it is placed, since all
//   it needs is one message-check, whose verdict reaches the batch only in the fix-up's commit. One that failed its review, or
//   has grown past its budget since it passed, is its change's red and is ejected.
// - A first-pass refusal, each row under `make land`'s `Every refusal:` line, two spaces in, one unit `first-pass <row>`. Lines
//   after it that are indented deeper are more of the same refusal and are read as one with it: taken as rows of their own they
//   would name no change.
// - The green-gate stamp's refusal, which `make land` asks for again once every gate it named ran green ([`STAMP`]), one unit a
//   stale area its `gate-stamp` lines name two spaces in, `land-stamp <area>: <why>`, or `land-stamp` and the line itself where
//   none is read. It is the lane's own red and names no change, so the caller stops with the batch open and does not look for a
//   culprit.
// - A markdown file past its size bar, from the `md-size: <file> is <N> bytes` lines ([`MD_SIZE`]) of `make done`'s preflight
//   refusal ([`PREFLIGHT`]), one unit a file, `<file> md-size`, read as a first-pass row whose text is the line whole. A change
//   whose delta holds the file is given the line, and a file no change holds is a row naming no change. The check's other lines
//   (`was moved from`, `is not a row`) name no size and are no unit, nor are such lines with no preflight failure beside them.
//
// Which changes a unit names:
//
// - A crate's: every change whose delta has a path under the crate's directory. A crate's dependents are not counted, so a change
//   to `core` that turns `lane`'s tests red is placed on nobody here and is left to the caller's search.
// - A file's: every change whose delta holds that path.
// - A suite's: every change that holds the guard's script of that name, its `tests/hooks/test-<stem>.` files, or its guard's
//   sources (`<snake>*` in a directory of `l7r_paths::guard_files::MODULE_DIRS`, the stem's dashes as underscores).
// - A row's: the changes whose tasks the row opens with (`T13, T14: ...`, the first pass's own form for a task's refusal), and
//   those with a path the row's text names. Where one of the row's refusals ([`refusals`]) names a failing line
//   (`<path>:<line>`), that refusal is read by those files alone, whether or not a change holds one. A push row is read by what
//   its check said, never by the document its refusal cites nor by the place an owed notice names: the change that last edited a
//   cited document is not at fault. Where several changes hold a failing line's file, the caller leaves it in the delta of the
//   one that last wrote it alone, and in none where a commit of `develop` outside the set did
//   (`rust/gate/crates/lane_batch/src/run/last_wrote.rs`).
//
// The verdict ([`attribute`]): where every red unit names exactly one change, those changes are placed, each with its units.
// Where every unit names a change and some unit several, the changes any unit names are the candidates; a change that one unit
// names alone joins them and is not ejected first, the easier route, since the halving finds it in its turn. Anything else is
// unplaced, no unit read or a unit that no change touches, and the caller searches over every change that ran.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use serde_json::Value;

use crate::place::{package_of, Place};

pub use another::{another, another_of, shown, tests_alone};
pub use cases::{cases, suites, Case};
pub use contested::{contested, Contested};

// The Phase steps whose red is a unit of its crates.
pub const STEPS: &[&str] = &[
    "test",
    "lint",
    "cover-build",
    "cover-run",
    "build",
    "format",
];
// The steps whose crate red one pass of a fix-up builder fixes.
const ONE_PASS: [&str; 2] = ["lint", "format"];
// `make hooks-test`'s line for a red suite (the Makefile's `hooks-test` recipe).
const SUITE: &str = "HOOK TESTS FAILED: ";
// The gate's line for a guard message owed a review or a cut (`l7r-guard messages check`,
// `rust/guard/src/suite_tools/messages.rs`).
const MESSAGE: &str = "GUARD MESSAGE ";
// The `<why>`s of a wording no review has ruled on yet: one message-check, its verdict recorded, answers it.
const UNREVIEWED: [&str; 2] = [
    "NEW OR CHANGED, NOT REVIEWED",
    "NEW OR CHANGED AND OVER BUDGET",
];
// A guard message's unit opens with this, its key after it.
pub const MESSAGE_UNIT: &str = "guard-message ";
// The cover step's line for a file with lines no test reaches (`rust/gate/crates/rustc/src/rustc.rs`'s `cover_ran`):
// `<path> - lines no test reaches: <lines>`.
const UNREACHED: &str = " - lines no test reaches: ";
// cargo's line for a failing test (`thread '<name>' panicked at <path>:<line>:<col>:`), its path from the workspace's root, [`WORKSPACE`].
const PANICKED: &str = "' panicked at ";
const WORKSPACE: &str = "rust/";
// A file unit's step, written as a crate unit's is, `<file> <step>`.
const COVER_RUN: &str = "cover-run";
// `make land`'s line that opens the first pass's refusals, where it refused before anything ran. The rows follow, [`ROW_INDENT`]
// in, and a row's own further lines deeper still.
const ROWS: &str = "Every refusal:";
// A first-pass row's indent; a line of the block indented deeper continues the row above it.
const ROW_INDENT: &str = "  ";
// How the row of a first-pass hold opens (`held by <the mark's task>`), and the clause that names the tasks it holds.
const HOLD: &str = "held by ";
const BESIDE: &str = " cannot land beside it";
// A first-pass row's unit is cut to this many characters (the line `make lane-wait` prints stays one line).
const ROW_CUT: usize = 120;
// A first-pass row's unit opens with this, the row's text after it.
pub const ROW_UNIT: &str = "first-pass ";
// A `push-checks` first-pass row, and what opens each refusal in it, `sync-with-main: <its refusal>`
// (`rust/gate/crates/cohort/src/push.rs`'s `CHECKS`).
const PUSH_ROW: &str = "push-checks:";
const REFUSING: &str = "sync-with-main: ";
// The `push-checks` refusals that one fix-up pass fixes: spec-lint's, a finding in a spec file the batch's own change wrote, and
// spec-paths', whose every line gives the words to write (498 T09). A knob: another refusal joins it once a fix-up is shown to
// answer it.
const FIXABLE: &[&str] = &[
    "spec-lint found something",
    "spec-paths found a new reference",
];
// `make land`'s line where the green-gate stamp still refuses after the gates it named ran green
// (`rust/gate/crates/land_run/src/long_runs.rs`), and the stamp's own line, under which the stale areas stand [`ROW_INDENT`] in
// (`rust/gate/crates/tree/src/stamp.rs`).
pub const STAMP: &str =
    "land: the gates it named are green, but the green-gate stamp still refuses";
const STAMP_LINE: &str = "gate-stamp:";
// A stamp refusal's unit opens with this, its stale area's line after it.
pub const STAMP_UNIT: &str = "land-stamp";
// `make done`'s line for a preflight red, where `make quick` failed and nothing expensive ran, and the md-size check's line for a
// file past its bar, `md-size: <file> is <N> bytes, ...`.
pub const PREFLIGHT: &str = "GATE FAILED: preflight";
pub const MD_SIZE: &str = "md-size: ";
// An md-size unit's step, after its file.
const MD_SIZE_STEP: &str = "md-size";
// A several-crate unit names this many of its crates and counts the rest, so the owed line stays one line (GUESS knob, a reading aid).
const NAMED: usize = 3;

// One red unit and what it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Red {
    // As the `run` line's `red` and a repair entry's `units` write it.
    pub unit: String,
    kind: Kind,
}

// What a red is run again over ([`Red::rerun`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rerun {
    // The crates' directories, from the tree's root.
    Crates(Vec<String>),
    // A hook suite's guard file.
    Suite(String),
}

impl Red {
    // Whether this is a first-pass row (the `first-pass` unit), or a preflight md-size red, which is read as one.
    #[must_use]
    pub fn is_row(&self) -> bool {
        matches!(self.kind, Kind::Row(_) | Kind::MdSize { .. })
    }

    // Whether this is a crate's red Phase line of `step`. The correctness tier asks it to drop its `lint` lines, which it reports
    // and never ejects for.
    #[must_use]
    pub fn of_step(&self, step: &str) -> bool {
        matches!(self.kind, Kind::Crates(_))
            && self
                .unit
                .strip_suffix(step)
                .is_some_and(|u| u.ends_with(' '))
    }

    // The crates' directories of a red `test` Phase line. None for any other unit.
    #[must_use]
    pub fn tested_crates(&self) -> &[String] {
        match &self.kind {
            Kind::Crates(dirs) if self.unit.ends_with(" test") => dirs,
            _ => &[],
        }
    }

    // The crates' directories of a red `test` or `build` Phase line: what the correctness tier runs on `develop` alone, since a crate that
    // does not build there is `develop`'s own red as a failing test is. None for any other unit.
    #[must_use]
    pub fn probed_crates(&self) -> &[String] {
        match &self.kind {
            Kind::Crates(dirs) if self.of_step("test") || self.of_step("build") => dirs,
            _ => &[],
        }
    }

    // The failing test's file, from the tree's root, of a unit that is that file or a path its message names. None for any other unit, a
    // path a shell check's finding names among them.
    #[must_use]
    pub fn test_file(&self) -> Option<&str> {
        match &self.kind {
            Kind::Test(test) => Some(test),
            Kind::Named { test, .. } if test.ends_with(".rs") => Some(test),
            _ => None,
        }
    }

    // How this red alone is run again, asked of the crates `tree` holds: the crates of a red `test` or `build` Phase line, the crate
    // of a failing test's file, or a hook suite by its guard. None for any other unit, whose red no such run can show gone.
    #[must_use]
    pub fn rerun(&self, tree: &Path) -> Option<Rerun> {
        match &self.kind {
            Kind::Crates(dirs) if self.of_step("test") || self.of_step("build") => {
                Some(Rerun::Crates(dirs.clone()))
            }
            Kind::Test(test) | Kind::Named { test, .. } => {
                package_of(tree, test).map(|c| Rerun::Crates(vec![c]))
            }
            Kind::Suite(guard) => Some(Rerun::Suite(guard.clone())),
            _ => None,
        }
    }

    // The crates' directories of a red `lint` or `format` Phase line: what the lane's own lint fix runs over before it asks a
    // fix-up builder. None for any other unit.
    #[must_use]
    pub fn lint_crates(&self) -> &[String] {
        match &self.kind {
            Kind::Crates(dirs) if ONE_PASS.iter().any(|s| self.of_step(s)) => dirs,
            _ => &[],
        }
    }

    // Whether one pass of a fix-up builder fixes it: a file the cover step lists, a crate's red `lint` or `format` line, a
    // first-pass row of [`fixable`]'s, or a guard message that rides. A crate's red `cover-run` line is none, though its unit
    // ends in the same word as such a file's: it is a failed run, a test failing under coverage. So this reads the kind and not
    // the unit's words.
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

    // A first-pass row's whole text, or an md-size red's line, for the fix-up's brief to carry whole (the unit cuts a row to
    // [`ROW_CUT`] characters). None for any other unit.
    #[must_use]
    pub fn row_text(&self) -> Option<&str> {
        match &self.kind {
            Kind::Row(text) | Kind::MdSize { line: text, .. } => Some(text),
            _ => None,
        }
    }

    // An md-size red's file, for a caller that has to name a file several changes hold; none for any other unit.
    #[must_use]
    pub fn md_size_file(&self) -> Option<&str> {
        match &self.kind {
            Kind::MdSize { file, .. } => Some(file),
            _ => None,
        }
    }

    // Whether it is a guard message no review has ruled on yet. Such a red is one pass's and the batch's fix-up's, wherever the
    // record places it. A wording no change of the set carries is red in every set, so a halving over it would eject every
    // change, one by one.
    #[must_use]
    pub fn rides(&self) -> bool {
        matches!(self.kind, Kind::Message { owed: true, .. })
    }

    // Whether it is a first-pass row that is no hold, or an md-size red, and names `change`. It is asked of the batch's changes
    // and of its fix-up's own delta. There, a row that the fix-up's edit of the engine left (a claim now owed, a declaration) is
    // the fix-up's to answer, whether or not a change of the batch holds that file too.
    #[must_use]
    pub fn row_naming(&self, change: &Change) -> bool {
        (matches!(&self.kind, Kind::Row(text) if !text.starts_with(HOLD))
            || matches!(self.kind, Kind::MdSize { .. }))
            && touches(self, change)
    }

    // Whether it is a first-pass row with a failing line in `file`.
    #[must_use]
    pub fn fails_in(&self, file: &str) -> bool {
        matches!(&self.kind, Kind::Row(text) if refusals(text)
            .iter()
            .any(|r| places(&failing_lines(r), file)))
    }
}

// Whether a first-pass row is one that a fix-up's one pass fixes: a `push-checks` row whose every refusal is of [`FIXABLE`]. It
// is read by the refusals' own words and never by the paths they name, which a long refusal may have cut away.
fn fixable(text: &str) -> bool {
    let mut refusing = text.split(REFUSING).skip(1).peekable();
    text.starts_with(PUSH_ROW)
        && refusing.peek().is_some()
        && refusing.all(|r| FIXABLE.iter().any(|f| r.starts_with(f)))
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Kind {
    // The crates' directories one Phase line names, from the tree's root.
    Crates(Vec<String>),
    // A file the cover step names, from the tree's root.
    File(String),
    // A failing test's file, from the tree's root.
    Test(String),
    // A path, from the tree's root, that a failing test's message or a shell check's finding names, and what names it: that
    // test's file, or that check.
    Named { file: String, test: String },
    // A guard's file name.
    Suite(String),
    // A guard message's guard (`no-branch-hooks`), and whether no review has ruled on its wording yet.
    Message { guard: String, owed: bool },
    // A first-pass row, whole.
    Row(String),
    // A stale area of the green-gate stamp that `make land` asked again after green gates. No change's.
    Stamp,
    // A file past its md-size bar in a preflight red, from the tree's root, and its md-size line whole. Read as a row.
    MdSize { file: String, line: String },
}

// A change as attribution reads it: the paths its delta touches, and its tasks, each as the landing's `T=` named it, `T12`, or
// `461:T12` in a landing of several features. The first-pass rows name it back in the same form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub files: Vec<String>,
    pub tasks: Vec<String>,
}

// The verdict on a red attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    // Each placed change, by its index among the changes, with its units, in the changes' order.
    Placed(Vec<(usize, Vec<String>)>),
    // Every unit names a change and some unit several: the changes any unit names, by their indices, in order. A halving runs
    // over these alone, the batch's other changes riding with each set it runs (`l7r_gate_lane_batch::halve`).
    Candidates(Vec<usize>),
    Unplaced,
}

// The text with its ANSI color sequences (`ESC [ ... m`) taken out.
pub fn plain(text: &str) -> String {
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

// The step of a `make static` step's Phase line (`scripts/gates/static-run.sh` writes one a step, as it ends).
pub const STATIC: &str = "static";

// Whether the event `e` lies inside `span` and ran in the tree of `place` (the readers' common test).
fn ours(e: &Value, span: (&str, &str), place: &Place) -> bool {
    let (t0, t1) = (
        e["t0"].as_str().unwrap_or_default(),
        e["t1"].as_str().unwrap_or_default(),
    );
    t0 >= span.0
        && !t1.is_empty()
        && t1 <= span.1
        && e["clone"].as_str().is_some_and(|c| place.is(c))
}

// The red `make static` steps of an attempt so far, for a reader of a gate that is still running. Where `make done` runs the
// static checks beside its other phases, it shows their output only after those have ended, so each red step is read here from
// its own Phase line: its kept `log` (relative to the common git directory, empty where the step kept none) and its first
// `findings`, in the order written, of the lines inside `span` and in the tree of `place`. A step's text is an output of its own
// to [`reds`].
#[must_use]
pub fn static_reds(
    events: &[Value],
    span: (&str, &str),
    place: &Place,
) -> Vec<(String, Vec<String>)> {
    events
        .iter()
        .filter(|e| {
            e["ev"] == "Phase" && e["step"] == STATIC && e["code"] != 0 && ours(e, span, place)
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

// The red units of an attempt: its red Phase lines among `events`, inside `span` (`t0` and `t1` as the event log stamps them) and in
// the tree of `place`, and its red suites and first-pass rows in `output`; each unit once, in the order read.
#[must_use]
pub fn reds(events: &[Value], span: (&str, &str), place: &Place, output: &str) -> Vec<Red> {
    let roots = place.roots();
    let mut out: Vec<Red> = Vec::new();
    let mut add = |r: Red| {
        if !out.contains(&r) {
            out.push(r);
        }
    };
    for e in events {
        let step = e["step"].as_str().unwrap_or_default();
        if e["ev"] != "Phase" || !STEPS.contains(&step) || e["code"] == 0 || !ours(e, span, place) {
            continue;
        }
        let crates: Vec<&str> = e["crates"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        // no crate, or a joined test build's, where each crate's own line follows
        if crates.is_empty() || (step == "build" && crates.len() > 1) {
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
    // the row being read, its continuation lines joined on
    let mut open: Option<String> = None;
    let row = |text: String| Red {
        unit: format!(
            "{ROW_UNIT}{}",
            text.chars().take(ROW_CUT).collect::<String>()
        ),
        kind: Kind::Row(text),
    };
    // the file of the failing test whose message is being read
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
    findings::units(&text, &roots, &mut add);
    stamp_units(&text, &mut add);
    md_size_units(&text, &roots, &mut add);
    out
}

// A unit for each file that a preflight red's md-size lines name with its size.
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

// The green-gate stamp's refusal after green gates: a unit for each stale area its `gate-stamp` lines name, or one of the
// refusal's own line where they name none.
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

// The units that one line of the output names by itself: a file with lines no test reaches, a failing test's file, a guard
// message, a red suite.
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

// The paths a failing test's message names, read on the lines after its `panicked at` line. `panic` is the test's file while its
// message is being read; returned is the same for the next line, none once the message ends.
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
    for file in findings::paths(line, roots) {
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

// A guard message's unit from its `GUARD MESSAGE <why>: <guard> <kind>, key <key>, ...` line; none for any other line.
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

// `path` from the tree's root where one of `roots` holds it, else whole.
fn under(path: &str, roots: &[std::path::PathBuf]) -> String {
    roots
        .iter()
        .find_map(|r| Path::new(path).strip_prefix(r).ok())
        .map_or_else(|| path.to_owned(), |p| p.to_string_lossy().into_owned())
}

// A suite job's guard file: a shard's `.<k>` and a `test-` before it taken off.
fn suite_of(job: &str) -> String {
    let job = job.strip_prefix("test-").unwrap_or(job);
    match job.rsplit_once('.') {
        Some((head, k)) if !k.is_empty() && k.chars().all(|c| c.is_ascii_digit()) => {
            head.to_owned()
        }
        _ => job.to_owned(),
    }
}

// Whether `red` names `change`, by the rules of this file's opening comment.
fn touches(red: &Red, change: &Change) -> bool {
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
            let sources = l7r_paths::guard_files::MODULE_DIRS
                .iter()
                .map(|d| format!("{d}{snake}"))
                .collect::<Vec<_>>();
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
                    // a task as the landing's `T=` wrote it: `T12`, or `461:T12` in a landing of several features
                    let digits = |d: &str| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit());
                    let id = t.split_once(':').map_or(*t, |(f, id)| {
                        if l7r_text::names::is_key(f) {
                            id
                        } else {
                            ""
                        }
                    });
                    id.strip_prefix(['T', 'S']).is_some_and(digits)
                })
                && named.iter().any(|t| change.tasks.iter().any(|c| c == t));
            let by_file = |refusal: &String| {
                let failing = failing_lines(refusal);
                change.files.iter().any(|f| {
                    if failing.is_empty() {
                        refusal.contains(f.as_str())
                    } else {
                        places(&failing, f)
                    }
                })
            };
            by_task || refusals(row).iter().any(by_file)
        }
        Kind::Stamp => false,
    }
}

// What a first pass's refusal names, and so what becomes of the batch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    // No first-pass row among the units: the first pass did not refuse.
    None,
    // The rows naming no change of the batch: a hold naming none of its tasks (never read by the paths it names), a lock, a round
    // no task of it owes, or an md-size row on a file several changes hold ([`shared`]). No change is ejected for them, since a
    // refusal that is no one change's fault would refuse each one's repair again.
    Unnamed(Vec<String>),
    // A wait, no change's red. Either a started task's mark holds the landing of the changes its rows name by task, until that
    // task lands; or every row naming a change is one that a filing clears ([`filing`]), and the change waits for the filing to
    // reach the base. The rows' units, the commands they name (`make land`, or the filing's), and the changes held, by their
    // indices, in order.
    Held {
        rows: Vec<String>,
        commands: Vec<String>,
        waiting: Vec<usize>,
    },
    // Every row names one change or more: the changes any row names, by their indices, in order, each with the rows naming it,
    // whole. A refusal is routed to its builder with its own command and is never read as a red.
    Named(Vec<(usize, Vec<String>)>),
}

// How a closing tick's row opens (`rust/gate/crates/task_tick/src/tick.rs`, `closing_said`); its reasons follow.
const CLOSING: &str = "tick: refused - this tick would close the feature, and:";
// The closing check's reason that a feature has no report, ``<spec> has no report.md - `make feature-report F=<f>
// WRITE=1` writes it (FR-009)``, read by its command and its end.
const REPORT: (&str, &str) = (
    " has no report.md - `make feature-report F=",
    " WRITE=1` writes it",
);
const REPORT_END: &str = "(FR-009)";
// The claims refusal that a check's filing answers (`rust/gate/crates/land_run/src/claims_wait.rs`, `claims_cure`): a check owed,
// none in flight.
const CLAIMS_OWED: &str = "claims-gate.sh: a claim is owed a check and none is in flight - ";

// Whether a first-pass row is cleared by a record the session files and never by a change to the code: `make feature-report`, for
// a closing tick whose every reason is the missing report, or `make claims-checked`, for a claim owed its check with none in
// flight. A fresh builder handed such a row could only hand in the same commit again. A closing tick that owes anything else as
// well is no filing. A knob: another row joins it once a filing alone is shown to clear it.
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

// The commands a filing row names in backquotes (`make feature-report F=358 WRITE=1`, `make claims-checked`), each once.
fn filed(row: &str, out: &mut Vec<String>) {
    for cmd in row.split('`').skip(1).step_by(2) {
        if cmd.starts_with("make ") && !out.iter().any(|c| c == cmd) {
            out.push(cmd.to_owned());
        }
    }
}

// The tasks a hold row holds: those its ` - and <tasks> cannot land beside it` names, which are every task of the landing. None
// where the row is no hold or names none.
fn held_tasks(row: &str) -> Vec<&str> {
    row.strip_prefix(HOLD)
        .and_then(|r| r.split_once(BESIDE))
        .and_then(|(head, _)| head.rsplit_once(" - and "))
        .map_or(Vec::new(), |(_, tasks)| tasks.split_whitespace().collect())
}

// The `make land` commands a row names in parentheses, as in `land them together (make land F=461 T="T36 T107")`, each once.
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

// Takes out of `reds` the plan gate's row that owes the review of batch `batch` itself; true where one was there. The attempt
// already carries that review as its units, and left in, the row would name no change and stop the runner with the batch's fix-up
// never asked. The caller asks it only while the batch's review is red.
//
// It is read by the batch id the row names ([`names_batch`]) and not by its head, which a long refusal may have cut away. A row
// whose readable heads owe another entry too stays: the easier route, and it is then read as any row is.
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

// Whether a plan-gate row names batch `batch`'s open review findings by its id: by the entry's reason
// (`batch <id> has tier review findings open`) or by the command it names (`BATCH=<id> `), whichever a cut left.
fn names_batch(text: &str, batch: &str) -> bool {
    text.contains(&format!("batch {batch} has tier review findings open"))
        || text.contains(&format!("BATCH={batch} "))
}

// Whether an entry head is the batch's own `<own> (tier-review-red)`, whole or cut from the front (its `what` a suffix of `own`).
fn own_head(segment: &str, own: &str) -> bool {
    let what = segment
        .split_once("plan-gate.sh: ")
        .map_or(segment, |(_, w)| w);
    what.strip_suffix(" (tier-review-red)")
        .is_some_and(|w| !w.is_empty() && own.ends_with(w))
}

// Whether a plan-gate row's segment is an owed entry's head, `<what> (<rule>)`, the rule in lower-case words and hyphens as the
// gate prints it. A reason that ends in a reference, such as `(FR-004)`, is not.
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

// Whether `red` is a preflight md-size row on a file that several of `changes` hold. Its growth is theirs together, so no one
// builder can answer it: each, handed it back, would hand in the same growth again. What clears it is the file's roll-over, which
// is the session's, so it is read as a row naming no change. The easier route: one more rule, and no split of the growth among
// the changes.
// PROCESS: FOREIGN_RED_EJECTS_NOTHING.shared_growth_no_builders
fn shared(red: &Red, changes: &[Change]) -> bool {
    matches!(red.kind, Kind::MdSize { .. })
        && changes.iter().filter(|c| touches(red, c)).count() > 1
}

// The first pass's refusal among `reds` over `changes`, the cases of [`Refusal`] tried in this order:
//
// - a row naming no change decides alone, though another names one: nothing lands while it stands, and the change is named again
//   once it clears;
// - a hold naming changes by task, or a change every row naming which is a filing, leaves those changes waiting whatever the
//   other rows name: the rest runs again and meets its own refusal afresh;
// - otherwise each row goes to the changes it names.
// PROCESS: FOREIGN_RED_EJECTS_NOTHING.foreign_row_ejects_nothing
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
            || !changes.iter().any(|c| touches(r, c))
            || shared(r, changes)
        {
            unnamed.push(r.unit.clone());
        }
    }
    if !unnamed.is_empty() {
        return Refusal::Unnamed(unnamed);
    }
    // a change waits where every row naming it is a filing, and those rows' commands are named
    for (i, change) in changes.iter().enumerate() {
        let naming: Vec<&(&Red, &String)> =
            rows.iter().filter(|(r, _)| touches(r, change)).collect();
        if naming.is_empty() || !naming.iter().all(|(_, t)| filing(t)) {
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
                    .filter(|(r, _)| touches(r, &changes[i]))
                    .map(|(_, t)| (*t).clone())
                    .collect();
                (!texts.is_empty()).then_some((i, texts))
            })
            .collect(),
    )
}

// The verdict on `reds` over `changes`, as this file's opening comment defines it.
#[must_use]
pub fn attribute(reds: &[Red], changes: &[Change]) -> Verdict {
    let mut placed: Vec<(usize, Vec<String>)> = Vec::new();
    let mut several: BTreeSet<usize> = BTreeSet::new();
    // a failing test's file that a change holds, or a path its message names that one holds, stands in for its crate's `test`
    // red; one that no change holds is dropped, and its crate's red stands
    let held = |r: &Red| changes.iter().any(|c| touches(r, c));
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
            .filter(|&i| touches(red, &changes[i]))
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

pub mod afresh;
pub mod alike;
mod another;
mod cases;
mod contested;
pub mod failed;
mod findings;
pub mod phases;
pub mod preflight;
mod words;
use words::places;
pub use words::{checks, failing_lines, refusals};

#[cfg(test)]
mod tests;
