//! `l7r-gate measure tier-findings` (`make tier-findings`; feature 464 T06, FR-012 as amended 2026-11-28): the tier review's
//! findings a class at a time, each with how many a dependent had to change for and how many had occurred before the fix - the
//! process reviewer's figures, never a bare count. The log and its reading are the reviews crate's `tier_review`.

use std::path::{Path, PathBuf};

use l7r_gate_reviews::reviews::tier_review;

use crate::Reply;

/// The table for the clone `root` belongs to (its git common directory's lane log).
#[must_use]
pub fn cli(_rest: &[String], root: &Path) -> Reply {
    let common = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .output()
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
