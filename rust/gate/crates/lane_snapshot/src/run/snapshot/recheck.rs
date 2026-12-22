// A RED STAGING'S TIP NO LONGER HAS (feature 465 T20): before a snapshot batch's red owes a repair - a fix-up builder, an ejection's
// fix entry or an integrate entry where its revert cannot be made - or an eject, its failing check alone runs again over its crates
// on `staging`'s current tip, ONE run (`make rust-recheck STEP= CRATE=`). WHY: lane-55 (2026-12-01) froze `develop`'s snapshot
// 554ad8403c, red in three crates' lint on 465 T16; `staging`'s tip by then held T18's re-hand 3739c26c53, which carried the fix-up
// r94 that mended that lint, yet the lane filed integrate repair r96 and its builder found nothing to do.
//
// - WHEN: every unit of the red is of ONE step a crate-scoped re-run answers alone ([`STEP_OF`]): a crate's red Phase line of
//   `lint`, `format` or `test`; a crate family's `cover-build` or a crate's `cover-run` (465 T22: both the `cover` step,
//   `l7r-gate.sh rust cover --crate`); a file the cover step names (`<file> cover-run`, its crate's `cover`) or a failing test's
//   file (`<file> test`, its crate's `test`), the crate the nearest directory above the file on `staging`'s tip whose
//   `Cargo.toml` is a `[package]` ([`crates_of`]). Each crate a directory of `staging`'s tip and each file a file of it, no
//   several-crate unit cut short (`(+<k> more)`); `staging`'s tip is not the snapshot (else it holds nothing newer); and the
//   batch has not re-checked at that tip already. That is at most one run for each `staging` tip the batch meets, not one a
//   batch: a red asks at up to three points (ASKED AGAIN AT THE EJECT, below), each a run only where `staging` moved meanwhile.
//   Units of `test` beside `cover` ones are one `cover` run over all their paths (465 T22's f97: a test failing under coverage
//   turns its crate's cover red, so the snapshot tier records it as `<crate> cover-run` beside `<file> test`, and `cover` answers
//   both) - but only where each `test` unit's crate on `staging`'s tip is its unit tests alone ([`cover_answers`], 465 T23: the
//   coverage build is `--lib` and skips the rest; elsewhere the red goes on as before). Any other red (a build, a hook suite, a
//   guard message, a first-pass row, a review finding, `lint` or `format` beside another step) goes on as before: the label is the algorithmically easier route, the units naming a crate being the ones a
//   crate-scoped run answers. WHY 465 T22: lane-57's tier review (f94) found a cover or
//   test red `staging`'s tip had mended still filed the no-op repair T20 exists to stop (r98's candidate).
// - COST: one `make rust-recheck` over the failing units' crates alone; a `cover` re-check is that crate family's coverage build
//   and run (the heaviest step, the cost a repair's builder would pay anyway in its own gate).
// - GREEN on `staging`'s tip: a `recheck` line (`code` 0), the repair DROPPED in the batch's one end line, nothing ejected or filed;
//   the batch ends with what landed and its changes wait for `develop`'s next snapshot, which holds the fix. No batch forms again on
//   the same snapshot ([`waits`]): the correctness tier moves `develop` on to the fix.
// - RED there (or a run that could not start): a `recheck` line with its code, and the red goes on as before.
// - ASKED AGAIN AT THE EJECT (489 T77): just before a red is ejected or bisected, and once more at a bisection's end, before its first
//   red prefix is ejected or filed ([`super::red::step`], [`super::red::bisect`]). Where `staging` has not moved since the last re-check
//   this asks git for its tip and runs nothing. WHY: lane-587's one re-check read a red tip at 2026-12-18T15:30:13Z, r621's fix
//   eee2948b90 reached `staging` 8 s later, and at 16:33:55Z, its bisection over, r623 was filed for a red `staging` had mended.

use std::path::Path;
use std::process::Stdio;

