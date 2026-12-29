// Where a freed tree is parked: at the commit of the shared tools' good build where the tools are on for the clone, so that the
// tree's next make matches a kept build (`tools_same`) and does not build its own; at the clone's HEAD otherwise, and where work
// the tree holds is in HEAD but not in that commit.

use std::path::Path;

use karo_gate_core::ci::fixtures::{commit, git, put};

use super::{env, words};
use crate::builder_tree::run;
use crate::told::layout_world;

fn tools(dir: &Path, on: &Path, good: &str) {
    let t = dir.join("tools");
    std::fs::create_dir_all(t.join("good")).unwrap();
    std::fs::write(t.join("on"), format!("{}\n", on.display())).unwrap();
    std::fs::write(t.join("good/commit"), format!("{good}\n")).unwrap();
}

#[test]
fn a_freed_tree_is_parked_at_the_tools_build_else_at_the_clone_s_head() {
    let (dir, root) = layout_world("park");
    let e = env(&dir);
    let b1 = dir.join("repo/.worktrees/b1");
    let good = git(&root, &["rev-parse", "HEAD"]);
    commit(&root, "scripts/later.py", "w = 1\n");
    crate::world::develops(&root);
    let head = git(&root, &["rev-parse", "HEAD"]);
    let cycle = |t: &str| {
        assert_eq!(run(&words(&["take", t, "9001"]), &root, &e).code, 0);
        run(&words(&["release", t, "9001"]), &root, &e)
    };
    // no tools at all (the fixture's default): the clone's HEAD
    let r = cycle("T01");
    assert!(r.stdout.contains("at the clone's HEAD"), "{}", r.stdout);
    assert_eq!(git(&b1, &["rev-parse", "HEAD"]), head);
    // the tools on for this clone: parked at their good build's commit, said so
    tools(&dir, &root, &good);
    let r = cycle("T02");
    assert_eq!(git(&b1, &["rev-parse", "HEAD"]), good, "{}", r.stdout);
    assert!(
        r.stdout
            .contains(&format!("at the tools' build, develop's {}", &good[..10])),
        "{}",
        r.stdout
    );
    // the next handout brings it to develop's tip again
    assert_eq!(run(&words(&["take", "T03", "9001"]), &root, &e).code, 0);
    assert_eq!(git(&b1, &["rev-parse", "HEAD"]), head);
    // work the tree holds that HEAD has and the good commit lacks (a landed edit): the clone's HEAD
    put(&b1, "scripts/later.py", "w = 1\n");
    put(&b1, "scripts/landed.py", "z = 1\n");
    put(&root, "scripts/landed.py", "z = 1\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "landed"]);
    crate::world::develops(&root);
    let head = git(&root, &["rev-parse", "HEAD"]);
    let r = run(&words(&["release", "T03", "9001"]), &root, &e);
    assert!(r.stdout.contains("at the clone's HEAD"), "{}", r.stdout);
    assert_eq!(git(&b1, &["rev-parse", "HEAD"]), head);
    // the tools on for another clone, or naming a commit this clone lacks: the clone's HEAD
    tools(&dir, &dir.join("elsewhere"), &good);
    assert!(cycle("T04").stdout.contains("at the clone's HEAD"));
    tools(&dir, &root, &"f".repeat(40));
    assert!(cycle("T05").stdout.contains("at the clone's HEAD"));
    assert_eq!(git(&b1, &["rev-parse", "HEAD"]), head);
}
