// A plan's digests: each block's and each task section's, and the stamp of the code that computes them.
//
// They are a file of their own because the digest index on disk (`history/index.rs`) keeps every version's digests for every later
// process, so a parser that digests otherwise must never answer from an index another parser wrote. The index is stamped with the
// hash of the code that computes a digest ([`stamp`]): this file and the files [`SOURCES`] names, compiled in, and the version of
// the Unicode tables std's `char` methods read. `sections.rs` could not be hashed so, since its other functions reach the plan
// template. The test `the_digests_reach_nothing_outside_their_hashed_sources` keeps the set closed: it holds every file `SOURCES`
// names to reaching only std, `fancy_regex` (its version and its dependencies' pinned by `Cargo.lock`, their entries hashed) and the other files
// it names.
//
// THE LOCK ITSELF IS NOT COMPILED IN: `digests/pinned.txt` holds the entries of `fancy_regex` and of what it is built of, and the test
// `the_pinned_packages_are_the_lock_s` holds that file to the lock. The lock is the whole workspace's and commits change it all day, for
// crates no digest reaches: compiled in, each such change built this crate and all that stands on it again, past the shared compiler
// cache; hashed whole, it made every index on disk unreadable to the builds after it.
// PROCESS: RUST_BUILD_SETTINGS.unchanged_from_cache
//
// The stamp is not the binary's build id, because the index lives in the common git directory, which the clone and every pool tree
// share, and each tree's `karo-gate` binary differs from the next: every rebuild and every switch between trees would drop the
// others' index and spend seconds on writing it again. Stamped by this code, only an edit of it does.

use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_base::sha256;
use karo_os::plan_text::{blocks, task_sections};

// The files a digest is computed from, compiled in, by their paths from the tree's root.
pub(crate) const SOURCES: [(&str, &str); 5] = [
    (
        "rust/gate/crates/plan/src/plan/sections/digests.rs",
        include_str!("digests.rs"),
    ),
    (
        "rust/guard/shared/os/src/plan_text.rs",
        include_str!("../../../../../../guard/shared/os/src/plan_text.rs"),
    ),
    (
        "rust/guard/shared/text/src/regex.rs",
        include_str!("../../../../../../guard/shared/text/src/regex.rs"),
    ),
    (
        "rust/guard/shared/base/src/sha256.rs",
        include_str!("../../../../../../guard/shared/base/src/sha256.rs"),
    ),
    (
        "rust/gate/crates/plan/src/plan/sections/digests/pinned.txt",
        include_str!("digests/pinned.txt"),
    ),
];

// The hash of the code that computes a digest ([`SOURCES`]) and of the Unicode version its `char` methods read: an index stamped
// with another was written by another parser.
pub(crate) fn stamp() -> String {
    static STAMP: LazyLock<String> = LazyLock::new(|| stamp_of(&SOURCES, char::UNICODE_VERSION));
    STAMP.clone()
}

pub(crate) fn stamp_of(sources: &[(&str, &str)], unicode: (u8, u8, u8)) -> String {
    let mut all = format!("unicode {unicode:?}\n").into_bytes();
    for (path, text) in sources {
        all.extend(format!("{path} {}\n", text.len()).into_bytes());
        all.extend(text.as_bytes());
    }
    sha256::hex(&all)
}

// The line `make plan-archive` leaves where finished sections were: left out of every block's digest, so that archiving a section
// owes its neighbor no review.
static ARCHIVE_LINE: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"(?m)^<!-- plan-archive: [^\n]*? -->\n?")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

pub(crate) fn digest(data: &[u8]) -> String {
    sha256::hex(data)
}

pub(crate) fn strip_archive(text: &str) -> String {
    ARCHIVE_LINE.replace_all(text, "").into_owned()
}

pub(crate) fn block_digest(text: &str) -> String {
    digest(strip_archive(text).as_bytes())
}

// (key, digest, text) of each block and of each task's section of `plan`: what the digest index keeps a version by.
pub(crate) type Digested = (Vec<(String, String, String)>, Vec<(String, String, String)>);

// The blocks' and the task sections' digests of `plan`, each beside its key and text.
pub(crate) fn of(plan: &str) -> Digested {
    let blocks = blocks(plan)
        .into_iter()
        .map(|(key, body, _)| (key, block_digest(&body), body))
        .collect();
    let sections = task_sections(plan)
        .into_iter()
        .map(|(task, section)| (task, digest(section.as_bytes()), section))
        .collect();
    (blocks, sections)
}

#[cfg(test)]
mod tests;
