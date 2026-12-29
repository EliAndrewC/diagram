// A filing under designated work: whether it is in, and why, is written down and said, and nothing is held.

use karo_lane::pool_hold::{self, designated};
use karo_text::builder_pool;

use super::super::tests::{common_of, env_of, landed, quick_repo, words};
use karo_gate_core::ci::fixtures::{put, task_files};

const UTC: &str = "2026-12-27T15:00:00Z";

// Would catch: a filing taken in with nothing to take it in, a follow-up or a showstopper passed over, a stopped runner's fault left out
// for want of its tag, a detection task or any other held, and a filing from a fix-up's tree not known for one.
//
// Asserts POOL_TREES_KEPT_BUSY.designated_only, BUILDER_SCHEDULING_POLICY.status_line_bug_next.
#[test]
fn what_puts_a_filing_in_is_written_down_and_said() {
    let (_dir, root) = quick_repo("task-add-designated");
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T01 named\n- [ ] T02 plain\n",
    );
    landed(&root);
    let common = common_of(&root);
    let file = |flags: &[&str], title: &str, env: &[(&str, &str)]| {
        let mut w = vec!["9001"];
        w.extend_from_slice(flags);
        let r = super::super::cli_with(&words(&w), &root, title, &env_of(env));
        assert_eq!(r.code, 0, "{}", r.stderr);
        r.stdout
    };
    assert!(!file(&[], "before it", &[("TASK_OF", "9001 T02")]).contains("designate:"));
    // what it came of is kept with no work designated
    let kept = pool_hold::came_of::read(&common);
    assert_eq!(kept.values().collect::<Vec<_>>(), [&["9001 T02"]]);
    let d = designated::Designated {
        names: vec!["9001 T01".to_owned()],
        utc: UTC.to_owned(),
        changed: UTC.to_owned(),
        ..designated::Designated::default()
    };
    designated::change(&common, |was| *was = Some(d)).unwrap();
    let outside = "is outside the designated work and waits until it ends";
    let plain = file(&[], "unrelated", &[]);
    assert!(plain.contains(outside) && plain.contains("OF="), "{plain}");
    let detected = file(&["--detection"], "a stall missed", &[]);
    assert!(detected.contains(outside), "{detected}");
    let needed = file(&[], "needed", &[("TASK_OF", "9001 T01")]);
    assert!(needed.contains("is in the designated work\n"), "{needed}");
    let blocking = file(&["--blocking"], "stops all work", &[]);
    assert!(blocking.contains("in the designated work, a new showstopper"));
    let stopped = file(&["--bugfix"], "the lane's runner stopped", &[]);
    assert!(stopped.contains("a new showstopper"), "{stopped}");
    let line = file(&["--bugfix"], "the status line miscounts", &[]);
    assert!(line.contains("in the designated work, a new bug of the status line"));
    let wish = file(&[], "the status line names the day", &[]);
    assert!(wish.contains(outside), "{wish}");
    assert!(pool_hold::read(&common).is_empty());
    assert_eq!(designated::read(&common).unwrap().marks.len(), 3);
    // from the tree of a lane repair
    let b7 = root.join("b7");
    std::fs::create_dir_all(&b7).unwrap();
    let mut trees = builder_pool::read_all(&common);
    trees.push(builder_pool::Tree {
        tree: b7.clone(),
        feature: "9001-x".to_owned(),
        tasks: vec!["T02".to_owned()],
        since: UTC.to_owned(),
    });
    builder_pool::write(&common, &trees).unwrap();
    let brief = serde_json::json!({"utc": UTC, "event": "brief", "tree": b7, "repair": "r1"});
    put(&common, "builder-pool.log", &format!("{brief}\n"));
    let said = super::marked(&common, &b7, ("9001 T90", "plain"), &[]).unwrap();
    assert!(said.contains("come of a repair"), "{said}");
}

// Would catch: a parent that names no one task read as one, and a record that cannot be written losing the filing with no word.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn a_bad_parent_files_nothing_and_a_failed_record_is_said() {
    let (_dir, root) = quick_repo("task-add-designated-no");
    let common = common_of(&root);
    let file = |of: &str| {
        super::super::cli_with(&words(&["9001"]), &root, "a", &env_of(&[("TASK_OF", of)]))
    };
    for (of, why) in [
        ("9001", "9001 is a whole feature"),
        ("word", "word is no task and no feature"),
    ] {
        let r = file(of);
        assert_eq!(r.code, 2);
        assert!(r.stderr.contains(why) && r.stderr.contains("nothing written"));
    }
    let d = designated::Designated::default();
    designated::change(&common, |was| *was = Some(d)).unwrap();
    let lock = common.join(format!("{}.lock", designated::FILE));
    std::fs::remove_file(&lock).unwrap();
    std::fs::create_dir(&lock).unwrap();
    let said = file("");
    assert!(said
        .stderr
        .contains("filed, but not written into the designated work"));
}
