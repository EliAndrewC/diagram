// A STANDALONE TASK THROUGH THE FLOW: `S2.md`, filed under `specs/open/standalone-tasks`, is handed in, promoted or ejected by its id as a
// feature's task is. Its key is the word `standalone` where a feature's is its number, as the Makefile gives it for `T=S2`.

use l7r_base::builder_pool;
use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_land_carry::eject_revert::{eject, Ejection};

use super::{handed, World, DEVELOP, STAGING, WORK};

const KEY: &str = "standalone";
const OPEN: &str = "specs/open/standalone-tasks/S2.md";
const CLOSED: &str = "specs/closed/standalone-tasks/S2.md";
const OWN: &str = "---\nid: S2\ntitle: the flow's own task\nkind: mechanism/tooling\nresearch: rendering\n---\n\nWhy.\n";

// `OPEN` filed onto `staging`, the pool tree at that tip and held for S2.
fn filed(w: &World) -> String {
    let filing = w.root.parent().unwrap().join("filing");
    let at = filing.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    put(&filing, OPEN, OWN);
    git(&filing, &["add", "-A"]);
    git(&filing, &["commit", "-qm", "S2: filed"]);
    let was = git(&filing, &["rev-parse", "HEAD"]).trim().to_owned();
    git(&w.root, &["update-ref", STAGING, &was]);
    git(&w.tree, &["checkout", "-q", "--detach", &was]);
    let mut trees = builder_pool::read_all(&w.common);
    for t in trees.iter_mut().filter(|t| t.tree == w.tree) {
        KEY.clone_into(&mut t.feature);
        t.tasks = vec!["S2".to_owned()];
    }
    builder_pool::write(&w.common, &trees).unwrap();
    was
}

// The standalone tasks' files as `rev` holds them, open and closed.
fn files(w: &World, rev: &str) -> Vec<String> {
    let names = git(
        &w.root,
        &[
            "ls-tree",
            "-r",
            "--name-only",
            rev,
            "specs/open",
            "specs/closed",
        ],
    );
    names.lines().map(str::to_owned).collect()
}

// S2 filed, then handed in by its id: the commit before the hand-in, and the hand-in's own.
fn handed_in(w: &World) -> (String, String) {
    let was = filed(w);
    put(&w.tree, WORK, "the flow's work\n");
    let var = |name: &str| match name {
        "MSG" => "S2: the flow's work\n\nDecisions: none".to_owned(),
        _ => String::new(),
    };
    let args = ["S2".to_owned(), KEY.to_owned()];
    handed(&l7r_gate_land::hand_in_with(&args, &w.tree, &var));
    (was, w.tip(STAGING))
}

// The hand-in's one commit holds the work and the file's move, though S2 is the only standalone task open: its home never closes, so no
// closing check is asked. The promotion carries it.
#[test]
fn a_standalone_task_is_handed_in_and_promoted_by_its_id() {
    let w = World::new("flow-standalone");
    let (was, tip) = handed_in(&w);
    assert_eq!(w.tip(&format!("{tip}^")), was);
    let mut changed = w.changed(&tip);
    changed.retain(|p| !p.starts_with("docs/"));
    // git names a moved file by its new place
    assert_eq!(changed, [WORK, CLOSED]);
    assert_eq!(files(&w, &tip), [CLOSED]);
    let closed = git(&w.root, &["show", &format!("{tip}:{CLOSED}")]);
    assert!(closed.contains("\nverify: DONE. "), "{closed}");
    assert!(w.promote());
    assert_eq!(files(&w, &w.tip(DEVELOP)), [CLOSED]);
}

// Ejected before its promotion, its file stands open again as it was filed, though the open folder had gone with it, and its repair names it.
#[test]
fn a_standalone_task_ejected_is_open_again() {
    let w = World::new("flow-standalone-eject");
    let (_, tip) = handed_in(&w);
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    let e = Ejection {
        branch: STAGING.to_owned(),
        change: tip.clone(),
        feature: KEY.to_owned(),
        tasks: vec!["S2".to_owned()],
        snapshot: tip,
        batch: "check-1".to_owned(),
        why: "red".to_owned(),
        units: vec!["hooks-changed".to_owned()],
        ..Ejection::default()
    };
    eject(&lane, "2026-12-24T11:11:46Z", &e).unwrap();
    assert_eq!(files(&w, &w.tip(STAGING)), [OPEN]);
    let again = git(&w.root, &["show", &format!("{STAGING}:{OPEN}")]);
    assert_eq!(again.trim(), OWN.trim());
    let open = l7r_queue::builder_queue::repairs::open(&w.common);
    assert_eq!(open[0].tasks, ["S2"]);
}
