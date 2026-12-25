// A tree past the memory one builder may take: its warning written once a crossing, grown while unread, gone with its holder.

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{lines, looped, put, world};
use crate::measure::sampler::{over::Over, Env, DIR};

const GIB: u64 = 1 << 30;

// The warning of the fixture's `451 T274`.
fn file(env: &Env) -> PathBuf {
    env.common
        .join("l7r-events/samples/over-memory/451-T274.json")
}

fn warned(env: &Env) -> Value {
    serde_json::from_str(&std::fs::read_to_string(file(env)).unwrap()).unwrap()
}

// A sample in which `451 T274`'s tree holds `hundredths` of a GiB.
fn row(hundredths: u64) -> Value {
    json!({"tree_pss": {"451 T274": hundredths * GIB / 100}})
}

// A process of `kb` working in `cwd`, run as `args`.
fn process(proc: &Path, pid: &str, cwd: &Path, kb: u64, args: &str) {
    let dir = proc.join(pid);
    put(&dir.join("smaps_rollup"), &format!("Pss: {kb} kB\n"));
    put(&dir.join("cmdline"), &args.replace(' ', "\0"));
    symlink(cwd, dir.join("cwd")).unwrap();
}

// Asserts BUILDER_MEMORY_WARNED.once_a_crossing.
#[test]
fn a_crossing_is_warned_of_once_with_its_peak_and_again_only_after_a_fall() {
    let (dir, env) = world("over");
    process(&env.proc, "21", &dir.join("b1"), 1024, "make rust-test");
    process(
        &env.proc,
        "22",
        &dir.join("b1/rust"),
        3 << 20,
        "python3 /tmp/x.py",
    );
    let mut over = Over::default();
    // at the cap is not past it
    assert!(over.after(&env, &row(300), 0).is_empty());
    assert!(!file(&env).exists());
    let crossed = "1970-01-01T00:00:10Z 451 T274's tree took 3.37 GiB, past the 3 of builder-mem-gib: python3 /tmp/x.py";
    assert_eq!(over.after(&env, &row(338), 10), [crossed]);
    assert_eq!(
        warned(&env),
        json!({"utc": "1970-01-01T00:00:10Z", "gib": "3.37", "cap": "3", "pid": "22", "args": "python3 /tmp/x.py", "args_gib": "3.00"})
    );
    // unread, it follows the peak and not a fall from it, with no second line
    assert!(over.after(&env, &row(450), 20).is_empty());
    assert!(over.after(&env, &row(400), 30).is_empty());
    assert_eq!(warned(&env)["gib"], "4.50");
    // read, it is not written again, however high, until the tree has been under the cap
    std::fs::remove_file(file(&env)).unwrap();
    assert!(over.after(&env, &row(600), 40).is_empty());
    assert!(!file(&env).exists());
    assert!(over.after(&env, &row(100), 50).is_empty());
    assert_eq!(over.after(&env, &row(338), 60).len(), 1);
    assert!(file(&env).exists());
}

// Asserts BUILDER_MEMORY_WARNED.cap_is_a_setting.
// Asserts BUILDER_MEMORY_WARNED.own_builder_alone.
#[test]
fn the_cap_is_the_setting_and_a_warning_goes_with_its_holder() {
    let (_dir, env) = world("over-set");
    let mut over = Over::default();
    let set = |v: &str| {
        put(
            &l7r_lane_facts::knobs::clone_of(&env.common).join("docs/settings/switches.json"),
            &json!({"builder-mem-gib": {"state": v}}).to_string(),
        );
    };
    set("0");
    assert!(over.after(&env, &row(900), 0).is_empty());
    set("5");
    assert!(over.after(&env, &row(500), 0).is_empty());
    // no process of the tree's read: said so
    let line = over.after(&env, &row(501), 0);
    assert!(line[0].ends_with("past the 5 of builder-mem-gib: no process read"));
    assert_eq!(warned(&env).get("pid"), None);
    // another task's warning, its tree released, is removed, and this one's stands
    let gone = file(&env).with_file_name("451-T9999.json");
    put(&gone, "{}");
    over.after(&env, &row(501), 0);
    assert!(!gone.exists() && file(&env).exists());
}

// Asserts BUILDER_MEMORY_WARNED.warned_at_next_call.
// Would catch the loop never asking: the sampler itself writes the warning and its line.
#[test]
fn the_sampler_s_loop_warns() {
    let (dir, mut env) = world("over-loop");
    env.max_s = 20;
    process(
        &env.proc,
        "22",
        &dir.join("b1"),
        4 << 20,
        "python3 /tmp/x.py",
    );
    looped(&env, &mut |_| ());
    assert_eq!(warned(&env)["gib"], "4.00");
    let log = lines(&env.common.join(DIR).join("sampler.log"));
    assert!(log
        .iter()
        .any(|l| l.contains("451 T274's tree took 4.00 GiB")));
}
