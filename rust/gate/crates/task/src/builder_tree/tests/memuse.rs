//! NO NEW TREE PAST THE CONTAINERS' MEMORY LINE (470 T25): a fixture cgroup whose anon + kernel is past
//! `l7r_shared::memuse::REFUSE_FRAC` of its `memory.max` refuses a new tree and hands back a tree the task already holds; a fresh
//! sample's shared figure is read over the own one; under the line, uncapped or unread, the handout stands.

use super::{common_of, env, layout_world, words};
use crate::builder_tree::run;

fn put(path: &std::path::Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

const GIB: u64 = 1 << 30;

/// The clone `root`'s lane and tier runners under `proc`, each session at its peak's anon (470 T38): nothing reserved, so the
/// line is 0.7 of the cap as these tests' figures read it.
fn at_peak(proc: &std::path::Path, root: &std::path::Path) {
    let common = common_of(root).to_string_lossy().into_owned();
    let kb = l7r_shared::memuse::RESERVE_BYTES / 1024 + 1;
    for (pid, argv) in [
        (10, vec!["/x/l7r-gate", "lane", "--work", &common]),
        (
            20,
            vec!["/x/l7r-gate", "lane", "--work", "--tier", "check", &common],
        ),
    ] {
        let dir = proc.join(pid.to_string());
        put(&dir.join("cmdline"), &format!("{}\0", argv.join("\0")));
        put(
            &dir.join("stat"),
            &format!("{pid} (l7r-gate) S 1 {pid} {pid} 0 -1\n"),
        );
        put(&dir.join("status"), &format!("RssAnon:\t{kb} kB\n"));
    }
}

#[test]
fn a_new_tree_is_refused_past_the_memory_line_and_a_held_one_handed_back() {
    let (dir, root) = layout_world("pool-memuse");
    let mut e = env(&dir);
    at_peak(&e.proc, &root);
    // room for three tasks' trees
    e.cap = 3;
    // 5.5 GiB of anon + kernel (the page cache's 4 GiB not counted) under 0.7 of 10 GiB: handed out
    put(
        &e.cgroup.join("memory.stat"),
        &format!("anon {}\nfile {}\nkernel {}\n", 5 * GIB, 4 * GIB, GIB / 2),
    );
    put(&e.cgroup.join("memory.max"), &format!("{}\n", 10 * GIB));
    let first = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(first.code, 0, "{}", first.stderr);
    put(
        &e.cgroup.join("memory.stat"),
        &format!("anon {}\nkernel {}\n", 7 * GIB, GIB),
    );
    // the tree T01 holds comes back whatever the reading
    let again = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(again.code, 0, "{}", again.stderr);
    // a task holding none is refused, the figures and the wait said
    let none = run(&words(&["take", "T02", "9001-x"]), &root, &e);
    assert_eq!(none.code, 2);
    assert_eq!(none.stderr, "builder-tree: refused - no tree handed out: memory in use is 8.00 of 10.00 GiB (anon + kernel, this container's own - no fresh sample of the containers' shared cap), past the line of 0.7 of the cap less 0.00 GiB held for the lane gate's and tier's peaks (7.00 GiB); a builder's compile adds up to 2.54 GiB, and at 9.0 GB in use memguard killed the tier runner (2026-12-02, 470 T25, T38)\nbuilder-tree: wait for a running compile to end and ask again (make sampler shows the reading each sample, `mem_use`)\n");
    // a fresh sample's shared figure is read over the own one: under the line, handed out
    let samples = common_of(&root).join("l7r-events/samples/mem-samples.jsonl");
    put(
        &samples,
        &format!(
            "{{\"shared\":{{\"used\":{},\"max\":{}}}}}\n",
            3 * GIB,
            10 * GIB
        ),
    );
    let shared = run(&words(&["take", "T02", "9001-x"]), &root, &e);
    assert_eq!(shared.code, 0, "{}", shared.stderr);
    // and over it, refused, the shared cap named
    put(
        &samples,
        &format!(
            "{{\"shared\":{{\"used\":{},\"max\":{}}}}}\n",
            9 * GIB,
            10 * GIB
        ),
    );
    let over = run(&words(&["take", "T03", "9001-x"]), &root, &e);
    assert_eq!(over.code, 2);
    assert!(
        over.stderr.starts_with("builder-tree: refused - no tree handed out: memory in use is 9.00 of 10.00 GiB (anon + kernel, the containers' shared cap as the sampler read it), past the line of 0.7"),
        "{}",
        over.stderr
    );
    // no cap and no sample: no reading, handed out
    std::fs::remove_file(&samples).unwrap();
    put(&e.cgroup.join("memory.max"), "max\n");
    let free = run(&words(&["take", "T03", "9001-x"]), &root, &e);
    assert_eq!(free.code, 0, "{}", free.stderr);
}

/// The lane's repair r1 of 9001 `task`, ejected from lane-1 and owed, written into `root`'s lane files.
fn owe(root: &std::path::Path, id: &str, task: &str) {
    let lane = common_of(root).join("l7r-lane");
    let append = |file: &str, line: String| {
        let path = lane.join(file);
        let was = std::fs::read_to_string(&path).unwrap_or_default();
        put(&path, &format!("{was}{line}\n"));
    };
    append("repairs.jsonl", format!("{{\"utc\": \"2026-12-02T05:28:21Z\", \"repair\": \"{id}\", \"feature\": \"9001-x\", \"tasks\": [\"{task}\"], \"kind\": \"fix\", \"ejected\": [\"0123456789abcdef0123456789abcdef0123456{}\"], \"batch\": \"lane-1\", \"why\": \"red\", \"units\": [\"rust/gate lint\"], \"attempt\": \"/c/.git/l7r-lane/attempts/lane-1-1.log\"}}", &id[1..]));
    append("lane.jsonl", format!("{{\"utc\": \"2026-12-02T05:28:21Z\", \"event\": \"eject\", \"batch\": \"lane-1\", \"change\": \"0123456789abcdef0123456789abcdef0123456{}\", \"repair\": \"{id}\", \"why\": \"red\"}}", &id[1..]));
}

#[test]
fn a_lane_repair_owed_gets_the_next_tree_and_an_ordinary_handout_yields_to_it() {
    // RED FIRST (470 T28; r129, lane-84, 2026-12-02): the repair was refused at 6.33 and 6.05 GiB as an ordinary task, while five
    // ordinary builders held the memory and nothing held their next handouts back for it
    let (dir, root) = layout_world("pool-memuse-lane");
    let mut e = env(&dir);
    at_peak(&e.proc, &root);
    e.cap = 4;
    put(&e.cgroup.join("memory.max"), &format!("{}\n", 10 * GIB));
    // 5 GiB in use: under the 7.00 GiB line, but less than a compile's 2.54 GiB below it
    put(
        &e.cgroup.join("memory.stat"),
        &format!("anon {}\nkernel 0\n", 5 * GIB),
    );
    // no repair owed: handed out as ever
    let plain = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(plain.code, 0, "{}", plain.stderr);
    // the lane's repair of T02 owed, no tree holding it: an ordinary handout yields, the repair named
    owe(&root, "r1", "T02");
    let ordinary = run(&words(&["take", "T03", "9001-x"]), &root, &e);
    assert_eq!(ordinary.code, 2);
    assert_eq!(ordinary.stderr, "builder-tree: refused - no tree handed out: the lane's owed repair 9001 T02 (repair r1) holds no tree yet, and memory in use is 5.00 of 10.00 GiB (anon + kernel, this container's own - no fresh sample of the containers' shared cap), less than a compile's 2.54 GiB under the line of 0.7 of the cap less 0.00 GiB held for the lane gate's and tier's peaks (7.00 GiB): the next tree is the lane's (470 T28: r129 waited past the line on 2026-12-02 while five ordinary builders held the memory)\nbuilder-tree: brief the repair first (make builder-next prints its command), or ask again once it holds its tree or a running compile ends\n");
    // the repair's own handout goes ahead
    let repair = run(&words(&["take", "T02", "9001-x"]), &root, &e);
    assert_eq!(repair.code, 0, "{}", repair.stderr);
    // held, it is owed no more room: the ordinary handout goes ahead
    let after = run(&words(&["take", "T03", "9001-x"]), &root, &e);
    assert_eq!(after.code, 0, "{}", after.stderr);
    // past the line a repair still waits - the line is memguard's - and is told ordinary handouts yield to it meanwhile
    owe(&root, "r2", "T04");
    put(
        &e.cgroup.join("memory.stat"),
        &format!("anon {}\nkernel 0\n", 8 * GIB),
    );
    let waits = run(&words(&["take", "T04", "9001-x"]), &root, &e);
    assert_eq!(waits.code, 2);
    assert!(
        waits.stderr.starts_with("builder-tree: refused - no tree handed out: memory in use is 8.00 of 10.00 GiB")
            && waits.stderr.ends_with("builder-tree: this is the lane's repair 9001 T04 (repair r2): an ordinary handout yields to it from 4.46 GiB in use meanwhile, so the room a running compile frees is its (470 T28)\n"),
        "{}",
        waits.stderr
    );
    // each refusal a line of the pool's log, its why said (470 T32): the ordinary handout's yield, then the repair's past the line
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    let whys: Vec<String> = log
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .filter(|l| l["event"] == "memory-refused")
        .map(|l| {
            format!(
                "{} {}",
                l["detail"].as_str().unwrap(),
                l["why"].as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(whys, ["9001 T03 yield", "9001 T04 line"]);
}

#[test]
fn an_arbiter_tooling_fix_s_handout_yields_to_no_owed_repair() {
    // RED FIRST (477 T230; 477 T229, 2026-12-08): the fix of ask:lane-ejects-develop-ticks was refused for "the lane's owed repair
    // 484 T37 (r394); 477 T199 (r399); 477 T211 (r401) holds no tree yet" - the repairs that fix answers
    let (dir, root) = layout_world("pool-memuse-arbiter");
    let mut e = env(&dir);
    at_peak(&e.proc, &root);
    e.cap = 4;
    put(&e.cgroup.join("memory.max"), &format!("{}\n", 10 * GIB));
    put(
        &e.cgroup.join("memory.stat"),
        &format!("anon {}\nkernel 0\n", 5 * GIB),
    );
    owe(&root, "r1", "T02");
    let tasks = root.join("specs/9001-x/tasks.md");
    let was = std::fs::read_to_string(&tasks).unwrap_or_default();
    put(
        &tasks,
        &format!("{was}\n- [ ] T05 [ask:lane-z-stuck] the fix the ruling asks\n"),
    );
    put(
        &root.join("specs/477-lane/arbiter.jsonl"),
        "{\"trigger\": \"ask:lane-z-stuck\", \"fix\": \"open\", \"tooling_fix\": \"a.rs\"}\n",
    );
    let fix = run(&words(&["take", "T05", "9001-x"]), &root, &e);
    assert_eq!(fix.code, 0, "{}", fix.stderr);
    // an ordinary handout still yields
    let ordinary = run(&words(&["take", "T03", "9001-x"]), &root, &e);
    assert_eq!(ordinary.code, 2, "{}", ordinary.stderr);
}

/// A memory refusal on the pool's log with its reading (470 T32): r129's two refusals at 6.33 and 6.05 GiB (2026-12-02 about 05:35Z)
/// left no line there nor in `l7r-events`, so no tool could count the handouts held; a handout the reading lets through writes none.
#[test]
fn a_memory_refusal_is_a_line_of_the_pool_s_log_with_its_reading() {
    let (dir, root) = layout_world("pool-memuse-log");
    let e = env(&dir);
    at_peak(&e.proc, &root);
    put(
        &e.cgroup.join("memory.stat"),
        &format!("anon {}\nkernel {}\n", 7 * GIB, GIB),
    );
    put(&e.cgroup.join("memory.max"), &format!("{}\n", 10 * GIB));
    let none = run(&words(&["take", "T02,T03", "9001-x"]), &root, &e);
    assert_eq!(none.code, 2);
    let log =
        std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap_or_default();
    let lines: Vec<serde_json::Value> = log
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .filter(|l: &serde_json::Value| l["event"] == "memory-refused")
        .collect();
    assert_eq!(
        lines,
        [serde_json::json!({
            "utc": "2026-11-26T12:00:00Z", "event": "memory-refused", "detail": "9001 T02,T03", "why": "line", "builders": 3,
            "mem_use": {"used": 8 * GIB, "max": 10 * GIB, "from": "own", "line": 7 * GIB, "reserve": 0}
        })]
    );
    // under the line: handed out, no further refusal logged
    put(&e.cgroup.join("memory.stat"), &format!("anon {GIB}\n"));
    let took = run(&words(&["take", "T02,T03", "9001-x"]), &root, &e);
    assert_eq!(took.code, 0, "{}", took.stderr);
    let after = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert_eq!(after.matches("memory-refused").count(), 1);
}

/// THE TIER'S AND THE LANE GATE'S PEAK RESERVED (470 T38): at 2026-12-02 about 09:43 laptop time memguard killed the tier runner at
/// 9.0 GB in use with five builders, the gate and the tier running, the 0.6 line held - trees handed out while the two sat idle (the
/// figures here at 470 T69's 0.7).
#[test]
fn the_idle_tier_s_and_gate_s_peaks_are_held_under_the_line() {
    // RED FIRST: 6 GiB in use, under 0.7 of 10 GiB, was handed out with neither runner holding its peak
    let (dir, root) = layout_world("pool-memuse-reserve");
    let e = env(&dir);
    std::fs::create_dir_all(&e.proc).unwrap();
    put(
        &e.cgroup.join("memory.stat"),
        &format!("anon {}\nkernel 0\n", 6 * GIB),
    );
    put(&e.cgroup.join("memory.max"), &format!("{}\n", 10 * GIB));
    let idle = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(idle.code, 2, "{}", idle.stderr);
    assert!(
        idle.stderr.contains("memory in use is 6.00 of 10.00 GiB")
            && idle.stderr.contains("past the line of 0.7 of the cap less 1.81 GiB held for the lane gate's and tier's peaks (5.19 GiB)"),
        "{}",
        idle.stderr
    );
    // the two runners at their peaks, their use already in the reading: the line is 0.7 of the cap again, handed out
    at_peak(&e.proc, &root);
    let busy = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(busy.code, 0, "{}", busy.stderr);
}

/// THE LINE RECALIBRATED AFTER 470 T48 (470 T69): with both runners idle the 0.6 line, 4.19 GiB, refused a third builder at 4.76 GiB
/// in use (2026-12-02), while no post-T48 sample read 8 GiB; at 0.7 the line is 5.19 GiB, and a reading past it is still refused.
#[test]
fn a_third_builder_at_4_76_gib_with_both_runners_idle_is_handed_out() {
    // RED FIRST: at REFUSE_FRAC 0.6 this handout was refused, past the line of 4.19 GiB
    let (dir, root) = layout_world("pool-memuse-t69");
    let e = env(&dir);
    std::fs::create_dir_all(&e.proc).unwrap();
    put(&e.cgroup.join("memory.max"), &format!("{}\n", 10 * GIB));
    let stat = |mib: u64| {
        put(
            &e.cgroup.join("memory.stat"),
            &format!("anon {}\nkernel 0\n", mib << 20),
        );
    };
    stat(4874); // 4.76 GiB
    let third = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(third.code, 0, "{}", third.stderr);
    stat(5376); // 5.25 GiB
    let past = run(&words(&["take", "T02", "9001-x"]), &root, &e);
    assert_eq!(past.code, 2, "{}", past.stderr);
    assert!(past.stderr.contains("past the line of 0.7 of the cap less 1.81 GiB held for the lane gate's and tier's peaks (5.19 GiB)"), "{}", past.stderr);
}

/// A MEASUREMENT'S SMALL SHARE PAST THE LINE (470 T47): 470 T45's brief was refused at 3.32 GiB in use, under T38's line of 3.31, as
/// a builder's - though a measurement compiles nothing at its handout. A warm tree passes up to `MEASURE_SHARE_GIB` past the line,
/// unwarmed and yielding to no lane repair; a cold one (its guard built) and a reading past the share are refused as any.
#[test]
fn a_measurement_takes_a_warm_tree_a_small_share_past_the_line_unwarmed() {
    let (dir, root) = layout_world("pool-memuse-measure");
    let mut e = env(&dir);
    at_peak(&e.proc, &root);
    e.cap = 2;
    put(&e.cgroup.join("memory.max"), &format!("{}\n", 10 * GIB));
    let stat = |gib: f64| {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a test's few GiB"
        )]
        let bytes = (gib * 1_073_741_824.0) as u64;
        put(
            &e.cgroup.join("memory.stat"),
            &format!("anon {bytes}\nkernel 0\n"),
        );
    };
    // a tree made and freed under the line: warm and free
    stat(1.0);
    let first = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(first.code, 0, "{}", first.stderr);
    assert_eq!(
        run(&words(&["release", "T01", "9001-x"]), &root, &e).code,
        0
    );
    // RED FIRST: 0.32 GiB past the 7.00 line, a builder's handout refused, the measurement's handed out unwarmed, a repair owed
    stat(7.32);
    owe(&root, "r1", "T09");
    let ordinary = run(&words(&["take", "T02", "9001-x"]), &root, &e);
    assert_eq!(ordinary.code, 2, "{}", ordinary.stderr);
    let measure = run(&words(&["take", "T03", "9001-x", "measurement"]), &root, &e);
    assert_eq!(measure.code, 0, "{}", measure.stderr);
    assert!(
        measure.stderr.contains("builder-tree: a measurement's handout stands on its share by the memory line: 7.32 GiB in use, the line 7.00 GiB, a measurement's share up to 1.00 GiB past it (470 T47) - it compiles nothing at its handout, so its tree is not pre-warmed\n")
            && !measure.stderr.contains("pre-warming"),
        "{}",
        measure.stderr
    );
    // no free tree: a cold one would build its guard, refused as any handout past the line
    let cold = run(&words(&["take", "T04", "9001-x", "measurement"]), &root, &e);
    assert_eq!(cold.code, 2, "{}", cold.stderr);
    assert!(cold.stderr.starts_with("builder-tree: refused - no tree handed out: memory in use is 7.32 of 10.00 GiB") && cold.stderr.ends_with("builder-tree: a measurement takes only a warm tree past the line: a cold one builds its guard (470 T47)\n"), "{}", cold.stderr);
    // past the share, refused too
    assert_eq!(
        run(&words(&["release", "T03", "9001-x"]), &root, &e).code,
        0
    );
    stat(8.01);
    let past = run(&words(&["take", "T05", "9001-x", "measurement"]), &root, &e);
    assert_eq!(past.code, 2, "{}", past.stderr);
    assert!(
        past.stderr.starts_with(
            "builder-tree: refused - no tree handed out: memory in use is 8.01 of 10.00 GiB"
        ),
        "{}",
        past.stderr
    );
}

/// A MEASUREMENT'S COLD TREE YIELDS IN THE BAND (lane-90's f140, 470 T52): between a compile's room under the line and the line,
/// with a lane repair owed, a measurement with no free tree was given a cold one - its guard built, a compile - where 470 T28's
/// code refused it; a warm tree still passes, yielding to no repair (470 T47).
#[test]
fn a_measurement_s_cold_tree_yields_to_an_owed_repair_under_the_line() {
    let (dir, root) = layout_world("pool-memuse-measure-band");
    let mut e = env(&dir);
    at_peak(&e.proc, &root);
    e.cap = 3;
    put(&e.cgroup.join("memory.max"), &format!("{}\n", 10 * GIB));
    let stat = |gib: u64| {
        put(
            &e.cgroup.join("memory.stat"),
            &format!("anon {}\nkernel 0\n", gib * GIB),
        );
    };
    // a tree made and freed under the yield point: warm and free
    stat(1);
    let first = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(first.code, 0, "{}", first.stderr);
    assert_eq!(
        run(&words(&["release", "T01", "9001-x"]), &root, &e).code,
        0
    );
    // 5 GiB in use: past the 4.46 yield point, under the 7.00 line, the lane's repair of T02 owed (not T09, which the fixture's tasks.md ticks: a landed repair is owed nothing)
    stat(5);
    // no repair owed yet: the measurement stands on its share, with nothing to yield to
    let alone = run(&words(&["take", "T03", "9001-x", "measurement"]), &root, &e);
    assert_eq!(alone.code, 0, "{}", alone.stderr);
    let freed = run(&words(&["release", "T03", "9001-x"]), &root, &e);
    assert_eq!(freed.code, 0, "{}", freed.stderr);
    owe(&root, "r1", "T02");
    // the warm tree passes on the share, yielding to no repair
    let warm = run(&words(&["take", "T03", "9001-x", "measurement"]), &root, &e);
    assert_eq!(warm.code, 0, "{}", warm.stderr);
    // RED FIRST: no free tree - a cold one would build its guard, so it yields as any handout
    let cold = run(&words(&["take", "T04", "9001-x", "measurement"]), &root, &e);
    assert_eq!(cold.code, 2, "{}", cold.stderr);
    assert!(cold.stderr.starts_with("builder-tree: refused - no tree handed out: the lane's owed repair 9001 T02 (repair r1) holds no tree yet, and memory in use is 5.00 of 10.00 GiB"), "{}", cold.stderr);
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(
        log.lines().any(|l| l.contains("\"memory-refused\"")
            && l.contains("9001 T04")
            && l.contains("\"yield\"")),
        "{log}"
    );
}

/// THE BAND WITH NO REPAIR OWED (470 T55): past the yield point and under the line, a measurement with no free tree is given a cold
/// one - nothing to yield to: the share refuses no cold tree there.
#[test]
fn a_measurement_s_cold_tree_is_made_under_the_line_with_no_repair_owed() {
    let (dir, root) = layout_world("pool-memuse-measure-cold");
    let mut e = env(&dir);
    at_peak(&e.proc, &root);
    e.cap = 3;
    put(&e.cgroup.join("memory.max"), &format!("{}\n", 10 * GIB));
    put(
        &e.cgroup.join("memory.stat"),
        &format!("anon {}\nkernel 0\n", 5 * GIB),
    );
    let cold = run(&words(&["take", "T01", "9001-x", "measurement"]), &root, &e);
    assert_eq!(cold.code, 0, "{}", cold.stderr);
    assert!(
        cold.stderr.contains("is NEW and held by 9001 T01: COLD")
            && !cold.stderr.contains("refused"),
        "{}",
        cold.stderr
    );
}

/// RED FIRST (468 T163): a lane repair the session holds (`make pool-hold TASKS=r<n>`) or set aside by a remembered `SCHED_OK` is no
/// repair owed, so no ordinary handout yields to it - on 2026-12-05 the room held for r224, which could not be worked until 468 T156's
/// tooling fix landed, refused every other tree and gave the coordinator no way to set it aside.
#[test]
fn an_ordinary_handout_yields_to_no_repair_the_session_holds() {
    let (dir, root) = layout_world("pool-memuse-held");
    let mut e = env(&dir);
    at_peak(&e.proc, &root);
    e.cap = 4;
    put(&e.cgroup.join("memory.max"), &format!("{}\n", 10 * GIB));
    put(
        &e.cgroup.join("memory.stat"),
        &format!("anon {}\nkernel 0\n", 5 * GIB),
    );
    owe(&root, "r1", "T02");
    let ordinary = run(&words(&["take", "T03", "9001-x"]), &root, &e);
    assert_eq!(ordinary.code, 2);
    put(
        &common_of(&root).join("pool-hold.json"),
        r#"{"tasks": [{"name": "r1", "reason": "waits on its tooling fix", "utc": "2026-12-05T05:00:00Z"}]}"#,
    );
    let after = run(&words(&["take", "T03", "9001-x"]), &root, &e);
    assert_eq!(after.code, 0, "{}", after.stderr);
}

#[test]
fn an_ordinary_handout_yields_to_a_fix_up_the_runner_holds_for_its_gate_s_end() {
    // 468 T155: a fix-up filed early is written `owed` moved and deferred, the lane's runner's to brief; the queue passes it over
    // as the runner's (468 T141), and the yield read it as no repair owed. Kept by 468 T219's fix-up (f268): the room is the
    // runner's brief's at its gate's end, else that brief is refused at the line and falls to the session. Once the runner gives
    // the fix-up back (its line written unmoved), the session's brief is yielded to as ever
    let (dir, root) = layout_world("pool-memuse-deferred");
    let mut e = env(&dir);
    at_peak(&e.proc, &root);
    e.cap = 4;
    put(&e.cgroup.join("memory.max"), &format!("{}\n", 10 * GIB));
    put(
        &e.cgroup.join("memory.stat"),
        &format!("anon {}\nkernel 0\n", 5 * GIB),
    );
    l7r_shared::tiers::set(
        &root,
        l7r_shared::tiers::LANE_DISPATCH,
        "runner",
        l7r_shared::tiers::By {
            why: "468 T155's test",
            who: "test",
            utc: "2026-12-05T01:40:00Z",
        },
    )
    .unwrap();
    owe(&root, "r1", "T02");
    let lane = common_of(&root).join("l7r-lane/lane.jsonl");
    let was = std::fs::read_to_string(&lane).unwrap();
    put(&lane, &format!("{was}{{\"utc\": \"2026-12-05T01:48:16Z\", \"event\": \"owed\", \"batch\": \"lane-1\", \"repair\": \"r1\", \"line\": \"lane: ...\", \"moved\": true, \"deferred\": true}}\n"));
    let given = std::fs::read_to_string(&lane).unwrap();
    put(&lane, &format!("{given}{{\"utc\": \"2026-12-05T02:20:00Z\", \"event\": \"owed\", \"batch\": \"lane-1\", \"repair\": \"r1\", \"line\": \"lane: r1's brief refused\"}}\n"));
    let ordinary = run(&words(&["take", "T03", "9001-x"]), &root, &e);
    assert_eq!(ordinary.code, 2, "{}", ordinary.stderr);
    assert!(
        ordinary.stderr.starts_with("builder-tree: refused - no tree handed out: the lane's owed repair 9001 T02 (repair r1) holds no tree yet"),
        "{}",
        ordinary.stderr
    );
    // the session's brief takes it; held, the ordinary handout goes ahead
    assert_eq!(run(&words(&["take", "T02", "9001-x"]), &root, &e).code, 0);
    let after = run(&words(&["take", "T03", "9001-x"]), &root, &e);
    assert_eq!(after.code, 0, "{}", after.stderr);
}

#[test]
fn the_runner_s_own_brief_yields_to_no_repair() {
    // 468 T219: the runner's own brief starts outside the builder count and yields to no repair, its own deferred fix-up or a
    // repair the session must brief; an ordinary handout still yields to both (468 T155, kept by the fix-up of f268)
    let (dir, root) = layout_world("pool-memuse-runner");
    let mut e = env(&dir);
    at_peak(&e.proc, &root);
    e.cap = 4;
    put(&e.cgroup.join("memory.max"), &format!("{}\n", 10 * GIB));
    put(
        &e.cgroup.join("memory.stat"),
        &format!("anon {}\nkernel 0\n", 5 * GIB),
    );
    l7r_shared::tiers::set(
        &root,
        l7r_shared::tiers::LANE_DISPATCH,
        "runner",
        l7r_shared::tiers::By {
            why: "468 T219's test",
            who: "test",
            utc: "2026-12-05T12:00:00Z",
        },
    )
    .unwrap();
    owe(&root, "r1", "T02");
    // the runner's to brief at its gate's end: moved and deferred, holding no tree
    let lane = common_of(&root).join("l7r-lane/lane.jsonl");
    let was = std::fs::read_to_string(&lane).unwrap();
    put(&lane, &format!("{was}{{\"utc\": \"2026-12-05T12:00:01Z\", \"event\": \"owed\", \"batch\": \"lane-1\", \"repair\": \"r1\", \"line\": \"lane: ...\", \"moved\": true, \"deferred\": true}}\n"));
    let ordinary = run(&words(&["take", "T03", "9001-x"]), &root, &e);
    assert_eq!(ordinary.code, 2, "{}", ordinary.stderr);
    assert!(
        ordinary
            .stderr
            .contains("the lane's owed repair 9001 T02 (repair r1) holds no tree yet"),
        "{}",
        ordinary.stderr
    );
    // a repair the session must brief is yielded to as well, but not by the runner's own brief
    owe(&root, "r2", "T04");
    let held = run(&words(&["take", "T05", "9001-x"]), &root, &e);
    assert_eq!(held.code, 2, "{}", held.stderr);
    assert!(held.stderr.contains("(repair r2)"), "{}", held.stderr);
    // 468 T232: a task of no owed repair, so only the mask lets the runner through (its own T02 passes as `mine` unmasked)
    let unmasked = run(&words(&["take", "T06", "9001-x"]), &root, &e);
    assert_eq!(unmasked.code, 2, "{}", unmasked.stderr);
    e.lane_agent = true;
    let runner = run(&words(&["take", "T06", "9001-x"]), &root, &e);
    assert_eq!(runner.code, 0, "{}", runner.stderr);
}
