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

// The step run from `cwd`, the commit's subject `message`.
#[must_use]
pub fn cli(cwd: &Path, message: Option<&str>) -> Reply {
    let root = l7r_gate_task_base::place::repo_root(cwd);
    let staged = l7r_gate_task_add::task_add::coordinator::at_staged(&root);
    let gate = answering(&std::env::current_exe().unwrap_or_default(), LAND);
    filed(&root, message.unwrap_or_default().trim(), staged, &gate)
}

// The record of `root` committed alone as `message`, and where `staged` filed onto `staging` through the gate binary `gate`. Exit 1
// where it was not committed, or not filed; the setting is written either way, and the reply names the command that finishes it.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.set_without_a_task
#[must_use]
pub fn filed(root: &Path, message: &str, staged: bool, gate: &Path) -> Reply {
    let mut said = Reply {
        stdout: String::new(),
        stderr: String::new(),
        code: 0,
    };
    let record = settings_dir::tracked(root, RECORD);
    let done = if message.is_empty() {
        Err("MSG= names no subject".to_owned())
    } else if staged {
        alone(root, message)
    } else {
        git(root, &["add", "--", &record])
            .and_then(|_| git(root, &["commit", "-q", "-m", message, "--", &record]))
            .map(|_| None)
            .ok_or_else(|| "git commit failed".to_owned())
    };
    match done {
        Err(why) => {
            let _ = writeln!(said.stderr, "setting: written in {} but NOT committed ({why}) - run there: make file-staged MSG=\"<why>\" FILES=\"{record}\"", root.display());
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

// The record's text in the commit `rev`, by the name of its folder there.
fn committed(root: &Path, rev: &str) -> Option<String> {
    settings_dir::either(RECORD, |p| git(root, &["show", &format!("{rev}:{p}")]))
}

// Whether the commit just made on `root`'s HEAD took `hand-in-base` from `staged`.
fn left_staged(root: &Path) -> bool {
    let staged = |rev: &str| {
        let text = committed(root, rev).unwrap_or_default();
        let all: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
        all["hand-in-base"]["state"] == "staged"
    };
    staged("HEAD~1") && !staged("HEAD")
}

// The record's change against HEAD committed alone on it: the commit's short id.
fn alone(root: &Path, message: &str) -> Result<Option<String>, String> {
    let path = root.join(RECORD);
    let before = committed(root, "HEAD");
    let after = std::fs::read_to_string(&path).map_err(|e| format!("{RECORD}: {e}"))?;
    if before.as_deref() == Some(after.as_str()) {
        return Err(format!("{RECORD} holds nothing HEAD lacks"));
    }
    let mut wrote = own::Wrote::default();
    wrote.moved(
        root,
        Moved {
            path,
            before,
            after: Some(after),
        },
    );
    own::commit(root, &wrote, message)
}

#[cfg(test)]
mod tests;
