// The READMEs of the project that a script, or a write whose files the command does not name, left changed
// (`karo_hooks::after_script`), a patch's or an archive's among them, since one that another program makes is not read beforehand. The name and the place are judged as `readme_hooks` judges a command's words.

use std::path::{Path, PathBuf};

use super::{in_tree, named};
use karo_base::listed::capped;
use karo_base::state::field;
use karo_hooks::after_script::{trees, unread, Look};
use karo_hooks::protocol::{Answer, Event};
use karo_os::log;
use karo_os::session::Session;

// Git is asked about the whole tree: a pathspec that finds a README in any case takes it three times as long.
const LOOK: Look = Look {
    name: "readme",
    places: &[],
    // ESCAPE RECORDED ELSEWHERE: README_OK
    token: Some("README_OK"),
};

// The mark of a command that starts a script, applies a patch, unpacks an archive or writes files it does not name, in the project's trees that it can write in. One that
// carries `README_OK` never comes here, and so is not told.
pub(super) fn marked(event: &Event, main: &str) -> Vec<Answer> {
    let input = event.input.get("tool_input");
    let cmd = input.map_or("", |t| field(t, "command"));
    if !unread(cmd) {
        return Vec::new();
    }
    let project: Vec<PathBuf> = trees(cmd, Path::new(field(&event.input, "cwd")))
        .into_iter()
        .filter(|t| in_tree(&t.join("x").to_string_lossy(), main))
        .collect();
    LOOK.before(event, &project)
}

// PROCESS: README_WRITTEN_BY_GM.script_judged_after
// The READMEs that a command marked before it ran left changed.
pub(super) fn told(event: &Event, session: &Session, main: &str) -> Vec<Answer> {
    let mut changed = LOOK.after(event);
    for c in &mut changed {
        c.files.retain(|f| named(f) && in_tree(f, main));
    }
    changed.retain(|c| !c.files.is_empty());
    if changed.is_empty() {
        return Vec::new();
    }
    let lists: Vec<String> = changed
        .iter()
        .map(|c| {
            let lines: Vec<String> = c.files.iter().map(|f| format!("  {f}")).collect();
            capped(
                &lines,
                "  ",
                &format!("git -C {} status --short -uall", c.tree),
            )
        })
        .collect();
    let files: Vec<&str> = changed
        .iter()
        .flat_map(|c| c.files.iter().map(String::as_str))
        .collect();
    log::fire(
        "readme",
        "blocked",
        &files.join(" "),
        "script-write",
        &event.input,
        session,
    );
    vec![Answer::Refuse(format!(
        "A README was changed while this command ran:\n\n{}\n\n\
READMEs are written by the GM, not by sessions. Undo what this command wrote, and nothing it did not:\n  \
- a file git holds: DISCARD_OK=\"undoes a script's write\" git -C <its tree> checkout HEAD -- <file>\n  \
- a new file: rm <file>  # README_OK: undoes what the guard told of\n  \
- one it committed: git -C <its tree> checkout <the commit before> -- <file>  # README_OK: undoes what the guard told of\n    \
(git rm for a new one, with the same comment), then commit\n\
What a session must know goes in a CLAUDE.md, or a topic doc one names. Where the GM delegated this edit in their own\n\
words, leave it, and end the next such command with  # README_OK: <their words, 2 or more>",
        lists.join("\n")
    ))]
}

#[cfg(test)]
mod tests;
