// A red that `staging`'s tip no longer has. Before a red of a snapshot batch costs a repair or an ejection, its failing check alone
// is run again over its crates on `staging`'s current tip, one run (`make rust-recheck STEP= CRATE=`). `staging` may have been
// mended since the batch froze its snapshot, and the repair's builder would then find nothing to do. Even a `cover` run, the
// heaviest, costs no more than that builder would spend on it in its own gate.
//
// - When. Every unit of the red has to be of one step that a run over a few crates can answer ([`STEP_OF`]): a crate's red `lint`,
//   `format` or `test`; a crate family's `cover-build` or a crate's `cover-run`, both the `cover` step; or a file that the cover
//   step (`<file> cover-run`) or a failing test (`<file> test`) names, whose crate is the nearest directory above it on `staging`'s
//   tip with a `Cargo.toml` that is a `[package]` ([`crates_of`]). Each crate and each file has to stand on `staging`'s tip, and no
//   unit of several crates may be cut short (`(+<k> more)`). `staging`'s tip must not be the snapshot, which would hold nothing
//   newer, and the batch must not have checked at that tip already.
// - `test` beside `cover`. A test that fails under coverage turns its crate's cover red, and is recorded as `<crate> cover-run`
//   beside `<file> test`. One `cover` run answers both, but only where the crate of each `test` unit has nothing but unit tests
//   ([`cover_answers`]).
// - Any other red (a build, a hook suite, a guard message, a first-pass row, a review finding, `lint` or `format` beside another
//   step) goes on as it stands, because no one run over a few crates answers it.
// - Green on `staging`'s tip: a `recheck` line (`code` 0), and the repair is dropped in the batch's one end line, nothing ejected
//   or filed. The batch ends with what landed, and its changes wait for `develop`'s next snapshot, which holds the fix. No batch
//   forms again on the same snapshot ([`waits`]).
// - A `test` or `cover` run stands on no kept green (`attribute::afresh`): a green says nothing of the machine, so a red of the host
//   would be dropped as mended by the green its crate was kept at. `lint` and `format` read the tree alone and keep theirs.
// - Red there, or a run that could not start: a `recheck` line with its code, and the red goes on as it stands.
//
// It is asked again just before a red is ejected or bisected, and once more at the end of a bisection, before its first red prefix
// is ejected or filed ([`super::red::step`], [`super::red::bisect`]). A bisection can take an hour, in which the fix may reach
// `staging`. Where `staging` has not moved since the last time, asking again costs one question to git and runs nothing.

use std::path::Path;
use std::process::Stdio;

use l7r_gate_land_base::branches::{self, short, STAGING};
use l7r_gate_rustc_base::unit_tests_only;
use serde_json::{json, Value};

use super::super::seam::drive;
use super::super::{features, git, in_tree, spec_of, HandIn, Lane, Redden};
use crate::attribute::afresh::FRESH;
use crate::log;

mod step;

use step::{Desc, Do, OnTip, Outcome};

// The lane log's event of a re-check.
pub const EVENT: &str = crate::moot::RECHECK;
// The steps whose run reads the machine, and so stands on no kept green.
const OF_THE_HOST: [&str; 2] = ["test", "cover"];
// The Makefile's target that runs one step over its crates.
const TARGET: &str = "rust-recheck";
// Each red unit's step, and the step that a run over its crates is.
const STEP_OF: [(&str, &str); 5] = [
    ("lint", "lint"),
    ("format", "format"),
    ("test", "test"),
    ("cover-build", "cover"),
    ("cover-run", "cover"),
];

// The one run that answers all of `units`: its step, and the paths they name, which are crates' directories or files. None where a
// unit is not `<path> ... <step>` with a step of [`STEP_OF`], is cut short, or is of another step than the rest; `test` units
// beside `cover` ones are the exception, one `cover` run answering both.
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

// The crates of `paths` in `tree`, each once. A directory is a crate; a file's crate is the nearest directory above it, below
// `tree`, whose `Cargo.toml` is a `[package]`, which the workspace's manifest at `rust/` is not. None where a path is neither or a
// file is under no crate.
fn crates_of(tree: &Path, paths: &[String]) -> Option<Vec<String>> {
    let mut crates: Vec<String> = Vec::new();
    for p in paths {
        let at = tree.join(p);
        let c = if at.is_dir() {
            p.clone()
        } else if at.is_file() {
            crate::place::package_of(tree, p)?
        } else {
            return None;
        };
        if !crates.contains(&c) {
            crates.push(c);
        }
    }
    Some(crates)
}

