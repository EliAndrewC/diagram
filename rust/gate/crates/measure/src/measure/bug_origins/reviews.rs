// Whether the change a commit made had a plan review: the verdicts of the plan review records, those of closed features among them, and the
// sections that say of their work that it is a small change, for which none runs.

use std::collections::HashSet;
use std::path::Path;

use karo_gate_core::checks::git_text;
use karo_gate_plan::plan::says_small_change;
use karo_os::plan_text::task_sections;
use karo_records::features::review_record::DIR;
use serde_json::Value;

use super::fixes::file_of;

#[derive(Debug, Default)]
pub struct Reviews {
    reviewed: HashSet<String>,
    small: HashSet<String>,
}

// The number a feature's directory or record opens with, `standalone` for the standalone tasks' record.
fn number(name: &str) -> &str {
    name.split('-').next().unwrap_or_default()
}

// The name of the file a task's own is read by, so that one key stands for `S16` and for `529 T14`.
fn key(feature: &str, id: &str) -> String {
    if id.starts_with('S') {
        file_of(id)
    } else {
        file_of(&format!("{feature} {id}"))
    }
}

impl Reviews {
    pub fn read(root: &Path, common: &Path, tip: &str) -> Self {
        let mut out = Self::default();
        for entry in std::fs::read_dir(common.join(DIR))
            .into_iter()
            .flatten()
            .flatten()
        {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.ends_with(".json") {
                out.verdicts(number(&name), &entry.path());
            }
        }
        let listed = git_text(
            root,
            &[
                "ls-files",
                "--",
                ":(glob)specs/**/archive/plan-review/*.json",
            ],
        );
        for path in listed.lines() {
            out.verdicts(feature_in(path), &root.join(path));
        }
        out.small_changes(root, tip);
        out
    }

    // The tasks of the record at `path` that hold a verdict.
    fn verdicts(&mut self, feature: &str, path: &Path) {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        let record: Value = serde_json::from_str(&text).unwrap_or_default();
        for (id, task) in record["tasks"].as_object().into_iter().flatten() {
            if task["verdict"].is_string() {
                self.reviewed.insert(key(feature, id));
            }
        }
    }

    // The tasks whose section, in their own file or a plan, says small change.
    fn small_changes(&mut self, root: &Path, tip: &str) {
        let args = ["grep", "-l", "-F", "**Small change.**", tip, "--", "specs"];
        for place in git_text(root, &args).lines() {
            let text = git_text(root, &["show", place]);
            let path = place.split_once(':').map_or(place, |(_, p)| p);
            for (id, section) in task_sections(&text) {
                if says_small_change(&section) {
                    self.small.insert(key(feature_in(path), &id));
                }
            }
        }
    }

    // What the change of the task `name` had, or of a commit made for none.
    pub fn of(&self, name: Option<&str>) -> &'static str {
        let file = name.map(file_of).unwrap_or_default();
        if self.reviewed.contains(&file) {
            "reviewed"
        } else if self.small.contains(&file) {
            "skipped: small change"
        } else {
            "none on record"
        }
    }
}

// The number of the feature that `path` stands in.
fn feature_in(path: &str) -> &str {
    let after = path.rsplit_once("features/").map_or("", |(_, p)| p);
    number(after.split('/').next().unwrap_or_default())
}
