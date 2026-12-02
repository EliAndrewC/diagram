//! NO NEW TREE PAST THE CONTAINERS' MEMORY LINE (470 T25): a handout that would give a tree to a task holding none is refused
//! while the memory in use (`l7r_shared::memuse::reading`: anon + kernel, the containers' shared slice where the clone's sampler
//! read it fresh, else this container's own) is past `l7r_shared::memuse::REFUSE_FRAC` of its cap. At 2026-12-02 about 01:40Z,
//! six builders and the tier runner took the containers to 9.3 GB in use against the 10 GB cap and memguard killed the tier
//! runner; the process slots (`pids.rs`, 463 T108) were the handout's only reading of the container. A tree the tasks already hold
//! is handed back as ever; unread or uncapped is no reading, never refused. No escape: the reading clears itself as compiles end.

use l7r_shared::memuse;

use super::{refused, Env};
use crate::Reply;

/// The refusal while the reading at `common`'s samples file and `env.cgroup` is past the line; none otherwise.
pub(super) fn refusal(env: &Env, common: &std::path::Path) -> Option<Reply> {
    let samples = common.join("l7r-events/samples/mem-samples.jsonl");
    let at = memuse::reading(&samples, &env.cgroup, crate::now_secs())
        .filter(|u| u.over(memuse::REFUSE_FRAC))?;
    let whose = if at.from == "shared" {
        "the containers' shared cap as the sampler read it"
    } else {
        "this container's own - no fresh sample of the containers' shared cap"
    };
    Some(refused(format!(
        "builder-tree: refused - no tree handed out: memory in use is {} of {} GiB (anon + kernel, {whose}), past {} of the cap ({} GiB); a builder's compile adds up to 2.54 GiB, and at 9.3 GB in use memguard killed the tier runner (2026-12-02 about 01:40Z, 470 T25)\nbuilder-tree: wait for a running compile to end and ask again (make sampler shows the reading each sample, `mem_use`)\n",
        memuse::gib(at.used),
        memuse::gib(at.max),
        memuse::REFUSE_FRAC,
        memuse::gib(at.line(memuse::REFUSE_FRAC)),
    )))
}
