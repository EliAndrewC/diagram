// Each world holds what it says, read back by the readers the reviews use, so that a fixture that drifts from what they read fails here
// and not as a wrong answer in a review's test.

use l7r_text::layout::{common_dir, Layout, Shape};

use super::*;

// What `git <args>` prints in `root`, trimmed.
fn asked(root: &Path, args: &[&str]) -> String {
    let o = l7r_os::spawn::output(Command::new("git").arg("-C").arg(root).args(args)).unwrap();
    String::from_utf8_lossy(&o.stdout).trim().to_owned()
}

// What the gate's launcher answers `<engine>` in `root`: its exit and the path it names.
fn launched(root: &Path, engine: &str) -> (Option<i32>, String) {
    let mut cmd = Command::new(root.join("scripts/gates/l7r-gate.sh"));
    let o = l7r_os::spawn::output(cmd.arg(engine)).unwrap();
    let said = String::from_utf8_lossy(&o.stdout).trim().to_owned();
    (o.status.code(), said)
}

fn read(root: &Path, rel: &str) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(root.join(rel)).unwrap()).unwrap()
}

// The world held in memory and the real one answer a review's questions alike, or a test on the first would prove nothing of the second.
#[test]
fn a_held_repository_and_a_real_one_answer_alike() {
    let real = {
        // before the first held repository of this thread, so the `git` started is the real one
        let r = real_repo("real");
        std::fs::write(r.join(".git/stale-building-maps"), "").unwrap();
        put(&r, "a.txt", "a");
        commit(&r, "one");
        let tree = linked(&r);
        assert_eq!(common_dir(&tree), Some(r.join(".git")));
        let bin = r.join(".git/engine.bin").display().to_string();
        assert_eq!(launched(&r, "hamlet"), (Some(0), bin));
        assert_eq!(launched(&r, "building-maps").0, Some(1));
        sh(&r, "test \"$(make -s engine-key)\" = ''");
        (
            asked(&r, &["rev-list", "--count", "origin/main..HEAD"]),
            asked(&r, &["status", "--porcelain", "--", "scripts", "Makefile"]),
            Layout::from_common(&r.join(".git")).shape(),
        )
    };
    let h = repo("held");
    std::fs::write(h.join(".git/stale-building-maps"), "").unwrap();
    put(&h, "a.txt", "a");
    commit(&h, "one");
    let bin = h.join(".git/engine.bin").display().to_string();
    assert_eq!(launched(&h, "hamlet"), (Some(0), bin));
    assert_eq!(launched(&h, "building-maps").0, Some(1));
    let lock = l7r_os::spawn::output(&mut Command::new("flock")).unwrap();
    assert_eq!(lock.status.code(), Some(0));
    let held = (
        asked(&h, &["rev-list", "--count", "origin/main..HEAD"]),
        asked(&h, &["status", "--porcelain", "--", "scripts", "Makefile"]),
        Layout::from_common(&h.join(".git")).shape(),
    );
    assert_eq!(held, real);
    assert_eq!(held, ("1".to_owned(), String::new(), Shape::Layout));
}

// A world dropped answers nothing more: the next test of its thread would else read a repository that is gone.
#[test]
fn a_world_that_is_gone_answers_nothing() {
    let r = repo("gone");
    let at = r.to_path_buf();
    drop(r);
    let mut cmd = Command::new(at.join("scripts/gates/l7r-gate.sh"));
    assert!(l7r_os::spawn::output(cmd.arg("hamlet")).is_err());
}

#[test]
fn a_world_of_files_alone_has_the_layout_and_its_linked_tree() {
    let r = bare("bare");
    assert_eq!(Layout::from_common(&r.join(".git")).shape(), Shape::Layout);
    assert_eq!(common_dir(&linked_files(&r)), Some(r.join(".git")));
    // named again, the coordinator's tree has one entry and not two
    let tree = coordinator_of(&r);
    let named = l7r_text::builder_pool::read_all(&r.join(".git"));
    assert_eq!(named.iter().filter(|t| t.tree == tree).count(), 1);
}

// The cache's entry of each drawing names the drawing as it stands, a redrawn one's too: a review reads a drawing whose entry is of
// another as not drawn.
#[test]
fn a_drawing_is_entered_as_it_stands() {
    use l7r_gate_pool::cache::{entry::META, DIR, ENTRIES};
    let r = bare("drawn");
    let size = |tier: &str, name: &str| {
        let meta = read(&r, &format!("{DIR}/{ENTRIES}/{tier}/{name}/{META}"));
        meta["artifacts"].to_string()
    };
    hamlet(&r, "a", &["well"]);
    let manifest = read(&r, "pool/hamlets/a/a.json");
    assert_eq!(manifest, json!({"ink_classes": {"well": 1}}));
    assert_eq!(read(&r, "pool/hamlets/a/a.driver.json"), manifest);
    let first = size("hamlets", "a");
    drawn_as(&r, "a", "{\"ink_classes\": {}}");
    assert_ne!(size("hamlets", "a"), first);
    // a folder outside the live pool is a frozen exhibit, with no spec
    map(&r, "legacy", "b", &[]);
    assert!(!r.join("legacy/hamlets/b/b.spec.json").exists());
    compound(&r, "c", &["hall"]);
    let svg = std::fs::read_to_string(r.join("pool/compounds/c/c.svg")).unwrap();
    assert_eq!(svg, "<svg><g data-kind=\"hall\"/></svg>");
    let first = size("compounds", "c");
    redraw(&r, "c", "<svg/>");
    assert_ne!(size("compounds", "c"), first);
    cleared(&r, &["pool"]);
    assert!(!r.join("pool").exists());
}

#[test]
fn a_feature_s_task_is_the_one_started_and_its_events_are_timed() {
    use l7r_records::features::marks::DIR;
    let r = bare("feature");
    feature(&r, "001-x", "- [ ] T1 a\n");
    let named = read(&r, ".tooling/feature.json");
    assert_eq!(
        named["feature_directory"],
        json!("specs/open/features/001-x")
    );
    started(&r, "001-x", "T1");
    started(&r, "001-x", "T2");
    let marks = std::fs::read_dir(r.join(".git").join(DIR)).unwrap();
    assert_eq!(marks.count(), 1);
    unstarted(&r);
    unstarted(&r);
    assert!(!r.join(".git").join(DIR).exists());
    events(&r, "001-x", &[(60, "Stop", false), (0, "Prompt", true)]);
    let log = std::fs::read_to_string(r.join(".git/l7r-events/001-x.jsonl")).unwrap();
    let rows = log.lines().map(|l| serde_json::from_str(l).unwrap());
    let rows: Vec<serde_json::Value> = rows.collect();
    assert_eq!((&rows[0]["ev"], rows[0].get("gm")), (&json!("Stop"), None));
    assert_eq!(rows[1]["gm"], json!(true));
    let at = |v: &serde_json::Value| l7r_os::iso::epoch(v["t"].as_str().unwrap());
    let apart = at(&rows[1]) - at(&rows[0]);
    assert!((59.0..=61.0).contains(&apart), "{apart}");
}
