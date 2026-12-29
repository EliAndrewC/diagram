// The open tasks a move carries: every open task's file of the closing feature, `tasks/F498.T06.md`, in order. No line in one is read as
// a task, nor is any of `tasks.md`, whose GM review box is no task and stays.
//
// A task that cannot be placed is REFUSED BY NAME and the move writes nothing: a file that cannot be read as a task, with its faults, a stray
// `.md` among them; a second open file of one id; or one whose id is ticked or archived elsewhere in the feature, which is a stale copy.

use karo_records::features::task_view::{self, on_disk, own_id};
use karo_records::features::tasks::{archived, id_key, DIR};
use std::path::Path;

// One open task: its id, the whole text of its file, and the file by its path under the feature directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Open {
    pub id: String,
    pub text: String,
    pub file: String,
}

// What the gather found: the tasks to carry, in order, and the refusals.
#[derive(Debug, Default)]
pub(crate) struct Found {
    pub open: Vec<Open>,
    pub refused: Vec<String>,
}

// The open tasks of the feature at `d`, `done` its archived tasks' text, and every one it cannot place.
pub(crate) fn gather(d: &Path, done: &str) -> Found {
    let mut found = Found::default();
    for file in task_view::of_dir(d).iter().filter(|f| f.open) {
        let path = on_disk(d, file);
        let rel = path.strip_prefix(d).unwrap_or(&path).to_string_lossy();
        if let Err(faults) = &file.task {
            let why = faults.join("; ");
            found.refused.push(format!(
                "{rel} - no task's file: {why}: mend it, or move it out of {DIR}/"
            ));
            continue;
        }
        let id = own_id(file);
        let twin = found.open.iter().find(|b| id_key(&b.id) == id_key(id));
        if archived(done, id) {
            found.refused.push(format!(
                "{rel} {id} - an open file whose task is ticked or archived elsewhere in the feature: remove the stale file"
            ));
        } else if let Some(twin) = twin {
            let first = &twin.file;
            found.refused.push(format!(
                "{rel} {id} - a second open file of the task in {first}: keep one"
            ));
        } else {
            found.open.push(Open {
                id: id.to_owned(),
                text: std::fs::read_to_string(&path).unwrap_or_default(),
                file: rel.into_owned(),
            });
        }
    }
    found
}
