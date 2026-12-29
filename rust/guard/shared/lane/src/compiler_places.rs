// THE COMPILER PLACES, one count for the machine: how many compiler tokens every build shares (`rust/gate/crates/rustc/src/rustc/slot/pool.rs`),
// as a setting. `make tiers SET=compiler-places=<n> REASON="<why>"` writes the record and a file of that name beside the tokens, and every
// build that starts afterwards or waits for its first token reads it: `pool.rs` through [`read`], `scripts/hooks/lib/build-slot-pool.sh` by the same rule in its
// `_build_slot_laid`. The builds' other counts are laid the same way ([`ALL`]): the wide slots, and the places kept for the critical
// path's builds and the short ones.
//
// WHY A FILE BESIDE THE TOKENS, NOT THE RECORD READ BY EACH BUILD: the tokens are the account's, shared by every tree, and a tool kept
// from another tree knows its tokens' directory and no repository. The shell would have to find the coordinator's tree in the registry
// and read its JSON in every hook that builds; and a suite, whose tokens stand in a directory of its own, would read the live count.
// `KARO_BUILD_TOKENS` in a run's own environment stands over the file, and [`TOKENS`] under it; so do the others' own variables and defaults.

use std::path::{Path, PathBuf};

use karo_lane_facts::knobs;

// One count laid for the builds: the knob of the record, which is the file's name too, its default where no count is set, and the
// fewest it takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Laid {
    pub knob: &'static str,
    pub unset: usize,
    pub fewest: usize,
}

// PROCESS: COMPILER_PLACES_SHARED.one_pool
// The compiler tokens at the full limit, where no count is set; `slot/pool.rs` says why eight; `build-slot-pool.sh` holds the same.
pub const TOKENS: usize = 8;
// The compiler places. Each default here is its row's, which a test holds equal.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.read_from_the_record
pub const PLACES: Laid = Laid {
    knob: "compiler-places",
    unset: TOKENS,
    fewest: 1,
};
// PROCESS: COMPILER_PLACES_SHARED.limit_lowers_places
// The wide build slots at the full limit; `slot.rs` says why two.
pub const WIDE: Laid = Laid {
    knob: "build-wide",
    unset: 2,
    fewest: 1,
};
// PROCESS: COMPILER_PLACES_SHARED.critical_first
// The places only a build on the critical path takes.
pub const CRITICAL: Laid = Laid {
    knob: "critical-places",
    unset: 2,
    fewest: 0,
};
// PROCESS: COMPILER_PLACES_SHARED.short_builds_apart
// The places past those that only a build of one crate, or a critical one, takes; `slot/pool.rs` says why two.
pub const SHORT: Laid = Laid {
    knob: "short-places",
    unset: 2,
    fewest: 0,
};
// Every count laid so.
pub const ALL: [Laid; 4] = [PLACES, WIDE, CRITICAL, SHORT];

// Where the tokens stand under the account's `home`.
#[must_use]
pub fn dir(home: &Path) -> PathBuf {
    home.join(".cache/karo-build-slots")
}

// The count set for the compiler tokens under `slots` ([`Laid::read`]).
#[must_use]
pub fn read(slots: &Path) -> Option<usize> {
    PLACES.read(slots)
}

// The compiler places the record holds ([`Laid::recorded`]). A build reads [`read`], never this.
#[must_use]
pub fn recorded(common: &Path) -> usize {
    PLACES.recorded(common)
}

impl Laid {
    // The count the knob `name` lays; none where it lays none.
    #[must_use]
    pub fn of(name: &str) -> Option<Self> {
        ALL.into_iter().find(|l| l.knob == name)
    }

    // The count `text` names: its first line, one or two digits with no zero in front, so that a slip of the hand cannot open hundreds
    // and the shell, which reads a leading zero as octal, never reads another number. None for anything else, or under the fewest.
    fn count(self, text: &str) -> Option<usize> {
        let word = text.lines().next()?.trim();
        let digits = word.bytes().all(|b| b.is_ascii_digit());
        let plain = digits && word.len() <= 2 && (word == "0" || !word.starts_with('0'));
        let count = word.parse().ok().filter(|_| plain)?;
        (count >= self.fewest).then_some(count)
    }

    // The count laid under `slots`; none where none is, or where the file holds no count.
    #[must_use]
    pub fn read(self, slots: &Path) -> Option<usize> {
        self.count(&std::fs::read_to_string(slots.join(self.knob)).ok()?)
    }

    // The count the record holds in the clone whose git common directory is `common`; the default where the record does not read.
    #[must_use]
    pub fn recorded(self, common: &Path) -> usize {
        knobs::count(common, self.knob, self.unset)
    }

