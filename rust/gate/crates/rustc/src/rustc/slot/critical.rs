// THE CRITICAL SLOT (feature 477 T676, its first step; the GM 2026-12-17 ~01:4xZ: "Can we reserve a builder slot for the promotion
// queue?"): check-2974's rust test build waited 8 minutes and more for a wide slot (`/diagram/.git/l7r-lane/attempts/check-2974.log`)
// while the two counted slots 477 T628 left were held by the lane's land build, a builder tree's pre-warm and tool rebuilds - the
// correctness tier's promotion waiting behind work no session was waiting on.
//
// So past the counted wide slots, `L7R_BUILD_SLOTS_CRITICAL` slots (one), files `critical-<i>` beside the `slot-<i>`, that only a
// build on the critical path takes: a cargo call whose run carries `L7R_BUILD_CRITICAL`, which the correctness tier's runner puts on the
// `make`s of its checks alone (`lane`'s `snapshot::command`), the promotion the GM named, and the lane's runners strip from
// everything else they start - the landing gate's makes too, which take the counted slots as before (its plan review: his words
// name the promotion alone) (`runner::run::STRIPPED`: a builder they dispatch, a tool build), so no
// builder, pre-warm or tool rebuild takes it. A critical build waits on the critical slot and a free counted wide slot at once
// (`slot.rs`'s `take_or`, the lane's overflow loop) and takes whichever frees first, so it never waits longer than before. Its
// start mark says `critical` (`mark.rs`); a hold of a counted slot it took says `wide` as before.
//
// ITS MEMORY (UNRESEARCHED, a knob for RN-205's reviewer): a third compiling call at once beside the two counted ones. At the
// slot's -j 3 the default pool held at once rises from 9 rustc (2 x 3 + the room's 1 + the lane's 2) to 12, only while every one
// of them is held; 477 T621's fit (3.83 GiB base, 0.235 a rustc) puts 12 at 6.65 GiB, under memguard's kill at about 9.3, but its
// samples at 10-14 rustc at once reached p99 9.09 GiB, so the margin is thin: T664's per-crate peaks, not yet measured, are what
// judges it, and `L7R_BUILD_SLOTS_CRITICAL=0` (or `L7R_BUILD_JOBS_CRITICAL`) backs it out.
//
// ITS -j, 8 (477 T689, the task line's start; UNRESEARCHED, a knob for RN-205's reviewer): over check-2950..2981 (2026-12-17) a
// code-changing promotion took 13-52 minutes, 76% of it compiling, its slot wait 0% at the median once this slot stood, and a cold
// build at -j 3 runs about 2.3 times as long as at -j 22 (477 T628's results), so the -j, not the wait, is the tier's cost now.
// The develop tool refresh the lane's runner waits on (`tool-source.sh`) runs at this -j too, from a counted wide slot. ITS MEMORY:
// the pool held at once with every slot held rises from 12 rustc to 17 (2 x 3 + 1 + 2 + 8), and to 22 with the refresh in a
// wide slot at 8 as well; 477 T621's fit puts 17 at 7.8 GiB and 22 at 9.0, against memguard's kill at about 9.3 - past every
// count its samples bore (p99 9.09 GiB at 10-14). T664's per-crate peaks are still unmeasured; 477 T689's follow-up measures it.

use super::{jobs, Slots};

// Set (to anything not blank) on a run whose builds are on the critical path; the correctness tier's runner sets it, nothing else does.
pub const MARK: &str = "L7R_BUILD_CRITICAL";
// How many critical slots there are beside the wide ones; `0` is none.
pub(in crate::rustc) const COUNT: &str = "L7R_BUILD_SLOTS_CRITICAL";
// PROCESS: GUESS
// THE COUNT (GUESS, a knob): one - the GM's "a builder slot", the tier and the landing seldom compiling at the same instant.
pub(in crate::rustc) const DEFAULT: usize = 1;
// The critical slot's -j (`jobs.rs`).
pub(in crate::rustc) const JOBS: &str = "L7R_BUILD_JOBS_CRITICAL";
// PROCESS: GUESS
pub(in crate::rustc) const JOBS_DEFAULT: usize = 8;

impl Slots {
    // The critical slots as the run's environment has them: none for a run not marked critical, none where there are no wide
    // slots (`L7R_BUILD_SLOTS=0`, a run under a holder), else `L7R_BUILD_SLOTS_CRITICAL` files `critical-<i>` beside the wide ones.
    pub(in crate::rustc) fn critical(
        env: &dyn Fn(&str) -> Option<String>,
        home: &std::path::Path,
    ) -> Self {
        let wide = Self::of(env, home);
        let marked = env(MARK).is_some_and(|v| !v.trim().is_empty());
        if wide.count == 0 || !marked {
            return Self { count: 0, ..wide };
        }
        let count = env(COUNT)
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(DEFAULT);
        Self {
            count,
            stem: "critical",
            knob: COUNT,
            room: None,
            jobs: jobs::of(env, JOBS, JOBS_DEFAULT),
            ..wide
        }
    }
}
