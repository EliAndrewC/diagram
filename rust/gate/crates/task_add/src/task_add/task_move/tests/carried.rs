// What goes with a task that moves: its rulings, reviews, repairs and waits, its own file, and where a general feature's tasks go.

use super::*;

// A map that does not read refuses the move before anything is written; and an id that left a feature is not given in it again.
// Asserts FEATURE_TASK_CAP.old_reference_followed.
#[test]
fn a_map_that_does_not_read_refuses_the_move_and_an_id_that_left_is_not_given_again() {
    let dir = unborn("task-move-map-refused");
    let (root, d, common) = world(&dir);
    let to = root.join("specs/open/features/9002-y-2");
    let before = (read(&d.join("tasks.md")), read(&to.join("tasks.md")));
    let claim = |_: &str| -> Result<PathBuf, String> { Err("no claim".into()) };
    assert!(claim("y-3").is_err());
    let s = Settings {
        fill: 50,
        cap: 100,
        date: "d".into(),
        common: Some(common),
        open_repairs: Vec::new(),
        stay: std::collections::BTreeSet::new(),
        one: false,
        claim: &claim,
    };
    put(&root.join(super::super::MAP), "not a map line\n");
    let err = run(&root, &d, &[to.clone()], &s).unwrap_err();
    let refused =
        err.starts_with("task-move: refused, nothing written - specs/task-map.tsv line 1");
    assert!(refused, "{err}");
    assert_eq!(
        (read(&d.join("tasks.md")), read(&to.join("tasks.md"))),
        before
    );
    // 9002 T03 left for 9001 T05, so 9001 T05 going back takes the id after it and closes no loop ([`the_map_refuses_a_loop`] asks the map)
    let map = root.join(super::super::MAP);
    put(&map, "9002 T03\t9001 T05\t2026-12-01\n");
    let out = run(&root, &d, &[to.clone()], &s).unwrap();
    assert!(out.contains("9001 T05 -> 9002 T04"), "{out}");
    assert!(mapped("x", &[], "d").is_err());
    assert_eq!(
        mapped("9002 T03\t9001 T05\td", &[], "d").unwrap(),
        "9002 T03\t9001 T05\td\n"
    );
}

// The rulings of the feature directory `d`.
fn told(d: &Path) -> Vec<Value> {
    let text = l7r_records::features::rulings::text(d);
    let rows = text.lines().map(|l| serde_json::from_str(l).unwrap());
    rows.collect()
}

