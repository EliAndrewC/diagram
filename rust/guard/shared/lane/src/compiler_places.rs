// THE COMPILER PLACES, one count for the machine: how many compiler tokens every build shares (`rust/gate/crates/rustc/src/rustc/slot/pool.rs`),
// as a setting. `make tiers SET=compiler-places=<n> REASON="<why>"` writes the record and this file, [`FILE`] beside the tokens, and every
// build that starts afterwards reads it: `pool.rs` through [`read`], `scripts/hooks/lib/build-slot.sh` by the same rule in its `_build_slot_places`.
//
// WHY A FILE BESIDE THE TOKENS, NOT THE RECORD READ BY EACH BUILD: the tokens are the account's, shared by every tree, and a tool kept
// from another tree knows its tokens' directory and no repository. The shell would have to find the coordinator's tree in the registry
// and read its JSON in every hook that builds; and a suite, whose tokens stand in a directory of its own, would read the live count.
// `L7R_BUILD_TOKENS` in a run's own environment stands over the file, and [`TOKENS`] under it.

use std::path::{Path, PathBuf};

use l7r_lane_facts::knobs;

// The knob of the record. Its default is [`TOKENS`], which a test holds equal.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.read_from_the_record
pub const KNOB: &str = "compiler-places";
// PROCESS: COMPILER_PLACES_SHARED.one_pool
// The compiler tokens at the full limit, where no count is set; `slot/pool.rs` says why eight; `build-slot.sh` holds the same.
pub const TOKENS: usize = 8;
// The file's name; `build-slot.sh` names the same.
// PROCESS: NONE
pub const FILE: &str = "compiler-places";

// Where the tokens stand under the account's `home`.
#[must_use]
pub fn dir(home: &Path) -> PathBuf {
    home.join(".cache/l7r-build-slots")
}

// The count `text` names: its first line, one or two digits with no zero in front, so that a slip of the hand cannot open hundreds and
// the shell, which reads a leading zero as octal, never reads another number. None for anything else.
fn count(text: &str) -> Option<usize> {
    let word = text.lines().next()?.trim();
    let digits = word.bytes().all(|b| b.is_ascii_digit());
    if digits && word.len() <= 2 && !word.starts_with('0') {
        word.parse().ok()
    } else {
        None
    }
}

// The count set for the tokens under `slots`; none where none is, or where the file holds no count.
#[must_use]
pub fn read(slots: &Path) -> Option<usize> {
    count(&std::fs::read_to_string(slots.join(FILE)).ok()?)
}

// The count the record holds in the clone whose git common directory is `common`; the default where the record does not read. A build
// reads [`read`], never this.
#[must_use]
pub fn recorded(common: &Path) -> usize {
    let state = knobs::value(&knobs::clone_of(common), KNOB).ok();
    state.and_then(|v| v.parse().ok()).unwrap_or(TOKENS)
}

// `to` as a count the file takes, else why not.
//
// # Errors
// Anything but a whole number from 1 to 99.
pub fn takes(to: &str) -> Result<(), String> {
    let why = || format!("compiler-places takes a whole number from 1 to 99, not {to:?}");
    count(to).map(|_| ()).ok_or_else(why)
}

// `to` written for the tokens under `slots`: beside the file and then renamed over it, so a build that reads meanwhile reads the old count
// or the new one, never half of one.
//
// # Errors
// A directory or a file that cannot be written, with the command that writes it by hand.
pub fn write(slots: &Path, to: &str) -> Result<(), String> {
    let (at, new) = (
        slots.join(FILE),
        slots.join(format!("{FILE}.{}", std::process::id())),
    );
    std::fs::create_dir_all(slots)
        .and_then(|()| std::fs::write(&new, format!("{to}\n")))
        .and_then(|()| std::fs::rename(&new, &at))
        .map_err(|e| format!("builds do not read it yet ({e}) - {}\n", by_hand(slots, to)))
}

// The command that lays `to` for the builds by hand.
fn by_hand(slots: &Path, to: &str) -> String {
    format!("echo {to} > {}", slots.join(FILE).display())
}

// What `make tiers` adds where the record's `recorded` is not what builds read under `slots`, as after the cache was cleared or the
// record was changed by hand; none where they agree.
#[must_use]
pub fn differs(slots: &Path, recorded: usize) -> Option<String> {
    let reads = read(slots).unwrap_or(TOKENS);
    (reads != recorded).then(|| {
        format!(
            "compiler-places: the record says {recorded} and builds read {reads} - {}\n",
            by_hand(slots, &recorded.to_string())
        )
    })
}

#[cfg(test)]
mod tests {
    use super::{differs, dir, read, takes, write, FILE};
    use l7r_base::tempdir::TempDir;

    // Only one or two digits are a count, a leading zero none; the shell's suite holds the same words (`test-l7r-gate.18.sh`).
    // Asserts COMPILER_PLACES_SHARED.one_pool.
    #[test]
    fn a_count_is_one_or_two_digits_and_anything_else_is_none() {
        let t = TempDir::new("compiler-places-read");
        assert_eq!(read(t.path()), None);
        for (text, want) in [
            ("10\n", Some(10)),
            (" 9 \n12\n", Some(9)),
            ("99", Some(99)),
            ("100", None),
            ("0", None),
            ("010", None),
            ("+9", None),
            ("ten", None),
            ("\n", None),
            ("", None),
        ] {
            std::fs::write(t.join(FILE), text).unwrap();
            assert_eq!(read(t.path()), want, "{text:?}");
        }
        assert_eq!(takes("12"), Ok(()));
        let why = "compiler-places takes a whole number from 1 to 99, not \"100\"";
        assert_eq!(takes("100"), Err(why.to_owned()));
    }

    // Asserts COMPILER_PLACES_SHARED.one_pool.
    #[test]
    fn a_count_written_is_read_and_a_difference_from_the_record_is_said_with_its_fix() {
        let t = TempDir::new("compiler-places-write");
        let slots = dir(t.path());
        assert_eq!(differs(&slots, 8), None);
        let echo = format!("echo 10 > {}", slots.join(FILE).display());
        let said = format!("compiler-places: the record says 10 and builds read 8 - {echo}\n");
        assert_eq!(differs(&slots, 10), Some(said));
        write(&slots, "10").unwrap();
        assert_eq!((read(&slots), differs(&slots, 10)), (Some(10), None));
        assert_eq!(std::fs::read_dir(&slots).unwrap().count(), 1);
        // a directory that cannot be made: the error, and the count by hand
        std::fs::write(t.join("file"), "").unwrap();
        let err = write(&t.join("file"), "10").unwrap_err();
        assert!(
            err.starts_with("builds do not read it yet (") && err.contains("echo 10 > "),
            "{err}"
        );
    }
}
