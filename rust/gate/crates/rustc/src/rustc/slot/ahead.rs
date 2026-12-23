// THE COORDINATOR'S BUILD WAITS AHEAD. The coordinating session's own tool build (`l7r-gate.sh`'s and `l7r-guard.sh`'s, in the tree
// the registry holds under `coordinator`) holds up more than itself: a message the GM types meanwhile is read only once that call
// ends. At the policy `places`, in an ordinary place among the waiters, it can stand for minutes while the pre-warms of builder
// trees take slot after slot.
//
// So a build that waits ahead holds the `ahead` file beside the slots (`scripts/hooks/lib/build-slot.sh` takes it), and while it is
// held no other taker of one slot takes a COUNTED wide slot (`take_every` alone does not ask): `first_free` and `spare` read none
// of them free, so the next counted slot freed is the waiter's, which then lets `ahead` go. It adds no build to the machine - one
// reordering of who takes the next slot - so the slots' memory budget is as it was. NOT ahead of the small lane, which a wide build
// never takes, nor of a room slot (`room.rs`), which any build may take meanwhile, the waiter too, whichever frees first. A waiter
// that dies frees the file with its lock, as a slot's holder does.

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

// One look at the open `ahead` file: is a waiter's lock on it? The look's own lock is SHARED: a child another thread or process
// forks while the look's file is open holds a copy of it until its exec, so the lock outlives the look. An exclusive one so kept
// would read as a waiter to the next look; a shared one is passed by every look and refused only by a waiter's exclusive lock. A
// waiter's own take (`build-slot.sh`) still finds a look in flight in its way for that instant, and takes `ahead` at its next poll.
pub(in crate::rustc) fn look(flock: &str, file: &std::fs::File) -> bool {
    matches!(try_lock_as(flock, file, "-s"), Try::Busy)
}
