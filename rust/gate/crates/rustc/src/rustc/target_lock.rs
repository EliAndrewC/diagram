// THE TREE'S TARGET LOCK BEFORE THE SLOT. Cargo holds its build directory (`<target>/<profile>/.cargo-lock`, an exclusive `flock`)
// for the length of a call, so a second cargo of the same tree waits on it. A call of the checks that took its build slot first and
// then started cargo would hold that slot with no thread running while the tree's other cargo finished its
// build, and other trees would wait for a slot nobody used.
//
// So a call waits for its build directory's lock to be free FIRST, holding nothing, and then takes its slot (`slot::around`,
// `slot::around_small`). A look asks the lock of the file, opened read only and never made, and drops it at once, so a cargo asking at that
// very instant waits for no longer than that. The wait is the slot's own throughput
// rule, never a refusal: its ceiling, notice and poll are the slot's knobs, past the ceiling the call goes on to its slot all the
// same (said), and a lock file missing or one that cannot be locked, or no slots on the machine (a run under a holder,
// `KARO_BUILD_SLOTS=0`) is no wait.
//
// AND AGAIN BEFORE THE TOKEN: the slot taken, a call may stand for minutes in line for a compiler token while another cargo of the
// tree starts, and the token it then got would be held with nothing compiling. So with its token in hand it looks once more, and where the
// directory is held it gives the token back, waits, and asks again (`jobs.rs`'s `bound`). That wait has no ceiling, since past one the
// token would stand idle after all; the slot is kept, places being plenty and tokens the line.
//
// THE TURN: cargo takes its lock only a while after it starts, so two calls that each saw it free would each hold a token. A call with
// a token takes the file `.karo-turn` beside the lock, never waiting for it, and holds it with its token; one that finds it taken gives the
// token back. The shell's tool builds take the same file (`build-slot-pool.sh`, `_build_slot_turn`), and a cheap one builds in the checks' own
// directory. A take under a holder takes neither token nor turn, so no call waits for its own. The wait writes no `Phase` line of its own: it falls in its step's span (`build`, `lint`); a
// coverage build's falls in none, its clock starting after its slot is taken.
// PROCESS: COMPILER_PLACES_SHARED.no_place_held_idle

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::slot::pool::LOCK_SH;
use super::slot::{try_lock, try_lock_as, Slots};

// The lock file the cargo call `args` takes: `.cargo-lock` of its profile's build directory under the call's `CARGO_TARGET_DIR`
// (else `tree`, the run's target directory). `dev` and `test` build in `debug`, `release` and `bench` in `release`, any other
// profile in its own name; a word after `--` is the program's, never cargo's.
pub(super) fn lock_of(args: &[String], env: &BTreeMap<String, String>, tree: &Path) -> PathBuf {
    let target = env
        .get("CARGO_TARGET_DIR")
        .filter(|t| !t.is_empty())
        .map_or_else(|| tree.to_path_buf(), PathBuf::from);
    let mut profile = "dev".to_owned();
    let mut words = args.iter().take_while(|w| *w != "--");
    while let Some(w) = words.next() {
        if w == "--release" {
            "release".clone_into(&mut profile);
        } else if w == "--profile" {
            if let Some(p) = words.next() {
                profile.clone_from(p);
            }
        } else if let Some(p) = w.strip_prefix("--profile=") {
            p.clone_into(&mut profile);
        }
    }
    let dir = match profile.as_str() {
        "dev" | "test" => "debug",
        "release" | "bench" => "release",
        other => other,
    };
    target.join(dir).join(".cargo-lock")
}

// Is `lock` held by another process at this instant? Never where the file is missing or cannot be locked. The look is shared, so that
// two looks at once never read each other as a holder.
fn held(lock: &Path) -> bool {
    File::open(lock).is_ok_and(|file| try_lock_as(&file, LOCK_SH) == Ok(false))
}

// The turn's file, beside cargo's `lock`.
fn turn_file(lock: &Path) -> PathBuf {
    lock.with_file_name(".karo-turn")
}

// A build directory's turn, held until dropped; no file where it could not be locked at all.
pub(super) struct Turn {
    _file: Option<File>,
}

// The turn of the build directory of `lock`, taken at once; none where another build holds the directory, by cargo's lock or the turn.
pub(super) fn turn(lock: &Path) -> Option<Turn> {
    if held(lock) {
        return None;
    }
    let path = turn_file(lock);
    let _ = path.parent().map(std::fs::create_dir_all);
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .ok();
    let taken = file.as_ref().is_some_and(|f| try_lock(f) == Ok(false));
    (!taken).then_some(Turn { _file: file })
}

// Wait, holding no slot, while the build directory of `lock` is held - by `slots`' clock, poll, notice and ceiling, each notice and
// the ceiling said through `say`; none where the machine has no slots.
pub(super) fn wait_free(slots: &Slots, lock: &Path, say: &mut dyn FnMut(&str)) {
    if slots.count > 0 {
        wait_within(slots, slots.ceiling, lock, say);
    }
}

// `wait_free` for as long as `ceiling`.
pub(super) fn wait_within(
    slots: &Slots,
    ceiling: Duration,
    lock: &Path,
    say: &mut dyn FnMut(&str),
) {
    let began = slots.clock.now();
    let mut next = slots.notice;
    while held(lock) || held(&turn_file(lock)) {
        let so_far = slots.clock.now().saturating_sub(began);
        if so_far >= ceiling {
            say(&format!(
                "rust-checks: waited {} s on this tree's target lock {} - taking a build slot anyway (feature 461 T253)\n",
                so_far.as_secs(),
                lock.display()
            ));
            return;
        }
        if so_far >= next {
            say(&format!(
                "rust-checks: waiting on this tree's target lock {}, {} s so far - another build of this tree holds it; no compiler token is held meanwhile (519 T13)\n",
                lock.display(),
                so_far.as_secs()
            ));
            next += slots.notice;
        }
        slots.clock.sleep(slots.poll);
    }
}
