// THE CRITICAL SLOT (feature 477 T676, its first step; the GM 2026-12-17 ~01:4xZ: "Can we reserve a builder slot for the promotion
// queue?"): check-2974's rust test build waited 8 minutes and more for a wide slot (`/diagram/.git/l7r-lane/attempts/check-2974.log`)
// while the two counted slots 477 T628 left were held by the lane's land build, a builder tree's pre-warm and tool rebuilds - the
// correctness tier's promotion waiting behind work no session was waiting on.
//
// So past the counted wide slots, `L7R_BUILD_SLOTS_CRITICAL` slots (one), files `critical-<i>` beside the `slot-<i>`, that only a
// build on the critical path takes: a cargo call whose run carries `L7R_BUILD_CRITICAL`, which the correctness tier's runner puts on the
// `make`s of its checks alone (`lane`'s `snapshot::command`), the promotion the GM named, and the lane's runners strip from
// everything else they start - the landing gate's makes too, which take the counted slots as before (its plan review: his words
// name the promotion alone) (`lane_base::ask::STRIPPED`: a builder they dispatch, a tool build), so no
// builder, pre-warm or tool rebuild takes it - but develop's tool refresh, which promotion and validation both wait on and which says
// so itself (`tool-source.sh`'s `tools_refresh`, 497 T11). A critical build waits on the critical slot and a free counted wide slot at once
// (`slot.rs`'s `take_or`, the lane's overflow loop) and takes whichever frees first, so it never waits longer than before. Its
// start mark says `critical` (`mark.rs`); a hold of a counted slot it took says `wide` as before.
//
// ITS MEMORY (UNRESEARCHED, a knob for RN-205's reviewer): a third compiling call at once beside the two counted ones. At the
// slot's -j 3 the default pool held at once rises from 9 rustc (2 x 3 + the room's 1 + the lane's 2) to 12, only while every one
// of them is held; 477 T621's fit (3.83 GiB base, 0.235 a rustc) puts 12 at 6.65 GiB, under memguard's kill at about 9.3, but its
// samples at 10-14 rustc at once reached p99 9.09 GiB, so the margin is thin: T664's per-crate peaks, not yet measured, are what
// judges it, and `L7R_BUILD_SLOTS_CRITICAL=0` backs it out.
//
// ITS -j, 8 (477 T689), RETIRED BY 477 T700: no slot has a -j of its own since the token pool (`pool.rs`); a run marked critical takes
// the pool's reserved tokens (`L7R_BUILD_TOKENS_RESERVED`) beside the rest, whichever slot it holds.
//
// A CRITICAL BUILD WAITS IN THE OPEN (477 T706; the GM 2026-12-17 ~06:0xZ: "more than half an hour to promote one single commit"):
// check-2996's tool build waited 300+ s in `build-slot.sh`'s counted slots, held by a builder's pre-warm (`cargo test --no-run`) and
// its tool build - `build-slot.sh` took no critical slot, which it now does under the same mark. Where the critical slot and every
// counted one are held, the critical build holds `critical-wait` ([`WAIT`]) beside them from its first wait until its take; a
// pre-warm reads it ([`waiting`]) and starts no build while it is held, and the build it has in flight it KILLS and asks again
// once none waits (`prewarm.rs`, its "never cuts" rule's one exception: a pre-warm is the one compile nobody waits on, and a
// build cut mid-write leaves a link `stale.rs` heals once at the builder's next build - a cost paid by a builder, never the
// promotion). The lane gate's makes carry the mark too since 477 T700, so its tool builds and its waits are served the same.
//
// A REPAIR PROMOTION WAITS FOR IS ON THE CRITICAL PATH TOO (494 T58): its builder's checks stood behind ordinary builders' builds for
// the counted slots while `develop` waited for the repair. No runner hands a builder the mark (`STRIPPED`, as before): each run reads
// it for itself at its start ([`reader`]), from the tree's holder and the open repair (`l7r_lane`'s `lane_log/promotion.rs`, which
// says which repairs count), so it ends with the hold. The pre-warm, which yields to critical builds, never reads it. The shell's
// tool builds ask the same rule through `l7r-rust critical` ([`STEP`]; `build-slot.sh`'s `build_slot_critical_of`).

use std::fs::File;
use std::path::Path;

use l7r_base::env::Rooted;

use super::{ahead, try_lock, Slots, Try};
use crate::Reply;