// In a whole move, the rulings and reviews that name a moved task are copied into each successor holding one, their bare references
// qualified and a `moved_from` added, and the old lines kept; a line naming no moved task is left. The open repair entries that
// name a moved task are renamed to its successor; an answered one, another feature's and one naming none are left.
#[test]
fn a_moved_task_s_rulings_reviews_and_open_repairs_go_with_it() {
    let dir = unborn("task-move-records");
    let (root, d, common) = world(&dir);
    let to = root.join("specs/open/features/9002-y-2");
    let arbiter = [
        json!({"unit": "spec-fidelity|plan:9001-x#T02", "ruling": "continue", "why": "T02 waits on T01", "tags": ["T02", 3]}),
        json!({"trigger": "ask:tier-9001-T03-stuck", "why": "and 9001 T05 too"}),
        json!({"fix_of": "ask:x", "task": "9001 T01", "note": "done work"}),
    ];
    let lines = arbiter
        .iter()
        .map(|v| format!("{v}\n"))
        .collect::<Vec<_>>()
        .concat();
    put(
        &d.join("arbiter.jsonl"),
        &format!("{lines}not json\n[\"T02\"]\n"),
    );
    put(
        &d.join("gm-review.jsonl"),
        &format!(
            "{}\n{}\n",
            json!({"kind": "question", "question": "ask T06?", "status": "kept"}),
            json!({"question": "hold T06?", "status": "kept"})
        ),
    );
    put(&to.join("arbiter.jsonl"), "{\"own\": 1}");
    let repairs = [
        json!({"repair": "r1", "feature": "9001-x", "tasks": ["T02", "T03", "T01", "9001:T05", "7:T1"]}),
        json!({"repair": "r2", "feature": "9001-x", "tasks": ["T02"]}),
        json!({"repair": "r3", "feature": "9005-z", "tasks": ["T02"]}),
        json!({"repair": "r4", "feature": "9001-x", "tasks": ["T01"]}),
    ];
    let text = repairs
        .iter()
        .map(|v| format!("{v}\n"))
        .collect::<Vec<_>>()
        .concat();
    put(&common.join("l7r-lane/repairs.jsonl"), &text);
    let claim = |slug: &str| {
        let p = root.join(format!("specs/open/features/9003-{slug}"));
        std::fs::create_dir_all(&p).unwrap();
        Ok(p)
    };
    let s = Settings {
        fill: 4,
        cap: 100,
        date: "2026-12-17".into(),
        common: Some(common.clone()),
        open_repairs: ["r1", "r3", "r4"]
            .map(|id| l7r_queue::builder_queue::repairs::Repair {
                id: id.into(),
                ..Default::default()
            })
            .into(),
        stay: std::collections::BTreeSet::new(),
        one: false,
        claim: &claim,
    };
    let out = run(&root, &d, &[to.clone()], &s).unwrap();
    let said = out.contains("4 ruling and review lines copied, 1 open repairs renamed");
    assert!(said, "{out}");
    let rows = |p: &Path| -> Vec<Value> {
        read(p)
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    };
    let further = root.join("specs/open/features/9003-y-3");
    // 9002 took T05 (T03) and T02 (T04); 9003 T03 (T01), T04 (T02) and T06 (T03)
    let ours = told(&to);
    assert_eq!(ours.len(), 3, "{ours:?}");
    assert!(ours.contains(&json!({"own": 1})), "{ours:?}");
    let of = |key: &str, said: &str| ours.iter().find(|r| r[key] == said).unwrap();
    let moved = of("unit", "spec-fidelity|plan:9001-x#T02");
    let stuck = of("trigger", "ask:tier-9001-T03-stuck");
    assert_eq!(moved["why"], "9002 T04 waits on 9001 T01");
    assert_eq!(moved["tags"], json!(["9002 T04", 3]));
    assert_eq!(
        moved["moved_from"],
        json!({"feature": "9001-x", "tasks": ["9001 T02"]})
    );
    assert_eq!(
        stuck["moved_from"]["tasks"],
        json!(["9001 T03", "9001 T05"])
    );
    let theirs = told(&further);
    assert_eq!(theirs.len(), 1);
    assert_eq!(theirs[0]["trigger"], "ask:tier-9001-T03-stuck");
    let reviews = rows(&further.join("gm-review.jsonl"));
    assert_eq!(reviews[0]["question"], "hold 9003 T03?");
    // a question to the GM stands on his one list, so no row of it is copied
    assert_eq!(reviews.len(), 1);
    // the row still waits on the GM, so the successor it went to has his box, and the other none
    let boxed = "- [ ] GM review (make gm-reviewed F=9003) [lands-open]";
    assert_eq!(read(&further.join("tasks.md")).matches(boxed).count(), 1);
    assert!(!to.join("gm-review.jsonl").exists());
    assert!(!read(&to.join("tasks.md")).contains("make gm-reviewed"));
    assert_eq!(read(&d.join("arbiter.jsonl")).lines().count(), 5);
    let after = rows(&common.join("l7r-lane/repairs.jsonl"));
    assert_eq!(after[0]["feature"], "9002-y-2");
    assert_eq!(
        after[0]["tasks"],
        json!(["T04", "9003:T01", "9001:T01", "T03", "7:T1"])
    );
    assert_eq!(after[0]["moved_from"]["feature"], "9001-x");
    assert_eq!(&after[1..], &repairs[1..]);
}

