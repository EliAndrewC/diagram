//! PROCESS: `NO_LOCAL_BRANCHES`
//! `no-branch-hooks` (ported from the shell of the same name, feature 449 T021): THIS PROJECT DOES NOT USE FEATURE BRANCHES, spec-kit
//! work included (GM 2026-07-27). Isolation already comes from the session's own tree, so a branch is a second axis that buys nothing, and
//! it broke the stop-work push for a whole session. This is the backstop for a branch made by hand; `NO_BRANCH_OK` with a reason is the
//! escape (a throwaway bisect, another session's work), and another repository under `/host-l7r-repo` is not this guard's business.
//! It also keeps the lane's two branches, `staging` and `develop`, the tools' alone (feature 461 T132, plan D16: [`tiers`]), and,
//! while `hand-in-base` is `staged`, main the lane's alone (464 T61: [`main_push`]), and a handout's `task/` branch
//! `make builder-tree`'s alone (463 T157: [`task`]).
// GUARD_EDIT_OK: feature 464 T61 - a new operation: a session's push to main refused at hand-in-base staged, naming make file-staged
// GUARD_EDIT_OK: feature 464 T125 - fixing a guard that fired on correct work: a branch creation matched per simple command
// GUARD_EDIT_OK: feature 464 T128 - lane-36's review: an unescaped update-ref --stdin of an unreadable input judged as an escaped one
// GUARD_EDIT_OK: feature 463 T157 - a new operation: a hand-made task/ branch refused, naming make builder-tree as its one maker

use crate::protocol::{Answer, Event, Guard};
use crate::shared::escape::{escape_or_refuse, Escape};
use crate::shared::log;
use crate::shared::session::Session;
use crate::shared::state::field;
use crate::shared::tree;

/// The guard.
pub const GUARD: Guard = Guard {
    name: "no-branch-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

/// The options that make a branch, by subcommand: `checkout`'s, then `switch`'s.
const CREATES: [(&str, &[&str]); 2] = [
    ("checkout", &["-b", "-B", "--branch"]),
    ("switch", &["-c", "-C", "--create", "--force-create"]),
];

/// Does a simple command of `cmd` make a branch (464 T125)? Read per simple command (`shared::tree::commands`), so a mover named
/// inside another command's quoted argument - a `make task-add` TITLE, a commit message - is a mention, never a move.
fn creates(cmd: &str) -> bool {
    tree::commands(cmd).into_iter().any(|seg| {
        let words: Vec<&str> = seg.split_whitespace().collect();
        tiers::git_sub(&words).is_some_and(|(at, _)| {
            CREATES.iter().any(|(sub, opts)| {
                words.get(at) == Some(sub) && words[at + 1..].iter().any(|w| opts.contains(w))
            })
        })
    })
}

/// The refusal (GM 2026-07-27; reworded for the develop branch layout and cut by message-check, 476 T11). What it no longer says:
/// a branch once broke the stop-work procedure for a whole session - sync-with-main.sh pushed the local ref NAMED main instead of
/// HEAD, so work committed on a branch was rejected as non-fast-forward while every diagnostic reported it strictly ahead; spec-kit
/// passes because common.sh's `get_current_branch()` returns `SPECIFY_FEATURE` ahead of git, so `check_feature_branch()` in
/// setup-plan.sh / setup-tasks.sh passes with no branch, and its branch creation is off (.specify/extensions.yml, `before_specify`).
const REFUSAL: &str =
    "BLOCKED (no-branch): this project does not use feature branches; your tree (.worktrees/<role>)
already isolates you.

Instead:
  - Ordinary work: commit on the tree's detached HEAD, then hand in with make builder-done (a
    builder) or make file-staged (the coordinator).
  - Spec-kit: export SPECIFY_FEATURE=NNN-slug.

