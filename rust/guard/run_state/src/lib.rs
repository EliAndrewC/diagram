// The guards that read what is running or was run: the gate and its review, the finished run, the watchdog, the builder pool, the
// measurements, and the guards that ask whose run or tree a call touches. `karo_guard` holds every guard's place in the fixed order.

pub mod guards;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