// Whether a `cover` run answers every `test` unit of `units` in `tree`: each one's crate has nothing but unit tests there
// (`unit_tests_only`), the only crates for which the gate lets a green cover stand for the tests. The coverage build is `cargo test
// --no-run --lib`, which never runs a doctest, a `tests/` target, a binary's own tests or a test under `#[cfg(not(coverage))]`, so
// a green cover of another crate could drop a repair that `staging` still needs. True where `units` hold no `test` one.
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

// Whether a green re-check ended a batch frozen at `d`: no batch forms again there.
pub(super) fn waits(lane: &[Value], d: &str) -> bool {
    lane.iter()
        .any(|x| x["event"] == EVENT && x["code"] == 0 && x["frozen"] == d)
}

// The red `r` of batch `id`'s `set`, frozen at `d`, checked again: the batch's end line where its check is green on `staging`'s
// tip, else none. The candidate is checked out in `tree`, whose HEAD is put back where it was either way. [`step::next`] decides
// each call, and [`act`] makes it.
//
// # Errors
//
// `staging` unreadable, or a line that could not be written.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder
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
        // one file for each tip: the same attempt is checked again where `staging` has moved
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

// What the decisions rest on: the red's one run and, only where it has one, `staging`'s tip and the lines of the lane's log.
fn read(l: &Lane, id: &str, d: &str, tree: &Path, r: &Redden) -> Result<Desc, String> {
    let check = checkable(&r.units);
    if check.is_none() {
        return Ok(Desc::default());
    }
    let tip = branches::tip(tree, STAGING)?;
    let back = git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned();
    Ok(described(&log::read(l.common), (id, d), check, tip, back))
}

// The description of batch `id`'s red at snapshot `d`, from what git said: its run `check`, `staging`'s `tip` and the tree's HEAD
// `back`; and from the lane's log `lines`: the snapshot the batch first froze, and whether it has checked at that tip already.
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

// Whether batch `id` was checked again at `tip` already.
fn asked(lines: &[Value], id: &str, tip: Option<&str>) -> bool {
    let of = |x: &&Value| x["event"] == EVENT && x["batch"] == id;
    lines
        .iter()
        .filter(of)
        .any(|x| x["staging"].as_str() == tip)
}

// What [`act`] acts on: batch `id`'s red `r` of `set` in `tree`, the run's output `kept`.
struct On<'a> {
    id: &'a str,
    tree: &'a Path,
    set: &'a [&'a HandIn],
    r: &'a Redden,
    kept: String,
}

// One call and its outcome. It decides nothing of its own: which call comes next is [`step::next`]'s.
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

// The red's paths read on the tip checked out in `tree`, from its files alone: the crates they are in there, and whether a `cover`
// run answers the red's `units`.
fn on_tip(tree: &Path, desc: &Desc, units: &[String]) -> OnTip {
    OnTip {
        crates: (desc.check.as_ref()).and_then(|(_, paths)| crates_of(tree, paths)),
        cover: cover_answers(tree, units),
    }
}

// `make rust-recheck STEP= CRATE=` in `tree`, its output written to `kept`: its exit, -1 where it could not start or its output
// could not be kept.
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
    // run under the feature of the batch's first change, as the landing's own `make` is
    let features = features(set);
    let spec = spec_of(tree, id, features.first().map_or("", String::as_str))?;
    let spec_dir = l7r_gate_core::spec_dir::rel(tree, &spec);
    let env = [
        ("SPECIFY_FEATURE", spec.as_str()),
        ("SPECIFY_FEATURE_DIRECTORY", spec_dir.as_str()),
        ("L7R_LANE_BATCH", id),
    ];
    let words = words(step, crates);
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    Ok(in_tree(tree, &words, &env)
        .stdout(Stdio::from(out))
        .stderr(Stdio::from(err))
        .status()
        .map_or(-1, |s| s.code().unwrap_or(-1)))
}

// `make`'s words for one `step` over `crates`.
fn words(step: &str, crates: &[String]) -> Vec<String> {
    let mut out = vec![
        "--no-print-directory".to_owned(),
        TARGET.to_owned(),
        format!("STEP={step}"),
        format!("CRATE={}", crates.join(" ")),
    ];
    if OF_THE_HOST.contains(&step) {
        out.push(FRESH.to_owned());
    }
    out
}

#[cfg(test)]
mod tests;
