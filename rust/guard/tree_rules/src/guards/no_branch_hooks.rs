// PROCESS: `NO_LOCAL_BRANCHES`
// `no-branch-hooks`: THIS PROJECT DOES NOT USE FEATURE BRANCHES, not even for a feature's work. Isolation already comes from the session's
// own tree, so a branch is a second axis that buys nothing. This is the backstop for a branch made by hand; `NO_BRANCH_OK` with a reason
// is the escape (a throwaway bisect, another session's work), and another repository under `/host-l7r-repo` is not this guard's business.
// What makes a branch is read in one place ([`made`]).
// It also keeps the lane's two branches, `staging` and `develop`, the tools' alone ([`tiers`], [`descent`]), a handout's `task/` branch
// `make builder-tree`'s alone ([`task`]) and, while `hand-in-base` is `staged`, main the lane's alone ([`main_push`]).

use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_os::log;
use l7r_os::session::Session;
use l7r_tree_walk::tree;

// The guard.
pub const GUARD: Guard = Guard {
    name: "no-branch-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

// PROCESS: NO_LOCAL_BRANCHES.hand_branch_refused
// The refusal. A feature needs no branch even for its name: the gate takes that from `SPECIFY_FEATURE`, else `.tooling/feature.json`, and
// reads no branch (`rust/gate/crates/ci/src/ci/features.rs`, `active_feature`).
const REFUSAL: &str =
    "BLOCKED (no-branch): this project does not use feature branches; your tree (.worktrees/<role>)
already isolates you.

Instead:
  - Ordinary work: commit on the tree's detached HEAD, then hand in with make builder-done (a
    builder) or make file-staged (the coordinator).
  - Feature work: export SPECIFY_FEATURE=NNN-slug.

If you really need a branch (a throwaway bisect, recovering another session's work), put
NO_BRANCH_OK in the command with a reason (2+ words, 8+ characters).";

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let cmd = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, "command"));
    if cmd.is_empty() {
        return Vec::new();
    }
    let shown: String = cmd.chars().take(200).collect();
    // at hand-in-base staged a session's push to main is refused before NO_BRANCH_OK is read, which does not excuse it
    if let Some(refused) = to_main(cmd, &shown, event, session) {
        return vec![refused];
    }
    // PROCESS: NO_LOCAL_BRANCHES.escape_with_reason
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
    // what the tiers' words cannot see - an update-ref `--stdin` whose input the command does not write - is judged as an
    // escaped one is: refused where either branch has a tip, or the repository cannot be read
    if let Some(refused) = rewound(cmd, &shown, event, session) {
        return vec![refused];
    }
    // PROCESS: NO_LOCAL_BRANCHES.creation_alone
    // PROCESS: NO_LOCAL_BRANCHES.mention_passes
    // PROCESS: UNLANDED_WORK_BACKED_UP.guards_pass_it
    let Some(branch) = made::made(cmd, standing(event)) else {
        return Vec::new();
    };
    // PROCESS: NO_LOCAL_BRANCHES.task_branch_by_handout
    // a task/ branch is a handout's, made by make builder-tree alone
    let (key, text) = if task::is_task(&branch) {
        ("task-branch-creation", task::REFUSAL)
    } else {
        ("branch-creation", REFUSAL)
    };
    log::fire("no-branch", "blocked", &shown, key, &event.input, session);
    vec![Answer::Refuse(text.to_owned())]
}

// Where the shell stands as the call begins.
fn standing(event: &Event) -> &str {
    let cwd = event.input.get("cwd").and_then(|c| c.as_str());
    cwd.filter(|c| !c.is_empty()).unwrap_or(".")
}

// A command's hand move of `staging` or `develop` that drops the ref's tip, or may, refused unless `descent::TOKEN` escapes it:
// `NO_BRANCH_OK` excuses a hand move, never one that loses a hand-in.
fn rewound(cmd: &str, shown: &str, event: &Event, session: &Session) -> Option<Answer> {
    let hit = descent::rewind(cmd, standing(event))?;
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

// A session's push to main from a staged clone, refused unless `main_push::TOKEN` escapes it.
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
pub mod made;
pub mod main_push;
pub mod task;
pub mod tiers;

#[cfg(test)]
mod tests;
