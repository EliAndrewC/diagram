// PROCESS: `GM_ASSISTANT_TREE_UNWRITTEN`
//
// `gm-tree-hooks`: NO WRITE LANDS IN GM-ASSISTANT'S MAIN WORKING TREE FROM A KARO SESSION, because uncommitted edits there make every
// gm-assistant push be refused. Judged: the file a file tool names, and a Bash command's WRITE targets as the main-tree guard's interpreter
// finds them, never a mention. A gm-assistant clone and the rest of `/host-l7r-repo` are not this guard's business, and git's own writes
// there are repo-safety's; a file git's redirect or output option fills is judged here. `GM_TREE_OK: <reason>` escapes a Bash call, for the GM's explicit say-so; an edit has no escape, because the compliant
// route is a clone. What a script writes there no reading of the command sees, so it is told after the command (`told`).

use std::path::{Path, PathBuf};

use karo_base::escape::{enough, escape_or_refuse, reasons_used, Escape};
use karo_base::listed::capped;
use karo_base::state::field;
use karo_hooks::after_script::{said, unread, Look};
use karo_hooks::protocol::{Answer, Event, Guard};
use karo_os::log;
use karo_os::session::Session;
use karo_tree_walk::tree::{classify, git_writes_a_file, normpath, walk_judged, Target};

// The guard.
pub const GUARD: Guard = Guard {
    name: "gm-tree-hooks",
    events: &["PreToolUse", "PostToolUse", "PostToolUseFailure"],
    matcher: "Bash|Edit|Write|NotebookEdit",
    decide,
};

// PROCESS: GM_ASSISTANT_TREE_UNWRITTEN.no_main_tree_write
const TREE: &str = "/host-l7r-repo/gm-assistant";

// The look after a script: the whole tree, and no commit, since git's own writes are repo-safety's.
const LOOK: Look = Look {
    name: "gm-tree",
    places: &[],
    token: None,
};

// PROCESS: GM_ASSISTANT_TREE_UNWRITTEN.other_places_pass
// The first path the call would write inside the tree, its own trees' directories (`.clones/` and `.worktrees/`) not counted.
pub(crate) fn offending(event: &Event, tree: &str, home: &str) -> Option<String> {
    let input = event.input.get("tool_input")?;
    if event.tool() != "Bash" {
        let named = Some(field(input, "file_path"))
            .filter(|p| !p.is_empty())
            .unwrap_or(field(input, "notebook_path"));
        let path = named.starts_with('/').then(|| normpath(named));
        return path.filter(|p| classify(Some(p), tree) == "main");
    }
    let cmd = field(input, "command");
    let standing = Some(field(&event.input, "cwd")).filter(|c| !c.is_empty());
    if !cmd.contains("gm-assistant") && !standing.is_some_and(|c| c.starts_with(tree)) {
        return None;
    }
    // PROCESS: GM_ASSISTANT_TREE_UNWRITTEN.judged_by_landing
    walk_judged(cmd, standing, tree, home)
        .targets
        .into_iter()
        // a `python3 -c` program that only reads is a target marked "read", which is no write; a stdin program that can write
        // is a write where the shell stands
        .find(|t| t.class == "main" && t.how != "read" && !gits_own(t))
        .map(|t| t.path.unwrap_or_else(|| tree.to_owned()))
}

// Whether the write is git's own, which repo-safety judges: not the file a git command's redirect fills, nor the one a reading
// subcommand's output option names, since repo-safety refuses git's writing verbs alone and passes both.
// PROCESS: GM_ASSISTANT_TREE_UNWRITTEN.git_writes_left
fn gits_own(t: &Target) -> bool {
    karo_text::spelled::program_of(&t.head) == "git" && !t.redirect && !git_writes_a_file(&t.head)
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let tree = std::env::var("GM_TREE_ROOT").unwrap_or_else(|_| TREE.to_owned());
    judge(
        event,
        session,
        &tree,
        &std::env::var("HOME").unwrap_or_default(),
    )
}

// PROCESS: GM_ASSISTANT_TREE_UNWRITTEN.no_main_tree_write
pub(crate) fn judge(event: &Event, session: &Session, tree: &str, home: &str) -> Vec<Answer> {
    if event.name != "PreToolUse" {
        return told(event, session, tree);
    }
    let refused = refusal(event, session, tree, home);
    if refused.is_empty() {
        return marked(event, tree);
    }
    refused
}

