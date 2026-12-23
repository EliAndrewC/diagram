// 477 T489: A HAND BRIEF INTO A TREE WHOSE HOLDER IS ALIVE IS REFUSED. At 14:26:53Z on 2026-12-13 the session briefed repair r497
// (477 T440) into b4 a second time while its first builder (`a10d640d6a839a86a`, briefed 14:01:04Z) still wrote its transcript, to
// 14:48Z; `make builder-status` had said nothing was live. Red on the old code: 1 of 1 (2026-12-13), the second brief passed.

use std::time::{Duration, SystemTime};

use l7r_lane::builder_brief::parse;

use super::{env, run, words, world};

// The session's agent `id` briefed by `block`'s marker, its transcript last moved `ago` seconds before now.
fn agent(config: &std::path::Path, id: &str, block: &str, ago: u64) {
    let dir = config.join("projects/-diagram/s1/subagents");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("agent-{id}.jsonl"));
    let first = serde_json::json!({"type": "user", "message": {"content": block}});
    std::fs::write(&file, format!("{first}\n")).unwrap();
    let at = SystemTime::now() - Duration::from_secs(ago);
    std::fs::File::options()
        .append(true)
        .open(file)
        .unwrap()
        .set_modified(at)
        .unwrap();
}

// The first brief takes the tree; its builder at work 30 s ago, a second brief of the same task is refused naming it, with the
// tree still held; its escape passes it, said; a builder silent past the bound, another session's or the runner's brief is no hold.
// Asserts BUILDER_BRIEF_FROM_TOOLING.one_builder_a_tree.
#[test]
fn a_second_brief_into_a_tree_a_live_builder_holds_is_refused() {
    let (dir, root) = world("brief-alive");
    let mut e = env(&dir);
    e.session = "s1".to_owned();
    let brief = |e: &crate::builder_tree::Env| run(&words(&["T01", "9001", "fix"]), &root, e, "");
    let first = brief(&e);
    assert_eq!(first.code, 0, "{}", first.stderr);
    let tree = parse(&first.stdout).unwrap().tree;
    agent(&e.config, "a10d", &first.stdout, 30);
    let second = brief(&e);
    assert_eq!(
        (second.code, second.stdout.as_str()),
        (2, ""),
        "{}",
        second.stdout
    );
    let said = format!("builder-brief: refused - {} is held for 9001 T01 by a live builder of this session, a10d (its transcript moved 3", tree.display());
    assert!(second.stderr.starts_with(&said), "{}", second.stderr);
    assert!(
        second
            .stderr
            .contains("HOLDER_OK=\"<why, two words or more>\""),
        "{}",
        second.stderr
    );
    // a ground of one word is none; two pass it, said
    e.holder_ok = "gone".to_owned();
    assert_eq!(brief(&e).code, 2);
    e.holder_ok = "its builder ended unreported".to_owned();
    let past = brief(&e);
    assert_eq!(past.code, 0, "{}", past.stderr);
    assert!(
        past.stderr
            .contains("briefed again on HOLDER_OK: its builder ended unreported"),
        "{}",
        past.stderr
    );
    e.holder_ok.clear();
    // another session's builders are not this one's; the runner's brief is the runner's (477 T484's side)
    e.session = "s2".to_owned();
    assert_eq!(brief(&e).code, 0);
    e.session = "s1".to_owned();
    e.lane_agent = true;
    assert!(!brief(&e).stderr.contains("a live builder of this session"));
    e.lane_agent = false;
    // silent past the bound: gone
    agent(&e.config, "a10d", &first.stdout, 2_000);
    assert_eq!(brief(&e).code, 0);
}
