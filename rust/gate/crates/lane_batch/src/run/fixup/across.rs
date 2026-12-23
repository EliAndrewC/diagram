// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.lint_fix_keeps_tests
// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.test_fix_keeps_untouched
// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.other_red_keeps_nothing
// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.partial_rerun
// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.own_attempt_only
// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.no_green_kept
// A check that passed stays passed across its fix-up. A passed check's kept result is keyed by its inputs, and a lint fix moves
// them, so without this a batch would run every test and coverage check again after a fix that can hardly change their answer. The
// next landing's gate runs them again over the fixed code, and that is the backstop.
//
// The class table ([`KEEPS`], a GUESS table; `docs/process/audits/fixup-kept-results.md`) gives each class of red a fix-up answers
// and the checks that passed beside it which its fix keeps. The batch's next attempt keeps a check only where every red the fix-up
// answered is of a class that keeps it, so it keeps none where a red is of no class (a build, a first-pass row, a guard message).
// Where any red is a test's, a coverage run's or a tier review's ([`REVIEW`]), it keeps them only in the crates the fix-up's commit
// does not touch ([`UNTOUCHED`]). The reds it answered are those of its `fixup` line and every red appended since, as its repair
// entry holds them ([`answered`]); the line's own reds alone would keep too much.
//
// When ([`kept`]): the attempt is the fix-up's own. Its commit is not dropped, the set is the one the fix-up was asked over, and
// the main beneath it is the same as beneath the red attempt (the merge base of the batch as carried with `origin/main`, against
// the tree's). A halving's set, a candidate with changes held out and a carry onto a moved main keep nothing, so a check is kept
// only where nothing but the fix itself can have changed what it judges.
//
// The partial run (`land-tier-checks` set to `fixup-partial`; `docs/process/process-decisions.md`, "Validation re-runs only what
// the fix-up touched"): the fix-up's own attempt keeps what either rule keeps ([`partial`]). Each check the class table keeps is
// kept at the class's own scope, and every other check of [`PARTIAL`] in the scope [`REACH`]: only the crates the commit touches
// and those built on them, and the guard suites its paths select, run again. Both rules are needed, since a lint fix-up under the
// second alone would run more tests and suites again than at `full`. A unit red at the red attempt was never marked green, so it
// runs again. `full`, the default, is the class table alone.
//
// How: the attempt's `make land` is told `L7R_KEPT_ACROSS=<the fix-up's short sha> <batch>-<red attempt> <check,check>`, with
// `untouched` after it where the keep is the untouched crates' alone; at `fixup-partial` each check carries its own scope,
// `<check>:<scope>`, and there is no fourth word. Every attempt is told `L7R_LANE_ATTEMPT=<batch>-<n>` ([`ATTEMPT`]). The crate
// checks mark each crate green at the attempt that ran it and stand on that mark where told to, saying `kept across fix-up <sha>`.
// They keep no new green for it, so that the next landing's gate runs the check again (`l7r-gate`'s `rustc/across.rs`).

use std::path::Path;

use serde_json::Value;

use super::super::{git, short, Lane};
use super::{asked, entry_of, Fix};
use crate::log;

use crate::ask::{ACROSS, ATTEMPT};

// The crate checks a fix-up's class keeps.
const CRATE_CHECKS: &[&str] = &["test", "test-counters", "cover"];
// The checks a lint or a format fix-up keeps: the crate checks and the guard suites (`hooks`: `make hooks-test` stands a suite
// green at the red attempt on its mark, `tests/hooks/hookrun.sh`). A suite is no crate's, so no class kept only in untouched crates
// keeps it, and one test or coverage red among a fix-up's reds runs every suite again.
const LINT_CHECKS: &[&str] = &["test", "test-counters", "cover", "hooks"];

// The fourth word of [`ACROSS`]: the keep holds only in the crates the fix-up's commit does not touch (`rustc/across.rs` reads it).
pub const UNTOUCHED: &str = "untouched";

// A check's scope at `land-tier-checks` `fixup-partial`: the keep holds only where the fix-up's commit does not reach - a crate
// none of whose kept key's inputs it changes (`rustc/across.rs`), a guard suite its paths do not select (`tests/hooks/hookrun.sh`,
// `make hooks-test`'s `deps --own` over its files).
pub const REACH: &str = "reach";

// Every check a fix-up's attempt keeps at `fixup-partial`, whatever its reds' classes, at the least in the scope [`REACH`]
// ([`partial`]): the crate checks the rust-checks mark at an attempt, the lint, dead code and format among them, and the guard
// suites.
pub const PARTIAL: &[&str] = &[
    "test",
    "test-counters",
    "cover",
    "lint",
    "dead",
    "format",
    "hooks",
];

