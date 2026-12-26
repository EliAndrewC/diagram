// A repair's brief on a tree a plain brief took. The plain brief takes its tree at `develop`'s tip with no ejected change applied, so
// handed back as it stands it would leave the repair's builder to move it onto `staging` by hand. So a repair's take (`at=staging
// keep=...`) of a tree held from a take with no `at` hands it out again where it carries no work - released and taken as the repair's
// handout, at `staging`'s tip with the ejected change applied - and refuses where it does.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, git, put};

use crate::builder_tree::Env;
use crate::told::{layout_world, staged, Told};
use crate::world::{common_of, pool_of, words};

const MAIN: &str = "refs/remotes/origin/main";
const DEVELOP: &str = "refs/heads/develop";
const STAGING: &str = "refs/heads/staging";

// `make builder-brief T=T01 F=9001 KIND=fix [REPAIR=r1]` in `root` under `e`.
fn brief(root: &Path, repair: &str, e: &Env) -> l7r_gate_core::Reply {
    crate::builder_brief::run(
        &words(&["T01", "9001", "fix", "", "", "", "", "", "", repair]),
        root,
        e,
        "",
    )
}

// C1 (T01) committed on `develop`, ejected on `staging` (reverted there), T01 given a plain brief first and repair r1 then opened for
// it: its tree taken at `develop`'s tip, C1 committed under it. The world's dir, its root, the tree, C1 and `staging`'s tip.
fn plain_first(tag: &str) -> (Told, PathBuf, PathBuf, [String; 2]) {
    plain_in(layout_world(tag), staged)
}

// [`plain_first`] in the fixture given, described or real, its brief under `env` of its directory.
fn plain_in<D: std::ops::Deref<Target = l7r_os::tempdir::TempDir>>(
    (dir, root): (D, PathBuf),
    env: fn(&Path) -> Env,
) -> (D, PathBuf, PathBuf, [String; 2]) {
    let back = git(&root, &["rev-parse", "--abbrev-ref", "HEAD"]);
    git(&root, &["update-ref", MAIN, "HEAD"]);
    commit(&root, "scripts/n.py", "n = 1\n");
    let c1 = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    git(&root, &["revert", "--no-edit", &c1]);
    let s1 = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", STAGING, &s1]);
    git(&root, &["reset", "-q", "--hard", &c1]);
    git(&root, &["checkout", "-q", &back]);
    let r = brief(&root, "", &env(&dir));
    assert_eq!(r.code, 0, "{}", r.stderr);
    // the repair is filed after the plain brief, since a brief naming no REPAIR= of a task an open repair names is refused
    let lane = common_of(&root).join("l7r-lane");
    put(&lane, "repairs.jsonl", &format!("{{\"utc\": \"2026-12-13T14:00:00Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"fix\", \"ejected\": [\"{c1}\"], \"batch\": \"check-1\", \"why\": \"red\", \"units\": [\"a red\"], \"attempt\": \"a.log\"}}\n"));
    put(&lane, "lane.jsonl", &format!("{{\"utc\": \"2026-12-13T14:00:01Z\", \"event\": \"eject\", \"batch\": \"check-1\", \"change\": \"{c1}\", \"repair\": \"r1\", \"why\": \"red\"}}\n"));
    let tree = pool_of(&root)
        .into_iter()
        .find(|t| t.tasks == ["T01"])
        .unwrap()
        .tree;
    assert_ne!(git(&tree, &["rev-parse", "HEAD"]), s1);
    (dir, root, tree, [c1, s1])
}

// Asserts REPAIR_TREE_AT_ITS_REF.plain_hold_handed_out_again.
#[test]
fn a_repair_s_brief_hands_a_clean_tree_a_plain_brief_took_out_again_at_staging_with_its_change_applied(
) {
    // not handed back as it stood ("already holds it"), at develop's tip with nothing applied
    let (dir, root, _tree, [c1, s1]) = plain_first("pool-rehand");
    let r = brief(&root, "r1", &staged(&dir));
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(!r.stderr.contains("already holds it"), "{}", r.stderr);
    assert!(r.stderr.contains("handed out again"), "{}", r.stderr);
    let held = pool_of(&root)
        .into_iter()
        .find(|t| t.tasks == ["T01"])
        .unwrap()
        .tree;
    assert_eq!(git(&held, &["rev-parse", "HEAD"]), s1, "{}", r.stderr);
    assert_eq!(
        std::fs::read_to_string(held.join("scripts/n.py")).unwrap(),
        "n = 1\n"
    );
    assert!(
        git(&held, &["status", "--porcelain"]).contains("A  scripts/n.py"),
        "{}",
        r.stderr
    );
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    let holds = log
        .lines()
        .any(|l| l.contains("\"event\":\"builds-on\"") && l.contains(c1.as_str()));
    assert!(holds, "{log}");
    // its start recorded as the repair's, so that its hand-in goes where the `hand-in-base` knob says and not by the rule for a tree
    // started at `develop`
    let started = l7r_text::builder_pool::started(&common_of(&root), &held).unwrap();
    assert_eq!(started.start, "origin");
    // asked again, the repair's own hold: handed back as it stands
    let again = brief(&root, "r1", &staged(&dir));
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert!(
        again.stderr.contains("already holds it"),
        "{}",
        again.stderr
    );
}

