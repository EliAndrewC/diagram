// The command line: each verb reaches its piece, and the lane flow test's two doors read what their caller gives them.

use std::cell::RefCell;
use std::path::Path;

use karo_gate_core::ci::fixtures::git;
use karo_gate_land_base::testkit::held::{self, repo};
use karo_gate_land_run::testkit::{fx, NOTE};
use karo_os::tempdir::TempDir;

fn asked(args: &[&str], cwd: &Path) -> karo_gate_core::Reply {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    crate::cli(&args, cwd)
}

// Catches a verb that reaches another piece's command, or falls through to a landing.
#[test]
fn each_verb_is_dispatched_to_its_own_piece() {
    let (_dir, root) = repo("land-verbs");
    let at = root.to_string_lossy().into_owned();
    let head = git(&root, &["rev-parse", "HEAD"]);
    // `land --unfinished [<tree>]`: the tree its working directory's where none is named
    assert_eq!(asked(&["--unfinished"], &root.join("rust")).code, 0);
    assert_eq!(asked(&["--unfinished", &at], Path::new("/")).code, 0);
    for (args, said) in [
        (vec!["--carry"], "usage: karo-gate land --carry"),
        (vec!["--hand-in"], "usage: make builder-done"),
        (vec!["--take-main"], "take-main"),
        (vec!["--file-staged"], "file-staged"),
        (vec!["--file-onto-staging", &head], "file-staged"),
        (vec!["--file-beside", &head], "file-staged"),
        (vec!["--tick", "451"], "usage: tick-task.py"),
        (vec!["--keep", "merge", "nothing"], "keep: "),
    ] {
        let r = asked(&args, &root);
        let all = format!("{}{}", r.stdout, r.stderr);
        assert!(all.contains(said), "{args:?}: {all}");
    }
    let stubs = asked(&["--pull-stubs", &head], &root);
    let none = (0, String::new(), String::new());
    assert_eq!((stubs.code, stubs.stdout, stubs.stderr), none);
    // a merge to finish where none stands, and git's four merge drivers given no files
    for verb in [
        "--merge-archive",
        "--merge-union",
        "--merge-tasks",
        "--merge-plan",
        "--merge-keyed",
    ] {
        assert_ne!(asked(&[verb], &root).code, 0, "{verb}");
    }
    // no verb: a landing, its own usage refusal
    assert_eq!(asked(&["only-one"], &root).code, 2);
}

// `--tiers-init` makes `staging` where it is missing.
#[test]
fn the_tiers_are_made_through_the_command_line() {
    let (_dir, root, _origin) = held::with_origin("land-tiers-init");
    let r = asked(&["--tiers-init"], &root);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let head = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(git(&root, &["rev-parse", "refs/heads/staging"]), head);
}

// No `MSG` given, in a directory that is no builder's tree: refused as `make builder-done` is refused there, and nothing done.
#[test]
fn the_hand_in_door_reads_its_variables_from_its_caller() {
    let dir = TempDir::new("hand-in-door");
    let args = ["T01".to_owned(), "9001".to_owned()];
    let asked = RefCell::new(Vec::new());
    let var = |n: &str| {
        asked.borrow_mut().push(n.to_owned());
        String::new()
    };
    let said = crate::hand_in_with(&args, &dir, &var);
    assert_ne!(said.code, 0, "{}", said.stdout);
    let asked = asked.into_inner();
    assert!(asked.iter().any(|n| n == "MSG"), "{asked:?}");
}

// The landing's door runs the landing's own argument checks. No feature directory stands here, so nothing lands, whether it is given
// the lane's variables or none.
#[test]
fn the_landing_door_runs_the_landing_s_own_checks() {
    let dir = TempDir::new("land-door");
    let args = ["9001".to_owned(), String::new()];
    let land = |vars: &[(&str, &str)]| crate::land_with(&args, &dir, "n", vars, &dir).code;
    assert_eq!(land(&[]), 2);
    assert_eq!(land(&[("KARO_LANE_BATCH", "lane-1")]), 2);
    // on a landing's fixture, its tools the caller's, reached by the recorded escape (no lane tree here, so the route would
    // refuse before the landing asked them): the tasks.md unreadable, so it ends red
    let fx = fx("land-door-tools");
    std::fs::write(fx.root.join("specs/open/features/449-x/tasks.md"), [0xff]).unwrap();
    let args = ["449".to_owned(), "T1".to_owned()];
    let tools = fx.dir.join("tree/scripts");
    let vars = [
        ("KARO_LAND_ALONE", "1"),
        ("LAND_HERE_OK", "the door's own test, no lane tree here"),
    ];
    assert_ne!(
        crate::land_with(&args, &fx.root, NOTE, &vars, &tools).code,
        0
    );
}
