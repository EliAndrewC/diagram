// PROCESS: WORK_COMPARED_WITH_DEVELOP.base_from_helper
// THE BRANCH WORK IS COMPARED WITH: `develop` where the tiers are staged, main only in a repository that has no `develop`. Every guard
// and gate that asks what a piece of work changed, or whether it has landed, asks here and names no branch of its own: main moves only
// when a validation lands `develop` on it, so read from main one task's change is everyone's since the last landing, and work that is
// done reads as not done.
//
// A landing alone is judged against main. A gate's check asks `karo_gate_core::delta_base`, which knows a landing by the empty base it is
// handed and asks here otherwise. The hold of a started task is the exception: at a landing too it asks
// here (`karo_records::features::touch::delta_of` says why). Code that must name main itself says why in a comment directly above it, `// NAMES MAIN: <why>`,
// which the gate's scan `rust/gate/crates/checks/src/checks/main_refs.rs` asks for.

use std::path::Path;

use crate::tool::command;
use karo_text::names::STAGING;

// What the correctness tier has passed: what every tree starts from.
pub const DEVELOP: &str = "refs/heads/develop";
// Main as last fetched.
// NAMES MAIN: the helper
pub const MAIN: &str = "origin/main";

// `git <args>`'s one line in the repository `dir` is in, or its git common directory; empty where it failed.
fn line(dir: &Path, args: &[&str]) -> String {
    crate::spawn::output(command("git").arg("-C").arg(dir).args(args))
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_default()
}

fn stands(dir: &Path, name: &str) -> bool {
    crate::ref_tips::id(dir, name).is_some()
}

// The branch work in `dir`'s repository is compared with.
#[must_use]
pub fn of(dir: &Path) -> &'static str {
    if stands(dir, DEVELOP) {
        DEVELOP
    } else {
        MAIN
    }
}

// PROCESS: WORK_COMPARED_WITH_DEVELOP.handed_in_from_staging
// The branch a session's or a builder's finished work stands on first: `staging`, which holds all of `develop`; [`of`]'s where there
// is no `staging`.
#[must_use]
pub fn handed_in(dir: &Path) -> &'static str {
    if stands(dir, STAGING) {
        STAGING
    } else {
        of(dir)
    }
}

// PROCESS: WORK_COMPARED_WITH_DEVELOP.starts_at_develop
// Whether `dir`'s repository has the tiers' branch `staging`, which hand-ins and filings land on. One without it (a scratch repository, a
// plain checkout) reads its own files where a clone of the tiers reads `staging`'s.
#[must_use]
pub fn tiered(dir: &Path) -> bool {
    stands(dir, STAGING)
}

// HEAD's merge base with [`of`]'s branch: where the work in `dir` began. Empty where there is none.
#[must_use]
pub fn merge_base(dir: &Path) -> String {
    line(dir, &["merge-base", "HEAD", of(dir)])
}

// [`of`]'s branch as a message names it: `develop`, or `origin/main`.
#[must_use]
pub fn word(branch: &str) -> &str {
    branch.strip_prefix("refs/heads/").unwrap_or(branch)
}

#[cfg(test)]
mod tests;