// A round arbiter's tooling fix made before the move stands made in the successor its ruling is copied into, with the closing
// feature's directory gone. Its done row names no moved task, and were it left behind the successor would read the fix as open and
// the scheduler would hold its tasks. A fix pending on a task ticked in the closing feature is done there too; one open at the move
// stays open.
#[test]
fn a_fix_made_before_the_move_stands_made_in_the_successor() {
    use l7r_gate_reviews::reviews::closing::open_fixes;
    let dir = unborn("task-move-fixes");
    let (root, d, _) = world(&dir);
    let to = root.join("specs/open/features/9002-y-2");
    let ruling = |t: &str| json!({"trigger": t, "why": "T02 is held", "tooling_fix": "mend it", "fix": "open"});
    let rows = [
        ruling("ask:made"),
        json!({"fix_of": "ask:made", "status": "done", "note": "mended"}),
        ruling("ask:ticked"),
        json!({"fix_of": "ask:ticked", "status": "pending", "note": "mended", "task": "9001 T01"}),
        ruling("ask:open"),
        json!({"trigger": "ask:left", "why": "no task named", "tooling_fix": "mend it", "fix": "open"}),
        json!({"fix_of": "ask:left", "status": "done"}),
    ];
    let lines: String = rows.iter().fold(String::new(), |mut folded, v| {
        let _ = writeln!(folded, "{v}");
        folded
    });
    put(&d.join("arbiter.jsonl"), &lines);
    let open = |d: &Path| -> Vec<String> { open_fixes(d).into_iter().map(|(t, _)| t).collect() };
    assert_eq!(open(&d), ["ask:open"]);
    let s = Settings {
        fill: 50,
        cap: 100,
        date: "2026-12-18".into(),
        common: None,
        open_repairs: Vec::new(),
        stay: std::collections::BTreeSet::new(),
        one: false,
        claim: &|_: &str| Err("no further successor".to_owned()),
    };
    let out = run(&root, &d, &[to.clone()], &s).unwrap();
    assert!((s.claim)("x").is_err());
    std::fs::remove_dir_all(&d).unwrap();
    assert_eq!(open(&to), ["ask:open"], "{out}");
    assert!(!l7r_records::features::rulings::text(&to).contains("ask:left"));
}

// A wait two tasks' words say is written on the task that waits where they went to different successors, on a line and in a file's header:
// `after T5` on the one that says it, `lands before T5` on T5. Two in one successor keep the words alone, and other words are no wait.
#[test]
fn a_wait_between_two_successors_is_carried() {
    let dir = unborn("task-move-crossing");
    let (root, d, _) = world(&dir);
    let to = root.join("specs/open/features/9002-y-2");
    put(
        &d.join("tasks.md"),
        "# Tasks\n\n- [ ] T01 one, lands before T03\n- [ ] T02 two, lands before T04, see T03\n- [ ] T03 three, after T02\n- [ ] T05 five, after T03, thereafter T01\n",
    );
    put(
        &d.join("tasks/F9001.T04.md"),
        "---\nid: F9001.T04\ntitle: four, after T01\ntype: Lane\n---\n",
    );
    let claim = |slug: &str| {
        let p = root.join(format!("specs/open/features/9003-{slug}"));
        std::fs::create_dir_all(&p).unwrap();
        Ok(p)
    };
    let s = Settings {
        fill: 4,
        cap: 100,
        date: "2026-12-24".into(),
        common: None,
        open_repairs: Vec::new(),
        stay: std::collections::BTreeSet::new(),
        one: false,
        claim: &claim,
    };
    // T01 and T02 to 9002 as T03 and T04; T03, T05 and T04 to 9003
    run(&root, &d, &[to.clone()], &s).unwrap();
    let further = root.join("specs/open/features/9003-y-3");
    let tasks = read(&further.join("tasks.md"));
    assert!(tasks.contains(
        "- [ ] T01 [waits-on: F9002.T03, F9002.T04] (moved from 9001 T03) three, after 9002 T04\n"
    ));
    assert!(
        tasks.contains("- [ ] T02 (moved from 9001 T05) five, after T01, thereafter 9002 T03\n")
    );
    let file = read(&further.join("tasks/F9003.T03.md"));
    assert!(file.contains("\nwaits-on: F9002.T04, F9002.T03\n"));
    assert!(!read(&to.join("tasks.md")).contains("waits-on"));
}