use l7r_gate_land_base::branches::{self, short, STAGING};
use l7r_gate_rustc_base::unit_tests_only;
use serde_json::{json, Value};

use super::super::seam::drive;
use super::super::{features, git, in_tree, spec_of, HandIn, Lane, Redden};
use crate::log;

mod step;

use step::{Desc, Do, OnTip, Outcome};

// The lane log's event of a re-check.
pub const EVENT: &str = "recheck";
// The Makefile's target that runs one step over its crates.
const TARGET: &str = "rust-recheck";
// Each red unit's step and the step a crate-scoped run of it is (465 T22: a cover red is `l7r-gate.sh rust cover --crate`).
const STEP_OF: [(&str, &str); 5] = [
    ("lint", "lint"),
    ("format", "format"),
    ("test", "test"),
    ("cover-build", "cover"),
    ("cover-run", "cover"),
];

// The one run's step and the paths of `units` - crates' directories, and the files a `<file> test` or `<file> cover-run` unit
// names - where every unit is `<path> ... <step>` of a run's step of [`STEP_OF`], no unit is cut short, and one run answers them
// all: every unit of one step, or `test` units beside `cover` ones, which `cover` answers too (465 T22's f97: a test that fails under
// coverage turns its crate's cover red, `rustc/cover.rs`'s `missed`, so the snapshot tier records a failing test as its crate's
// `cover-run` beside `<file> test`).
fn checkable(units: &[String]) -> Option<(String, Vec<String>)> {
    let mut step: Option<&str> = None;
    let mut paths: Vec<String> = Vec::new();
    for u in units {
        let words: Vec<&str> = u.split_whitespace().collect();
        let (last, dirs) = words.split_last()?;
        let (_, run) = STEP_OF.iter().find(|(s, _)| s == last)?;
        if dirs.is_empty() || dirs.iter().any(|d| d.starts_with('(')) {
            return None;
        }
        step = match (step, *run) {
            (None, r) => Some(r),
            (Some(s), r) if s == r => Some(s),
            (Some("test" | "cover"), "test" | "cover") => Some("cover"),
            _ => return None,
        };
        for d in dirs {
            if !paths.iter().any(|c| c == d) {
                paths.push((*d).to_owned());
            }
        }
    }
    Some((step?.to_owned(), paths))
}

// The crates of `paths` in `tree` (465 T22), each once: a directory is a crate; a file is the nearest directory above it, below
// `tree`, whose `Cargo.toml` is a `[package]` (the workspace's manifest at `rust/` is none). None where a path is neither, or a
// file is under no crate: the red goes on as before.
fn crates_of(tree: &Path, paths: &[String]) -> Option<Vec<String>> {
    let mut crates: Vec<String> = Vec::new();
    for p in paths {
        let at = tree.join(p);
        let c = if at.is_dir() {
            p.clone()
        } else if at.is_file() {
            Path::new(p)
                .ancestors()
                .skip(1)
                .filter(|a| !a.as_os_str().is_empty())
                .find(|a| {
                    std::fs::read_to_string(tree.join(a).join("Cargo.toml"))
                        .is_ok_and(|m| m.lines().any(|l| l.trim() == "[package]"))
                })?
                .to_string_lossy()
                .into_owned()
        } else {
            return None;
        };
        if !crates.contains(&c) {
            crates.push(c);
        }
    }
    Some(crates)
}

// Whether a `cover` run answers every `test` unit of `units` in `tree` (465 T23, lane-59's f98): each one's crate there is its unit
// tests alone (`rustc_base`'s `unit_tests_only`), as the gate lets a green cover stand for a crate's tests only there. The coverage build
// is `cargo test --no-run --lib`: a doctest, a `tests/` target, a binary's own tests or a test under `#[cfg(not(coverage))]` it never
// runs (`rust/gate/crates/checks/src/checks/research_pointers/tests.rs`'s pointer test one, observed 2026-12-01), so a green cover
// there could drop a repair `staging`'s tip still owes. True where `units` hold no `test` one.
fn cover_answers(tree: &Path, units: &[String]) -> bool {
    let tests: Vec<String> = units
        .iter()
        .filter_map(|u| u.strip_suffix(" test"))
        .flat_map(str::split_whitespace)
        .map(str::to_owned)
        .collect();
    crates_of(tree, &tests).is_some_and(|cs| {
        cs.iter()
            .all(|c| unit_tests_only(&tree.join(c).join("Cargo.toml")))
    })
}

