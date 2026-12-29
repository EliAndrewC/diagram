// A REPAIR'S LINE in a brief's block: what the lane ejected or left in the tree, where the tree stands and what the builder reads
// first; and a fix-up's STOP POINT, its CHECKS line and its head starts.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_queue::builder_queue::repairs::{self, staged, Repair};

// A correctness-tier repair (`staging` to `develop`, a `check-<n>` batch) mends the small things its red names as a fix-up does, since a
// task for each costs more than mending it (468 T91, the GM 2026-12-03: "Should that also apply for the staging -> develop promotion
// too?"). Any other repair's line says nothing of it, nor one of develop's own red, whose builder
// leaves the ejected changes' code alone. It stands here, for its own builder, and in no page.
// PROCESS: BUILDER_STEP_WEIGHED.row_judged
fn small_beside(r: &Repair) -> &'static str {
    if r.batch.starts_with("check-") && !(r.kind == "fix" && r.why == DEVELOP_RED) {
        " Mend small things its output names in these files too, with tests; file only what one pass cannot."
    } else {
        ""
    }
}

// A staged integrate repair's line: where the tree stands and what stands in it, or none where `r` is no such entry.
fn staged_line(r: &Repair) -> Option<String> {
    let short = |s: &str| s.get(..10).unwrap_or(s).to_owned();
    let (what, stands, todo) = match r.why.as_str() {
        "main" if r.main.is_empty() => (
            "red merge of main",
            "staging's tip, which holds the merge".to_owned(),
            "fix the red on top",
        ),
        "main" => (
            "main not taken",
            format!(
                "staging's tip, origin/main {} merged in uncommitted",
                short(&r.main)
            ),
            "resolve what stands unmerged, `git add` it, make it green; your hand-in is the merge",
        ),
        "revert" => (
            "revert cannot be made",
            format!(
                "staging's tip, {} reverted uncommitted, the record put back",
                r.changes.first().map_or_else(String::new, |c| short(c))
            ),
            "resolve what stands unmerged, `git add` it, make it green",
        ),
        // a red batch of develop's own commits alone, no hand-in among them
        _ if r.alone() => (
            "develop's own commits, red alone",
            "staging's tip, which holds them".to_owned(),
            "fix it on top, green; your hand-in is ONE commit there",
        ),
        // develop's own red, or a spent fix-up's findings, mended on `staging`, which holds develop
        w @ (staged::WHY_DEVELOP | staged::WHY_SPENT) => (
            if w == staged::WHY_DEVELOP {
                "develop's own red"
            } else {
                "a spent fix-up's findings"
            },
            "staging's tip, which holds develop".to_owned(),
            "fix it on top, green; your hand-in is ONE commit there",
        ),
        // the hand-ins' red a red merge of main left behind, mended on `staging`, which holds them
        staged::WHY_HAND_INS => (
            "the hand-ins' red behind a red merge of main",
            "staging's tip, which holds the hand-ins".to_owned(),
            "fix it on top, green; your hand-in is ONE commit there",
        ),
        // an eject whose stacked revert reached past its change's files: nothing reverted, its red mended on top
        staged::WHY_ON_TOP => (
            "revert too wide, nothing reverted",
            "staging's tip, which holds the change".to_owned(),
            "fix its red on top, green; your hand-in is ONE commit there",
        ),
        // the ruling on a change nothing reverted, carried out on top of it
        _ if r.ruled_on_top() => (
            "ruled by the round arbiter, nothing reverted",
            "staging's tip, which holds the change".to_owned(),
            "do what the ruling asks on top, green; your hand-in is ONE commit there",
        ),
        // an ended batch's fix-up whose carry onto `staging` stopped, picked onto it in the tree
        staged::WHY_ENDED => (
            "an ended batch's fix-up not carried",
            format!(
                "staging's tip, the fix-up {} applied uncommitted",
                r.changes.first().map_or_else(String::new, |c| short(c))
            ),
            "resolve what stands unmerged, `git add` it, make it green; your hand-in is the carry",
        ),
        _ => return None,
    };
    Some(format!(
        "REPAIR {} (batch {}, integrate: {what}): your tree stands at {stands} - {todo}.{} Read first: {}",
        r.id,
        r.batch,
        small_beside(r),
        r.read()
    ))
}

// The `why` of a red the correctness tier found on `develop` alone (a copy of `DEVELOP_RED` in
// `rust/gate/crates/lane_base/src/tier.rs`, a crate this one does not depend on).
const DEVELOP_RED: &str = "develop";

// A JOINED ENTRY: a repair of the correctness tier's red ejections (`fix`, `why` `red`, a `check-<n>` batch, as the lane's
// `snapshot/red.rs` `joinable` finds it) holding more than one task - a later ejection joined it, each ejection one change. Its
// tasks are handed in one at a time, the entry open until all are, so its line says so, never "ONE commit", which would contradict
// the runner's restart line (`lane_dispatch/src/dispatch/builder/tier.rs`).
fn joined(r: &Repair) -> bool {
    r.kind == "fix" && r.why == "red" && r.batch.starts_with("check-") && r.tasks.len() > 1
}

