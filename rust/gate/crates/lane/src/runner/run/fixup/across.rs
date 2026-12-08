//! A CHECK PASSED STAYS PASSED ACROSS ITS FIX-UP (feature 468 T19; the GM 2026-12-01: "if all of our unit tests have passed, but
//! there were linting errors, and then we fix the linting errors, then I don't think it's necessary to rerun the unit tests ... that
//! will be caught during the next landing"; `specs/449-rust-codebase/port-talk-gm-goal.md`, the forty-sixth entry). Before it a fix-up's
//! next attempt re-ran a passed crate's tests and coverage whenever the fix moved that crate's code: a passed unit's kept key is its
//! inputs', and a lint fix moves them.
//!
//! THE CLASS TABLE ([`KEEPS`], a GUESS table; `docs/process/audits/fixup-kept-results.md`): each class of red a fix-up answers, and the checks
//! that passed beside it which its fix keeps. The batch's next attempt keeps a check where EVERY red the fix-up answered is of a class
//! keeping it: the checks the classes share, none where any red is of no class (a build, a first-pass row, a guard message); where any
//! red is a test or a coverage one, or a tier review's (468 T253, [`REVIEW`]), only in the crates the fix-up's commit does not touch
//! (468 T23, [`UNTOUCHED`]). The reds it
//! answered are its `fixup` line's and every red appended to its one fix-up since, as its repair entry holds them ([`answered`],
//! 468 T222: until then the line's first reds alone, so lane-215's lint fix-up with a cover-run appended kept cover on 15 crates,
//! `rust/gate/crates/tree` among them though the fix changed `tree/src/stamp.rs`).
//!
//! WHEN ([`kept`]): that attempt is the fix-up's own - its commit not dropped, the set the fix-up was asked over, and the same main
//! beneath it as the red attempt's (the merge base of the batch as carried and `origin/main`, against the tree's and `origin/main`'s).
//! A halving's set, a cut, a re-carry onto a moved main all keep nothing, so what is kept is only what the fix itself could change.
//!
//! THE PARTIAL RE-RUN (468 T203; the GM 2026-12-05, `docs/process/process-decisions.md` "Validation re-runs only what the fix-up
//! touched": "I feel like the rerun gate should be partial"): at `land-tier-checks` `fixup-partial` the fix-up's own attempt keeps
//! what EITHER rule keeps ([`partial`]): each check the class table keeps, at the class's own scope (a lint or format fix-up's crate
//! checks and guard suites everywhere, as at `full`: the GM's 2026-12-01 words, which the partial re-run reduces further and revokes
//! nothing of), and every other check of [`PARTIAL`] in the scope [`REACH`] - the crates its commit touches and those built on them,
//! and the guard suites its paths select, run again; the rest stand on the red attempt's green. A unit red at the red attempt was
//! never marked, so it runs again. `full`, the default, is the class table alone. WHY BOTH (review f261 of batch lane-214): with
//! the class table set aside a lint fix-up re-ran the tests, coverage and suites of every crate and suite its commit reached, more
//! than at `full`.
//!
//! HOW: the attempt's `make land` is told `L7R_KEPT_ACROSS=<the fix-up's short sha> <batch>-<red attempt> <check,check>`, with
//! `untouched` after it where the keep is the untouched crates' alone - at `fixup-partial` each check carrying its own scope,
//! `<check>:<scope>` ([`partial`]), and no fourth word - and every attempt `L7R_LANE_ATTEMPT=<batch>-<n>`
//! ([`ATTEMPT`]); the crate checks mark each crate green at the attempt that ran it and stand
//! on that mark where told to, saying `kept across fix-up <sha>` and keeping no new green - so the next landing's gate runs the check
//! again over the fixed code, the backstop the GM named (`l7r-gate`'s `rustc/across.rs`).

use std::path::Path;

use serde_json::Value;

use super::super::{git, short, Lane};
use super::{asked, entry_of, Fix};
use crate::log;

/// The variable every attempt's `make land` is told its own attempt in: `<batch>-<n>`.
pub(in crate::runner::run) const ATTEMPT: &str = "L7R_LANE_ATTEMPT";
/// The variable a fix-up's attempt is told what it keeps in: `<the fix-up's sha> <batch>-<red attempt> <check,check>`.
pub(in crate::runner::run) const ACROSS: &str = "L7R_KEPT_ACROSS";

/// The crate checks a fix-up's class keeps.
const CRATE_CHECKS: &[&str] = &["test", "test-counters", "cover"];
/// The checks a lint or a format fix-up keeps: the crate checks and the guard suites (`hooks`, 468 T24: `make hooks-test` stands a
/// suite green at the red attempt on its mark, `tests/hooks/hookrun.sh`). A suite is no crate's, so no class kept only in untouched
/// crates keeps it, and one test or coverage red among a fix-up's reds runs every suite again.
const LINT_CHECKS: &[&str] = &["test", "test-counters", "cover", "hooks"];

/// The fourth word of [`ACROSS`]: the keep holds only in the crates the fix-up's commit does not touch (`rustc/across.rs` reads it).
pub(in crate::runner::run) const UNTOUCHED: &str = "untouched";

