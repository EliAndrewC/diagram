// THE COORDINATOR'S BUILD WAITS AHEAD (feature 477 T358): the coordinating session's own tool build (`l7r-gate.sh`'s and
// `l7r-guard.sh`'s, in the tree the registry holds under `coordinator`) took its place among every other waiter for a wide slot,
// and the GM's message typed meanwhile waited for that call: at 2026-12-10 13:22:35Z `make builder-brief` waited 131 s for a slot
// while the pre-warms of two builder trees took slot after slot (`holds.jsonl`, 30-odd takes from 13:22:37Z to 13:24:46Z), then
// built 90 s; the 13:25:34Z message reached the session at 13:26:33Z (477 T353's figures). Its builds that waited at all, from the
// event log: 4,070 s of wait over 72 of l7r-gate on 2026-12-09, 1,426 s over 48 on 2026-12-08.
//
// So a build that waits ahead holds the `ahead` file beside the slots (`scripts/hooks/lib/build-slot.sh` takes it), and while it is
// held no other taker takes a COUNTED wide slot: `first_free` and `spare` read none free, so a check's take waits, a pre-warm starts
// nothing, and the next counted slot freed is the waiter's, which then lets `ahead` go. It adds no build to the machine - one
// reordering of who takes the next slot - so the slots' memory budget is as it was. NOT ahead of the small lane, which a wide build
// never takes, nor of a room slot (`room.rs`), which any build may take meanwhile - the waiter too since 489 T74, whichever frees first. A waiter that dies frees
// the file with its lock, as a slot's holder does.

use std::path::Path;

use super::{try_lock_as, Slots, Try};

// The file a build waiting ahead holds, beside the slot files (`build-slot.sh`'s `_build_slot_ahead` names the same).
pub(in crate::rustc) const FILE: &str = "ahead";

// Is a build waiting ahead of these slots at this instant? Only for the wide slots (the stem `slot`); the look holds the file
// with a shared lock for the length of one `flock` start (`look`). No file, or one that cannot be asked, is
// none ahead: the rule is throughput, never a refusal.
pub(in crate::rustc) fn waiting(slots: &Slots) -> bool {
    slots.stem == "slot" && held(&slots.flock, &slots.dir.join(FILE))
}

fn held(flock: &str, file: &Path) -> bool {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(file)
        .is_ok_and(|f| look(flock, &f))
}

// One look at the open `ahead` file: is a waiter's lock on it? The look's own lock is SHARED (483 T26): a child another thread or
// process forks while the look's file is open holds a copy of it until its exec, so the lock outlives the look; an exclusive one
// so kept read as a waiter to the next look (2 of 20 red under `make under-load` in this crate's test, lane-412), a shared one is
// passed by every look and refused only by a waiter's exclusive lock. A waiter's own take (`build-slot.sh`) still finds a look in
// flight in its way for that instant, and takes `ahead` at its next poll.
pub(in crate::rustc) fn look(flock: &str, file: &std::fs::File) -> bool {
    matches!(try_lock_as(flock, file, "-s"), Try::Busy)
}