// Asserts REPAIR_TREE_AT_ITS_REF.plain_hold_handed_out_again.
#[test]
fn a_repair_s_brief_on_a_plain_brief_s_tree_holding_work_is_refused_its_work_untouched() {
    let (dir, root, tree, [_, s1]) = plain_first("pool-rehand-work");
    std::fs::write(tree.join("scripts/n.py"), "n = 1\nfixed\n").unwrap();
    let was = git(&tree, &["rev-parse", "HEAD"]);
    let r = brief(&root, "r1", &staged(&dir));
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(r.stderr.contains("carries work"), "{}", r.stderr);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), was);
    assert_ne!(was, s1);
    assert_eq!(
        std::fs::read_to_string(tree.join("scripts/n.py")).unwrap(),
        "n = 1\nfixed\n"
    );
    let held = || {
        pool_of(&root)
            .into_iter()
            .find(|t| t.tree == tree)
            .unwrap()
            .tasks
    };
    assert_eq!(held(), ["T01"]);
    // clean, but moved off its base by hand: refused too, where it stands
    git(&tree, &["checkout", "-q", "--", "scripts/n.py"]);
    git(&tree, &["checkout", "-q", "--detach", &s1]);
    let r = brief(&root, "r1", &staged(&dir));
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(r.stderr.contains("moved off its base"), "{}", r.stderr);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), s1);
    assert_eq!(held(), ["T01"]);
}

// A runner's builder whose task was ejected while it worked briefs the repair from its own tree. Would catch: it refused as a hand
// brief's (529 T01, 2026-12-26), a second builder let in beside it, its brief line naming no repair (its tick would be refused still),
// and a report sent where the runner that launched it does not look.
// Asserts REPAIR_TREE_AT_ITS_REF.taken_up_in_place.
#[test]
fn the_builder_at_work_in_an_ejected_task_s_tree_takes_up_its_repair_there() {
    let (dir, root, tree, _) = plain_first("pool-taken-up-brief");
    std::fs::write(tree.join("scripts/new.py"), "new\n").unwrap();
    let e = Env {
        lane_agent: true,
        ..staged(&dir)
    };
    let common = common_of(&root);
    put(&common, "l7r-lane/agents/launched.jsonl", &format!("{{\"utc\": \"2026-12-26T07:07:35Z\", \"tree\": \"{}\", \"pid\": 4242, \"marker\": \"run-9001-T01\", \"agent_log\": \"/l/a.log\"}}\n", tree.display()));
    put(&e.proc, "4242/stat", "4242 (claude) S 1 1\n");
    put(&e.proc, "4242/environ", "L7R_LANE_AGENT=run-9001-T01\0");
    // the runner's own brief beside that builder: this process is not under it
    let runner = brief(&root, "r1", &e);
    assert_eq!(runner.code, 2, "{}", runner.stdout);
    assert!(
        runner.stderr.contains("so the runner starts none"),
        "{}",
        runner.stderr
    );
    let me = std::process::id();
    let stat = format!("{me} (l7r-gate) S 4242 1\n");
    put(&e.proc, &format!("{me}/stat"), &stat);
    let r = brief(&root, "r1", &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let marker = r.stdout.lines().next().unwrap().to_owned();
    let at = format!("TREE={}", tree.display());
    assert!(marker.ends_with(&at), "{marker}");
    assert!(r.stdout.contains("\nTAKEN UP BY YOU: "), "{}", r.stdout);
    assert!(!r.stdout.contains("GO ON FROM IT"), "{}", r.stdout);
    assert!(tree.join("scripts/new.py").is_file());
    let log = std::fs::read_to_string(common.join("builder-pool.log")).unwrap();
    let last = log
        .lines()
        .rfind(|l| l.contains("\"event\":\"brief\""))
        .unwrap();
    assert!(last.contains("\"repair\":\"r1\""), "{last}");
}

// The runner's brief of a repair whose task's tree a run-list builder ended in, under its marker and as the run list makes it. Would catch:
// that hold called a hand brief's, and a fresh builder not sent on from the work and the notes there.
// Asserts REPAIR_TREE_AT_ITS_REF.taken_up_in_place.
#[test]
fn a_repair_s_brief_goes_on_in_the_tree_its_task_s_ended_run_list_builder_left() {
    for lane_agent in [true, false] {
        let (dir, root, tree, _) = plain_first("pool-left-brief");
        std::fs::write(tree.join("scripts/new.py"), "new\n").unwrap();
        let e = Env {
            lane_agent,
            ..staged(&dir)
        };
        let common = common_of(&root);
        // the plain brief of the fixture, made by hand there, logged as the run list's
        let pool = std::fs::read_to_string(common.join("builder-pool.log")).unwrap();
        put(
            &common,
            "builder-pool.log",
            &pool.replace(",\"hand\":true", ""),
        );
        let was = std::fs::read_to_string(common.join("l7r-lane/lane.jsonl")).unwrap();
        let at = tree.display();
        put(&common, "l7r-lane/lane.jsonl", &format!("{was}{{\"utc\": \"2026-11-26T12:00:02Z\", \"event\": \"move\", \"move\": \"run-dispatch\", \"task\": \"9001 T01\", \"agent_log\": \"/l/a.log\", \"builder\": \"{at}\"}}\n{{\"utc\": \"2026-11-26T13:00:00Z\", \"event\": \"move\", \"move\": \"run-ended\", \"task\": \"9001 T01\", \"agent_log\": \"/l/a.log\"}}\n"));
        let r = brief(&root, "r1", &e);
        assert_eq!(r.code, 0, "{}", r.stderr);
        assert!(r
            .stdout
            .lines()
            .next()
            .unwrap()
            .ends_with(&format!("TREE={at}")));
        assert!(r.stdout.contains("GO ON FROM IT"), "{}", r.stdout);
        assert!(!r.stdout.contains("TAKEN UP BY YOU"), "{}", r.stdout);
        assert!(tree.join("scripts/new.py").is_file());
    }
}

mod e2e;