/// The fourth word of [`ACROSS`] at `land-tier-checks` `fixup-partial` (468 T203): the keep holds only where the fix-up's commit does
/// not reach - a crate none of whose kept key's inputs it changes (`rustc/across.rs`), a guard suite its paths do not select
/// (`tests/hooks/hookrun.sh`, `make hooks-test`'s `deps --own` over its files).
pub(in crate::runner::run) const REACH: &str = "reach";

/// Every check a fix-up's attempt keeps at `fixup-partial`, whatever its reds' classes (468 T203), at the least in the scope
/// [`REACH`] ([`partial`]): the crate checks the rust-checks mark at an attempt, the lint, dead code and format among them, and the
/// guard suites.
pub(in crate::runner::run) const PARTIAL: &[&str] = &[
    "test",
    "test-counters",
    "cover",
    "lint",
    "dead",
    "format",
    "hooks",
];

/// THE CLASS TABLE (GUESS; `docs/process/audits/fixup-kept-results.md`): a red's class - its unit's step - the passed checks a fix-up
/// answering it keeps, and whether only in the crates its commit does not touch. A lint or a format fix moves code a test or a
/// coverage run almost never judges differently (the GM: "the risk of a test failing because of a lint error is very small"), so
/// neither re-runs the crate checks' tests or coverage anywhere, nor the guard suites that passed. A test or a coverage red (`<dir> test`, `<file> test`, a coverage gap
/// `<file> cover-run`, a failed cover run `<dir> cover-run`) is answered by a fix that changes what those checks judge in the crates it
/// touches - 468 T19's task line, "a fix-up that changes code to answer a test or coverage red re-runs those units in its crates" -
/// so those crates run again and the rest keep (468 T23). Not in the table, so keeping nothing: a build red, a first-pass row and a
/// guard message.
pub(in crate::runner::run) const KEEPS: [(&str, &[&str], bool); 4] = [
    ("lint", LINT_CHECKS, false),
    ("format", LINT_CHECKS, false),
    ("test", CRATE_CHECKS, true),
    ("cover-run", CRATE_CHECKS, true),
];

/// THE CLASS TABLE'S ROW FOR A TIER REVIEW'S RED (468 T253; GUESS, as [`KEEPS`]): `review <finding> <class>` (`snapshot/review.rs`'s
/// `placements`) keeps the crate checks only in the crates the fix-up's commit does not touch, as a test or a coverage red does -
/// a scope, redo or edge fix changes Rust code, and a prose fix can still edit a doc comment, so the crates it touches run again,
/// the rest stand, and the next landing's gate runs every crate over the fixed code (the backstop of the GM's 2026-12-05 ruling,
/// `docs/process/process-decisions.md`, "Validation re-runs only what the fix-up touched"). Before it a review red was of no class, so a
/// fix-up answering one kept nothing (lane-218 to lane-221: cover re-ran over 5, 34, 34 and 34 crates,
/// `docs/records/measurements/2026-12-06/468-t223-partial-rerun/results.md`). Not here, so keeping nothing: an `interface` finding - a crate
/// built on the one changed is untouched by the commit, yet reads the new interface - and a class no word of these.
const REVIEW: (&str, &[&str], bool) = ("review", CRATE_CHECKS, true);
/// The review classes [`REVIEW`] answers (`tier_review::Class::word`).
const REVIEW_CLASSES: [&str; 4] = ["edge", "redo", "scope", "prose"];

/// The class table's row of red `unit`; none where it is of no class.
fn class(unit: &str) -> Option<&'static (&'static str, &'static [&'static str], bool)> {
    // a first-pass row's or a guard message's text may end in a step's word: neither is a crate's red
    let rows = [crate::attribute::ROW_UNIT, crate::attribute::MESSAGE_UNIT];
    if rows.iter().any(|r| unit.starts_with(r)) {
        return None;
    }
    if let Some(finding) = unit.strip_prefix("review ") {
        let word = finding.split_once(' ').map(|(_, w)| w);
        return word.filter(|w| REVIEW_CLASSES.contains(w)).map(|_| &REVIEW);
    }
    KEEPS
        .iter()
        .find(|(step, ..)| unit.strip_suffix(step).is_some_and(|d| d.ends_with(' ')))
}

/// Whether a fix-up answering `units` keeps only in the crates its commit does not touch: some red's class says so.
pub(in crate::runner::run) fn untouched(units: &[String]) -> bool {
    units
        .iter()
        .any(|u| class(u).is_some_and(|(.., only)| *only))
}

/// The checks a fix-up answering every red of `units` keeps: those every red's class keeps, in [`KEEPS`]'s order; none where a red
/// is of no class, or there is none.
pub(in crate::runner::run) fn keeps(units: &[String]) -> Vec<&'static str> {
    let classes: Option<Vec<&[&str]>> = units
        .iter()
        .map(|u| class(u).map(|(_, kept, _)| *kept))
        .collect();
    let Some((first, rest)) = classes.as_deref().and_then(<[_]>::split_first) else {
        return Vec::new();
    };
    first
        .iter()
        .copied()
        .filter(|c| rest.iter().all(|k| k.contains(c)))
        .collect()
}