// Whether a green re-check ended a batch frozen at `d` (the module's doc): no batch forms again there.
pub(super) fn waits(lane: &[Value], d: &str) -> bool {
    lane.iter()
        .any(|x| x["event"] == EVENT && x["code"] == 0 && x["frozen"] == d)
}

// The red `r` of batch `id`'s `set`, frozen at `d`, its candidate checked out in `tree` (the module's doc): the batch's end line
// where its check is green on `staging`'s tip, else none - the tree's HEAD put back where it was either way. Decided by
// [`step::next`] (491 T04), each call made by [`act`].
//
// # Errors
//
// `staging` unreadable, or a line that could not be written.
pub(super) fn dropped(
    l: &Lane,
    id: &str,
    d: &str,
    tree: &Path,
    set: &[&HandIn],
    r: &Redden,
) -> Result<Option<String>, String> {
    let desc = read(l, id, d, tree, r)?;
    let on = On {
        id,
        tree,
        set,
        r,
        // a file a tip: the attempt is re-checked again where `staging` moved (489 T77)
        kept: format!(
            "{}.recheck-{}.log",
            r.attempt,
            short(desc.tip.as_deref().unwrap_or_default())
        ),
    };
    let green = drive(&desc, step::next, |a| act(l, &on, &desc, a))?;
    let tip = desc.tip.as_deref().unwrap_or_default();
    let step = desc.check.as_ref().map_or("", |(s, _)| s.as_str());
    Ok(green.then(|| mended(id, d, r, (step, tip, &on.kept))))
}

// The end line of batch `id`, frozen at `d`, whose red `r` is green on `staging`'s `tip` in its one run of `step`, its output `kept`.
fn mended(id: &str, d: &str, r: &Redden, (step, tip, kept): (&str, &str, &str)) -> String {
    format!(
        "lane: batch {id} (develop's snapshot {}) red at attempt {} in {} - green on staging's tip {} ({step} over its crates, one run): repair dropped, nothing ejected; the batch ends and its changes still to land wait for develop's next snapshot: {kept}",
        short(d),
        r.n,
        r.units.join(", "),
        short(tip)
    )
}

// THE READER of the step's description: the red's one run, and only where it has one `staging`'s tip and the lane's log's lines.
fn read(l: &Lane, id: &str, d: &str, tree: &Path, r: &Redden) -> Result<Desc, String> {
    let check = checkable(&r.units);
    if check.is_none() {
        return Ok(Desc::default());
    }
    let tip = branches::tip(tree, STAGING)?;
    let back = git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned();
    Ok(described(&log::read(l.common), (id, d), check, tip, back))
}

// The description of batch `id`'s red at snapshot `d` from what git said (491 T19: decided on the values read): its run `check`,
// `staging`'s `tip`, the tree's HEAD `back`, and the lane's log `lines` - the snapshot the batch first froze, and whether it re-checked
// at that tip already.
fn described(
    lines: &[Value],
    (id, d): (&str, &str),
    check: Option<(String, Vec<String>)>,
    tip: Option<String>,
    back: String,
) -> Desc {
    let frozen = lines
        .iter()
        .find(|x| x["event"] == "batch" && x["batch"] == id)
        .and_then(|x| x["snapshot"].as_str())
        .unwrap_or(d)
        .to_owned();
    let done = asked(lines, id, tip.as_deref());
    Desc {
        check,
        tip,
        snapshots: [d.to_owned(), frozen],
        done,
        back,
    }
}