If you really need a branch (a throwaway bisect, recovering another session's work), put
NO_BRANCH_OK in the command with a reason of two words or more.";

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let cmd = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, "command"));
    if cmd.is_empty() {
        return Vec::new();
    }
    let shown: String = cmd.chars().take(200).collect();
    // 464 T61: at hand-in-base staged a session's push to main is the lane's, whatever NO_BRANCH_OK says
    if let Some(refused) = to_main(cmd, &shown, event, session) {
        return vec![refused];
    }
    match escape_or_refuse(cmd, "NO_BRANCH_OK") {
        Escape::Escaped(why) => {
            if let Some(refused) = rewound(cmd, &shown, event, session) {
                return vec![refused];
            }
            log::fire(
                "no-branch",
                "escaped",
                &why,
                "no-branch-ok",
                &event.input,
                session,
            );
            return Vec::new();
        }
        Escape::Refused(text) => {
            log::fire(
                "no-branch",
                "blocked",
                &shown,
                "NO_BRANCH_OK-no-reason",
                &event.input,
                session,
            );
            return vec![Answer::Refuse(text)];
        }
        Escape::None => {}
    }
    if let Some(hit) = tiers::hit(cmd) {
        log::fire(
            "no-branch",
            "blocked",
            &shown,
            hit.what.key(),
            &event.input,
            session,
        );
        return vec![Answer::Refuse(tiers::refusal(&hit))];
    }
    // 464 T128: what the tiers' words cannot see - an update-ref `--stdin` whose input the command does not write - is judged as an
    // escaped one is: refused where either branch has a tip
    if let Some(refused) = rewound(cmd, &shown, event, session) {
        return vec![refused];
    }
    if cmd.contains("/host-l7r-repo") {
        return Vec::new();
    }
    // 463 T157: a task/ branch is a handout's, made by make builder-tree alone
    if task::made(cmd) {
        log::fire(
            "no-branch",
            "blocked",
            &shown,
            "task-branch-creation",
            &event.input,
            session,
        );
        return vec![Answer::Refuse(task::REFUSAL.to_owned())];
    }
    if !creates(cmd) {
        return Vec::new();
    }
    log::fire(
        "no-branch",
        "blocked",
        &shown,
        "branch-creation",
        &event.input,
        session,
    );
    vec![Answer::Refuse(REFUSAL.to_owned())]
}

/// An escaped command's hand move of `staging` or `develop` that drops the ref's tip, refused unless `descent::TOKEN` escapes it
/// too (464 T35): `NO_BRANCH_OK` excuses a hand move, never one that loses a hand-in.
fn rewound(cmd: &str, shown: &str, event: &Event, session: &Session) -> Option<Answer> {
    let standing = field(&event.input, "cwd");
    let hit = descent::rewind(cmd, if standing.is_empty() { "." } else { standing })?;
    let (verdict, detail, key, answer) = match escape_or_refuse(cmd, descent::TOKEN) {
        Escape::Escaped(why) => ("escaped", why, "no-branch-rewind-ok", None),
        Escape::Refused(text) => (
            "blocked",
            shown.to_owned(),
            "NO_BRANCH_REWIND_OK-no-reason",
            Some(text),
        ),
        Escape::None => (
            "blocked",
            shown.to_owned(),
            "tier-branch-rewind",
            Some(descent::refusal(&hit)),
        ),
    };
    log::fire("no-branch", verdict, &detail, key, &event.input, session);
    answer.map(Answer::Refuse)
}

/// A session's push to main from a staged clone (464 T61), refused unless `main_push::TOKEN` escapes it.
fn to_main(cmd: &str, shown: &str, event: &Event, session: &Session) -> Option<Answer> {
    let hit = main_push::hit(cmd, field(&event.input, "cwd"))?;
    let (verdict, detail, key, answer) = match escape_or_refuse(cmd, main_push::TOKEN) {
        Escape::Escaped(why) => ("escaped", why, "main-push-ok", None),
        Escape::Refused(text) => (
            "blocked",
            shown.to_owned(),
            "MAIN_PUSH_OK-no-reason",
            Some(text),
        ),
        Escape::None => (
            "blocked",
            shown.to_owned(),
            "staged-main-push",
            Some(main_push::refusal(&hit)),
        ),
    };
    log::fire("no-branch", verdict, &detail, key, &event.input, session);
    answer.map(Answer::Refuse)
}

pub mod descent;
pub mod main_push;
pub mod task;
pub mod tiers;

#[cfg(test)]
mod tests;
