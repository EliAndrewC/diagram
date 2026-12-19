// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
// A PICK OFFERED ONLY WHERE A HANDOUT COULD SERVE IT (494 T65): at `start-base` `develop` a handout merges `origin/main` onto
// `develop`'s tip, and a merge its rules cannot finish refuses every tree. The offers read that only from the last refusal's
// record (`l7r_lane::base_refused`), which ends when either tip moves - and `develop` moves with each filing. WHY: on 2026-12-19
// at 07:07Z and 07:11Z the watchdog woke the session with "a builder tree is free and make builder-next offers 494 T61 - brief it":
// T61 had been refused at 07:06:37Z and 07:07:40Z, and `develop` had since moved to a tip main 0f845c19f0 still did not merge onto.
// `super::served` asks a moved pair again, but only for a refusal its own wait saw standing, and never in a quiet wait, which a
// run list makes. (The 07:14Z and 07:16Z wakes offered 496 T22, whose tree starts at `staging`'s tip: one a handout could serve.)
//
// So before a pick is said the pair as it stands is merged with no side effect ([`super::pair::still_refused`]: git's own merge,
// and where that conflicts the door's rules in a scratch tree). One that refuses is recorded, so the pool-idle Stop and `make
// builder-next` read it too, and the offer is asked again over it: a repair or a pick that starts at `staging`'s tip is still
// offered, the rest are not. Nothing is said of the wait (the task line allows quiet or one line): the conflict's own repair was
// said as it was filed. One that merges is remembered, so a conflict the rules resolve costs one scratch checkout a pair of tips
// and not one a check. Label: the literal thing (the task line's "the same merge question builder-tree asks").

use std::cell::RefCell;
use std::path::Path;

use l7r_lane::base_refused::{self, Refused};
use l7r_lane::tiers::{start_base, Start};

// The pair of tips (`develop`, `origin/main`) a check last found to merge, kept by one wait or watch.
pub(crate) type Passed = RefCell<Option<(String, String)>>;

// What `offer` names under the git common directory `common`, asked again where a handout from `develop` proves refused.
pub(crate) fn offered(
    common: &Path,
    passed: &Passed,
    offer: &dyn Fn() -> Vec<String>,
) -> Vec<String> {
    let got = offer();
    if got.is_empty() || !newly_refused(common, passed) {
        return got;
    }
    offer()
}

// Whether a handout from `develop` is refused over the tips as they stand with no refusal recorded over them, recorded now; a pair
// that merges kept in `passed`. No file is named to the check, so any conflict is put to the door's rules.
fn newly_refused(common: &Path, passed: &Passed) -> bool {
    if start_base(common) != Ok(Start::Develop) || base_refused::standing(common).is_some() {
        return false;
    }
    let Some((develop, main)) = base_refused::tips(common) else {
        return false;
    };
    let pair = Some((develop.clone(), main.clone()));
    if *passed.borrow() == pair {
        return false;
    }
    let unnamed = Refused {
        develop: String::new(),
        main: String::new(),
        said: String::new(),
    };
    let Some(said) = super::pair::still_refused(common, &unnamed, &develop, &main) else {
        *passed.borrow_mut() = pair;
        return false;
    };
    // a record unwritten costs one more check, and the pick said as before
    base_refused::record(common, &develop, &main, &said).is_ok()
}

#[cfg(test)]
mod tests;