/// The checks a fix-up answering every red of `units` keeps at `fixup-partial` (review f261), each `<check>:<scope>` in
/// [`PARTIAL`]'s order: one the class table keeps ([`keeps`]) at the class's scope - `untouched` where [`untouched`], else none, and
/// then the bare check - and every other in [`REACH`].
pub(in crate::runner::run) fn partial(units: &[String]) -> Vec<String> {
    let class = keeps(units);
    let own = if untouched(units) { UNTOUCHED } else { "" };
    PARTIAL
        .iter()
        .map(|c| match (class.contains(c), own) {
            (true, "") => (*c).to_owned(),
            (true, own) => format!("{c}:{own}"),
            (false, _) => format!("{c}:{REACH}"),
        })
        .collect()
}

/// The reds the fix-up of `fixup` line `line` answered, first and appended (468 T222): the line's own units, then each its repair
/// `entry` gained since (the reds appended to the one fix-up are amended into that entry in place, `fixup::amend`); none where the
/// line names no units.
pub(in crate::runner::run) fn answered(line: &Value, entry: &Value) -> Option<Vec<String>> {
    let strings = |v: &Value| -> Vec<String> {
        v.as_array()
            .into_iter()
            .flatten()
            .filter_map(|u| u.as_str().map(str::to_owned))
            .collect()
    };
    line["units"].as_array()?;
    let mut units = strings(&line["units"]);
    for u in strings(&entry["units"]) {
        if !units.contains(&u) {
            units.push(u);
        }
    }
    Some(units)
}

/// [`ACROSS`]'s value for an attempt of batch `id` over the commits `shas` in `tree`, its fix-up's `fixup` line `line`, the reds
/// that fix-up answered `units` ([`answered`]) and its `commit` (none where it was dropped): where the attempt is the fix-up's own
/// (the module's doc) and its reds' classes keep a check
///   - or, `partial` (`land-tier-checks` `fixup-partial`, 468 T203), every check of [`PARTIAL`], each at its own scope
///     ([`partial`]); else none.
pub(in crate::runner::run) fn kept(
    tree: &Path,
    (id, line, units): (&str, &Value, &[String]),
    (commit, partial): (Option<&str>, bool),
    shas: &[&str],
) -> Option<String> {
    let commit = commit?;
    let checks = if partial {
        self::partial(units)
    } else {
        keeps(units).into_iter().map(str::to_owned).collect()
    };
    let carried: Vec<&str> = line["carried"]
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let main = |rev: &str| {
        git(tree, &["merge-base", rev, "origin/main"])
            .1
            .trim()
            .to_owned()
    };
    let then = main(line["base"].as_str()?);
    let same = carried == shas && !then.is_empty() && then == main("HEAD");
    let scope = if partial {
        String::new()
    } else if untouched(units) {
        format!(" {UNTOUCHED}")
    } else {
        String::new()
    };
    (same && !checks.is_empty()).then(|| {
        format!(
            "{} {id}-{} {}{scope}",
            short(commit),
            line["n"],
            checks.join(",")
        )
    })
}

/// [`ACROSS`]'s value for attempt over `shas` of batch `id` in `tree`, read from the lane's log and its fix-up's repair entry:
/// [`kept`] of its fix-up over every red it answered ([`answered`]), none where the batch asked none.
pub(in crate::runner::run) fn of(l: &Lane, id: &str, tree: &Path, shas: &[&str]) -> Option<String> {
    let lines = log::read(l.common);
    let line = asked(&lines, id)?;
    let entry = line["repair"]
        .as_str()
        .map_or(Value::Null, |r| entry_of(l, r));
    let units = answered(line, &entry)?;
    let partial = l7r_shared::tiers::fixup_partial(l.common);
    kept(
        tree,
        (id, line, &units),
        (Fix::read(l, id).commit.as_deref(), partial),
        shas,
    )
}

/// WHAT EVERY GATE OF ATTEMPT `n` OF BATCH `id` OVER `shas` IN `tree` IS TOLD (468 T203): its attempt [`ATTEMPT`], `<batch>-<n>`,
/// and where it is the fix-up's own, what it keeps ([`ACROSS`], [`of`]) - `make land`'s and a snapshot batch's `make done`, the gate
/// beside its review and the gate at the reply alike. WHY: until 468 T203 only `make land` was told, so the gate beside a snapshot
/// batch's review - its red attempt - marked no green, and the attempt after its fix-up stood on nothing (batch lane-196,
/// 2026-12-05: 0 checks kept across a one-file fix-up of rust/gate/crates/measure, 36 guard suites run again). The gate beside the
/// review shares its number with the next attempt (468 T25), so its marks are the ones that attempt's `fixup` line names.
pub(in crate::runner::run) fn told(
    l: &Lane,
    id: &str,
    tree: &Path,
    shas: &[&str],
    n: usize,
) -> Vec<(&'static str, String)> {
    let mut env = vec![(ATTEMPT, format!("{id}-{n}"))];
    env.extend(of(l, id, tree, shas).map(|k| (ACROSS, k)));
    env
}
