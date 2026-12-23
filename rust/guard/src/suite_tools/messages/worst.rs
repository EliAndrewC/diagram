// The messages that grow with a list, at their worst case. The suites render such a message with the few items their fixtures hold,
// while a session meets it with many: static-runs' refusal over the tree's crates was some ten times as long as in its suite. So
// `messages check` holds each one here too, rendered at [`MANY`] items - static-runs' at every crate of the tree, its list's real
// bound - against its kind's budget and a verdict of its wording. Each item is as long as the
// longest the sessions' transcripts showed of its kind, cut where the message cuts it.
//
// They were found by comparing each wording's longest and shortest rendering in those transcripts and reading the code of the ones
// that varied. Three need a word:
//
// - Static-runs' refusal and the pop-ups' batch refusal (`l7r_check_rounds::checks::handle::batch_said`) are never capped, since the
//   list is the fix command's argument, so each is held whole, the pop-ups' at more than any refusal has named.
// - Set-down's open-task blocks are not here: each names one task, its title cut at 80 characters, so they grow with no list and the
//   suite's renderings stand for them.

use std::path::Path;

use super::Message;
use crate::guards::{
    blocked_fetch_hooks, discard_hooks, finished_run_hooks, pair_hooks, review_round_hooks,
    static_runs_hooks,
};
use l7r_base::layout;
use l7r_base::listed;
use l7r_check_rounds::checks::{self, git_stdout};
use l7r_guard_run_state::guards::pair_hooks::dropped::{self, Call};

// The items each list holds at its worst case: past [`listed::SHOWN`] many times over, a GUESS (the longest list the transcripts showed
// held 34).
// PROCESS: GUARD_MESSAGE_TERSE.worst_case_held
pub const MANY: usize = 40;

// Every crate of the tree at `root`: the packages under `rust/` its tracked files name - static-runs' list at its bound.
#[must_use]
pub fn tree_crates(root: &Path) -> Vec<String> {
    static_runs_hooks::crates_of(root, git_stdout(root, &["ls-files", "rust"]).lines())
}

fn message(guard: &str, kind: &str, text: String) -> (Message, String) {
    let keyed = text.clone();
    let m = Message {
        guard: guard.to_owned(),
        kind: kind.to_owned(),
        chars: text.chars().count(),
        text,
    };
    (m, keyed)
}

fn many(f: impl Fn(usize) -> String) -> Vec<String> {
    (1..=MANY).map(f).collect()
}

const URL: &str = "https://www.city.takayama.lg.jp/s/_res/projects/default_project/_page_/001/005/279/takayama-jinya.pdf";

// blocked-fetch's attempts notice: [`MANY`] earlier attempts at [`URL`].
fn attempts() -> Vec<String> {
    let sought = "x".repeat(300);
    [
        vec![
            format!("attempts: {URL} - {MANY} earlier attempt(s):"),
            "  filter verdict: KEEP (the record's threshold met)".to_owned(),
        ],
        many(|i| format!("  2026-11-{:02} Q 0088: not-found - {sought}", i % 28 + 1)),
    ]
    .concat()
}

// review-round's stale-terms list: [`MANY`] candidates, capped as the guard caps it.
fn stale() -> String {
    let block = |i: usize| {
        format!(
            "  specs/451-time-retro-and-efficiency/plan.md:{i}  `REFUSE_BUDGET` still with 1,800\n      the refusal budget stands at 1,800 \
characters, the 90th percentile 967 priced and not taken, set from the wordings make hooks-test HOOKS_ALL=1 rendered\n      \
(changed in specs/451-time-retro-and-efficiency/tasks.md to: the budget is 2,400 characters)"
        )
    };
    let blocks = many(block);
    format!(
        "stale-terms: {MANY} candidate(s) - each names a subject whose value CHANGED and still carries the old value:\n{}",
        listed::capped(&blocks, "  ", "make stale-terms F=451")
    )
}

