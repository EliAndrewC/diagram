// `karo-gate measure tier-findings` (`make tier-findings`): the tier review's findings a class at a time, each with how many a
// dependent had to change for and how many had occurred before the fix, since a bare count does not say what a finding was worth.
// The log and its reading are the reviews crate's `tier_review`.

use std::path::{Path, PathBuf};

use karo_gate_reviews::reviews::tier_review;

use crate::Reply;

// The table for the clone `root` belongs to (its git common directory's lane log).
#[must_use]
pub fn cli(_rest: &[String], root: &Path) -> Reply {
    let common =
        karo_os::spawn::output(std::process::Command::new("git").arg("-C").arg(root).args([
            "rev-parse",
            "--path-format=absolute",
            "--git-common-dir",
        ]))
        .ok()
        .filter(|o| o.status.success())
        .map(|o| PathBuf::from(String::from_utf8_lossy(&o.stdout).trim()));
    match common {
        Some(c) => Reply {
            stdout: tier_review::figures(&tier_review::read(&c)),
            stderr: String::new(),
            code: 0,
        },
        None => Reply {
            stdout: String::new(),
            stderr: format!(
                "tier-findings: {} is in no git repository\n",
                root.display()
            ),
            code: 1,
        },
    }
}

#[cfg(test)]
mod tests;
