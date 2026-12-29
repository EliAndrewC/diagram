// A HAND-IN ACROSS AN ARCHIVE ROLLOVER: the base moves under a hand-in, `staging` rolling feature 900's archive over into a new part, while
// the builder's work carries a stray copy at that part's name from an earlier base. The archive's merge rule renumbers `staging`'s part by
// `git mv`, which git refuses on a path still in conflict, so `staging`'s copy is taken before the move; otherwise the hand-in would stick
// with the archive's conflicts left in its tree. The hand-in commits, `staging`'s part renumbered after the work's, the stray copy gone.

use karo_gate_core::ci::fixtures::{git, put};

use super::{handed, World, SPEC, STAGING};

// Feature 900's archive in `tree` with `task` ticked and folded into a part of its own (the tick's fold), its parts' names.
fn ticked(tree: &std::path::Path, task: &str) -> Vec<String> {
    put(
        tree,
        &format!("{SPEC}/tasks-done.md"),
        &format!("# 900-flow - ticked\n\n- [x] {task} ticked\n"),
    );
    karo_records::features::archive::fold(&tree.join(SPEC), true).unwrap()
}

#[test]
fn a_hand_in_whose_base_rolled_its_archive_over_commits_with_the_part_renumbered() {
    let w = World::new("flow-hand-in-archive-rollover");
    let filing = w.root.parent().unwrap().join("rollover");
    let at = filing.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    // the base the builder's tree was handed out at: an archive of one part
    ticked(&filing, "T90");
    git(&filing, &["add", "-A"]);
    git(&filing, &["commit", "-qm", "the archive's first part"]);
    let base = git(&filing, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &base]);
    git(&w.tree, &["checkout", "-q", "--detach", &base]);
    // `staging` moves: its archive rolled over into part 002
    let rolled = ticked(&filing, "T91");
    assert_eq!(rolled, ["archive/tasks-done/002-T91-T91.md"]);
    git(&filing, &["add", "-A"]);
    git(&filing, &["commit", "-qm", "the archive rolled over"]);
    let tip = git(&filing, &["rev-parse", "HEAD"]);
    let staged_part = git(&filing, &["show", &format!("HEAD:{SPEC}/{}", rolled[0])]);
    git(&w.root, &["update-ref", STAGING, &tip]);
    // the work carries its own part 002 and a stray copy at `staging`'s part's name, outside its index
    ticked(&w.tree, "T92");
    let stray = format!("{SPEC}/archive/tasks-done/002-T91-T91.md");
    put(&w.tree, &stray, "# a stray copy an earlier base left\n");
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    let listed = git(
        &w.root,
        &[
            "ls-tree",
            "-r",
            "--name-only",
            &tip,
            "--",
            &format!("{SPEC}/archive/tasks-done/"),
        ],
    );
    let names: Vec<&str> = listed
        .lines()
        .map(|l| l.rsplit('/').next().unwrap())
        .collect();
    assert!(names.contains(&"002-T92-T92.md"), "{names:?}");
    assert!(names.contains(&"003-T91-T91.md"), "{names:?}");
    assert!(!names.contains(&"002-T91-T91.md"), "{names:?}");
    let moved = git(
        &w.root,
        &[
            "show",
            &format!("{tip}:{SPEC}/archive/tasks-done/003-T91-T91.md"),
        ],
    );
    assert_eq!(moved, staged_part.replacen("part 2 (", "part 3 (", 1));
}

// Two other hand-ins of the feature landed under this one, the second's plan section put before the first's, so `staging`'s plan-done.md no
// longer opens with the text this work was built on: the hand-in commits, every section kept once, with no stop for a hand.
#[test]
fn a_hand_in_beside_two_that_archived_sections_keeps_them_all() {
    let w = World::new("flow-hand-in-done-files");
    let done = format!("{SPEC}/plan-done.md");
    let plan = |ids: &[&str]| {
        let section = |id: &&str| {
            format!("<!-- plan-archive: archived 2026-12-25 -->\n### {id} (a)\n\ntext of {id}\n\n")
        };
        "# 900-flow\n\n".to_owned() + &ids.iter().map(section).collect::<String>()
    };
    let filing = w.root.parent().unwrap().join("beside");
    let at = filing.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    let staged = |ids: &[&str]| {
        put(&filing, &done, &plan(ids));
        git(&filing, &["add", "-A"]);
        git(&filing, &["commit", "-qm", "sections archived"]);
        let tip = git(&filing, &["rev-parse", "HEAD"]);
        git(&w.root, &["update-ref", STAGING, &tip]);
        tip
    };
    let base = staged(&["T90", "T91"]);
    git(&w.tree, &["checkout", "-q", "--detach", &base]);
    staged(&["T90", "T92", "T91", "T93"]);
    put(&w.tree, &done, &plan(&["T90", "T91", "T94"]));
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    let held = git(&w.root, &["show", &format!("{tip}:{done}")]);
    for id in ["T90", "T91", "T92", "T93", "T94"] {
        assert_eq!(held.matches(&format!("### {id} (a)")).count(), 1, "{held}");
    }
}

// `staging` renumbered a part of the archive that the work's tree renumbered too, each to its own number: the old name stands on
// neither side, and git writes one text, the two headers between conflict markers, under both new ones. The hand-in commits the work's
// own copy, with no stop for a hand and no marker in what it commits.
#[test]
fn a_hand_in_that_renumbered_the_part_its_base_renumbered_commits_its_own_copy() {
    let w = World::new("flow-hand-in-renumbered-apart");
    let filing = w.root.parent().unwrap().join("renumbered");
    let at = filing.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    ticked(&filing, "T90");
    let part = "tasks-done/001-T90-T90.md";
    git(&filing, &["add", "-A"]);
    git(&filing, &["commit", "-qm", "the archive's first part"]);
    let base = git(&filing, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &base]);
    git(&w.tree, &["checkout", "-q", "--detach", &base]);
    // the part given number `n` in `tree`: its file, its header line and the index
    let renumbered = |tree: &std::path::Path, n: usize| {
        let to = format!("tasks-done/{n:03}-T90-T90.md");
        let archive = tree.join(SPEC).join("archive");
        let read = |rel: &str| std::fs::read_to_string(archive.join(rel)).unwrap();
        let text = karo_records::features::archive::merge::renumbered(&read(part), part, &to);
        let index = read("index.json").replace(part, &to);
        std::fs::write(archive.join(&to), text.unwrap()).unwrap();
        std::fs::write(archive.join("index.json"), index).unwrap();
        std::fs::remove_file(archive.join(part)).unwrap();
        format!("{SPEC}/archive/{to}")
    };
    renumbered(&filing, 4);
    git(&filing, &["add", "-A"]);
    git(&filing, &["commit", "-qm", "the part renumbered"]);
    let tip = git(&filing, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &tip]);
    let kept = renumbered(&w.tree, 5);
    let own = std::fs::read_to_string(w.tree.join(&kept)).unwrap();
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    let parts = format!("{SPEC}/archive/tasks-done/");
    let listed = git(
        &w.root,
        &["ls-tree", "-r", "--name-only", &tip, "--", &parts],
    );
    let of_t90: Vec<&str> = listed.lines().filter(|l| l.contains("T90")).collect();
    assert_eq!(of_t90, [kept.as_str()]);
    let committed = git(&w.root, &["show", &format!("{tip}:{kept}")]);
    assert_eq!(committed.trim_end(), own.trim_end());
}
