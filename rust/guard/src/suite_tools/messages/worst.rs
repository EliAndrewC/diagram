// The messages that grow with a list, at their worst case. The suites render such a message with the few items their fixtures hold,
// while a session meets it with many: static-runs' refusal over the tree's crates was some ten times as long as in its suite. So
// `messages check` holds each one here too, rendered at [`MANY`] items - static-runs' at every crate of the tree, its list's real
// bound - against its kind's budget and a verdict of its wording. Each item is as long as the
// longest the sessions' transcripts showed of its kind, cut where the message cuts it.
//
// They were found by comparing each wording's longest and shortest rendering in those transcripts and reading the code of the ones
// that varied. Three need a word:
//
// - Static-runs' refusal is never capped, since the list is the fix command's argument, so it is held whole.
// - Those of a project's own guards are rendered by the programs that hold them ([`listed`]).
// - Set-down's open-task blocks are not here: each names one task, its title cut at 80 characters, so they grow with no list and the
//   suite's renderings stand for them.

use std::path::Path;

use serde_json::json;

use super::Message;
use crate::guards::{discard_hooks, finished_run_hooks, review_round_hooks, static_runs_hooks};
use l7r_base::listed as lists;
use l7r_check_rounds::checks::{self, git_stdout};
use l7r_hooks::guards::listed_hooks::{KIND, WORST};
use l7r_os::listed::start;
use l7r_project::listed::read;
use l7r_text::layout;

// The items each list holds at its worst case: past [`lists::SHOWN`] many times over, a GUESS (the longest list the transcripts showed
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

// review-round's stale-terms list: [`MANY`] candidates, capped as the guard caps it.
fn stale() -> String {
    let block = |i: usize| {
        format!(
            "  F451/plan.md:{i}  `REFUSE_BUDGET` still with 1,800\n      the refusal budget stands at 1,800 \
characters, the 90th percentile 967 priced and not taken, set from the wordings make hooks-test HOOKS_ALL=1 rendered\n      \
(changed in F451/tasks.md to: the budget is 2,400 characters)"
        )
    };
    let blocks = many(block);
    format!(
        "stale-terms: {MANY} candidate(s):\n{}",
        lists::capped(&blocks, "  ", "make stale-terms F=451")
    )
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
        many(|i| format!("map-data/interactive/assets/modals/sheet/writing-rooms-{i:02}.md"));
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
            "checks-hooks",
            "refuse",
            checks::arbiter::refusal_unbatched(&triggers, root),
        ),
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
    ]
}

// The worst cases of the guards that the project of the tree at `root` lists, each program asked once.
//
// # Errors
// The list cannot be read, or a program of it gave no answer: its messages would go unheld, and `prune` would drop their verdicts.
pub fn listed(root: &Path) -> Result<Vec<(Message, String)>, String> {
    let mut asked: Vec<String> = Vec::new();
    let mut all = Vec::new();
    for program in read(root, KIND)? {
        if asked.contains(&program.command) {
            continue;
        }
        asked.push(program.command.clone());
        let input = json!({"hook_event_name": WORST, "root": root}).to_string();
        let said = start(root, &program, &input)?;
        if said.code == 0 && said.out.is_empty() {
            continue;
        }
        let out: serde_json::Value = serde_json::from_str(&said.out).unwrap_or_default();
        let messages = out["messages"].as_array().filter(|_| said.code == 0);
        let messages = messages.ok_or_else(|| {
            let (code, err) = (said.code, &said.err);
            program.failed(&format!(
                "its longest messages, asked for: exit {code}: {err}"
            ))
        })?;
        let of = |m: &serde_json::Value, k: &str| m[k].as_str().unwrap_or_default().to_owned();
        all.extend(
            messages
                .iter()
                .map(|m| message(&of(m, "guard"), &of(m, "kind"), of(m, "text"))),
        );
    }
    Ok(all)
}