// The block's line for the repair it serves: what the lane ejected and what the builder reads first. Several changes stand applied
// one over the other in the order carried and are handed in as one commit, a joined tier entry's task by task ([`joined`]); an
// integrate entry's is a change the lane could not bring onto main whole, its conflict left unmerged in the tree for this builder
// to resolve.
pub(super) fn repair_line(r: &Repair, tree: &Path) -> String {
    // the changes after the one in conflict wait in a file, one command a change
    let rest = || {
        karo_gate_task_tree::dones::rest::path(tree)
            .ok()
            .filter(|r| r.is_file())
    };
    line_over(r, &rest)
}

// [`repair_line`]'s words, `rest` answering the file of an integrate repair's changes left to apply, asked of no other entry.
pub(super) fn line_over(r: &Repair, rest: &dyn Fn() -> Option<PathBuf>) -> String {
    if r.kind == repairs::FIXUP {
        return fixup_line(r);
    }
    if let Some(line) = staged_line(r).filter(|_| r.kind == repairs::INTEGRATE) {
        return line;
    }
    let shas: Vec<&str> = r.changes.iter().map(|c| c.get(..10).unwrap_or(c)).collect();
    let (what, todo) = if r.kind == repairs::INTEGRATE {
        // short on purpose: the block must stay under the prefix guard's 2,000 characters with a real tree's paths
        let how = match r.why.as_str() {
            "push" => "push failed twice",
            // a carried batch's red that names no unit, never halved
            repairs::staged::WHY_UNNAMED => "red in no unit",
            "conflict" => "carry in conflict",
            "with" => "carried back, it stops",
            _ => "carry failed",
        };
        let then = if let Some(rest) = rest() {
            format!(
                ", then run each line of {} in order, each the same way",
                rest.display()
            )
        } else {
            String::new()
        };
        (
            format!("integrate: {how}"),
            format!("resolve what stands unmerged, `git add` it{then}, make it green"),
        )
    } else if r.why == DEVELOP_RED {
        // the red stands on develop without them: one builder fixes its cause and hands each change in again unchanged
        (
            "develop red".to_owned(),
            "the same red stands on develop alone: fix ITS cause, none of their own code"
                .to_owned(),
        )
    } else {
        (r.why.clone(), "fix it on top".to_owned())
    };
    let one = if shas.len() < 2 {
        ""
    } else if joined(r) {
        " in order, one over the other, each task handed in on its own, `make builder-done T=<that task>` (468 T202)"
    } else {
        " in order, one over the other, handed in as ONE commit"
    };
    format!(
        "REPAIR {} (batch {}, {what}): the lane ejected {}, applied in your tree uncommitted{one} - {todo}.{} Read first: {}",
        r.id,
        r.batch,
        shas.join(" "),
        small_beside(r),
        r.read()
    )
}

// A fix-up's STOP POINT: it fixes every red that one pass can fix, and nothing else. The one exception: a task line that a tier
// review's finding names may be restated (`docs/process/feature-work/part-2.md`), since otherwise its box would stay open. A guard
// message owed its review is one pass's too (the lane's `attribute::Red::rides`): its verdicts recorded in the fix-up's one commit
// reach the batch's candidate, which a record made anywhere else does not. The block names it in no word of its own - its unit is
// on the RED line and its `fix:` line in the gate's output, which the first clause covers.
//
// SMALL FINDINGS ARE THE FIX-UP'S, NOT FILED, since a task for each simple thing costs more than mending it: each review finding -
// a wording, a comment, a doc line, AND a small behavior fix it names (an error path's give-back, a regex edge, a missed read),
// with its test, in the batch's own files - is mended in the one commit, `make lint-fix` first for a lint the lane's head start
// left; the fix-up check reviews it (`tier_review::check_text`). What one pass cannot fix is said, with why, in the Decisions list
// and filed by no builder: the check leaves it `OPEN` with that reason and `make tier-review DO=fixed` files it (a builder's own
// `make task-add` would file it twice). A function too long is split by its steps, not trimmed under the bar (the lint's
// refusal says the rest). The words are few because the block is near the prefix guard's 2,000 characters.
pub(super) const FIXUP_STOP: &str = "STOP POINT (fix-up): fix EVERY red REPAIR and the gate's output name - lint first by `make lint-fix CRATE=`; long functions split by step; each review finding, a small behavior fix too, with its test. Its task line may be restated to match the code. No plan section, decide, review, claims, task-start. One pass cannot: say why in Decisions, file nothing.";

// The reds a fix-up's line names before "(+k more, in the gate's output)": the block stays under the prefix guard's 2,000
// characters however many files a batch left unreached (a GUESS knob, a reading aid; the gate's output names every one).
const REDS: usize = 4;