// Whether batch `id` was re-checked at `tip` already: a tip `staging` moved to since is asked again (489 T77).
fn asked(lines: &[Value], id: &str, tip: Option<&str>) -> bool {
    let of = |x: &&Value| x["event"] == EVENT && x["batch"] == id;
    lines
        .iter()
        .filter(of)
        .any(|x| x["staging"].as_str() == tip)
}

// What the actor acts on: batch `id`'s red `r` of `set` in `tree`, the run's output `kept`.
struct On<'a> {
    id: &'a str,
    tree: &'a Path,
    set: &'a [&'a HandIn],
    r: &'a Redden,
    kept: String,
}

// THE ACTOR: one call, its outcome; no `if` over the repository's state.
fn act(l: &Lane, on: &On, desc: &Desc, a: Do) -> Result<Outcome, String> {
    let (tree, r) = (on.tree, on.r);
    Ok(match a {
        Do::Tip(tip) => {
            let held = git(tree, &["checkout", "-q", "--detach", &tip]).0 == Some(0);
            Outcome::Tip(held.then(|| on_tip(tree, desc, &r.units)))
        }
        Do::Run { step, crates } => {
            let code = run(tree, on.id, on.set, &step, &crates, &on.kept)?;
            Outcome::Ran { code, crates }
        }
        Do::Back { checked } => {
            let _ = checked.then(|| git(tree, &["reset", "-q", "--hard"]));
            let _ = git(tree, &["checkout", "-q", "--detach", &desc.back]);
            Outcome::Back
        }
        Do::Line { code, crates } => {
            let [d, frozen] = &desc.snapshots;
            let step = desc.check.as_ref().map(|(s, _)| s);
            l.append(
                EVENT,
                &json!({"batch": on.id, "n": r.n, "snapshot": d, "frozen": frozen, "staging": desc.tip, "units": r.units,
                        "step": step, "crates": crates, "code": code, "attempt": on.kept}),
            )?;
            Outcome::Line { code }
        }
    })
}

// The red's paths read on the tip checked out in `tree` (491 T19: the files alone, no git): the crates a file's crate is where the
// tip has it (465 T22), and whether a `cover` run answers the red's `units` there (465 T23).
fn on_tip(tree: &Path, desc: &Desc, units: &[String]) -> OnTip {
    OnTip {
        crates: (desc.check.as_ref()).and_then(|(_, paths)| crates_of(tree, paths)),
        cover: cover_answers(tree, units),
    }
}

// `make rust-recheck STEP= CRATE=` in `tree` (`cover` too, 465 T22), its output written to `kept`: its exit (-1 where it could not start or be kept).
fn run(
    tree: &Path,
    id: &str,
    set: &[&HandIn],
    step: &str,
    crates: &[String],
    kept: &str,
) -> Result<i32, String> {
    let Ok((out, err)) = std::fs::File::create(kept).and_then(|f| Ok((f.try_clone()?, f))) else {
        return Ok(-1);
    };
    // the filing feature's, as the landing's own `make` was given it (`flaky::alone`'s rule)
    let features = features(set);
    let spec = spec_of(tree, id, features.first().map_or("", String::as_str))?;
    let spec_dir = l7r_gate_core::spec_dir::rel(tree, &spec);
    let env = [
        ("SPECIFY_FEATURE", spec.as_str()),
        ("SPECIFY_FEATURE_DIRECTORY", spec_dir.as_str()),
        ("L7R_LANE_BATCH", id),
    ];
    let words = [
        "--no-print-directory".to_owned(),
        TARGET.to_owned(),
        format!("STEP={step}"),
        format!("CRATE={}", crates.join(" ")),
    ];
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    Ok(in_tree(tree, &words, &env)
        .stdout(Stdio::from(out))
        .stderr(Stdio::from(err))
        .status()
        .map_or(-1, |s| s.code().unwrap_or(-1)))
}

#[cfg(test)]
mod tests;
