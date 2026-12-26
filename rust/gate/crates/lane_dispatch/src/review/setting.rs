// A SETTING'S COMMIT, PUT ONTO `staging` BY THE COMMAND THAT MADE IT (`l7r-gate lane setting-filed`, its commit's subject in `MSG`): the last
// step of each `make` target that writes `docs/settings/switches.json` - `make tiers SET=`, the switch of both bases, and the claims,
// port and research switches. Left on the coordinator's tree's detached HEAD, on no branch, the commit would be dropped by the next
// checkout of `staging` there, and the setting with it: on 2026-12-24 `research-trees=1`, set to stop a loop, read 9 again three
// minutes later (527 T31).
//
// In the coordinator's tree or a paperwork tree at `hand-in-base` `staged`, the record is committed alone and filed as a task's filing
// is ([`super::at_once`]): under the tree's commit lock, kept by a ref until `staging` holds it. Any other tree has no line to file to:
// there the record is committed on its HEAD and no more. A set that itself leaves `staged` cannot be filed either, since the filing's door
// refuses at the base it leaves for; the reply says that, and what would drop the commit.
//
// A set that turned a setting's place to `general` (`measure trials began`) left that in the list of settings: the change goes with the record,
// and any other edit of the list stays out. Files named on the command line are committed in the record's place: the look at a trial names
// `docs/settings/sheets/trials.jsonl`, and says nothing where the file holds nothing new.

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::program::{answering, LAND};
use l7r_gate_core::Reply;
use l7r_gate_lane_base::git::git;
use l7r_gate_reviews::reviews::clone_kept;
use l7r_gate_task_add::task_add::wrote::Moved;
use l7r_text::settings_dir;

use super::{at_once, own};

const RECORD: &str = "docs/settings/switches.json";
const LIST: &str = "docs/settings/knobs.json";

// The step run from `cwd`, the commit's subject `message`, over the files `named`, or the record.
#[must_use]
pub fn cli(cwd: &Path, message: Option<&str>, named: &[&str]) -> Reply {
    let root = l7r_gate_task_base::place::repo_root(cwd);
    let staged = l7r_gate_task_add::task_add::coordinator::at_staged(&root);
    let gate = answering(&std::env::current_exe().unwrap_or_default(), LAND);
    let message = message.unwrap_or_default().trim();
    if named.is_empty() {
        return filed(&root, message, staged, &gate);
    }
    let new: Vec<&str> = named
        .iter()
        .copied()
        .filter(|p| committed(&root, "HEAD", p) != std::fs::read_to_string(root.join(p)).ok())
        .collect();
    if new.is_empty() {
        return Reply {
            stdout: String::new(),
            stderr: String::new(),
            code: 0,
        };
    }
    files_filed(&root, message, staged, &gate, &new)
}

// Whether the list of settings differs from HEAD's in nothing but places that became `general`.
fn only_placed(root: &Path) -> bool {
    let rows = |text: Option<String>| -> Option<serde_json::Map<String, serde_json::Value>> {
        serde_json::from_str(&text?).ok()
    };
    let old = rows(committed(root, "HEAD", LIST));
    let new = rows(std::fs::read_to_string(root.join(LIST)).ok());
    let (Some(mut old), Some(new)) = (old, new) else {
        return false;
    };
    for (name, row) in &mut old {
        if new.get(name).is_some_and(|n| n["place"] == "general") {
            row["place"] = "general".into();
        }
    }
    old == new
}

// [`files_filed`] of the record, and of the list of settings where the set changed a place in it.
#[must_use]
pub fn filed(root: &Path, message: &str, staged: bool, gate: &Path) -> Reply {
    let list = std::fs::read_to_string(root.join(LIST)).ok();
    let placed = committed(root, "HEAD", LIST) != list && only_placed(root);
    let files: &[&str] = if placed { &[RECORD, LIST] } else { &[RECORD] };
    files_filed(root, message, staged, gate, files)
}

// `files` of `root` committed alone as `message`, and where `staged` filed onto `staging` through the gate binary `gate`. Exit 1
// where it was not committed, or not filed; the setting is written either way, and the reply names the command that finishes it.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.set_without_a_task
fn files_filed(root: &Path, message: &str, staged: bool, gate: &Path, files: &[&str]) -> Reply {
    let mut said = Reply {
        stdout: String::new(),
        stderr: String::new(),
        code: 0,
    };
    let tracked: Vec<String> = files
        .iter()
        .map(|f| settings_dir::tracked(root, f))
        .collect();
    let done = if message.is_empty() {
        Err("MSG= names no subject".to_owned())
    } else if staged {
        alone(root, message, files)
    } else {
        let onto = |words: &[&str]| {
            let paths = tracked.iter().map(String::as_str);
            let all: Vec<&str> = words.iter().copied().chain(paths).collect();
            git(root, &all)
        };
        onto(&["add", "--"])
            .and_then(|_| onto(&["commit", "-q", "-m", message, "--"]))
            .map(|_| None)
            .ok_or_else(|| "git commit failed".to_owned())
    };
    match done {
        Err(why) => {
            let _ = writeln!(said.stderr, "setting: written in {} but NOT committed ({why}) - run there: make file-staged MSG=\"<why>\" FILES=\"{}\"", root.display(), tracked.join(" "));
            said.code = 1;
            said
        }
        Ok(sha) => {
            let _ = writeln!(
                said.stdout,
                "\ncommitted: {}",
                message.trim_start_matches("chore: ")
            );
            match sha {
                Some(sha) => {
                    let kept = clone_kept::keep(root, &sha);
                    at_once::onto_staging(
                        said,
                        kept,
                        "setting: it is in force here and",
                        root,
                        gate,
                    )
                }
                None => {
                    if left_staged(root) {
                        said.stdout.push_str("setting: not filed onto staging, which hand-in-base has just left - scripts/sync-with-main.sh done takes this commit to main; a checkout of staging here before that drops it\n");
                    }
                    said
                }
            }
        }
    }
}

// The text of the settings file `file` in the commit `rev`, by the name of its folder there.
fn committed(root: &Path, rev: &str, file: &str) -> Option<String> {
    settings_dir::either(file, |p| git(root, &["show", &format!("{rev}:{p}")]))
}

// Whether the commit just made on `root`'s HEAD took `hand-in-base` from `staged`.
fn left_staged(root: &Path) -> bool {
    let staged = |rev: &str| {
        let text = committed(root, rev, RECORD).unwrap_or_default();
        let all: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
        all["hand-in-base"]["state"] == "staged"
    };
    staged("HEAD~1") && !staged("HEAD")
}

// The change of `files` against HEAD committed alone on it: the commit's short id.
fn alone(root: &Path, message: &str, files: &[&str]) -> Result<Option<String>, String> {
    let mut wrote = own::Wrote::default();
    for file in files {
        let path = root.join(file);
        let before = committed(root, "HEAD", file);
        let after = std::fs::read_to_string(&path).map_err(|e| format!("{file}: {e}"))?;
        if before.as_deref() == Some(after.as_str()) {
            return Err(format!("{file} holds nothing HEAD lacks"));
        }
        wrote.moved(
            root,
            Moved {
                path,
                before,
                after: Some(after),
            },
        );
    }
    own::commit(root, &wrote, message)
}

#[cfg(test)]
mod tests;