// The first [`REDS`] of `units`, with red suites (`hooks ...`) and phases that named no red (`phase ...`) put ahead of the rest,
// since the gate's output may name neither.
pub(super) fn shown_reds(units: &[String]) -> Vec<String> {
    let apart = |u: &&String| u.starts_with("hooks ") || u.starts_with("phase ");
    let (first, rest): (Vec<_>, Vec<_>) = units.iter().partition(apart);
    first.into_iter().chain(rest).take(REDS).cloned().collect()
}

// The parts of [`repair_line`] that grow with the entry, in the order they are cut where the block is too long: a fix-up's refused
// rows, then its reds; any other's reading.
pub(super) fn grown(r: &Repair) -> Vec<String> {
    if r.kind == repairs::FIXUP {
        return vec![refused_rows(r), shown_reds(&r.units).join("; ")];
    }
    vec![r.read()]
}

// The rows of the first-pass refusal a fix-up answers, each on a line of its own and whole: its unit is cut, and a cut row can lose the
// path it names.
fn refused_rows(r: &Repair) -> String {
    r.refused.lines().fold(String::new(), |mut out, row| {
        let _ = write!(out, "\nREFUSED by make land's first pass, whole: {row}");
        out
    })
}

// The block's line for a batch's fix-up: where the tree stands, what is red, and what is read first.
fn fixup_line(r: &Repair) -> String {
    let shown = shown_reds(&r.units);
    let more = r.units.len().saturating_sub(REDS);
    let rest = if more == 0 {
        String::new()
    } else {
        format!(" (+{more} more, in the gate's output)")
    };
    let refused = refused_rows(r);
    // The lane's lint head start - clippy's machine fixes and the format of the red crates - is taken before any folded commit. A
    // superseded fix-up the lane folded into this one is a head start too, its parked commit named so that nobody has to relay it
    // by hand.
    let lint = r.linted.as_ref().map_or(String::new(), |h| {
        format!(
            "\nHEAD START, first: `{}` - the lane's clippy --fix and format of {}; mend only what is still red after it",
            h.pick(),
            h.crates.join(" ")
        )
    });
    let head = r.folded.iter().fold(lint, |mut out, f| {
        let _ = write!(
            out,
            "\nHEAD START, first: `{}` - fix-up {} of batch {}, ended superseded and folded into this one; its work on the same reds",
            f.pick(),
            f.repair,
            f.batch
        );
        out
    });
    format!(
        "REPAIR {} (batch {}, fixup): your tree stands AT {} ({}), the batch's {} change(s) as the lane carried them, committed. RED: {}{rest}. Read first: {}{refused}{head}",
        r.id,
        r.batch,
        r.at,
        r.base.get(..10).unwrap_or(&r.base),
        r.changes.len(),
        shown.join("; "),
        r.read()
    )
}

// A fix-up's CHECKS line: `make lint-fix` where every red is a crate's lint or format and no first-pass row is refused, else `make
// crate-checks`. The lane keeps a lint or format fix-up's tests and coverage (docs/process/audits/fixup-kept-results.md), so
// running them there would spend nearly half such a fix-up's time for nothing
// (F468/measurements/2026-12-05/468-t220-fixup-time/results.md). `make lint-fix` runs the format itself, so no `make
// format` beside it.
pub(super) fn fixup_checks(r: Option<&Repair>, crates: &str, wait: &str) -> String {
    let lint_only = r.is_some_and(|r| {
        r.refused.is_empty()
            && !r.units.is_empty()
            && r.units
                .iter()
                .all(|u| u.ends_with(" lint") || u.ends_with(" format"))
    });
    if lint_only {
        format!("CHECKS (lint and format reds only): `make lint-fix CRATE=\"{crates}\"` - clippy's fixes, the format, the strict lint; exit 0 is clean. Tests and coverage are kept across a lint fix-up (468 T19): run neither.{wait}")
    } else {
        format!("CHECKS: `make crate-checks CRATE=\"{crates}\"` - lint-fix, test, then COVERAGE, to the first red.{}", super::checks_line::CHECK_WAIT)
    }
}

// A fix-up's head start (`karo_gate_task_base::carried::lacked`): each fix-up the lane's end or its own builder put on `clone`'s
// `staging` that the batch `r` stands at lacks, taken first, then the red run again before anything is fixed - else two fix-ups
// make one fix twice, and taking main into `staging` stops on every file of it. Empty where none is lacked.
// PROCESS: FIXUP_MERGED_BY_ITS_BUILDER.standing_fixup_taken_first
pub(super) fn carried_first(clone: &Path, r: &Repair) -> String {
    let lacked = karo_gate_task_base::carried::lacked(clone, &r.at, &r.batch);
    if lacked.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    for (commit, subject) in &lacked {
        let fixup = subject.split(" - ").next().unwrap_or(subject);
        let _ = writeln!(
            out,
            "HEAD START, first: `git cherry-pick -n {commit}` - {fixup}, which this batch lacks."
        );
    }
    out.push_str("Then run the red again BEFORE fixing anything: fix only what still stands, never a red those took.\n");
    out
}