// A whole move of tasks that are files, their feature holding boxes too: each file under its new id in the successor's `tasks/`, its waits
// renamed; its review current by the digest the successor's plan gives; its hold, run-list place and map line as a box's; the
// ruling that names it by its whole id copied; the old file closed as moved; both staged, for the filing takes no untracked file.
// Asserts FEATURE_TASK_CAP.moved_only_at_close.
#[test]
fn a_task_that_is_a_file_moves_as_one() {
    use l7r_records::features::archive::plan_parts;
    use l7r_records::features::{task_view, withdrawn_box};
    let dir = unborn("task-move-files");
    let (root, d, common) = world(&dir);
    assert_eq!(crate::git(&root, &["init", "-q"]).0, Some(0));
    let to = root.join("specs/open/features/9002-y-2");
    put(
        &d.join("tasks/F9001.T07.md"),
        "---\nid: F9001.T07\ntitle: seven, after T06\ntype: Lane\nkind: local/tooling\nwaits-on: F9001.T06, F9001.T01, F9001.T08\n---\n\n      folded in: a note on T06\n\nWhy T02.\n",
    );
    put(
        &d.join("tasks/F9001.T08.md"),
        "---\nid: F9001.T08\ntitle: eight\ntype: Lane\n---\n\n### T08 (eight)\n\nIt.\n",
    );
    // a box's section at the level a filing writes it, the files' after it
    put(&d.join("plan.md"), &format!("# Plan\n\n#{SECTION}"));
    let sections = task_sections(&plan_parts::full(&d));
    // T08's section was the plan's last at its review, and T02's and T07's were each reviewed before the next was filed
    let mut review: Value =
        serde_json::from_str(&l7r_records::features::review_record::text(&d).unwrap()).unwrap();
    for t in ["T02", "T07", "T08"] {
        let was = format!("{}\n", sections[t].trim_end());
        let sha = l7r_base::sha256::hex(was.as_bytes());
        review["tasks"][t] = json!({"section_sha256": sha, "verdict": "CLEAR"});
    }
    l7r_records::features::testkit::review(&d, review.to_string());
    let hold = json!({"tasks": [{"name": "9001 T07"}], "run": {"tasks": ["9001 T08"]}});
    put(&common.join("pool-hold.json"), &hold.to_string());
    let ruling = json!({"trigger": "ask:x", "why": "F9001.T08 is held"});
    put(&d.join("arbiter.jsonl"), &format!("{ruling}\n"));
    let s = Settings {
        fill: 50,
        cap: 100,
        date: "2026-12-24".into(),
        common: Some(common.clone()),
        open_repairs: Vec::new(),
        stay: std::collections::BTreeSet::new(),
        one: false,
        claim: &|_: &str| Err("no further successor".to_owned()),
    };
    assert!((s.claim)("x").is_err());
    let out = run(&root, &d, &[to.clone()], &s).unwrap();
    // the run list's T08, then the boxes T02 to T06, then the file T07
    for says in [
        "9001 T08 -> 9002 T03",
        "9001 T07 -> 9002 T09",
        "9001 T06 -> 9002 T08",
    ] {
        assert!(out.contains(says), "{out}");
    }
    assert!(out.contains("the 2 moved as files staged, old and new"));
    assert_eq!(
        read(&to.join("tasks/F9002.T09.md")),
        "---\nid: F9002.T09\ntitle: seven, after T08\ntype: Lane\nkind: local/tooling\nwaits-on: F9002.T08, F9001.T01, F9002.T03\nmoved-from: F9001.T07\n---\n\n      folded in: a note on 9002 T08\n\nWhy 9002 T04.\n"
    );
    let line = task_view::open_tasks(&to);
    assert!(line.contains("- [ ] T09 [kind: local/tooling] [moved-from: F9001.T07] "));
    let now = task_sections(&plan_parts::full(&to));
    let rec: Value =
        serde_json::from_str(&l7r_records::features::review_record::text(&to).unwrap()).unwrap();
    for t in ["T03", "T04", "T09"] {
        let sha = l7r_base::sha256::hex(now[t].as_bytes());
        assert_eq!(rec["tasks"][t]["section_sha256"], sha, "{t}");
    }
    let hold: Value = serde_json::from_str(&read(&common.join("pool-hold.json"))).unwrap();
    let held = json!({"tasks": [{"name": "9002 T09"}], "run": {"tasks": ["9002 T03"]}});
    assert_eq!(hold, held);
    assert!(read(&root.join(super::super::MAP)).contains("9001 T07\t9002 T09\t2026-12-24\n"));
    assert!(l7r_records::features::rulings::text(&to).contains("9001 T08"));
    // the old files closed, none left open
    let old = task_view::of_dir(&d);
    assert!(old.len() == 2 && old.iter().all(|f| !f.open));
    let closed = task_view::lines(&old, false);
    assert!(closed.contains(" Withdrawn 2026-12-24: moved to 9002 T09\n"));
    assert!(closed
        .lines()
        .filter(|l| l.starts_with("- "))
        .all(withdrawn_box));
    let staged = crate::git(&root, &["diff", "--cached", "--name-only"]).1;
    assert_eq!(
        String::from_utf8_lossy(&staged),
        "specs/open/features/9001-x/tasks/closed/F9001.T07.md\nspecs/open/features/9001-x/tasks/closed/F9001.T08.md\nspecs/open/features/9002-y-2/tasks/F9002.T03.md\nspecs/open/features/9002-y-2/tasks/F9002.T09.md\n"
    );
}