// pair-hooks' prerequisite refusal: [`MANY`] reviews whose findings no record verifies.
fn problems() -> String {
    many(|i| {
        format!("FR-003 building-review--county-magistracy-example-{i:02}: finding(s) N1, N2, C1, C2, C3, C4, C5, E1, Q1, N1, N2, N3, N4, C1, \
C2, C3, C4, E1, E2, Q1, N1, N3, N4, C1, C2, C3, C4, N1, N2, C1, C2, C3, C4, C5 from its last review have no record verifying them - add a measurements.json entry with \"verifies\", \"subject\": \
\"building-review--county-magistracy-example\" and \"answers\": \"1e4cd974884d\", or `make review-accept`")
    })
    .join("\n")
}

// pair-hooks' dropped-calls block: [`MANY`] refused size-audit calls.
fn left() -> Vec<Call> {
    (1..=MANY)
        .map(|i| Call {
            t: String::new(),
            kind: "size-audit".to_owned(),
            key: format!("size-audit: family quarters {i:02} (round-trip)"),
            refused: true,
            why: "round 3 of size-audit--family-quarters for size-audit in this feature - the cap is two (feature 294 FR-009).".to_owned(),
        })
        .collect()
}

// finished-run's Stop block: [`MANY`] runs, the second with no output file, so that its line, waited on by its pid, which no suite
// renders, is held here too.
fn runs() -> Vec<String> {
    many(|i| {
        let log = if i == 2 {
            "(no file)".to_owned()
        } else {
            format!("/tmp/claude-1000/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/scratchpad/t185/static-{i:02}.log")
        };
        finished_run_hooks::run_said(950_000 + u32::try_from(i).unwrap_or(0), "static", &log)
    })
}

// Each list-growing message at its worst case - [`MANY`] items, `crates` for static-runs', the lists a message keeps in a file written
// under `root`'s git directory - and the text its wording is keyed by: its own, but static-runs' over three crates, so a crate added
// to the tree moves its length, which the budget holds, and not its wording, whose review would stand.
#[must_use]
pub fn worst(crates: &[String], root: &Path) -> Vec<(Message, String)> {
    // the git common directory from the layout resolver, never `.git` joined onto the tree: a linked worktree's `.git` is a file; a
    // root in no repository keeps its own `.git`
    let git_dir = layout::common_dir(root).unwrap_or_else(|| root.join(".git"));
    let triggers = many(|i| {
        format!("reversal:/diagram/.clones/diagram-backlog/rust/guard/command_rules/src/guards/context_cap_hooks/case_{i:02}.rs")
    });
    let files =
        many(|i| format!("l7r/diagram/interactive/assets/modals/sheet/writing-rooms-{i:02}.md"));
    let kinds = many(|i| format!("choice/byre_form--detached_common{i:02}"));
    vec![
        {
            let (m, _) = message(
                "static-runs-hooks",
                "refuse",
                static_runs_hooks::refusal("449-rust-codebase", "T252", 2, crates),
            );
            let three = ["rust/a", "rust/b", "rust/c"].map(str::to_owned);
            (
                m,
                static_runs_hooks::refusal("449-rust-codebase", "T252", 2, &three),
            )
        },
        message(
            "review-round-hooks",
            "refuse",
            review_round_hooks::stale_refusal("451-time-retro-and-efficiency", &stale()),
        ),
        message(
            "blocked-fetch-hooks",
            "notice",
            blocked_fetch_hooks::attempts_said(URL, &attempts()),
        ),
        message(
            "checks-hooks",
            "refuse",
            checks::arbiter::refusal_unbatched(&triggers, root),
        ),
        message(
            "pair-hooks",
            "refuse",
            pair_hooks::review::prereq_refusal("glyph-check", &problems(), &git_dir),
        ),
        message("pair-hooks", "block", dropped::refusal(&left(), &git_dir)),
        message("discard-hooks", "refuse", discard_hooks::refusal(&files)),
        // a worktree removal's refusal lists one tree's files the same way
        message(
            "discard-hooks",
            "refuse",
            discard_hooks::tree_refusal(&[(
                "/diagram/.clones/diagram-backlog/.worktrees/probe".to_owned(),
                files.clone(),
            )]),
        ),
        message(
            "finished-run-hooks",
            "refuse",
            finished_run_hooks::refusal_of(&runs(), &git_dir),
        ),
        message(
            "check-bundle-hooks",
            "refuse",
            checks::handle::blocked_text(&checks::handle::batch_said("modal-depiction", &kinds)),
        ),
    ]
}
