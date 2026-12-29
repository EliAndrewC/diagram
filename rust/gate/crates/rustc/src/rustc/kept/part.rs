// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.filtered_green_kept
// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.whole_left_to_coverage
// A FILTERED RUN'S OWN GREEN. A filtered run (`--only`, and the picks of `test --reaching`) keeps its green under the crate's own
// test key and its filter words (`rust-checks/part-<crate>`), never as the crate's: the same words over unmoved inputs stand before any
// build is asked, and any other words, a moved input or a fresh run (`KARO_RUST_FRESH`) run. Without it a second `make builder-checks`
// over an unchanged tree would ask cargo again for each crate's build and run its filtered tests again.
//
// A WHOLE RUN LEFT TO THE COVERAGE AFTER IT: `make crate-checks`, and `make builder-checks` at `BUILDER_COVER=1` (off by default: the
// whole run is then the crate's only one, and runs), end in `rust cover` over the same crates, which runs every test of a crate whose
// tests are its unit tests alone ([`unit_tests_only`]), so their plain run of it is asked for a quick red before the costlier coverage
// build. Told [`FLAG`], a crate with any filtered green on this very code (`rust-checks/parted-<crate>`, the crate's test key) leaves
// its whole run to that coverage run: it compiled and the tests its builder chose passed. No green of the crate is kept here - the
// clean coverage run keeps it (`Verdict::keep_tests`) - and where a red before it stops the coverage, the checks are red and run again.

use std::path::Path;

use karo_base::sha256;

use super::super::only::first_three;
use super::stood::{keep_line, kept_lines, line, line_of, now, when};
use super::{kept_path, unit_tests_only, Kept, Verdict, World};

// The flag a `test` run takes where a coverage run over the same crates follows it.
pub(in crate::rustc) const FLAG: &str = "--cover-next";

// The kept files: the filtered greens by key and words, and the keys any filtered run was green on.
const PART: &str = "part";
const PARTED: &str = "parted";

// A filtered green's key: the crate's test key and its filter words, whatever their order.
fn part_key(key: &str, only: &[String]) -> String {
    let mut words: Vec<&str> = only.iter().map(String::as_str).collect();
    words.sort_unstable();
    words.dedup();
    sha256::hex(format!("{key}\n{}", words.join(" ")).as_bytes())
}

// The kept line a `test` run of `manifest` at `key` stands on though the whole crate's green does not: a filtered run on its own, a
// whole run before a coverage run on any filtered green of this code.
pub(super) fn stands(world: &World, manifest: &Path, kept: &Kept, key: &str) -> Option<String> {
    let only = world.only_of(manifest);
    let whole = only.is_empty();
    let (file, key) = if whole {
        (PARTED, key.to_owned())
    } else {
        (PART, part_key(key, only))
    };
    let lines = kept_lines(kept_path(&kept.git_dir, file, manifest).as_deref());
    line_of(&lines, &key)
        .filter(|_| !whole || (world.cover_next && unit_tests_only(manifest)))
        .cloned()
}

impl Verdict {
    // A green filtered run's keys kept: its own, and the crate's as one a filtered run was green on.
    pub(in crate::rustc) fn keep_part(self, world: &World, manifest: &Path, inputs: Option<&Kept>) {
        if let (Some(kept), Some(key)) = (inputs, self.key) {
            for (file, key) in [
                (PART, part_key(&key, world.only_of(manifest))),
                (PARTED, key),
            ] {
                let at = kept_path(&kept.git_dir, file, manifest);
                let lines = kept_lines(at.as_deref());
                keep_line(at.as_deref(), lines, Some(key), Some(now()));
            }
        }
    }

    // A standing crate's line: the whole green's, a filtered green's with its words, or the whole run left to the coverage.
    pub(in crate::rustc) fn line(&self, only: &[String], cmd: &str, shown: &str) -> String {
        if self.left {
            let when = when(self.stood);
            return format!("rust-checks: test on {shown} left to the coverage run after it, which runs every test of it - a filtered run was green on this code ({when})\n");
        }
        if self.part {
            let cmd = format!("{cmd} ONLY \"{}\"", first_three(only));
            return line(&cmd, shown, self.stood);
        }
        line(cmd, shown, self.stood)
    }
}
