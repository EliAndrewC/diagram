// 477 T489: `make builder-status` said "No builder of an open task reads as running" while the session's r497 builder (477 T440,
// b4, `a10d640d6a839a86a`, its transcript moving to 14:48Z) was at work at ~14:25Z, so the session briefed a second builder into
// b4 (`aff2dc5c473173f2f`, briefed 14:26:53Z). The probe named only builders whose task it read as in progress, and a repair's
// task (T440, ticked onto develop) was none. Red on the old code: 1 of 1 (2026-12-13).

use serde_json::json;

use super::super::idle::Blind;
use super::super::{idle_check, status};
use super::{append, own, world};

// Agent `id`'s own transcript, last written `ago` seconds before now.
fn aged(tr: &std::path::Path, id: &str, ago: u64) {
    let file = tr
        .with_extension("")
        .join(format!("subagents/agent-{id}.jsonl"));
    let at = std::time::SystemTime::now() - std::time::Duration::from_secs(ago);
    std::fs::File::options()
        .append(true)
        .open(file)
        .unwrap()
        .set_modified(at)
        .unwrap();
}

// A builder's first record: its brief's marker in its prompt, as a pool builder's dispatch carries it.
fn briefed(tr: &std::path::Path, id: &str, marker: &str) {
    own(
        tr,
        id,
        &json!({"isSidechain": true, "agentId": id, "type": "user",
                "message": {"role": "user", "content": format!("AGENT_PREFIX_OK: one more\n{marker}\nBlocks: none")}})
        .to_string(),
    );
}

// Today's shape: a builder whose task the probe reads as no open task in progress, its transcript moving 30 s ago - named live,
// with its tree, and the probe never says nothing runs; one silent past the bound, and an agent with no marker, are not named so.
#[test]
fn a_live_builder_of_no_task_in_progress_is_named_with_its_tree() {
    let (_dir, c, tr) = world("live-status", "no");
    l7r_base::env::set("SET_DOWN_ROOT", &c);
    l7r_base::env::set("L7R_IDLE_CHECK_SECS", "0");
    let input = json!({"transcript_path": tr.to_string_lossy(), "cwd": c.to_string_lossy(), "session_id": "s-live",
                       "background_tasks": []});
    let _ = idle_check(&input);
    append(&tr, r#"{"toolUseResult": {"agentId": "ab4"}}"#);
    briefed(
        &tr,
        "ab4",
        "BUILDER-BRIEF 477 T440 KIND=fix JOBS=1 TREE=/w/b4",
    );
    aged(&tr, "ab4", 30);
    briefed(
        &tr,
        "aold",
        "BUILDER-BRIEF 477 T9 KIND=fix JOBS=1 TREE=/w/b2",
    );
    aged(&tr, "aold", 2_000);
    own(
        &tr,
        "anomark",
        r#"{"type":"user","message":{"content":"a review"}}"#,
    );
    let said = status(&input, &Blind);
    assert!(
        said.contains("- ab4 477 T440: live in /w/b4, its transcript moved 3"),
        "{said}"
    );
    assert!(
        !said.contains("aold") && !said.contains("anomark"),
        "{said}"
    );
    assert!(!said.contains("No builder"), "{said}");
    l7r_base::env::unset("L7R_IDLE_CHECK_SECS");
    l7r_base::env::unset("SET_DOWN_ROOT");
}

// 494 T46: at 01:08Z on 2026-12-19 the coordinator's Stop was refused ("feature 496 has 23 open task(s) and nothing is running")
// on the start a runner's builder of 496 T01 made in its pool tree, while five runner builders held trees. A builder the runner
// launched into a held tree counts as running while its process lives; one ended, or one whose tree was given back, does not.
#[test]
fn a_builder_the_lane_s_runner_started_counts_as_running_while_it_lives() {
    use l7r_base::builder_pool::{self, Tree};
    let (_dir, c, tr) = world("runner-builder", "no");
    let common = super::common(&c);
    let proc = common.join("proc");
    l7r_base::env::set("SET_DOWN_PROC", &proc);
    let pool = |tasks: &[&str]| {
        let mut trees = builder_pool::read_all(&common);
        trees.retain(|t| t.tree != std::path::Path::new("/w/b2"));
        trees.push(Tree {
            tree: "/w/b2".into(),
            feature: "496".to_owned(),
            tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
            since: "2026-12-19T01:00:00Z".to_owned(),
        });
        builder_pool::write(&common, &trees).unwrap();
    };
    let idle = |listed_idle: bool| {
        super::verdict(&c, &tr.to_string_lossy(), listed_idle)
            .unwrap()
            .is_some_and(|t| t.contains("nothing is running"))
    };
    pool(&["T01"]);
    let record = l7r_lane::lane_wake::launched::path(&common);
    std::fs::create_dir_all(record.parent().unwrap()).unwrap();
    let launch = json!({"utc": "2026-12-19T01:00:05Z", "tree": "/w/b2", "pid": 41, "marker": "run-496-T01", "agent_log": "/a/41.log"});
    std::fs::write(&record, format!("{launch}\n")).unwrap();
    // its process gone: nothing runs
    assert!(idle(true) && idle(false));
    let at = proc.join("41");
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("stat"), "41 (claude) S 1 0").unwrap();
    let mark = format!("{}=run-496-T01\0", l7r_lane::lane_wake::agent::ENV);
    std::fs::write(at.join("environ"), mark).unwrap();
    // alive: running, the harness's own list of the session's work empty or not given
    assert!(!idle(true) && !idle(false));
    // its tree given back, its process not yet gone: it works nothing
    pool(&[]);
    assert!(idle(true));
    l7r_base::env::unset("SET_DOWN_PROC");
}
