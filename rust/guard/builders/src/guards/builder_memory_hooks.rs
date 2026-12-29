// `builder-memory-hooks`: a builder whose tree passed the memory one builder may take (the setting `builder-mem-gib` of `make tiers`) is
// told so at the end of its next Bash call, while it can still change course. At the containers' own limit a process is killed,
// anyone's, and the kill is the first its owner hears of it.
//
// The memory sampler finds the crossing and writes the warning (`karo_lane_facts::tree_memory`). This guard only prints it, once, and
// removes it, so it reads one small file a call. It refuses nothing, and speaks to the tree's own builder alone. A foreground call
// that runs away is told of as it ends, since nothing reaches a builder in the middle of its call.
//
// It carries the lane's word the same way ([`repair`]): a repair filed for the builder's own task while it works
// (`karo_lane_facts::repair_note`), which it would otherwise learn of only when its hand-in is refused.

mod repair;

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::guards::builder_confine_hooks::tree_of;
use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event, Guard};
use karo_lane_facts::tree_memory;
use karo_os::log::fire;
use karo_os::session::Session;
use karo_text::{builder_pool, layout};
use karo_tree_walk::tree::realpath;

// The guard.
pub const GUARD: Guard = Guard {
    name: "builder-memory-hooks",
    events: &["PostToolUse", "PostToolUseFailure"],
    matcher: "Bash",
    decide,
};

// PROCESS: BUILDER_MEMORY_WARNED.warned_at_next_call
pub(crate) fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let Some((common, holder)) = held(&event.input) else {
        return Vec::new();
    };
    let said = [
        (warning(&common, &holder), "tree-past-cap"),
        (repair::noted(&common, &holder), "repair-filed"),
    ];
    let mut out = Vec::new();
    for (text, rule) in said {
        let Some(text) = text else { continue };
        fire(
            "builder-memory",
            "reminded",
            &text,
            rule,
            &event.input,
            session,
        );
        out.push(Answer::Notice(text));
    }
    out
}

// The git common directory and the holder of the tree of the builder behind `input`.
fn held(input: &Value) -> Option<(PathBuf, String)> {
    let tree = tree_of(input)?;
    let common = layout::common_dir(&tree)?;
    let pool = builder_pool::read(&common);
    let holder = pool.iter().find(|t| realpath(&t.tree) == tree)?.holder();
    Some((common, holder))
}

// The record standing in `file`, taken away as it is read.
fn taken(file: &Path) -> Option<Value> {
    let said = serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()?;
    let _ = std::fs::remove_file(file);
    Some(said)
}

// PROCESS: BUILDER_MEMORY_WARNED.own_builder_alone
// PROCESS: BUILDER_MEMORY_WARNED.once_a_crossing
// The warning standing for the tree `holder` holds, taken away as it is read.
fn warning(common: &Path, holder: &str) -> Option<String> {
    let said = taken(&tree_memory::file(common, holder))?;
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
