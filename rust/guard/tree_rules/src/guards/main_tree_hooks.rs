// PROCESS: SESSION_WRITES_IN_OWN_TREE
//
// `main-tree-hooks`: A WRITE THAT WOULD LAND IN THE MAIN CHECKOUT, THE MIRROR, IS MOVED TO THE SESSION'S CLONE; ONE THAT NAMES THE MIRROR IS
// REFUSED. A command's verdict is `karo_tree_walk::tree::judge`; the clone is resolved only when a write would land in the mirror. A file
// tool's call names its file, so it is refused by that path alone. `MAIN_TREE_OK` with a reason stands the guard aside in a command; a
// file tool's call has no place for it that would not be written into the file.

use std::path::{Path, PathBuf};

use karo_base::escape::{escape_or_refuse, Escape};
use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event, Guard};
use karo_os::log;
use karo_os::session::Session;
use karo_text::layout::{Layout, Shape};
use karo_tree_walk::tree::{
    classify, context_line, explain, judge as tree_judge, normpath, Verdict,
};

// The guard.
pub const GUARD: Guard = Guard {
    name: "main-tree-hooks",
    events: &["PreToolUse"],
    matcher: "Bash|Edit|Write|NotebookEdit",
    decide,
};

// The mirror for a hook standing in `cwd`: the main checkout of the project, never of whatever repository the shell stands in. The
// project is the one around `cwd`, past a scratch repository inside a tree; else, from outside it (a scratch clone in `/tmp`), the one the
// guard serves, `KARO_GUARD_TREE`. Where neither names a coordinator's tree, the repository `cwd` stands in answers, so a registry that
// cannot be read leaves the main checkout held. Never the tree's own top cut at `/.clones/`: a
// tree under `/karo/.worktrees/` (its `.git` a file) would be taken for the mirror.
fn mirror(cwd: &Path) -> Option<PathBuf> {
    Layout::project_of(cwd)
        .or_else(|| {
            karo_text::env::opt("KARO_GUARD_TREE").and_then(|t| Layout::project_of(Path::new(&t)))
        })
        .or_else(|| Layout::of(cwd))
        .map(|l| l.main_checkout())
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
    if event.tool() != "Bash" {
        return judge_edit(event, session, here);
    }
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
    // the session's tree in the project that mirror belongs to, wherever the shell stands
    let clone = || {
        let mut of_project = Session::from_input(&event.input);
        of_project.main_seam = Some(main.clone());
        of_project
            .clone_dir()
            .map(|c| c.to_string_lossy().into_owned())
    };
    let v: Verdict = tree_judge(&event.input, &main, clone, home);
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

// A file tool's call, refused where the file it names lies in the mirror. The mirror is found from the file, never from where the shell
// stands: the path is absolute, so the shell's place says nothing of where the edit lands. Only a repository whose registry names a
// coordinator's tree has a mirror, so a scratch repository's files are its own.
// PROCESS: SESSION_WRITES_IN_OWN_TREE.named_refused
fn judge_edit(event: &Event, session: &Session, here: Option<&Path>) -> Vec<Answer> {
    let Some(input) = event.input.get("tool_input") else {
        return Vec::new();
    };
    let named = Some(field(input, "file_path"))
        .filter(|p| !p.is_empty())
        .unwrap_or(field(input, "notebook_path"));
    if !named.starts_with('/') {
        return Vec::new();
    }
    let path = normpath(named);
    let Some(layout) = Layout::of(Path::new(&path)).filter(|l| l.shape() == Shape::Layout) else {
        return Vec::new();
    };
    let main = layout.main_checkout().to_string_lossy().into_owned();
    if classify(Some(&path), &main) != "main" {
        return Vec::new();
    }
    log::fire(
        "main-tree",
        "blocked",
        &path,
        "named-main-edit",
        &event.input,
        session,
    );
    let rest = path.strip_prefix(&main).unwrap_or_default();
    let tree = standing_tree(here, &layout).unwrap_or_else(|| layout.coordinator());
    vec![Answer::Refuse(format!(
        "BLOCKED: this edit names a file of the mirror, {path}. Main is the integration point, never a workspace.\n\
Edit it in your tree: {}{rest}\n\
A write the mirror itself must have goes through Bash, with MAIN_TREE_OK=\"<reason: 2+ words, 8+ characters>\" in the command.",
        tree.display()
    ))]
}

// The tree under the layout's directory of trees that the shell stands in, a builder's among them.
fn standing_tree(here: Option<&Path>, layout: &Layout) -> Option<PathBuf> {
    let trees = layout.trees_dir();
    let name = here?.strip_prefix(&trees).ok()?.components().next()?;
    Some(trees.join(name))
}

#[cfg(test)]
mod tests;
