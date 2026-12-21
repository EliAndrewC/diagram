// CASE: A HELD TREE BROUGHT ONTO `staging` AND NO FURTHER, AND A CHANGE WHOSE CODE THE BASE REVERTED (494 T56). Red on f54e66b67e's
// code: `ONTO_STAGING=1` was read by nothing, so the only road onto `staging`'s tip was the hand-in itself (494 T40, three runs on
// 2026-12-19), which compiles nothing; and a change to code the base had since reverted (489 T99's test, ejected by d79b388065)
// was refused as dropped, the revert not named and no answer offered.

use l7r_base::builder_pool;
use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;

use super::{handed, World, FEATURE, MSG, STAGING};

const LIB: &str = "rust/x/src/lib.rs";
const BRANCH: &str = "task/900-T01";
const SCRATCH: &str = "refs/l7r/hand-in/900-T01";

// `make builder-done T=T01 F=900 <vars>` as the binary runs it.
fn done(w: &World, vars: &[(&str, &str)]) -> Reply {
    let args = ["T01".to_owned(), FEATURE.to_owned()];
    let var = |name: &str| {
        let given = vars.iter().find(|(k, _)| *k == name);
        given.map_or_else(String::new, |(_, v)| (*v).to_owned())
    };
    l7r_gate_land::hand_in_with(&args, &w.tree, &var)
}

fn brought(w: &World) -> Reply {
    done(w, &[("ONTO_STAGING", "1")])
}

// One commit of `files` onto `staging`, made in a tree of its own; its sha.
fn on_staging(w: &World, message: &str, files: &[(&str, &str)]) -> String {
    let other = w.root.parent().unwrap().join("other");
    let at = other.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    for (rel, text) in files {
        put(&other, rel, text);
    }
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "-qm", message]);
    let sha = git(&other, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &sha]);
    git(&w.root, &["worktree", "remove", "--force", &at]);
    sha
}

// The world with a crate `rust/x` on `staging`, its `lib.rs` holding `lib`, the pool tree handed out there.
fn with_crate(tag: &str, lib: &str) -> World {
    let w = World::new(tag);
    let manifest = ("rust/x/Cargo.toml", "[package]\nname = \"x\"\n");
    let at = on_staging(&w, "the crate", &[manifest, (LIB, lib)]);
    git(&w.tree, &["checkout", "-q", "--detach", &at]);
    w
}

// Nothing handed in: `staging` at `tip`, no scratch ref, the tree held at that tip with its work uncommitted.
fn held_at(w: &World, tip: &str) {
    assert_eq!(w.tip(STAGING), tip);
    assert_eq!(git(&w.tree, &["rev-parse", "HEAD"]), tip);
    assert_eq!(git(&w.root, &["for-each-ref", SCRATCH]), "");
    assert!(!git(&w.tree, &["status", "--porcelain"]).is_empty());
    let held = builder_pool::read(&w.common);
    assert!(held.iter().any(|t| t.tree == w.tree && !t.free()));
}

#[test]
fn a_held_tree_is_brought_onto_staging_and_nothing_is_handed_in_until_its_own_hand_in() {
    let w = with_crate("flow-onto-clean", "fn x() {}\n");
    let tip = on_staging(&w, "another's", &[("b.txt", "b\n")]);
    // as a handout leaves it: its start recorded, its task branch at it
    let from = git(&w.tree, &["rev-parse", "HEAD"]);
    let at = builder_pool::Started {
        start: "develop".to_owned(),
        base: from,
    };
    builder_pool::set_started(&w.common, &w.tree, &at).unwrap();
    let by = l7r_lane::tiers::By {
        why: "the flow test keeps hand-ins on task branches",
        who: "t",
        utc: "2026-12-19T00:00:00Z",
    };
    let clone = l7r_lane::tiers::clone_of(&w.common);
    l7r_lane::tiers::set(&clone, l7r_lane::tiers::HAND_IN_REF, "branch", by).unwrap();
    git(&w.tree, &["checkout", "-q", "-B", BRANCH]);
    put(&w.tree, LIB, "fn x() {}\nfn mine() {}\n");
    let said = brought(&w);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    held_at(&w, &tip);
    let check = "make builder-checks CRATE=\"rust/x\"";
    assert!(said.stdout.contains(check), "{}", said.stdout);
    assert!(said.stdout.contains("nothing handed in"));
    // the registry and the task branch stand at the tip, so the hand-in's `built_on` names what the tip brought
    let now = builder_pool::started(&w.common, &w.tree).unwrap();
    assert_eq!((now.start.as_str(), now.base.as_str()), ("staging", &*tip));
    assert_eq!(git(&w.tree, &["symbolic-ref", "--short", "HEAD"]), BRANCH);
    // the base's file is in the tree, and the hand-in that follows is one commit on that tip holding the work alone
    assert!(w.tree.join("b.txt").is_file());
    handed(&done(&w, &[("MSG", MSG)]));
    let log = std::fs::read_to_string(w.common.join("builder-pool.log")).unwrap();
    let line = log.lines().rfind(|l| l.contains("\"built_on\"")).unwrap();
    assert!(line.contains(&tip), "{line}");
    assert_eq!(w.tip(&format!("{STAGING}^")), tip);
    let changed = w.changed(STAGING);
    assert!(changed.contains(&LIB.to_owned()) && !changed.contains(&"b.txt".to_owned()));
}

