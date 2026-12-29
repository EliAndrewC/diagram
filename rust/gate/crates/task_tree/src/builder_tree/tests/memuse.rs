// The handout has no memory gate: a new tree is handed out whatever the memory reading, this container's own or the sampler's
// shared row, with a lane repair owed, and no `memory-refused` line is written. A held builder adds little memory by itself, and
// its compiles wait on the build slots, so the count bounds the trees and not the reading of one moment.

use super::{common_of, env, layout_world, words};
use crate::builder_tree::run;

fn put(path: &std::path::Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

const GIB: u64 = 1 << 30;

// The lane's repair `id` of 9001 `task`, ejected from lane-1 and owed, written into `root`'s lane files.
fn owe(root: &std::path::Path, id: &str, task: &str) {
    let lane = common_of(root).join("karo-lane");
    let append = |file: &str, line: String| {
        let path = lane.join(file);
        let was = std::fs::read_to_string(&path).unwrap_or_default();
        put(&path, &format!("{was}{line}\n"));
    };
    append("repairs.jsonl", format!("{{\"utc\": \"2026-12-02T05:28:21Z\", \"repair\": \"{id}\", \"feature\": \"9001-x\", \"tasks\": [\"{task}\"], \"kind\": \"fix\", \"ejected\": [\"0123456789abcdef0123456789abcdef0123456{}\"], \"batch\": \"lane-1\", \"why\": \"red\", \"units\": [\"rust/gate lint\"], \"attempt\": \"/c/.git/karo-lane/attempts/lane-1-1.log\"}}", &id[1..]));
    append("lane.jsonl", format!("{{\"utc\": \"2026-12-02T05:28:21Z\", \"event\": \"eject\", \"batch\": \"lane-1\", \"change\": \"0123456789abcdef0123456789abcdef0123456{}\", \"repair\": \"{id}\", \"why\": \"red\"}}", &id[1..]));
}

#[test]
fn a_new_tree_is_handed_out_at_any_memory_reading() {
    // at 8.00 of 10.00 GiB, and under a shared 9.50, both are handed out
    let (dir, root) = layout_world("pool-memuse");
    let mut e = env(&dir);
    e.cap = 4;
    put(
        &e.cgroup.join("memory.stat"),
        &format!("anon {}\nkernel {}\n", 7 * GIB, GIB),
    );
    put(&e.cgroup.join("memory.max"), &format!("{}\n", 10 * GIB));
    owe(&root, "r1", "T09");
    let own = run(&words(&["take", "T02", "9001-x"]), &root, &e);
    assert_eq!(own.code, 0, "{}", own.stderr);
    let samples = common_of(&root).join("karo-events/samples/mem-samples.jsonl");
    put(
        &samples,
        &format!(
            "{{\"shared\":{{\"used\":{},\"max\":{}}}}}\n",
            9 * GIB + GIB / 2,
            10 * GIB
        ),
    );
    let shared = run(&words(&["take", "T03", "9001-x"]), &root, &e);
    assert_eq!(shared.code, 0, "{}", shared.stderr);
    // a measurement's cold tree too, no share said
    let measure = run(&words(&["take", "T04", "9001-x", "measurement"]), &root, &e);
    assert_eq!(measure.code, 0, "{}", measure.stderr);
    assert!(!measure.stderr.contains("share"), "{}", measure.stderr);
    let log =
        std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap_or_default();
    assert!(!log.contains("memory-refused"), "{log}");
}
