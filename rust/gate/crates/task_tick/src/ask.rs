// The ask of a tick that the tests of the tick and of the wording check share.

use std::path::Path;

use crate::tests::REASON;
use crate::tick::Ask;

// A tick's ask in the fixture: the plan gate is escaped with a reason, and the tree is the fixture's own.
pub(crate) fn ask<'a>(root: &'a Path, dir: &'a Path, task: &'a str, note: &'a str) -> Ask<'a> {
    Ask {
        root,
        dir,
        task,
        note,
        escaped: Some(REASON.to_owned()),
        tree: root.to_path_buf(),
        landing: Vec::new(),
        batch: Vec::new(),
        env: &no_env,
        shared: None,
        section: crate::tick::Section::Owed,
        changed: None,
        repair: None,
        lookups: None,
    }
}

// No name is set, so the event log written is the fixture's own and never a session's.
fn no_env(_: &str) -> Option<String> {
    None
}
