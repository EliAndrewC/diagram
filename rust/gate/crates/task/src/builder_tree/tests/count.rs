//! THE STEPPED COUNT BOUNDS THE TREES HELD (470 T66): at the builder count the handout reads, a new tree is refused - a free warm
//! one too - while a tree the tasks hold is handed back and a repair the lane owes takes one past the count; each refusal a line of
//! the pool's log.

use super::{env, words, world};
use crate::builder_tree::run;

/// The lane's repair `id` of 9001 `task`, ejected from lane-1 and owed, written into `root`'s lane files (as `memuse.rs`'s).
fn owe(root: &std::path::Path, id: &str, task: &str) {
    let lane = root.join(".git/l7r-lane");
    std::fs::create_dir_all(&lane).unwrap();
    let append = |file: &str, line: String| {
        let path = lane.join(file);
        let was = std::fs::read_to_string(&path).unwrap_or_default();
        std::fs::write(&path, format!("{was}{line}\n")).unwrap();
    };
    append("repairs.jsonl", format!("{{\"utc\": \"2026-12-02T05:28:21Z\", \"repair\": \"{id}\", \"feature\": \"9001-x\", \"tasks\": [\"{task}\"], \"kind\": \"fix\", \"ejected\": [\"0123456789abcdef0123456789abcdef0123456{}\"], \"batch\": \"lane-1\", \"why\": \"red\", \"units\": [\"rust/gate lint\"], \"attempt\": \"/c/.git/l7r-lane/attempts/lane-1-1.log\"}}", &id[1..]));
    append("lane.jsonl", format!("{{\"utc\": \"2026-12-02T05:28:21Z\", \"event\": \"eject\", \"batch\": \"lane-1\", \"change\": \"0123456789abcdef0123456789abcdef0123456{}\", \"repair\": \"{id}\", \"why\": \"red\"}}", &id[1..]));
}

#[test]
fn a_new_tree_waits_at_the_stepped_count_a_free_warm_one_too_and_an_owed_repair_passes() {
    // RED FIRST (470 T66; 2026-12-01..02): at a stepped count of 2 the pool held 3.90 trees time-weighted - 325 of 478 takes found
    // the trees held at or past the count the handout read, since only a NEW tree past the unlowered cap was ever refused
    let (dir, root) = world("pool-count");
    let mut e = env(&dir);
    e.cap = 4;
    for t in ["T01", "T02", "T03"] {
        let r = run(&words(&["take", t, "9001-x"]), &root, &e);
        assert_eq!(r.code, 0, "{}", r.stderr);
    }
    // the sampler steps the count to 2; T03's builder hands in, leaving a free warm tree
    e.builders = 2;
    let released = run(&words(&["release", "T03", "9001-x"]), &root, &e);
    assert_eq!(released.code, 0, "{}", released.stderr);
    let refused = run(&words(&["take", "T04", "9001-x"]), &root, &e);
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    assert!(
        refused.stderr.starts_with("builder-tree: refused - no tree handed out: 2 builders' trees are held, at or past the builder count of 2")
            && refused.stderr.contains("held by 9001 T01 since")
            && refused.stderr.ends_with("make sampler shows the readings that step the count back up\n"),
        "{}",
        refused.stderr
    );
    // a tree the tasks already hold is handed back at the count
    let again = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(again.code, 0, "{}", again.stderr);
    // the lane's repair of T05 owed: it takes the free tree past the count (470 T28)
    owe(&root, "r1", "T05");
    let repair = run(&words(&["take", "T05", "9001-x"]), &root, &e);
    assert_eq!(repair.code, 0, "{}", repair.stderr);
    // one builder hands in: 2 held (T02 and the repair) - still at the count
    assert_eq!(
        run(&words(&["release", "T01", "9001-x"]), &root, &e).code,
        0
    );
    assert_eq!(run(&words(&["take", "T04", "9001-x"]), &root, &e).code, 2);
    // the count steps back up: handed out
    e.builders = 3;
    let up = run(&words(&["take", "T04", "9001-x"]), &root, &e);
    assert_eq!(up.code, 0, "{}", up.stderr);
    // each refusal a line of the pool's log
    let log = std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap();
    let refusals: Vec<String> = log
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .filter(|l| l["event"] == "count-refused")
        .map(|l| {
            format!(
                "{} {} {}",
                l["detail"].as_str().unwrap(),
                l["held"],
                l["builders"]
            )
        })
        .collect();
    assert_eq!(refusals, ["9001 T04 2 2", "9001 T04 2 2"]);
}

#[test]
fn a_tree_freed_as_landed_before_the_count_refuses_is_saved_and_named_first() {
    // the fixture's T09 is ticked: its tree is freed at the next handout, which the count still refuses with T01 and T02 held
    let (dir, root) = world("pool-count-landed");
    let mut e = env(&dir);
    e.cap = 4;
    for t in ["T01", "T02", "T09"] {
        let r = run(&words(&["take", t, "9001-x"]), &root, &e);
        assert_eq!(r.code, 0, "{}", r.stderr);
    }
    e.builders = 2;
    let refused = run(&words(&["take", "T04", "9001-x"]), &root, &e);
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    assert!(refused.stderr.starts_with("builder-tree: ") && refused.stderr.contains("was held by 9001 T09, which has landed: free\nbuilder-tree: refused - no tree handed out: 2 builders' trees are held"), "{}", refused.stderr);
    // the freeing was saved: the next handout of T09's tree finds it free, not landed again
    let again = run(&words(&["take", "T04", "9001-x"]), &root, &e);
    assert!(
        !again.stderr.contains("which has landed"),
        "{}",
        again.stderr
    );
}
