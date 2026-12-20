// A FILTERED RUN'S OWN GREEN (489 T61). A filtered run (`--only`, 451 T435; each crate of a `test --dependents` run, 477 T326) kept
// nothing, so the same part of the same code built and ran again every time it was asked. It now keeps its green under the crate's
// own test key and its filter words (`rust-checks/part-<crate>`), never as the crate's: the same words over unmoved inputs stand
// before any build is asked, and any other words, a moved input or a fresh run (`L7R_RUST_FRESH`) run.
//
// WHY (the cycles of 2026-12-17T21:00Z to 12-18T15:16Z, `builder-cycles.md`'s no-edit pairs read step by step): in a second `make
// builder-checks` over an unchanged tree the named crates' tests, the dependents' compile and the coverage already stood, and what ran
// was the dependents' filtered tests - some 28 crates each asking cargo for its build, a wait for a build slot of up to 101 s where
// nothing compiled, and its reached tests again.
//
// A WHOLE RUN LEFT TO THE COVERAGE AFTER IT: `make crate-checks`, and `make builder-checks` at `BUILDER_COVER=1` (off by default, 489
// T69: the whole run is then the crate's only one, and runs), end in `rust cover` over the same crates, which runs every test of a crate whose tests are its unit tests alone ([`unit_tests_only`], 449 T111), so their plain run of it is
// asked for a quick red before the costlier coverage build. Told [`FLAG`], a crate with any filtered green on this very code
// (`rust-checks/parted-<crate>`, the crate's test key) leaves its whole run to that coverage run: it compiled and the tests its
// builder chose passed. No green of the crate is kept here - the clean coverage run keeps it (`Verdict::keep_tests`) - and where a
// red before it stops the coverage, the checks are red and run again.

use std::path::Path;

use l7r_base::sha256;

use super::super::dependents::first_three;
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