// `make task-move F=9001 TO=standalone`: the tasks that are files become standalone ones, their old files and reviews gone and the map
// saying where they went; one that a tree of the pool holds stays, file and review; and a feature with a task that is still a line is
// refused with nothing written.
// Asserts FEATURE_TASK_CAP.general_to_standalone.
#[test]
fn a_general_feature_s_tasks_become_standalone_but_a_held_one() {
    let dir = crate::held::repo("move-alone");
    let root = crate::tests::root_of(&dir);
    let env = super::super::super::tests::env_of(&[]);
    let cli = || super::super::cli_with(&words(&["9001", "standalone"]), &root, &env);
    let d = root.join("specs/open/features/9001-x");
    l7r_gate_core::ci::fixtures::task_files(&d, "# Tasks\n");
    for (t, title) in [
        ("T07", "seven, after T08"),
        ("T08", "eight"),
        ("T09", "held"),
    ] {
        let text = format!("---\nid: F9001.{t}\ntitle: {title}\ntype: Lane\nkind: local/tooling\n---\n\n### {t} (why)\n\nIt.\n");
        put(&d.join(format!("tasks/F9001.{t}.md")), &text);
    }
    put(&d.join("tasks.md"), "# Tasks\n\n- [ ] T10 a line\n");
    let review = json!({"tasks": {"T07": {"verdict": "CLEAR"}, "T09": {"verdict": "CLEAR"}}});
    l7r_records::features::testkit::review(&d, review.to_string());
    let common = l7r_text::layout::common_dir(&root).unwrap();
    let trees = json!({"trees": [
        {"tree": "/x/b1", "feature": "9001-x", "tasks": ["T09"], "since": ""},
        {"tree": "/x/b2", "feature": "77", "tasks": ["T07", "9001:T09"], "since": ""},
    ]});
    put(&common.join("builder-pool.json"), &trees.to_string());
    let line = cli();
    assert_eq!(line.code, 2, "{}", line.stdout);
    assert!(line.stderr.contains("T10 is a line"), "{}", line.stderr);
    assert!(d.join("tasks/F9001.T07.md").is_file());
    put(&d.join("tasks.md"), "# Tasks\n");
    let done = cli();
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(done.stdout.contains("9001 T07 -> S1"), "{}", done.stdout);
    let home = root.join("specs/open/standalone-tasks");
    let first = read(&home.join("S1.md"));
    assert!(first.contains("title: seven, after S2"), "{first}");
    assert!(first.contains("moved-from: F9001.T07"), "{first}");
    assert!(home.join("S2.md").is_file() && !home.join("S3.md").exists());
    assert!(!d.join("tasks/F9001.T07.md").exists() && !d.join("tasks/closed").exists());
    assert!(d.join("tasks/F9001.T09.md").is_file());
    let left: Value =
        serde_json::from_str(&l7r_records::features::review_record::text(&d).unwrap()).unwrap();
    assert_eq!(left["tasks"], json!({"T09": {"verdict": "CLEAR"}}));
    assert!(read(&root.join(super::super::MAP)).contains("9001 T08\tS2\t"));
}
