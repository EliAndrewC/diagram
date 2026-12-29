// The open task that a red's crate or suite is already filed under: tagged `[blocking]` and `[bugfix]` on `staging`, its title naming the
// crate, a file of it, or the suite. Such a task is the red's repair, filed by hand while the snapshot was searched, and a search would put
// out a change that the task's builder is mending (S2073, filed for one crate of check-4217, 2026-12-27). What the task `touches` is not
// read: a task that changes a crate for another reason mends no red of it.

use std::path::Path;

use karo_gate_land_base::branches::STAGING;
use karo_queue::builder_queue::{policy, readings};
use karo_records::features::lookup::{features, At, Which};
use karo_records::features::task_view;
use karo_text::names::key_of;

// The folder of the standalone tasks, which no listing of the features holds.
const HOME: &str = "standalone-tasks";

// An open blocking fix: its name (`S2073`, `527 T14`) and its title.
pub(super) struct Filed {
    pub name: String,
    title: String,
}

impl Filed {
    // Whether its title names `what`: a crate's directory or a path under it, or a hook suite's guard file.
    pub(super) fn names(&self, what: &str) -> bool {
        let edge = |c: char| !(c.is_alphanumeric() || "/_-.".contains(c));
        self.title
            .split(edge)
            .map(|w| w.trim_end_matches('.'))
            .any(|w| {
                w.strip_prefix(what)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
                    || w.ends_with(&format!("/{what}"))
            })
    }
}

// `title` without the tags it opens with, one of which says what the task touches.
fn bare(title: &str) -> &str {
    let mut rest = title;
    while let Some((_, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
        rest = after.trim_start();
    }
    rest
}

// The open blocking fixes, as `staging` holds them.
pub(super) fn open(tree: &Path) -> Vec<Filed> {
    let open = features(At::Rev(tree, STAGING), Which::Open).unwrap_or_default();
    let mut names: Vec<&str> = open.iter().map(|f| f.name.as_str()).collect();
    names.push(HOME);
    let files = task_view::of_names(tree, STAGING, &names);
    let mut out = Vec::new();
    for (feature, own) in names.into_iter().zip(files) {
        for (id, title) in readings::open_boxes(&task_view::lines(&own, true)) {
            if policy::blocking(&title) && policy::bugfix(&title) {
                let name = if feature == HOME {
                    id
                } else {
                    format!("{} {id}", key_of(feature))
                };
                out.push(Filed {
                    name,
                    title: bare(&title).to_owned(),
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
