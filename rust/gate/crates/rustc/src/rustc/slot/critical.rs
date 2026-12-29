// THE CRITICAL SLOT. At the policy `places` the correctness tier's promotion would without it wait minutes for a wide slot while a
// tool rebuild, work that no session is waiting on, or a builder's checks hold them.
//
// So past the counted wide slots there are `KARO_BUILD_SLOTS_CRITICAL` slots (one), files `critical-<i>` beside the `slot-<i>`, that
// only a build on the critical path takes: a cargo call whose run carries `KARO_BUILD_CRITICAL`. The correctness tier's runner puts
// it on the `make`s of its checks (`lane_tier`'s `snapshot::command`) and the lane on its gate's (`lane_base::ask::in_tree`); the
// lane's runners strip it from everything else they start (`lane_base::ask::STRIPPED`: a builder they dispatch, a tool build), so
// no ordinary builder or tool rebuild takes the slot. Two others do: develop's tool refresh, which promotion and
// validation both wait on and which says so itself (`tool-source.sh`'s `tools_refresh`), and the builder of a repair that is waited
// for (below). A critical build waits on the critical slot and a free wide slot at once (`slot.rs`'s `take_or`) and takes whichever
// frees first, so the slot never makes it wait longer. Its start mark says `critical` (`mark.rs`); a hold of a counted slot it took
// says `wide`.
//
// It adds a cargo call and no rustc past the token pool's count; a run marked critical takes the pool's reserved tokens
// (`KARO_BUILD_TOKENS_RESERVED`) beside the rest, whichever slot it holds (`pool.rs`). `KARO_BUILD_SLOTS_CRITICAL=0` backs it out.
//
// A CRITICAL BUILD WAITS IN THE OPEN. Where the critical slot and every wide one are held, the critical build holds `critical-wait`
// ([`WAIT`]) beside them from its first wait until its take. A run that keeps its place from one build to the next reads it
// ([`waiting`], `stay.rs`) and gives that place up while it is held. `build-slot.sh` does the same for the shell's tool builds,
// under the same mark.
//
// A REPAIR THAT PROMOTION OR VALIDATION WAITS FOR IS ON THE CRITICAL PATH TOO: `develop`, or the lane's next batch, waits for its
// builder's checks, which would otherwise stand behind ordinary builders' builds. No runner hands a builder the mark (`STRIPPED`):
// each run reads it for itself at its start ([`reader`]), from the tree's holder and the open repair (`karo_lane`'s
// `lane_log/promotion.rs`, which says which repairs count), so it ends with the hold. The shell's tool builds ask the same rule through `karo-rust critical` ([`STEP`]; `build-slot.sh`'s
// `build_slot_critical_of`).

use std::path::Path;

use karo_os::tool::Held;
use karo_text::env::Rooted;
// the mark the lane's runners set, named in a crate that both they and this one build on
pub(in crate::rustc) use karo_gate_rustc_base::BUILD_CRITICAL as MARK;

use super::{ahead, try_lock, Slots};
use crate::Reply;

// The file a critical build holds while it waits, beside the slot files (`build-slot.sh` names the same).
pub(in crate::rustc) const WAIT: &str = "critical-wait";

// How many critical slots there are beside the wide ones; `0` is none.
pub(in crate::rustc) const COUNT: &str = "KARO_BUILD_SLOTS_CRITICAL";
// PROCESS: COMPILER_PLACES_SHARED.critical_first
// THE COUNT (GUESS, a knob): one, since the correctness tier and the landing seldom compile at the same instant.
pub(in crate::rustc) const DEFAULT: usize = 1;
// Whether the run is marked critical: `MARK` set to anything not blank.
pub(in crate::rustc) fn marked(env: &dyn Fn(&str) -> Option<String>) -> bool {
    env(MARK).is_some_and(|v| !v.trim().is_empty())
}

// `karo-rust critical`: exit 0 where the repair the tree's builder holds is one that promotion or validation waits for, 1 where not.
pub(in crate::rustc) const STEP: &str = "critical";

pub(in crate::rustc) fn answer(tree: &Path) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: String::new(),
        code: i32::from(!awaited(tree)),
    }
}

fn awaited(tree: &Path) -> bool {
    karo_text::layout::common_dir(tree)
        .is_some_and(|common| karo_lane::lane_log::promotion::awaited(&common, tree).is_some())
}

// `root`'s environment as the slots of a run read it: [`MARK`] set too where the tree's held repair is one that promotion or
// validation waits for.
// PROCESS: COMPILER_PLACES_SHARED.awaited_is_critical
pub(in crate::rustc) fn reader(root: &Rooted) -> impl Fn(&str) -> Option<String> + '_ {
    let env = root.reader();
    let repair = !marked(env) && awaited(root.path());
    move |k| {
        if repair && k == MARK {
            Some("1".to_owned())
        } else {
            env(k)
        }
    }
}

// The slots a run in `root` takes from, by its environment as [`reader`] reads it: the wide, the small lane's, the critical.
pub(in crate::rustc) fn sets(root: &Rooted, home: &Path) -> [Slots; 3] {
    let env = reader(root);
    let mut wide = Slots::of(&env, home)
        .with_room(&env)
        .with_limit(&env, Path::new(super::CGROUP));
    if let Some(p) = wide.pool.as_mut() {
        p.first = super::first::goes(&env, &p.dir, root.path());
    }
    [
        wide,
        Slots::small(&env, home).with_pool_limit(&env, Path::new(super::CGROUP)),
        Slots::critical(&env, home),
    ]
}

impl Slots {
    // The critical slots as the run's environment has them: none for a run not marked critical, none where there are no wide
    // slots (`KARO_BUILD_SLOTS=0`, a run under a holder), else `KARO_BUILD_SLOTS_CRITICAL` files `critical-<i>` beside the wide ones.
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

// Is a build on the critical path waiting for a slot at this instant? Asked of the counted wide slots, whose directory
// the critical ones share: a shared look, as `ahead.rs` looks; no slots, no file or one that cannot be opened is none waiting.
pub(in crate::rustc) fn waiting(slots: &Slots) -> bool {
    slots.count > 0
        && std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(slots.dir.join(WAIT))
            .is_ok_and(|f| ahead::look(&f))
}

// The wait mark taken and signed by `who`, a critical set's waiter, held until what is returned drops; none where another
// critical build holds it (it waits in the open already) or it cannot be opened - a throughput rule, never a refusal.
pub(in crate::rustc) fn wait_mark(slots: &Slots, who: &str) -> Option<Held> {
    let path = slots.dir.join(WAIT);
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
        .ok()?;
    if try_lock(&file) != Ok(true) {
        return None;
    }
    let _ = std::fs::write(&path, who);
    Some(Held(file))
}
