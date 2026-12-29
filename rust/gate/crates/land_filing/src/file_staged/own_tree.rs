// A tree that the project files by a command of its own: `karo-gate land --file-own`, run in that tree. Which trees these are, by what
// command each is filed and whether it may be filed now, the project's program `own-tree` says ([`asked`]); a project that lists none has
// no such tree. The tree's sessions commit their own work, so this files its HEAD and commits nothing, as `make file-staged COMMITTED=1`
// does ([`super::file_committed`]): steps 3 to 5 of [`super`], the tree left at `staging`'s new tip. Then comes the sync ([`synced`]): a
// tree whose HEAD `staging` already holds, and that is behind its tip, is moved to it, its uncommitted edits carried ([`super::moved`]), so
// its next session starts from what the lane has.
//
// Such a tree needs a door of its own: it is a linked tree and not the clone, and its sessions are no builders, so without this its commits
// would have no road onto `staging`. `make file-staged` there is refused, naming the tree's own command ([`super::ground`]).
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::Reply;
use karo_project::listed;
use serde_json::Value;

use super::super::branches::{self, short, STAGING};
use super::super::unfinished::{git, lines};
use super::{filing, ground, moved, must, refused, said, Door};

// What the project says of a tree that it files by a command of its own.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Own {
    // what a reply calls the tree
    name: String,
    // the command that files it
    command: String,
    // why `make file-staged` does not
    pub(super) by_hand: String,
    // why it may not be filed now, where it may not
    held: Option<String>,
}

// What the project's program `own-tree` answers of the tree whose top is `top`: one JSON object, or nothing for a tree that is none of its
// own. A tree whose list is from before the line is answered by its checkout's ([`listed::line`]).
// PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said
pub(super) fn asked(top: &Path) -> Result<Option<Own>, String> {
    let Some(one) = listed::line(top, listed::LANDING, "own-tree")? else {
        return Ok(None);
    };
    let answer = karo_os::listed::start(top, &one, "")?;
    if answer.code != 0 {
        return Err(one.failed(answer.err.trim()));
    }
    if answer.out.trim().is_empty() {
        return Ok(None);
    }
    let read = || {
        let all: Value = serde_json::from_str(&answer.out).ok()?;
        let word = |key: &str| Some(all.get(key)?.as_str()?.to_owned());
        Some(Own {
            name: word("name")?,
            command: word("command")?,
            by_hand: word("by_hand")?,
            held: word("held"),
        })
    };
    let unread = || one.failed(&format!("its answer cannot be read: {}", answer.out));
    read().ok_or_else(unread).map(Some)
}

// `karo-gate land --file-own`, from such a tree: its HEAD filed onto `staging`, nothing committed, the tree synced to the tip.
#[must_use]
pub fn file_own(tree: &Path) -> Reply {
    file_own_at(tree, None)
}

// [`file_own`] with `between` the test seam between the commit and the swap ([`super::filed`]; none outside the tests).
pub(super) fn file_own_at(tree: &Path, between: Option<&dyn Fn()>) -> Reply {
    let failed = |why: String| said(String::new(), format!("file-staged: {why}\n"), 1);
    let top = must(tree, &["rev-parse", "--show-toplevel"]);
    let own = match top.and_then(|top| asked(Path::new(&top))) {
        Ok(Some(own)) => own,
        Ok(None) => return refused(&format!("{} is no tree that the project files by a command of its own - file the clone by make file-staged", tree.display())),
        Err(why) => return failed(why),
    };
    let reply = run(tree, &own, between).unwrap_or_else(failed);
    // PROCESS: FILING_REPLAYED_NEVER_MERGED.filed_by_own_door
    // The filing's words name the tree they moved, here this one and never the clone. A stopped filing, merged by hand, is run again by
    // its own door: `make file-staged` refuses that tree, so every `make file-staged` a reply names becomes the tree's own command, which
    // takes no MSG=.
    let ours = |s: String| {
        s.replace("the clone", &own.name)
            .replace("make file-staged MSG=\"<subject>\" again", &own.command)
            .replace("make file-staged again", &own.command)
            .replace("make file-staged MSG=\"<subject>\"", &own.command)
            .replace("make file-staged", &own.command)
    };
    said(ours(reply.stdout), ours(reply.stderr), reply.code)
}

fn run(tree: &Path, own: &Own, between: Option<&dyn Fn()>) -> Result<Reply, String> {
    // PROCESS: FILING_REPLAYED_NEVER_MERGED.not_under_a_session
    if let Some(why) = &own.held {
        return Ok(refused(why));
    }
    if let Some(why) = ground(tree, Door::Own)? {
        return Ok(refused(&why));
    }
    let left = lines(&git(tree, &["diff", "HEAD", "--no-renames", "--name-only"])?.1);
    let mut reply = filing(tree, false, between, Door::Own)?;
    if reply.code == 0 {
        reply.stdout += &synced(tree)?;
    }
    if !left.is_empty() {
        let _ = writeln!(
            reply.stdout,
            "file-staged: a session left uncommitted, as it stands (not filed): {}",
            left.join("; ")
        );
    }
    Ok(reply)
}

// PROCESS: PAGES_TREE_FILED_AT_QUEUE_END.synced_for_next_queue
// The sync: the tree moved to `staging`'s tip where `staging` holds its HEAD and has moved past it. Returns what is said of it, empty
// where nothing moved.
pub(super) fn synced(tree: &Path) -> Result<String, String> {
    let (Some(tip), head) = (
        branches::tip(tree, STAGING)?,
        must(tree, &["rev-parse", "HEAD"])?,
    ) else {
        return Ok(String::new());
    };
    if tip == head || git(tree, &["merge-base", "--is-ancestor", &head, &tip])?.0 != 0 {
        return Ok(String::new());
    }
    Ok(match moved(tree, &head, &tip, false)? {
        None => format!(
            "file-staged: the clone synced to {STAGING}'s tip {} for the next queue\n",
            short(&tip)
        ),
        Some(note) => note,
    })
}
