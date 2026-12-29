// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.filtered_green_kept
// PROCESS: GATE_PREFLIGHT_FIRST.builder_checks_cheap_first
// THE GREEN OF A CRATE'S TESTS THAT REACH ITS CHANGE, KNOWN BEFORE THEY ARE PICKED. A run of them (`reaching.rs`) keeps, for each crate whose part of
// it was green, a line in `rust-checks/reached-<crate>`: the crate's test key and the commit its change is taken from. The two settle
// which tests are picked and what each reads, so where both stand the crate is passed over with no pick. A filtered green (`part.rs`)
// is kept by its words, which only the pick can say: a run over unmoved code scanned its crates' sources to learn that it owed nothing.
//
// A crate whose whole run is green at the key stands too, whatever the commit.

use std::path::{Path, PathBuf};

use karo_base::sha256;

use super::super::shown;
use super::stood::{keep_line, kept_lines, line, line_of, now, time_of};
use super::{kept_path, Kept, Reads, Verdict, World};

// The kept file.
pub(super) const REACHED: &str = "reached";

// The line that says the crate's last green stands, where it does for a change taken from the commit `base`. A fresh run
// (`KARO_RUST_FRESH`) stands on nothing.
pub(in crate::rustc) fn stands(
    world: &World,
    manifest: &Path,
    base: &str,
    inputs: &Kept,
) -> Option<String> {
    let (verdict, whole) = Verdict::standing(world, "test", manifest, Some(inputs));
    let at = if whole == Some(true) {
        verdict.stood
    } else {
        let key = reached_key(verdict.key.as_deref().filter(|_| !world.no_reuse)?, base);
        let lines = kept_lines(kept_path(&inputs.git_dir, REACHED, manifest).as_deref());
        time_of(line_of(&lines, &key)?)
    };
    Some(line("test", &shown(world, manifest), at))
}

fn reached_key(key: &str, base: &str) -> String {
    sha256::hex(format!("{key}\n{base}").as_bytes())
}

// Keeps the green of each crate of `asked` that stands once its run has ended, asked as the run asked it: its tests by their filters, or
// its compile where that is all it owed. So a crate that was red, or passed only when run again, keeps none.
pub(in crate::rustc) fn keep(world: &World, base: &str, asked: &[(PathBuf, bool)]) {
    let Some(inputs) = &world.read else { return };
    let source = Kept {
        reads: Reads::Source,
        ..inputs.clone()
    };
    for (manifest, compiled) in asked {
        let (tests, mut stands) = Verdict::standing(world, "test", manifest, Some(inputs));
        if *compiled {
            stands = Verdict::standing(world, "check", manifest, Some(&source)).1;
        }
        let at = kept_path(&inputs.git_dir, REACHED, manifest);
        if let (Some(key), Some(true)) = (tests.key, stands) {
            let lines = kept_lines(at.as_deref());
            keep_line(
                at.as_deref(),
                lines,
                Some(reached_key(&key, base)),
                Some(now()),
            );
        }
    }
}
