// 477 T554: A TREE ITS BUILDER STILL WORKS IN IS NOT FREED BY HAND, AND ONE FREED SO IS HELD AGAIN BY ITS TASKS PAST THE GATES. At
// 05:31Z on 2026-12-15 `make builder-tree-release` freed 486 T17's b4 while its runner resume worked there; its CLEAR hand-in was
// refused (no pool tree held) and re-holding was refused by the memory and builder-count gates. Red on the old code: 3 of 3
// (2026-12-15) - the release passed a process in the tree and a running brief naming it, and the re-hold was refused.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};

use super::{common_of, env, layout_world, pool_of, words};
use crate::builder_tree::run;

// Process `pid` named `name` under `proc`, standing in `cwd`, its parent `parent`.
fn process(proc: &Path, pid: u32, name: &str, cwd: &Path, parent: u32) {
    let dir = proc.join(pid.to_string());
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("comm"), format!("{name}\n")).unwrap();
    std::fs::write(
        dir.join("stat"),
        format!("{pid} ({name}) S {parent} {pid} {pid} 0 -1\n"),
    )
    .unwrap();
    let _ = std::fs::remove_file(dir.join("cwd"));
    std::os::unix::fs::symlink(cwd, dir.join("cwd")).unwrap();
}

#[test]
fn a_hand_release_is_refused_while_a_process_stands_in_the_tree() {
    let (dir, root) = layout_world("pool-occupied");
    let mut e = env(&dir);
    let r = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let b1 = dir.join("repo/.worktrees/b1");
    // a process elsewhere is none of its
    process(&e.proc, 900, "bash", &root, 1);
    process(&e.proc, 901, "claude", &b1.join("rust"), 1);
    let refused = run(&words(&["release", "T01", "9001-x"]), &root, &e);
    assert_eq!(refused.code, 2, "{}", refused.stdout);
    assert!(refused.stderr.starts_with(&format!("builder-tree: refused - {} is held by 9001 T01 and its builder reads as at work there: 1 process(es) stand in it (pid 901 claude)", b1.display())), "{}", refused.stderr);
    assert!(
        refused.stderr.contains(
            "make builder-tree-release T=T01 F=9001 RELEASE_OK=\"<why, two words or more>\""
        ),
        "{}",
        refused.stderr
    );
    assert_eq!(
        pool_of(&root)
            .iter()
            .find(|t| t.tree == b1)
            .unwrap()
            .holder(),
        "9001 T01"
    );
    // a landing's release is never held to it
    // the asker standing in the tree is its own builder: freed
    process(&e.proc, std::process::id(), "l7r-gate", &b1, 901);
    let own = run(&words(&["release", "T01", "9001-x"]), &root, &e);
    assert_eq!(own.code, 0, "{}", own.stderr);
    std::fs::remove_dir_all(e.proc.join(std::process::id().to_string())).unwrap();
    // held again, more than three in it: named three and counted; a one-word reason is none, two pass it, said
    let r = run(&words(&["take", "T02", "9001-x"]), &root, &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    for pid in 902..905 {
        process(&e.proc, pid, "cargo", &b1, 901);
    }
    let many = run(&words(&["release", "T02", "9001-x"]), &root, &e);
    assert!(
        many.stderr.contains(
            "4 process(es) stand in it (pid 901 claude, pid 902 cargo, pid 903 cargo and 1 more)"
        ),
        "{}",
        many.stderr
    );
    e.release_ok = "gone".to_owned();
    assert_eq!(
        run(&words(&["release", "T02", "9001-x"]), &root, &e).code,
        2
    );
    e.release_ok = "its builder ended unreported".to_owned();
    let passed = run(&words(&["release", "T02", "9001-x"]), &root, &e);
    assert_eq!(passed.code, 0, "{}", passed.stderr);
    assert!(passed.stderr.contains("released on RELEASE_OK: its builder ended unreported (its builder read as at work: 4 process(es)"), "{}", passed.stderr);
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(
        log.lines()
            .last()
            .unwrap()
            .contains("\"event\":\"hand-release\""),
        "{log}"
    );
    // the landing's release frees a tree in use, as ever
    e.release_ok.clear();
    let r = run(&words(&["take", "T03", "9001-x"]), &root, &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let landed = run(&words(&["landed", "9001", "T03"]), &root, &e);
    assert!(
        landed.stdout.contains("is free (9001 T03 released)"),
        "{}",
        landed.stdout
    );
}

#[test]
fn a_hand_release_is_refused_while_a_running_agent_s_brief_names_the_tree() {
    let (dir, root) = layout_world("pool-occupied-brief");
    let mut e = env(&dir);
    let r = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let b1 = dir.join("repo/.worktrees/b1");
    let project = e.config.join("projects/-diagram");
    put(
        &project,
        "s1.jsonl",
        "{\"toolUseResult\": {\"agentId\": \"a1\"}}\n",
    );
    let first = serde_json::json!({"type": "user", "message": {"content": format!("BUILDER-BRIEF 9001 T01 KIND=fix JOBS=1 TREE={}", b1.display())}});
    put(
        &project,
        "s1/subagents/agent-a1.jsonl",
        &format!("{first}\n"),
    );
    // no session asked: no brief read
    e.session = "s9".to_owned();
    let other = run(&words(&["release", "T01", "9001-x"]), &root, &e);
    assert_eq!(other.code, 0, "{}", other.stderr);
    let r = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    e.session = "s1".to_owned();
    let refused = run(&words(&["release", "T01", "9001-x"]), &root, &e);
    assert_eq!(refused.code, 2, "{}", refused.stdout);
    assert!(
        refused
            .stderr
            .contains("reads as at work there: a running agent's brief of this session names it."),
        "{}",
        refused.stderr
    );
    // both said together
    let proc = e.proc.clone();
    std::fs::create_dir_all(proc.join("950")).unwrap();
    std::os::unix::fs::symlink(&b1, proc.join("950/cwd")).unwrap();
    let both = run(&words(&["release", "T01", "9001-x"]), &root, &e);
    assert!(both.stderr.contains("1 process(es) stand in it (pid 950); a running agent's brief of this session names it."), "{}", both.stderr);
}

#[test]
fn a_tree_freed_by_hand_with_its_work_in_it_is_held_again_by_its_tasks_past_the_gates() {
    let (dir, root) = layout_world("pool-rehold");
    let mut e = env(&dir);
    e.cap = 3;
    for t in ["T01", "T02"] {
        let r = run(&words(&["take", t, "9001-x"]), &root, &e);
        assert_eq!(r.code, 0, "{}", r.stderr);
    }
    let b1 = dir.join("repo/.worktrees/b1");
    put(&b1, "scripts/work.py", "x = 1\n");
    let head = git(&b1, &["rev-parse", "HEAD"]);
    let freed = run(&words(&["release", "T01", "9001-x"]), &root, &e);
    assert_eq!(freed.code, 0, "{}", freed.stderr);
    // the count stepped to one and the memory past its line: a new task is refused, T01 held again
    e.builders = 1;
    let gib = 1u64 << 30;
    put(
        &e.cgroup,
        "memory.stat",
        &format!("anon {}\nkernel {}\n", 9 * gib, gib / 2),
    );
    put(&e.cgroup, "memory.max", &format!("{}\n", 10 * gib));
    assert_eq!(run(&words(&["take", "T03", "9001-x"]), &root, &e).code, 2);
    let again = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert_eq!(again.stdout, format!("{}\n", b1.display()));
    assert!(
        again
            .stderr
            .contains("is held again by 9001 T01, as its hand release left it"),
        "{}",
        again.stderr
    );
    assert_eq!(git(&b1, &["rev-parse", "HEAD"]), head);
    assert_eq!(
        std::fs::read_to_string(b1.join("scripts/work.py")).unwrap(),
        "x = 1\n"
    );
    assert_eq!(
        pool_of(&root)
            .iter()
            .find(|t| t.tree == b1)
            .unwrap()
            .holder(),
        "9001 T01"
    );
    // freed by hand again but clean: the ordinary handout's gates hold
    git(&b1, &["checkout", "-q", "--", "."]);
    std::fs::remove_file(b1.join("scripts/work.py")).unwrap();
    assert_eq!(
        run(&words(&["release", "T01", "9001-x"]), &root, &e).code,
        0
    );
    assert_eq!(run(&words(&["take", "T01", "9001-x"]), &root, &e).code, 2);
    // a hold started at develop: its own base ref put back with its start
    put(&b1, "scripts/work.py", "x = 2\n");
    let log = common_of(&root).join("builder-pool.log");
    let was = std::fs::read_to_string(&log).unwrap();
    let line = serde_json::json!({"utc": "2026-11-26T12:00:00Z", "event": "hand-release", "tree": b1,
        "detail": "9001 T01", "start": "develop", "base": head});
    std::fs::write(&log, format!("{was}{line}\n")).unwrap();
    let based = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert!(
        based.stderr.contains("its start develop restored"),
        "{}",
        based.stderr
    );
    assert_eq!(git(&root, &["rev-parse", "refs/l7r/base/9001-T01"]), head);
    let started = l7r_base::builder_pool::started(&common_of(&root), &b1).unwrap();
    assert_eq!(
        (started.start.as_str(), started.base.as_str()),
        ("develop", head.as_str())
    );
    // a hand release that recorded no start: held again, its start said unrecorded
    git(&b1, &["checkout", "-q", "--", "."]);
    let _ = std::fs::remove_file(b1.join("scripts/work.py"));
    assert_eq!(
        run(&words(&["release", "T01", "9001-x"]), &root, &e).code,
        0
    );
    put(&b1, "scripts/work.py", "x = 3\n");
    let was = std::fs::read_to_string(&log).unwrap();
    let line = serde_json::json!({"utc": "2026-11-26T12:00:00Z", "event": "hand-release", "tree": b1,
        "detail": "9001 T01"});
    std::fs::write(&log, format!("{was}{line}\n")).unwrap();
    let bare = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert!(
        bare.stderr.contains("its start unrecorded, none restored"),
        "{}",
        bare.stderr
    );
}

// A brief names a tree by its path alone: `b1` followed by an end, a space or a slash is named, `b10`, `b1-x` or `b1_x` is a longer
// tree's name, not it.
#[test]
fn a_brief_names_a_tree_by_its_whole_path() {
    use crate::builder_tree::occupied::named;
    let tree = Path::new("/w/b1");
    let briefs = |b: &[&str]| b.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert!(named(&briefs(&["TREE=/w/b1"]), tree));
    assert!(named(&briefs(&["cd /w/b1 && make"]), tree));
    assert!(named(&briefs(&["/w/b10 then /w/b1/rust"]), tree));
    assert!(!named(&briefs(&["/w/b10", "/w/b1-x", "/w/b1_x"]), tree));
    assert!(!named(&[], tree));
}

// 494 T76: a tree's own pre-warm, and the compile under it, is no builder at work - the hand release frees the tree, and a clean tree
// so freed is no hold to put back - while a builder's process beside it still refuses; and it still stands in the tree (`cwd_in`),
// which dropping one from disk waits for.
#[test]
fn a_tree_s_pre_warm_is_no_builder_at_work_in_it() {
    use crate::builder_tree::occupied::{builders, cwd_in};
    let (dir, root) = layout_world("pool-occupied-prewarm");
    let e = env(&dir);
    let take = || run(&words(&["take", "T01", "9001-x"]), &root, &e);
    let release = || run(&words(&["release", "T01", "9001-x"]), &root, &e);
    assert_eq!(take().code, 0);
    let b1 = dir.join("repo/.worktrees/b1");
    process(&e.proc, 900, "l7r-rust", &b1, 1);
    let line = "/cache/l7r-rust\0prewarm\0--since\0abc123\0";
    std::fs::write(e.proc.join("900/cmdline"), line).unwrap();
    process(&e.proc, 901, "rustc", &b1.join("rust"), 900);
    // a shell whose one argument only speaks of a pre-warm is a builder's
    process(&e.proc, 902, "bash", &b1, 1);
    std::fs::write(
        e.proc.join("902/cmdline"),
        "bash\0-c\0rust prewarm --since x\0",
    )
    .unwrap();
    assert_eq!(builders(&e.proc, &b1), [(902, "bash".to_owned())]);
    let no = release();
    assert!(
        no.stderr
            .contains("1 process(es) stand in it (pid 902 bash)"),
        "{}",
        no.stderr
    );
    std::fs::remove_dir_all(e.proc.join("902")).unwrap();
    assert!(cwd_in(&e.proc, &b1) && builders(&e.proc, &b1).is_empty());
    let freed = release();
    assert_eq!(freed.code, 0, "{}", freed.stderr);
    let again = take();
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert!(
        !again.stderr.contains("is held again by"),
        "{}",
        again.stderr
    );
}