// The class table (GUESS; `docs/process/audits/fixup-kept-results.md`): a red's class, which is its unit's step; the passed checks
// that a fix-up answering it keeps; and whether only in the crates its commit does not touch.
//
// - A lint or a format fix moves code that a test or a coverage run almost never judges differently, so it keeps the crate checks
//   everywhere and the guard suites.
// - A test or a coverage red (`<dir> test`, `<file> test`, a coverage gap `<file> cover-run`, a failed cover run `<dir> cover-run`)
//   is answered by a fix that changes what those checks judge in the crates it touches, so those crates run again and the rest
//   keep.
// - A build red, a first-pass row and a guard message are not in the table, and keep nothing.
pub const KEEPS: [(&str, &[&str], bool); 4] = [
    ("lint", LINT_CHECKS, false),
    ("format", LINT_CHECKS, false),
    ("test", CRATE_CHECKS, true),
    ("cover-run", CRATE_CHECKS, true),
];

// The class table's row for a tier review's red (GUESS, as [`KEEPS`]): `review <finding> <class>` keeps the crate checks only in
// the crates the fix-up's commit does not touch, as a test or a coverage red does. A scope, redo or edge fix changes Rust code, and
// even a prose fix can edit a comment in it, so the crates it touches run again; the rest stand until the next landing's gate. Two
// kinds are not here and keep nothing: an `interface` finding, since a crate built on the changed one is untouched by the commit
// and yet reads the new interface, and a finding whose class is none of [`REVIEW_CLASSES`].
const REVIEW: (&str, &[&str], bool) = ("review", CRATE_CHECKS, true);
// The review classes [`REVIEW`] answers (`tier_review::Class::word`).
const REVIEW_CLASSES: [&str; 4] = ["edge", "redo", "scope", "prose"];

// The class table's row of red `unit`; none where it is of no class.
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

// Whether a fix-up answering `units` keeps only in the crates its commit does not touch: some red's class says so.
#[must_use]
pub fn untouched(units: &[String]) -> bool {
    units
        .iter()
        .any(|u| class(u).is_some_and(|(.., only)| *only))
}

// The checks a fix-up answering every red of `units` keeps: those every red's class keeps, in [`KEEPS`]'s order; none where a red
// is of no class, or there is none.
pub fn keeps(units: &[String]) -> Vec<&'static str> {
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

// The checks a fix-up answering every red of `units` keeps at `fixup-partial`, each `<check>:<scope>` in [`PARTIAL`]'s order. One
// the class table keeps ([`keeps`]) has the class's scope: `untouched` where [`untouched`], else the bare check, which is kept
// everywhere. Every other has [`REACH`].
#[must_use]
pub fn partial(units: &[String]) -> Vec<String> {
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

// The reds that the fix-up of `fixup` line `line` answered, first and appended: the line's own units, then each its repair `entry`
// gained since (`fixup::amend` puts the reds appended to the one fix-up into that entry); none where the line names no units.
#[must_use]
pub fn answered(line: &Value, entry: &Value) -> Option<Vec<String>> {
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

// [`ACROSS`]'s value for an attempt of batch `id` over the commits `shas`: the checks kept where the attempt is the fix-up's own
// (the module's doc), else none, and none where no check is kept. `line` is its fix-up's `fixup` line, `units` the reds that fix-up
// answered ([`answered`]) and `commit` its commit. `then` and `now` are the main beneath the red attempt and beneath this one, each
// a merge base with `origin/main`, "" where there is none. The checks are those the reds' classes keep or, where `partial`
// (`land-tier-checks` is `fixup-partial`), every check of [`PARTIAL`], each at its own scope ([`partial`]).
pub fn kept(
    (id, line, units): (&str, &Value, &[String]),
    (commit, partial): (&str, bool),
    (then, now): (&str, &str),
    shas: &[&str],
) -> Option<String> {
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
    let same = carried == shas && !then.is_empty() && then == now;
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

// [`ACROSS`]'s value for an attempt over `shas` of batch `id` in `tree`, read from the lane's log and its fix-up's repair entry:
// [`kept`] over every red the fix-up answered ([`answered`]), none where the batch asked for none.
#[must_use]
pub fn of(l: &Lane, id: &str, tree: &Path, shas: &[&str]) -> Option<String> {
    let lines = log::read(l.common);
    let line = asked(&lines, id)?;
    let entry = line["repair"]
        .as_str()
        .map_or(Value::Null, |r| entry_of(l, r));
    let units = answered(line, &entry)?;
    // none where the fix-up was dropped or has not arrived
    let commit = Fix::read(l, id).commit?;
    let main = |rev: &str| {
        git(tree, &["merge-base", rev, "origin/main"])
            .1
            .trim()
            .to_owned()
    };
    let then = main(line["base"].as_str()?);
    let partial = l7r_lane::tiers::fixup_partial(l.common);
    kept(
        (id, line, &units),
        (&commit, partial),
        (&then, &main("HEAD")),
        shas,
    )
}

// What every gate of attempt `n` of batch `id` over `shas` in `tree` is told: its attempt [`ATTEMPT`], `<batch>-<n>`, and, where it
// is the fix-up's own, what it keeps ([`ACROSS`], [`of`]). `make land` is told, and a snapshot batch's `make done` too, both the
// gate beside its review and the gate at the reply: a red attempt that was not told marks no green, and the attempt after its
// fix-up then has nothing to stand on. The gate beside the review shares its number with the next attempt, so its marks are the
// ones that attempt's `fixup` line names.
#[must_use]
pub fn told(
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

#[cfg(test)]
mod tests;
