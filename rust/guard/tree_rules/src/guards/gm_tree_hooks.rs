// PROCESS: `GM_ASSISTANT_TREE_UNWRITTEN`
//
// `gm-tree-hooks`: NO WRITE LANDS IN GM-ASSISTANT'S MAIN WORKING TREE FROM A DIAGRAM SESSION, because uncommitted edits there make every
// gm-assistant push be refused. Judged: the file a file tool names, and a Bash command's WRITE targets as the main-tree guard's interpreter
// finds them, never a mention. A gm-assistant clone and the rest of `/host-l7r-repo` are not this guard's business, and git's own writes
// there are repo-safety's; a file git's redirect or output option fills is judged here. `GM_TREE_OK: <reason>` escapes a Bash call, for the GM's explicit say-so; an edit has no escape, because the compliant
// route is a clone.

use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::log;
use l7r_base::session::Session;
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_tree_walk::tree::{classify, git_writes_a_file, normpath, walk_judged, Target};

// The guard.
pub const GUARD: Guard = Guard {
    name: "gm-tree-hooks",
    events: &["PreToolUse"],
    matcher: "Bash|Edit|Write|NotebookEdit",
    decide,
};

// PROCESS: GM_ASSISTANT_TREE_UNWRITTEN.no_main_tree_write
const TREE: &str = "/host-l7r-repo/gm-assistant";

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
    l7r_base::spelled::program_of(&t.head) == "git" && !t.redirect && !git_writes_a_file(&t.head)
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

pub(crate) fn judge(event: &Event, session: &Session, tree: &str, home: &str) -> Vec<Answer> {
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