// The mark of a command that starts a script, or writes files it does not name, where it stands in the tree or it or its script names
// gm-assistant: a tree that nothing names is not looked at, since another session's change there would be laid to this command.
fn marked(event: &Event, tree: &str) -> Vec<Answer> {
    let cmd = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, "command"));
    let cwd = Path::new(field(&event.input, "cwd"));
    if !unread(cmd) || !(cwd.starts_with(tree) || said(cmd, cwd).contains("gm-assistant")) {
        return Vec::new();
    }
    LOOK.before(event, &[PathBuf::from(tree)])
}

// PROCESS: GM_ASSISTANT_TREE_UNWRITTEN.script_judged_after
// What a command marked before it ran left changed in the main tree.
fn told(event: &Event, session: &Session, tree: &str) -> Vec<Answer> {
    let files: Vec<String> = LOOK
        .after(event)
        .into_iter()
        .flat_map(|c| c.files)
        .filter(|f| classify(Some(f), tree) == "main")
        .collect();
    if files.is_empty() {
        return Vec::new();
    }
    let cmd = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, "command"));
    let shown = files.join(" ");
    // PROCESS: GM_ASSISTANT_TREE_UNWRITTEN.escape_bash_only
    if let Some(why) = reasons_used(cmd, "GM_TREE_OK").iter().find(|w| enough(w)) {
        log::fire(
            "gm-tree",
            "escaped",
            why,
            "gm-tree-ok",
            &event.input,
            session,
        );
        return Vec::new();
    }
    log::fire(
        "gm-tree",
        "blocked",
        &shown,
        "script-write",
        &event.input,
        session,
    );
    let lines: Vec<String> = files.iter().map(|f| format!("  {f}")).collect();
    let list = capped(&lines, "  ", &format!("git -C {tree} status --short -uall"));
    vec![Answer::Refuse(format!(
        "gm-assistant's main working tree was changed while this command ran:\n\n{list}\n\n\
A dirty main tree refuses every gm-assistant push. Undo what this command wrote, and nothing it did not:\n  \
- a file git holds: git -C {tree} show HEAD:<path> > {tree}/<path>  # GM_TREE_OK: undoes what the guard told of\n  \
- a new file: rm <file>  # GM_TREE_OK: undoes what the guard told of\n\
Then make the edit in a separate tree of gm-assistant's, or hand it over on an issue:\n\
python3 ~/.claude/hooks/issue_watch.py open EliAndrewC/gm-assistant \"<title>\" < body.md\n\
Where the GM told you to write here, leave it, and end the next such command with  # GM_TREE_OK: <their words, 2 or more>"
    ))]
}

// The refusal of a call whose words, read before it runs, write in the tree.
fn refusal(event: &Event, session: &Session, tree: &str, home: &str) -> Vec<Answer> {
    if !event.input.to_string().contains("gm-assistant") {
        return Vec::new();
    }
    let Some(hit) = offending(event, tree, home) else {
        return Vec::new();
    };
    let input = event.input.get("tool_input");
    let cmd = input.map_or("", |t| field(t, "command"));
    let shown: String = input
        .map_or("", |t| {
            Some(field(t, "command"))
                .filter(|c| !c.is_empty())
                .unwrap_or(field(t, "file_path"))
        })
        .chars()
        .take(200)
        .collect();
    // PROCESS: GM_ASSISTANT_TREE_UNWRITTEN.escape_bash_only
    if event.tool() == "Bash" {
        match escape_or_refuse(cmd, "GM_TREE_OK") {
            Escape::Escaped(why) => {
                log::fire(
                    "gm-tree",
                    "escaped",
                    &why,
                    "gm-tree-ok",
                    &event.input,
                    session,
                );
                return Vec::new();
            }
            Escape::Refused(text) => {
                log::fire(
                    "gm-tree",
                    "blocked",
                    &shown,
                    "GM_TREE_OK-no-reason",
                    &event.input,
                    session,
                );
                return vec![Answer::Refuse(text)];
            }
            Escape::None => {}
        }
    }
    log::fire(
        "gm-tree",
        "blocked",
        &shown,
        "write-in-gm-tree",
        &event.input,
        session,
    );
    // PROCESS: GM_ASSISTANT_TREE_UNWRITTEN.two_routes
    vec![Answer::Refuse(format!(
        "BLOCKED: a write into gm-assistant's main working tree ({hit}).\n\
A dirty main tree refuses every gm-assistant push. Make the edit in a gm-assistant clone\n\
(git clone /host-l7r-repo/gm-assistant /host-l7r-repo/gm-assistant/.clones/<name>, commit, its scripts/sync-with-main.sh done),\n\
or hand the wording to gm-assistant on an issue: python3 ~/.claude/hooks/issue_watch.py open EliAndrewC/gm-assistant \"<title>\" < body.md"
    ))]
}

#[cfg(test)]
mod tests;
