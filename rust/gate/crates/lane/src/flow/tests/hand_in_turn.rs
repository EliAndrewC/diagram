// HAND-INS TAKE TURNS AT THE LAST STEP, THEIR WORK A COMMIT MEANWHILE: while another hand-in is at its apply, its checks and its swap, one
// asked after it waits - its work kept as a commit, `staging` where it stood - and lands once that one ends. Without turns, hand-ins that
// run at once take the swap from each other and send each other back to the start.

use std::fs::File;
use std::time::Duration;

use l7r_gate_core::ci::fixtures::{git, put};

use super::{World, STAGING};

// A hand-in whose work changes what its checks are built from builds and commits before it takes a place in the line, and is carried in its
// turn onto the tip that stands, building again only for a move of the program's own code. One that built at the head of the line would
// hold up every hand-in behind it for the length of the build. The other hand-in reads the build log as soon as this one takes its place in
// the line, then moves `staging` and gives up its own place, so a hand-in that took its place before building is caught by an empty log.
#[test]
fn a_hand_in_that_builds_its_own_tools_builds_before_its_turn() {
    for (moved, builds) in [("// two\nfn a() {}\n", 1), ("fn a() { b() }\n", 2)] {
        let w = World::new("flow-hand-in-own-build");
        let (log, source) = (
            w.common.join("built.log"),
            "rust/gate/crates/checks/src/a.rs",
        );
        // the launcher and the crate stand on `staging`, and so in the tree's base
        let gate = format!("#!/bin/sh\n[ -n \"$L7R_GATE_PRINT_FRESH\" ] && {{ echo built >> {}; echo /the/program; }}\nexit 0\n", log.display());
        for (rel, text) in [
            (super::TOOL, gate.as_str()),
            ("rust/gate/crates/checks/Cargo.toml", "[package]\n"),
            (source, "// one\nfn a() {}\n"),
        ] {
            put(&w.tree, rel, text);
        }
        git(&w.tree, &["add", "-A"]);
        git(&w.tree, &["commit", "-qm", "the checks"]);
        let base = git(&w.tree, &["rev-parse", "HEAD"]);
        git(&w.root, &["update-ref", STAGING, &base]);
        put(
            &w.tree,
            "rust/gate/crates/checks/src/new.rs",
            "fn new() {}\n",
        );
        let line = w.common.join("l7r-hand-in-turn");
        std::fs::create_dir_all(&line).unwrap();
        let ahead = File::create(line.join("1")).unwrap();
        assert!(l7r_base::tool::flock(&ahead, "-n"));
        let (root, stood) = (w.root.clone(), base.clone());
        let other = std::thread::spawn(move || {
            while !line.join("2").exists() {
                std::thread::sleep(Duration::from_millis(5));
            }
            let built = std::fs::read_to_string(&log).unwrap_or_default();
            // `staging` moves while it waits
            let at = root.parent().unwrap().join("mover");
            let to = at.to_string_lossy().into_owned();
            git(&root, &["worktree", "add", "-q", "--detach", &to, &stood]);
            put(&at, source, moved);
            git(&at, &["commit", "-qam", "a move"]);
            let tip = git(&at, &["rev-parse", "HEAD"]);
            git(&root, &["update-ref", STAGING, &tip]);
            std::fs::remove_file(line.join("1")).unwrap();
            drop(ahead);
            (built, tip, log)
        });
        let said = w.hand_in();
        assert_eq!(said.code, 0, "{}", said.stderr);
        let (built, tip, log) = other.join().unwrap();
        assert_eq!(built, "built\n");
        let all = std::fs::read_to_string(log).unwrap();
        assert_eq!(all.lines().count(), builds, "{moved}");
        assert_eq!(git(&w.root, &["rev-parse", &format!("{STAGING}^")]), tip);
    }
}

const KEPT: &str = "refs/l7r/hand-in-work/900-T01";

#[test]
fn a_hand_in_waits_for_the_one_before_it_with_its_work_a_commit() {
    let w = World::new("flow-hand-in-turn");
    let was = w.tip(STAGING);
    put(&w.tree, "rust/turned.rs", "fn turned() {}\n");
    // another hand-in's ticket, held as its process holds it
    let line = w.common.join("l7r-hand-in-turn");
    std::fs::create_dir_all(&line).unwrap();
    let ahead = File::create(line.join("1")).unwrap();
    assert!(l7r_base::tool::flock(&ahead, "-n"));
    let (root, stood) = (w.root.clone(), was.clone());
    let other = std::thread::spawn(move || {
        while !line.join("2").exists() {
            std::thread::sleep(Duration::from_millis(5));
        }
        let kept = git(&root, &["show", &format!("{KEPT}:rust/turned.rs")]);
        let now = git(&root, &["rev-parse", STAGING]);
        std::fs::remove_file(line.join("1")).unwrap();
        drop(ahead);
        (kept, now == stood)
    });
    let said = w.hand_in();
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(other.join().unwrap(), ("fn turned() {}".to_owned(), true));
    let tip = w.tip(STAGING);
    assert_eq!(git(&w.root, &["rev-parse", &format!("{tip}^")]), was);
    assert_eq!(git(&w.root, &["for-each-ref", KEPT]), "");
}
