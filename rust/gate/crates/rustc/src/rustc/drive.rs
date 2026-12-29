// A run whose build folder is on the external drive (`karo_lane_facts::builds_outside`), when the drive goes away. A builder's folder is
// placed as its tree is handed out and a runner's before each `make`; this is the look at each run after that, so that a builder at work
// goes on with no new handout.

use std::path::Path;

use karo_gate_core::Reply;
use karo_lane_facts::builds_outside;

// The checks `run` over the build folder `cache`. With the drive away the folder is an empty one on the laptop's drive first; a red run
// that the drive went away under is made again there, once, and its own output dropped. `say` is given the line that says so.
// PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.lost_drive_is_no_red
pub(super) fn run(cache: &Path, run: &dyn Fn() -> Reply, say: &dyn Fn(&str)) -> Reply {
    let Some(was) = builds_outside::outside(cache) else {
        return run();
    };
    let first = (!builds_outside::away(cache)).then(run);
    let said = match &first {
        Some(r) if r.code == 0 => None,
        Some(r) => builds_outside::lost(cache, &was, &format!("{}{}", r.stdout, r.stderr)),
        None => builds_outside::lost(cache, &was, ""),
    };
    if let Some(line) = &said {
        say(line);
    }
    match first {
        Some(r) if said.is_none() => r,
        _ => run(),
    }
}

#[cfg(test)]
mod tests;
