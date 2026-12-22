// Which tasks a light builder takes (497 T07): by the line's tags alone, and never one turned back.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::{held, line, Lights};
use crate::handout::idle::{DISPATCHED, ENDED, TREE};
use l7r_base::builder_pool::Tree;
use l7r_base::tempdir::TempDir;

fn ids(tasks: &[&str]) -> Vec<String> {
    tasks.iter().map(|t| (*t).to_owned()).collect()
}

#[test]
fn a_line_is_light_by_its_tags_and_never_by_its_prose() {
    assert!(line("- [ ] T1 [kind: docs/tooling] reword the guide"));
    assert!(line(
        "- [ ] T2 [procedure: process-decision-conversion] convert `X`"
    ));
    // 501 T23: a measurement, its kind tag the follow-up's, compiles nothing itself
    assert!(line(
        "- [ ] T7 [measurement] [kind: speed/tooling] the slot waits a day"
    ));
    assert!(line(
        "- [ ] T8 [kind: local/tooling] measure which tier runs hold the crate"
    ));
    for heavy in [
        "- [ ] T3 [kind: mechanism/tooling] a guard",
        "- [ ] T4 docs only, no Rust code",
        "- [ ] T5 [procedure: verdict-apply] apply it",
        "- [ ] T6 [kind: nonsense] docs",
        "- [ ] T9 [kind: local/tooling] a check names a [measurement] tag",
    ] {
        assert!(!line(heavy), "{heavy}");
    }
}

#[test]
fn a_bundle_is_light_where_every_task_is_and_none_was_turned_back() {
    l7r_base::env::set("L7R_BUILDERS_LIGHT", "2");
    let dir = TempDir::new("queue-light");
    let common = dir.join(".git");
    let spec = dir.join("specs/497-x");
    std::fs::create_dir_all(&common).unwrap();
    std::fs::create_dir_all(&spec).unwrap();
    std::fs::write(
        spec.join("tasks.md"),
        "# Tasks\n\n- [ ] T1 [kind: docs/tooling] a\n- [ ] T2 [kind: docs/tooling] b\n- [ ] T3 [kind: local/tooling] c\n",
    )
    .unwrap();
    let read = || Lights::new(dir.path(), &common);
    assert!(read().takes("497", &ids(&["T1", "T2"])));
    // at a light count of 0 no task is light
    l7r_base::env::set("L7R_BUILDERS_LIGHT", "0");
    assert!(!read().takes("497", &ids(&["T1", "T2"])));
    l7r_base::env::set("L7R_BUILDERS_LIGHT", "2");
    assert!(!read().takes("497", &ids(&["T1", "T3"])));
    assert!(!read().takes("497", &ids(&["T9"])));
    assert!(!read().takes("498", &ids(&["T1"])));
    assert!(!read().takes("497", &[]));
    // a repair spanning features names each task with its feature's key, and is light as a bundle is
    assert!(read().takes("main", &ids(&["497:T1", "497:T2"])));
    assert!(!read().takes("main", &ids(&["497:T1", "497:T3"])));
    assert!(!read().takes("497", &ids(&["498:T1"])));
    std::fs::write(
        common.join(l7r_base::names::POOL_LOG),
        "{\"event\": \"light-back\", \"feature\": \"497\", \"tasks\": [\"T2\"]}\n",
    )
    .unwrap();
    assert!(read().takes("497", &ids(&["T1"])));
    assert!(!read().takes("497", &ids(&["T2"])));
}

// 497 T09: the conversion's tag alone is a conversion, in a bundle or a repair's name of another feature too, at a count of 0.
#[test]
fn a_conversion_is_told_by_its_procedure_tag_at_any_count() {
    let dir = l7r_base::tempdir::TempDir::new("queue-light-converts");
    let spec = dir.path().join("specs/9001-x");
    std::fs::create_dir_all(&spec).unwrap();
    std::fs::write(spec.join("tasks.md"), "# Tasks\n\n- [ ] T01 [kind: docs/tooling] a guide\n- [ ] T02 [kind: docs/tooling] [procedure: process-decision-conversion] convert `X`\n- [ ] T03 [procedure: close-out] the close-out of 9001 T02\n").unwrap();
    let lights = Lights::at(dir.path(), dir.path(), 0);
    let asks = |key: &str, t: &[&str]| {
        let t: Vec<String> = t.iter().map(|t| (*t).to_owned()).collect();
        lights.converts(key, &t)
    };
    assert!(asks("9001", &["T01", "T02"]) && asks("main", &["9001:T02"]));
    assert!(!asks("9001", &["T01"]) && !asks("9001", &["T09"]));
    // 500 T62: its close-out too
    assert!(asks("9001", &["T03"]));
}

// A task filed onto `staging` alone, its feature's directory in no tree yet, is read there.
#[test]
fn a_task_staging_alone_holds_is_read_there() {
    let dir = TempDir::new("queue-light-staged");
    let spec = dir.join("specs/497-x");
    std::fs::create_dir_all(&spec).unwrap();
    std::fs::write(spec.join("tasks.md"), "- [ ] T1 [kind: docs/tooling] a\n").unwrap();
    let git = |args: &[&str]| {
        let ran = l7r_base::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(dir.path())
                .args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args(args),
        )
        .unwrap();
        assert!(ran.status.success(), "{args:?}");
    };
    git(&["init", "-q"]);
    git(&["add", "-A"]);
    git(&["commit", "-qm", "filed onto staging"]);
    git(&["update-ref", super::STAGING, "HEAD"]);
    std::fs::remove_dir_all(&spec).unwrap();
    let lights = Lights::at(dir.path(), &dir.join(".git"), 1);
    assert!(lights.takes("497", &ids(&["T1"])));
    assert!(!lights.takes("497", &ids(&["T2"])));
}

// A light tree whose builder ended with its work kept there (477 T698) is no light builder at work.
#[test]
fn a_held_idle_light_tree_is_no_place_of_the_light_count() {
    let dir = TempDir::new("queue-light-idle");
    let common = dir.join(".git");
    let lane = l7r_base::names::lane_dir(&common).join(l7r_base::names::LANE_LOG);
    std::fs::create_dir_all(lane.parent().unwrap()).unwrap();
    let tree = |name: &str, task: &str| Tree {
        tree: PathBuf::from(format!("/p/{name}")),
        feature: "497".to_owned(),
        tasks: ids(&[task]),
        since: "2026-12-19T11:00:00Z".to_owned(),
    };
    let trees = [tree("light1", "T1"), tree("light2", "T2"), tree("b1", "T3")];
    let at_work = || -> Vec<PathBuf> {
        let held = held(&common, Path::new("/nonexistent"), &trees);
        held.iter().map(|t| t.tree.clone()).collect()
    };
    let both = ["/p/light1", "/p/light2"].map(PathBuf::from);
    assert_eq!(at_work(), both);
    let began = json!({"utc": "2026-12-19T11:01:00Z", "event": "move", "move": DISPATCHED, "task": "497 T1", "agent_log": "/l/a.log", TREE: "/p/light1"});
    let ended = json!({"utc": "2026-12-19T12:00:00Z", "event": "move", "move": ENDED, "agent_log": "/l/a.log"});
    std::fs::write(&lane, format!("{began}\n{ended}\n")).unwrap();
    assert_eq!(at_work(), both[1..]);
}