#[test]
fn a_conflict_is_named_and_the_same_command_after_its_resolution_still_hands_nothing_in() {
    let w = with_crate("flow-onto-conflict", "fn x() {}\n");
    let tip = on_staging(&w, "another's", &[(LIB, "fn theirs() {}\n")]);
    put(&w.tree, LIB, "fn mine() {}\n");
    let said = brought(&w);
    assert_eq!(said.code, 2);
    let named = format!("{LIB} (");
    assert!(said.stderr.contains(&named), "{}", said.stderr);
    let again = "make builder-done T=T01 F=900 ONTO_STAGING=1";
    assert!(said.stderr.contains(again), "{}", said.stderr);
    assert_eq!(w.tip(STAGING), tip);
    put(&w.tree, LIB, "fn theirs() {}\nfn mine() {}\n");
    git(&w.tree, &["add", "--", LIB]);
    let said = brought(&w);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    held_at(&w, &tip);
}

// A tree with no work of its own yet is moved, never told its work is missing.
#[test]
fn a_clean_tree_is_moved_onto_staging() {
    let w = World::new("flow-onto-empty");
    let tip = on_staging(&w, "another's", &[("b.txt", "b\n")]);
    let said = brought(&w);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert_eq!(git(&w.tree, &["rev-parse", "HEAD"]), tip);
    assert_eq!(w.tip(STAGING), tip);
}

#[test]
fn a_change_to_code_the_base_reverted_names_the_revert_and_its_answer() {
    let was = "fn x() {}\n";
    let w = with_crate("flow-onto-reverted", was);
    let theirs = "fn x() {}\nfn t99() { one() }\n";
    let t99 = on_staging(&w, "900 T99: its test", &[(LIB, theirs)]);
    git(&w.tree, &["checkout", "-q", "--detach", &t99]);
    let short = &t99[..10];
    let subject = format!("eject: revert 900-flow T99 ({short}) of snapshot abc - red");
    let revert = on_staging(&w, &subject, &[(LIB, was)]);
    put(&w.tree, LIB, "fn x() {}\nfn t99() { two() }\n");
    put(&w.tree, "notes/own.txt", "own\n");
    assert_eq!(done(&w, &[("MSG", MSG)]).code, 2);
    put(&w.tree, LIB, was);
    git(&w.tree, &["add", "--", LIB]);
    let said = done(&w, &[("MSG", MSG)]);
    assert_eq!(said.code, 1);
    assert!(said.stderr.contains(&subject), "{}", said.stderr);
    let road = format!("REVERTED=\"{}\"", &revert[..10]);
    assert!(said.stderr.contains(&road), "{}", said.stderr);
    // a commit that is no revert of the file is refused, the stop standing
    let wrong = done(&w, &[("MSG", MSG), ("REVERTED", &t99)]);
    assert_eq!(wrong.code, 2);
    handed(&done(&w, &[("MSG", MSG), ("REVERTED", &revert[..10])]));
    let changed = w.changed(STAGING);
    assert!(changed.contains(&"notes/own.txt".to_owned()) && !changed.contains(&LIB.to_owned()));
}

// 497 T25 (494 T41's b5, 2026-12-19 about 23:00Z): a held tree brought onto `staging`'s tip stands on its task branch at a commit of
// `staging` with none of its own. A sweep that read the hand-in refs while the tree stood detached for a moment (the hand-in
// detaches it, as `ONTO_STAGING=1` did) took the branch for a carried hand-in; its delete, once the tree stood on the branch again,
// left the tree's HEAD on no commit and its hand-in died on `git rev-parse HEAD`. Every sweep deletes through
// `l7r_lane::task_refs::delete`, which asks again at the delete, so the branch stands and the hand-in that follows hands in.
#[test]
fn a_sweep_that_read_the_branch_while_the_tree_stood_detached_leaves_it_and_the_hand_in_goes_on() {
    let w = with_crate("flow-onto-swept", "fn x() {}\n");
    let tip = on_staging(&w, "another's", &[("b.txt", "b\n")]);
    let by = l7r_lane::tiers::By {
        why: "the flow test keeps hand-ins on task branches",
        who: "t",
        utc: "2026-12-19T00:00:00Z",
    };
    let clone = l7r_lane::tiers::clone_of(&w.common);
    l7r_lane::tiers::set(&clone, l7r_lane::tiers::HAND_IN_REF, "branch", by).unwrap();
    git(&w.tree, &["checkout", "-q", "-B", BRANCH]);
    put(&w.tree, LIB, "fn x() {}\nfn mine() {}\n");
    assert_eq!(brought(&w).code, 0);
    let full = format!("refs/heads/{BRANCH}");
    assert_eq!(w.tip(&full), tip);
    git(&w.tree, &["checkout", "-q", "--detach"]);
    let read = l7r_lane::task_refs::read(&w.root).unwrap();
    git(&w.tree, &["checkout", "-q", BRANCH]);
    let swept = read.iter().find(|r| r.refname == full).unwrap();
    assert!(!l7r_lane::task_refs::delete(&w.root, &full, &swept.commit).unwrap());
    // held though detached: kept as well
    git(&w.tree, &["checkout", "-q", "--detach"]);
    assert!(!l7r_lane::task_refs::delete(&w.root, &full, &tip).unwrap());
    git(&w.tree, &["checkout", "-q", BRANCH]);
    assert_eq!(git(&w.tree, &["rev-parse", "HEAD"]), tip);
    handed(&done(&w, &[("MSG", MSG)]));
    assert_eq!(w.tip(&format!("{STAGING}^")), tip);
}
