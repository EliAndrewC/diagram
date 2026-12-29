use std::path::Path;

use serde_json::{json, Value};

use crate::checks::arbiter::{batch_triggers_in, rounds_left_in};
use crate::checks::{common_dir, OWED};
use karo_os::testkit::memory_clone_at as clone_at;

fn put(at: &Path, text: &str) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

fn row(n: u32, queue: &str) -> Value {
    json!({"kind": "round", "unit": format!("quote-check|q:{n}"), "feature": "998-pages", "queue": queue})
}

// A coordinator's batch over a feature's rounds took in those a running queue was ruling, and a second arbiter ruled them beside the
// queue's own.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds.
#[test]
fn a_batch_made_outside_the_pages_trees_leaves_a_running_queue_its_rounds() {
    let d = clone_at("batch-running");
    let git = common_dir(&d);
    let proc = d.join("proc");
    let log = git.join("page-sessions/run-1.log").display().to_string();
    for (tree, pid) in [("pages5", 41), ("pages2", 42), ("pages3", 43)] {
        put(
            &git.join("worktrees").join(tree).join("page-queue.running"),
            &format!("{pid} {log}\n"),
        );
    }
    // beside the running pages5: a tree with no mark, pages2's process gone, and pages3's pid another process's now
    put(&git.join("worktrees/b1/HEAD"), "");
    put(&proc.join("43/cmdline"), "vim\0");
    let runner = proc.join("41/cmdline");
    put(&runner, &format!("karo-gate\0page-session\0{log}\0"));
    put(Path::new(&log), "started s1 s1-write.md\n");
    put(
        &git.join("page-sessions/index.txt"),
        "s1 /d/.worktrees/pages5/specs/open/features/998-pages/briefs/s1-write.md\n",
    );
    let names = [1, 2, 3, 4].map(|n| format!("round:quote-check|q:{n}@3"));
    let [running, unnamed, other, ended] = names.clone();
    let rows = json!({
        (running.as_str()): row(1, "pages5"),
        (unnamed.as_str()): row(2, ""),
        (other.as_str()): row(3, "pages5"),
        (ended.as_str()): row(4, "pages3"),
    });
    put(&git.join(OWED), &rows.to_string());
    let at = proc.display().to_string();
    let env = |k: &str| match k {
        "SPECIFY_FEATURE" => Some("998-pages".to_owned()),
        karo_os::session::PROC_ENV => Some(at.clone()),
        _ => None,
    };
    std::fs::create_dir_all(d.join("specs/open/features/998-pages")).unwrap();
    // the bare batch, and the count its manifest says is left out
    let batch = batch_triggers_in(&d, &[], &env);
    assert_eq!(batch, [ended]);
    assert_eq!(rounds_left_in(&d, &batch, &env), 3);
    // one the caller names is left out all the same
    assert!(batch_triggers_in(&d, &[running], &env).is_empty());
    // the queue's own tree batches its own
    let pages = d.join(".worktrees/pages5");
    std::fs::create_dir_all(pages.join("specs/open/features/998-pages")).unwrap();
    std::fs::create_dir_all(pages.join(".git")).unwrap();
    put(&common_dir(&pages).join(OWED), &rows.to_string());
    assert_eq!(batch_triggers_in(&pages, &[], &env), names[..3]);
    // the queue ended: its rounds are the coordinator's
    std::fs::remove_file(runner).unwrap();
    assert_eq!(batch_triggers_in(&d, &[], &env), names);
}
