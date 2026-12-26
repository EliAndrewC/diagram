// WHAT THE COORDINATOR'S WATCHDOG FOUND THAT ONLY HAS TO BE FILED IS FILED HERE, so that no wake asks the session for it: a slow hook, or a
// tool built though its task had not changed it. Each waits in the lane's directory (`l7r_lane_facts::watch_filing`) until the next batch's run,
// and is then put as a note into the open task that holds it, or filed as a standalone task by the program behind `make task-add`. The open
// task is the one whose header this wrote, or for a hook an open speed task whose title names its slow step, as one filed by hand does. A
// filing that fails is said once a day and tried again beside the first batch an hour on; the others go on.
// PROCESS: COORDINATOR_KEPT_AWAKE.filing_wakes_nobody

use l7r_gate_land_base::branches::STAGING;
use l7r_lane_facts::watch_filing::{self, Filing as Found};
use l7r_records::features::lookup::{home, Kind};
use l7r_text::layout::Layout;

use std::path::Path;

use super::again::{id_of, open_with, Filing};
use super::beside::Files;
use super::look::{put_off, unfiled};
use crate::git::git;
use crate::tier::at;

// Files each that waits.
//
// # Errors
// A file or a line of the log that could not be written.
pub(super) fn filed(t: &Files) -> Result<(), String> {
    let tree = Layout::from_common(t.common).coordinator();
    for found in watch_filing::waiting(t.common) {
        if put_off(t, &found.key) {
            continue;
        }
        let open = open_with(&tree, &found.header()).or_else(|| named(&tree, &found.hook));
        let filing = match open {
            Some(id) => noted(&found, id),
            None => own(t.common, &found)?,
        };
        match filing.filed(t.common) {
            Ok(_) => found.done(t.common),
            Err(why) => unfiled(t, &found.key, &found.title, (&why, &filing))?,
        }
    }
    Ok(())
}

// The filing of `found` as a note in the open task `id`.
fn noted(found: &Found, id: String) -> Filing {
    Filing {
        args: vec!["task-add".to_owned()],
        env: vec![
            ("TASK_PRIORITY", found.place().to_owned()),
            ("TASK_TITLE", found.note.clone()),
            ("TASK_FOLD_INTO", id.clone()),
        ],
        into: Some(id),
    }
}

// The filing of `found` as a task of its own.
fn own(common: &Path, found: &Found) -> Result<Filing, String> {
    let section = found.section(common);
    at(&section, std::fs::write(&section, found.text()))?;
    let section = section.display().to_string();
    Ok(Filing {
        args: ["task-add", "--form", "file", "--section", &section]
            .map(str::to_owned)
            .to_vec(),
        env: found.answers(),
        into: None,
    })
}

// The open standalone task on `staging` of a `speed` kind whose title names the hook's step `hook`; none for no hook.
fn named(tree: &Path, hook: &str) -> Option<String> {
    if hook.is_empty() {
        return None;
    }
    let dir = home(Kind::Standalone);
    let found = git(tree, &["grep", "-F", "-e", hook, STAGING, "--", &dir])?;
    let open = format!("{STAGING}:");
    let speed = |path: &str| {
        let text = git(tree, &["show", &format!("{open}{path}")]).unwrap_or_default();
        let mut head = text.lines().skip(1).take_while(|l| *l != "---");
        head.any(|l| l.starts_with("kind: speed/"))
    };
    // `<branch>:<path>:<line>`
    let titles = found.lines().filter_map(|l| {
        let (path, line) = l.strip_prefix(&open)?.split_once(':')?;
        line.strip_prefix("title: ").map(|title| (path, title))
    });
    let mut paths = titles.filter(|(_, title)| names(title, hook));
    paths
        .find(|(p, _)| speed(p))
        .map(|(p, _)| id_of(p).to_owned())
}

// Whether `title` names `hook` as a whole word: `a-hooks` is no part of `data-hooks`, and a part's own name, `a-hooks/part`, names its hook.
fn names(title: &str, hook: &str) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    title.match_indices(hook).any(|(i, _)| {
        let (before, after) = (&title[..i], &title[i + hook.len()..]);
        !before.ends_with(word) && !after.starts_with(word)
    })
}
