// 477 T424, red first: a re-set of the run list (the GM 2026-12-12) named the list's own entries and was refused six times, each id
// dropped by hand - a follow-up joined from a builder's tree, its line on no branch yet; a task in flight; a task ticked since - and
// the run list could not take a task filed onto `staging` in a feature the coordinator's tree had not taken yet. Now a re-set keeps
// a name the standing run lists or a builder's tree holds, drops a ticked one quietly with its open lane repair listed in its place,
// reads a feature only `staging` holds, and still refuses a name that is none of these.

use l7r_base::builder_pool;
use l7r_gate_core::ci::fixtures::{git, put};
use l7r_lane::pool_hold;

use super::super::{run, Words};
use crate::told::layout_world;
use crate::world::{common_of, coordinator_entry};

fn words(tasks: &str, follow: &str) -> Words {
    Words {
        tasks: tasks.to_owned(),
        follow: follow.to_owned(),
        ..Words::default()
    }
}

// The open lane repair `r7` of the ticked `9001 T09`, its eject finding the task ticked (as r474 of 477 T407 did, 2026-12-12).
fn repair_of_t09(common: &std::path::Path) {
    put(common, "l7r-lane/repairs.jsonl", "{\"utc\": \"2026-12-12T20:00:00Z\", \"repair\": \"r7\", \"feature\": \"9001-x\", \"tasks\": [\"T09\"], \"kind\": \"fix\", \"ejected\": [\"0123456789abcdef0123456789abcdef01234561\"], \"batch\": \"lane-1\", \"why\": \"refusal\", \"units\": [], \"attempt\": \"/a.log\", \"ticked\": \"T09\"}\n");
    put(common, "l7r-lane/lane.jsonl", "{\"utc\": \"2026-12-12T20:00:00Z\", \"event\": \"eject\", \"batch\": \"lane-1\", \"change\": \"0123456789abcdef0123456789abcdef01234561\", \"repair\": \"r7\", \"why\": \"refusal\"}\n");
}

#[test]
fn a_re_set_keeps_joined_and_in_flight_names_and_drops_ticked_ones() {
    let (_dir, root) = layout_world("pool-run-reset");
    let common = common_of(&root);
    assert_eq!(run(&root, &words("9001 T02:2", "1"), "u").code, 0);
    // 9001 T30 joins from 9001 T02's builder's tree, its line in that tree alone
    pool_hold::hold_filed_by(&common, "9001 T30", "t", (&["9001 T02".to_owned()], None)).unwrap();
    // 9001 T31 joins too, filed with its kind
    pool_hold::hold_filed_by(
        &common,
        "9001 T31",
        "t",
        (&["9001 T02".to_owned()], Some("local")),
    )
    .unwrap();
    // 9001 T40 is in flight: a builder's tree holds it, its line not on any branch yet
    let b1 = builder_pool::Tree {
        tree: root.join("../b1"),
        feature: "9001".to_owned(),
        tasks: vec!["T40".to_owned()],
        since: "t".to_owned(),
    };
    builder_pool::write(&common, &[coordinator_entry(&root), b1]).unwrap();
    // every name ticked, no repair of one open: nothing left to run, refused, the standing run kept
    let all = run(&root, &words("9001 T09", ""), "u");
    let said = format!("{}{}", all.stdout, all.stderr);
    assert_ne!(all.code, 0, "{said}");
    assert!(
        said.contains("pool-run: every name is ticked (9001 T09)"),
        "{said}"
    );
    assert_eq!(
        pool_hold::run::read(&common).unwrap().tasks,
        ["9001 T02", "9001 T30", "9001 T31"]
    );
    // the re-set: the joined follow-up and the task in flight kept, the ticked task dropped and its repair listed in its place
    repair_of_t09(&common);
    let set = run(
        &root,
        &words("9001 T02 9001 T30 9001 T31 9001 T09 9001 T40", "1"),
        "u",
    );
    assert_eq!(set.code, 0, "{}{}", set.stdout, set.stderr);
    let r = pool_hold::run::read(&common).unwrap();
    assert_eq!(
        r.tasks,
        ["9001 T02", "9001 T30", "9001 T31", "r7", "9001 T40"]
    );
    // the follow-up is still a joined one, its depth its parent's less one, counted against the cap as before
    assert_eq!(r.joined, ["9001 T30", "9001 T31"]);
    // the follow-up joined with its kind keeps it through the re-set, its line in no tasks.md yet
    assert_eq!(r.kind.get("9001 T31").map(String::as_str), Some("local"));
    assert_eq!(r.depth["9001 T30"], 1);
    assert!(
        set.stdout
            .contains("pool-run: r7 listed in place of 9001 T09, ticked - its open lane repair"),
        "{}",
        set.stdout
    );
    assert!(
        set.stdout
            .contains("pool-run: 9001 T30, 9001 T31, 9001 T40 kept with no open box read yet"),
        "{}",
        set.stdout
    );
    // a name none of these is refused as before
    let bad = run(&root, &words("9001 T02 9001 T999", ""), "u");
    let said = format!("{}{}", bad.stdout, bad.stderr);
    assert!(
        bad.code != 0 && said.contains("pool-run: 9001 T999 - no box in its feature's tasks"),
        "{said}"
    );
}

#[test]
fn a_task_filed_in_a_feature_only_staging_holds_is_taken() {
    let (_dir, root) = layout_world("pool-run-staged");
    let common = common_of(&root);
    // 9002 is filed onto staging; the coordinator's tree, on main, has not taken it
    git(&root, &["checkout", "-q", "-b", "staging"]);
    put(
        &root,
        "specs/9002-y/tasks.md",
        "# Tasks\n\n- [ ] T01 filed onto staging\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "9002 filed onto staging"]);
    git(&root, &["checkout", "-q", "main"]);
    assert!(!root.join("specs/9002-y").exists());
    put(
        &root,
        "docs/settings/switches.json",
        "{\"hand-in-base\": {\"state\": \"staged\"}}",
    );
    let set = run(&root, &words("9002 T01", ""), "u");
    assert_eq!(set.code, 0, "{}{}", set.stdout, set.stderr);
    assert_eq!(pool_hold::run::read(&common).unwrap().tasks, ["9002 T01"]);
}
