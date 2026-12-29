// A builder whose tree takes more memory than one builder may (the setting `builder-mem-gib`) is warned, while the machine still has
// room: at the containers' own limit a process is killed, anyone's, and its owner learns of it only then. Nothing is stopped here, since
// most trees past the cap are compiling, which is their work.
//
// A crossing is one sample past the cap after one at or under it. It writes the tree's warning (`karo_lane_facts::tree_memory`), which the
// builder's next Bash call prints and removes, and a line of `sampler.log`. While the warning stands unread it follows the tree's
// peak. Once read it is not written again until the tree has been back under the cap. A warning whose tree no longer has that holder is
// removed, so no later builder reads it.

use std::collections::BTreeMap;

use karo_lane_facts::{knobs, tree_memory};
use karo_text::builder_pool;
use serde_json::{json, Value};

use super::{args_of, pss, utc, Env};

// PROCESS: NONE
// The bytes of a GiB.
const GIB: u64 = 1 << 30;

// The holders past the cap at the last sample, each with the highest its warning has said.
#[derive(Default)]
pub struct Over {
    peaks: BTreeMap<String, u64>,
}

impl Over {
    // PROCESS: BUILDER_MEMORY_WARNED.warned_at_next_call
    // PROCESS: BUILDER_MEMORY_WARNED.once_a_crossing
    // PROCESS: BUILDER_MEMORY_WARNED.cap_is_a_setting
    // Judges the sample `row` taken at `at`: the warnings written, and a line for each tree that has just passed the cap.
    pub fn after(&mut self, env: &Env, row: &Value, at: u64) -> Vec<String> {
        let cap = knobs::count(
            &env.common,
            tree_memory::CAP_GIB,
            tree_memory::CAP_GIB_UNREAD,
        ) as u64;
        let pool = builder_pool::read(&env.common);
        sweep(env, &pool);
        let past: Vec<(&builder_pool::Tree, u64)> = pool
            .iter()
            .filter_map(|t| Some((t, row["tree_pss"][t.holder()].as_u64()?)))
            .filter(|(_, bytes)| cap > 0 && *bytes > cap * GIB)
            .collect();
        self.peaks
            .retain(|holder, _| past.iter().any(|(t, _)| t.holder() == *holder));
        let mut said = Vec::new();
        for (tree, bytes) in past {
            let holder = tree.holder();
            let file = tree_memory::file(&env.common, &holder);
            let before = self.peaks.get(&holder);
            if before.is_some_and(|b| bytes <= *b || !file.exists()) {
                continue;
            }
            let warning = warning(env, tree, bytes, cap, at);
            if before.is_none() {
                said.push(format!(
                    "{} {holder}'s tree took {} GiB, past the {cap} of {}: {}",
                    utc(at),
                    gib(bytes),
                    tree_memory::CAP_GIB,
                    warning["args"].as_str().unwrap_or("no process read")
                ));
            }
            let _ = std::fs::create_dir_all(tree_memory::dir(&env.common));
            let _ = std::fs::write(&file, warning.to_string());
            self.peaks.insert(holder, bytes);
        }
        said
    }
}

// PROCESS: BUILDER_MEMORY_WARNED.own_builder_alone
// The warnings of holders that hold no tree of `pool`, removed.
fn sweep(env: &Env, pool: &[builder_pool::Tree]) {
    let held: Vec<_> = pool
        .iter()
        .map(|t| tree_memory::file(&env.common, &t.holder()))
        .collect();
    let there = std::fs::read_dir(tree_memory::dir(&env.common));
    for entry in there.into_iter().flatten().flatten() {
        if !held.contains(&entry.path()) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

// The warning's record: when, how much, the cap, and the largest process working in the tree.
fn warning(env: &Env, tree: &builder_pool::Tree, bytes: u64, cap: u64, at: u64) -> Value {
    let mut out = json!({"utc": utc(at), "gib": gib(bytes), "cap": cap.to_string()});
    if let Some((dir, most)) = pss::largest(&env.proc, tree) {
        out["pid"] = Value::from(dir.file_name().unwrap_or_default().to_string_lossy());
        out["args"] = Value::from(args_of(&dir));
        out["args_gib"] = Value::from(gib(most));
    }
    out
}

// `bytes` in GiB to two decimals, cut rather than rounded.
fn gib(bytes: u64) -> String {
    let hundredths = bytes * 100 / GIB;
    format!("{}.{:02}", hundredths / 100, hundredths % 100)
}
