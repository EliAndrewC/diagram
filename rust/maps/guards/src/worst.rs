// The messages of these guards that grow with a list, at their worst case, which `karo-guard messages` asks for (`listed_hooks::WORST`) and
// holds to a message's budget: the suites render each with the few items their fixtures hold. Each item is as long as the longest the
// sessions' transcripts showed of its kind.
// PROCESS: GUARD_MESSAGE_TERSE.worst_case_held

use std::path::Path;

use karo_check_rounds::checks::handle;
use karo_text::layout;
use serde_json::{json, Value};

use crate::guards::blocked_fetch_hooks;
use crate::guards::pair_hooks::dropped::{self, Call};
use crate::guards::pair_hooks::review;

// The items each list holds, as many as `karo-guard`'s own worst cases have.
// PROCESS: GUARD_MESSAGE_TERSE.worst_case_held
const MANY: usize = 40;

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
            capped: false,
            why: "round 3 of size-audit--family-quarters for size-audit in this feature - the cap is two (feature 294 FR-009).".to_owned(),
        })
        .collect()
}

// Each such message, its guard, its kind and its text; the lists it keeps in a file are written under `root`'s git directory.
pub fn worst(root: &Path) -> Vec<Value> {
    // the layout's common directory, never `.git` joined onto the tree: a linked worktree's `.git` is a file
    let git_dir = layout::common_dir(root).unwrap_or_else(|| root.join(".git"));
    let kinds = many(|i| format!("choice/byre_form--detached_common{i:02}"));
    let attempts = blocked_fetch_hooks::attempts_said(URL, &attempts());
    let prereq = review::prereq_refusal("glyph-check", &problems(), &git_dir);
    // said by `checks-hooks` of `karo-guard`, but over pop-ups, which only this project has; never capped: the list is the fix command's argument
    let batch = handle::blocked_text(&handle::batch_said("modal-depiction", &kinds));
    [
        ("blocked-fetch-hooks", "notice", attempts),
        ("pair-hooks", "refuse", prereq),
        ("pair-hooks", "block", dropped::refusal(&left(), &git_dir)),
        ("checks-hooks", "refuse", batch),
    ]
    .map(|(guard, kind, text)| json!({"guard": guard, "kind": kind, "text": text}))
    .into()
}
