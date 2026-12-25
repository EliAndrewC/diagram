// `builder-memory-hooks`: a builder whose tree passed the memory one builder may take (the setting `builder-mem-gib` of `make tiers`) is
// told so at the end of its next Bash call, while it can still change course. At the containers' own limit a process is killed,
// anyone's, and the kill is the first its owner hears of it.
//
// The memory sampler finds the crossing and writes the warning (`l7r_lane_facts::tree_memory`). This guard only prints it, once, and
// removes it, so it reads one small file a call. It refuses nothing, and speaks to the tree's own builder alone. A foreground call
// that runs away is told of as it ends, since nothing reaches a builder in the middle of its call.

use serde_json::Value;

use crate::guards::builder_confine_hooks::tree_of;
use l7r_base::log::fire;
use l7r_base::session::Session;
use l7r_base::state::field;
use l7r_base::{builder_pool, layout};
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_lane_facts::tree_memory;
use l7r_tree_walk::tree::realpath;

// The guard.
pub const GUARD: Guard = Guard {
    name: "builder-memory-hooks",
    events: &["PostToolUse", "PostToolUseFailure"],
    matcher: "Bash",
    decide,
};

// PROCESS: BUILDER_MEMORY_WARNED.warned_at_next_call
pub(crate) fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let Some(text) = warning(&event.input) else {
        return Vec::new();
    };
    fire(
        "builder-memory",
        "reminded",
        &text,
        "tree-past-cap",
        &event.input,
        session,
    );
    vec![Answer::Notice(text)]
}

// PROCESS: BUILDER_MEMORY_WARNED.own_builder_alone
// PROCESS: BUILDER_MEMORY_WARNED.once_a_crossing
// The warning standing for the tree of the builder behind `input`, taken away as it is read.
fn warning(input: &Value) -> Option<String> {
    let tree = tree_of(input)?;
    let common = layout::common_dir(&tree)?;
    let pool = builder_pool::read(&common);
    let held = pool.iter().find(|t| realpath(&t.tree) == tree)?;
    let file = tree_memory::file(&common, &held.holder());
    let said: Value = serde_json::from_str(&std::fs::read_to_string(&file).ok()?).ok()?;
    let _ = std::fs::remove_file(&file);
    let largest = match field(&said, "pid") {
        "" => String::new(),
        pid => format!(
            " The largest: `{}` ({} GiB, pid {pid}).",
            field(&said, "args"),
            field(&said, "args_gib")
        ),
    };
    Some(format!(
        "builder-memory: your tree's processes took {} GiB of memory at {}, past the {} GiB one builder may take.{largest} Stop what holds a \
         whole file or output in memory, and read or write it in parts: when memory runs out, memguard kills any session's process. If it \
         was your checks compiling, do nothing.",
        field(&said, "gib"),
        field(&said, "utc"),
        field(&said, "cap"),
    ))
}

#[cfg(test)]
mod tests;