    // `to` as a count the file takes, else why not.
    //
    // # Errors
    // Anything but a whole number from the fewest to 99.
    pub fn takes(self, to: &str) -> Result<(), String> {
        let (knob, fewest) = (self.knob, self.fewest);
        let why = || format!("{knob} takes a whole number from {fewest} to 99, not {to:?}");
        self.count(to).map(|_| ()).ok_or_else(why)
    }

    // `to` written for the builds under `slots`: beside the file and then renamed over it, so a build that reads meanwhile reads the old
    // count or the new one, never half of one.
    //
    // # Errors
    // A directory or a file that cannot be written, with the command that writes it by hand.
    pub fn write(self, slots: &Path, to: &str) -> Result<(), String> {
        let (at, new) = (
            slots.join(self.knob),
            slots.join(format!("{}.{}", self.knob, std::process::id())),
        );
        std::fs::create_dir_all(slots)
            .and_then(|()| std::fs::write(&new, format!("{to}\n")))
            .and_then(|()| std::fs::rename(&new, &at))
            .map_err(|e| {
                let by_hand = self.by_hand(slots, to);
                format!("builds do not read it yet ({e}) - {by_hand}\n")
            })
    }

    // The command that lays `to` for the builds by hand.
    fn by_hand(self, slots: &Path, to: &str) -> String {
        format!("echo {to} > {}", slots.join(self.knob).display())
    }

    // What `make tiers` adds where the record's `recorded` is not what builds read under `slots`, as after the cache was cleared or the
    // record was changed by hand; none where they agree.
    #[must_use]
    pub fn differs(self, slots: &Path, recorded: usize) -> Option<String> {
        let reads = self.read(slots).unwrap_or(self.unset);
        (reads != recorded).then(|| {
            format!(
                "{}: the record says {recorded} and builds read {reads} - {}\n",
                self.knob,
                self.by_hand(slots, &recorded.to_string())
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{dir, read, Laid, ALL, CRITICAL, PLACES, SHORT, WIDE};
    use karo_os::tempdir::TempDir;

    // Only one or two digits are a count, a leading zero none; the shell's suite holds the same words (`test-karo-gate.18.sh`).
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
            std::fs::write(t.join(PLACES.knob), text).unwrap();
            assert_eq!(read(t.path()), want, "{text:?}");
        }
        assert_eq!(PLACES.takes("12"), Ok(()));
        let why = "compiler-places takes a whole number from 1 to 99, not \"100\"";
        assert_eq!(PLACES.takes("100"), Err(why.to_owned()));
    }

    // Asserts COMPILER_PLACES_SHARED.one_pool.
    #[test]
    fn a_count_written_is_read_and_a_difference_from_the_record_is_said_with_its_fix() {
        let t = TempDir::new("compiler-places-write");
        let slots = dir(t.path());
        assert_eq!(PLACES.differs(&slots, 8), None);
        let echo = format!("echo 10 > {}", slots.join(PLACES.knob).display());
        let said = format!("compiler-places: the record says 10 and builds read 8 - {echo}\n");
        assert_eq!(PLACES.differs(&slots, 10), Some(said));
        PLACES.write(&slots, "10").unwrap();
        assert_eq!((read(&slots), PLACES.differs(&slots, 10)), (Some(10), None));
        assert_eq!(std::fs::read_dir(&slots).unwrap().count(), 1);
        // a directory that cannot be made: the error, and the count by hand
        std::fs::write(t.join("file"), "").unwrap();
        let err = PLACES.write(&t.join("file"), "10").unwrap_err();
        assert!(
            err.starts_with("builds do not read it yet (") && err.contains("echo 10 > "),
            "{err}"
        );
    }
    // Each count is laid in a file of its knob's name, 0 taken only where it may be none. The shell's suite holds the same words
    // (`test-karo-gate.18.sh`).
    // Asserts COMPILER_PLACES_SHARED.one_pool.
    #[test]
    fn every_laid_count_has_a_file_of_its_own_and_a_share_may_be_none() {
        let t = TempDir::new("compiler-places-laid");
        for (i, laid) in ALL.into_iter().enumerate() {
            assert_eq!(Laid::of(laid.knob), Some(laid));
            laid.write(t.path(), &(i + 3).to_string()).unwrap();
        }
        assert_eq!(ALL.map(|l| l.read(t.path())), [3, 4, 5, 6].map(Some));
        assert_eq!(Laid::of("builders"), None);
        let takes_none = ALL.map(|l| l.takes("0").is_ok());
        assert_eq!(takes_none, [false, false, true, true]);
        SHORT.write(t.path(), "0").unwrap();
        assert_eq!(SHORT.read(t.path()), Some(0));
        let why = "critical-places takes a whole number from 0 to 99, not \"00\"";
        assert_eq!(CRITICAL.takes("00"), Err(why.to_owned()));
        let said = WIDE.differs(t.path(), 2).unwrap();
        assert!(said.starts_with("build-wide: the record says 2 and builds read 4 - echo 2 > "));
    }
}
