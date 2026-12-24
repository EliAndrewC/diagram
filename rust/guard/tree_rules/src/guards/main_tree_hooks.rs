// PROCESS: SESSION_WRITES_IN_OWN_TREE
//
// `main-tree-hooks`: A WRITE THAT WOULD LAND IN THE MAIN CHECKOUT, THE MIRROR, IS MOVED TO THE SESSION'S CLONE; ONE THAT NAMES THE MIRROR IS
// REFUSED. The verdict is `l7r_tree_walk::tree::judge`; the clone is resolved only when a write would land in the mirror. `MAIN_TREE_OK`
// with a reason stands the guard aside.

use std::path::{Path, PathBuf};

use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::layout::Layout;
use l7r_base::log;
use l7r_base::session::Session;
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_tree_walk::tree::{context_line, explain, judge as tree_judge, Verdict};

// The guard.
pub const GUARD: Guard = Guard {
    name: "main-tree-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

// The mirror for a hook standing in `cwd`: the main checkout the layout resolver names. Never the tree's own top cut at `/.clones/`: a
// tree under `/diagram/.worktrees/` (its `.git` a file) would be taken for the mirror.
fn mirror(cwd: &Path) -> Option<PathBuf> {
    Layout::of(cwd).map(|l| l.main_checkout())
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let home = std::env::var("HOME").ok();
    judge(
        event,
        session,
        std::env::current_dir().ok().as_deref(),
        home.as_deref().unwrap_or("/home/agent"),
    )
}

pub(crate) fn judge(
    event: &Event,
    session: &Session,
    here: Option<&Path>,
    home: &str,
) -> Vec<Answer> {
    let cmd = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, "command"));
    if cmd.is_empty() {
        return Vec::new();
    }
    let shown: String = cmd.chars().take(200).collect();
    // PROCESS: SESSION_WRITES_IN_OWN_TREE.escape_reasoned
    match escape_or_refuse(cmd, "MAIN_TREE_OK") {
        Escape::Escaped(why) => {
            log::fire(
                "main-tree",
                "escaped",
                &why,
                "main-tree-ok",
                &event.input,
                session,
            );
            return Vec::new();
        }
        Escape::Refused(text) => {
            log::fire(
                "main-tree",
                "blocked",
                &shown,
                "MAIN_TREE_OK-no-reason",
                &event.input,
                session,
            );
            return vec![Answer::Refuse(text)];
        }
        Escape::None => {}
    }
    let Some(main) = here.and_then(mirror) else {
        return Vec::new();
    };
    let main = main.to_string_lossy().into_owned();
    // PROCESS: SESSION_WRITES_IN_OWN_TREE.landing_judged
    let mut v: Verdict = tree_judge(&event.input, &main, None, home, false);
    if v.verdict == "needs-clone" {
        let clone = session
            .clone_dir()
            .map(|c| c.to_string_lossy().into_owned());
        v = tree_judge(&event.input, &main, clone.as_deref(), home, true);
    }
    let note = |kind: &str, rule: &str| {
        let _ = log::write(&log::Entry {
            guard: "main-tree",
            event: kind,
            detail: &shown,
            rule,
            context: Some(v.context()),
            input: &event.input,
            session_name: &session.name(),
        });
    };
    match v.verdict {
        "allow" => Vec::new(),
        "rewrite" => {
            note("rewrote", "moved-to-clone");
            let mut updated = event.input.get("tool_input").cloned().unwrap_or_default();
            updated["command"] = serde_json::Value::String(v.command.clone().unwrap_or_default());
            vec![
                Answer::Rewrite(updated),
                Answer::Notice(context_line(&v, &main)),
            ]
        }
        _ => {
            note("blocked", v.reason);
            vec![Answer::Refuse(explain(&v, main.trim_end_matches('/')))]
        }
    }
}

#[cfg(test)]
mod tests;