// The file a critical build holds while it waits, beside the slot files (`build-slot.sh` names the same).
pub(in crate::rustc) const WAIT: &str = "critical-wait";

// Set (to anything not blank) on a run whose builds are on the critical path: the correctness tier's checks and, since 477 T700,
// the lane gate's makes (`lane_base::ask::in_tree`); nothing else sets it, and [`reader`] reads it as set in the tree of a
// repair promotion waits for. Develop's tool refresh takes the slot without it, by `build_slot_take`'s own argument (497 T11).
pub const MARK: &str = "L7R_BUILD_CRITICAL";
// How many critical slots there are beside the wide ones; `0` is none.
pub(in crate::rustc) const COUNT: &str = "L7R_BUILD_SLOTS_CRITICAL";
// PROCESS: GUESS
// THE COUNT (GUESS, a knob): one - the GM's "a builder slot", the tier and the landing seldom compiling at the same instant.
pub(in crate::rustc) const DEFAULT: usize = 1;
// Whether the run is marked critical: `MARK` set to anything not blank.
pub(in crate::rustc) fn marked(env: &dyn Fn(&str) -> Option<String>) -> bool {
    env(MARK).is_some_and(|v| !v.trim().is_empty())
}

// `l7r-rust critical`: exit 0 where the repair the tree's builder holds is one promotion waits for, 1 where not (494 T58).
pub(in crate::rustc) const STEP: &str = "critical";

pub(in crate::rustc) fn answer(tree: &Path) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: String::new(),
        code: i32::from(!awaited(tree)),
    }
}

fn awaited(tree: &Path) -> bool {
    l7r_base::layout::common_dir(tree)
        .is_some_and(|common| l7r_lane::lane_log::promotion::awaited(&common, tree).is_some())
}

// `root`'s environment as the slots of a run of `make` read it: [`MARK`] set too where the tree's held repair is one promotion waits
// for, but for the pre-warm's (the module's doc, 494 T58).
pub(in crate::rustc) fn reader<'a>(
    root: &'a Rooted,
    make: &str,
) -> impl Fn(&str) -> Option<String> + 'a {
    let env = root.reader();
    let repair = make != crate::rustc::prewarm::STEP && !marked(env) && awaited(root.path());
    move |k| {
        if repair && k == MARK {
            Some("1".to_owned())
        } else {
            env(k)
        }
    }
}

// The slots a run of `make` in `root` takes from, by its environment as [`reader`] reads it: the wide, the small lane's, the critical.
pub(in crate::rustc) fn sets(root: &Rooted, make: &str, home: &Path) -> [Slots; 3] {
    let env = reader(root, make);
    [
        Slots::of(&env, home)
            .with_room(&env)
            .with_limit(&env, Path::new(super::CGROUP)),
        Slots::small(&env, home).with_pool_limit(&env, Path::new(super::CGROUP)),
        Slots::critical(&env, home),
    ]
}

impl Slots {
    // The critical slots as the run's environment has them: none for a run not marked critical, none where there are no wide
    // slots (`L7R_BUILD_SLOTS=0`, a run under a holder), else `L7R_BUILD_SLOTS_CRITICAL` files `critical-<i>` beside the wide ones.
    pub(in crate::rustc) fn critical(
        env: &dyn Fn(&str) -> Option<String>,
        home: &std::path::Path,
    ) -> Self {
        let wide = Self::of(env, home);
        let marked = marked(env);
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
            ..wide
        }
    }
}

// Is a build on the critical path waiting for a slot at this instant (477 T706)? Asked of the counted wide slots, whose directory
// the critical ones share: a shared look, as `ahead.rs` looks; no slots, no file or one that cannot be opened is none waiting.
pub(in crate::rustc) fn waiting(slots: &Slots) -> bool {
    slots.count > 0
        && std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(slots.dir.join(WAIT))
            .is_ok_and(|f| ahead::look(&slots.flock, &f))
}

// The wait mark taken and signed by `who`, a critical set's waiter, held until the file returned drops; none where another
// critical build holds it (it waits in the open already) or it cannot be opened - a throughput rule, never a refusal.
pub(in crate::rustc) fn wait_mark(slots: &Slots, who: &str) -> Option<File> {
    let path = slots.dir.join(WAIT);
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
        .ok()?;
    if !matches!(try_lock(&slots.flock, &file), Try::Got) {
        return None;
    }
    let _ = std::fs::write(&path, who);
    Some(file)
}
