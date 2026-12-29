// The claims of process decisions, `karo-gate claims --kind process ...` ([`process`]), and what they share with the project's own
// claims, whose crate is built on this one: a Rust file's items ([`items`]), an index's rows ([`rows`], [`saved`]), an agent's reply
// ([`reply`], [`triage`]) and the command line ([`verbs`]).

pub mod items;
pub mod process;
pub mod reply;
pub mod rows;
pub mod saved;
pub mod triage;
pub mod verbs;

use karo_gate_core::{record, Reply};

// A pattern written here, compiled.
fn re(pattern: &str) -> fancy_regex::Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

// Catches a pattern added to a module and left out of its `WARM`, which a command would then compile as it first meets it.
#[cfg(test)]
#[test]
fn every_pattern_of_a_module_that_warms_its_own_is_warmed() {
    for (source, warmed) in [
        (include_str!("items.rs"), items::WARM.len()),
        (include_str!("reply.rs"), reply::WARM.len()),
        (include_str!("triage.rs"), triage::WARM.len()),
    ] {
        assert_eq!(source.matches(": LazyLock<Regex> =").count(), warmed);
    }
}

// The scratch repositories of the tests here: a file written, and git asked of a repository held in memory.
#[cfg(test)]
mod scratch {
    use std::path::Path;

    pub fn put(root: &Path, name: &str, text: &str) {
        rows::write(&root.join(name), text).unwrap();
    }

    pub fn git(root: &Path, args: &[&str]) -> String {
        crate::record::repo::git(root, args)
    }

    pub fn git_held(root: &Path) {
        karo_os::testkit::git::run(&root.to_string_lossy(), &["init", "-q", "-b", "main"]);
    }

    use crate::rows;
}
