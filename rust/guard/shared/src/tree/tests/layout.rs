//! 463 T005 (step 2, unit G3): the walk's trees in both layouts (FR-008). Today's session clones stand under the mirror's
//! `.clones/`; the develop branch layout's trees under its `.worktrees/` (`layout::WORKTREES`), the coordinator's among them, each a
//! linked worktree whose `.git` is a file. A write there is a tree's, never the mirror's, and a `cd` into one is never rewritten.

use super::{classify, input, judge, mirror, walk};

/// A mirror whose coordinator tree stands at `.worktrees/coordinator`, its `.git` a worktree's file.
fn layout(tag: &str) -> (crate::tempdir::TempDir, String, String) {
    let d = crate::tempdir::TempDir::new(&format!("guard-tree-layout-{tag}"));
    let main = d.join("diagram");
    let tree = main.join(".worktrees/coordinator");
    std::fs::create_dir_all(main.join(".git/worktrees/coordinator")).unwrap();
    std::fs::create_dir_all(&tree).unwrap();
    let gitdir = main.join(".git/worktrees/coordinator");
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gitdir.display())).unwrap();
    (
        d,
        main.to_string_lossy().into_owned(),
        tree.to_string_lossy().into_owned(),
    )
}

#[test]
fn a_tree_under_either_layouts_directory_is_a_tree_never_the_mirror() {
    assert_eq!(
        [
            classify(Some("/m/.worktrees"), "/m"),
            classify(Some("/m/.worktrees/b1/x"), "/m"),
            classify(Some("/m/.clones/c/x"), "/m"),
            classify(Some("/m/.worktreesx/y"), "/m"),
            classify(Some("/m/x/.worktrees/y"), "/m"),
        ],
        ["clone", "clone", "clone", "main", "main"]
    );
    // a place known only by its start lies where that start does, in either layout
    let (_d, m, _c) = mirror("layout-under");
    for (cmd, class) in [
        (format!("echo x > {m}/.worktrees/b1/$X"), "clone"),
        (format!("echo x > {m}/.clones/b1/$X"), "clone"),
        (format!("echo x > {m}/.worktreesx/$X"), "main"),
    ] {
        let t = walk(&cmd, Some("/tmp"), &m, "/home/u").targets;
        assert_eq!(t[0].class, class, "{cmd}");
    }
}

#[test]
fn a_cd_into_a_layout_tree_is_left_and_a_write_there_allowed() {
    let (_d, m, c) = layout("cd");
    // the coordinator's own tree: no write in the mirror, nothing rewritten
    let v = judge(
        &input(&format!("cd {c} && touch a"), "/tmp"),
        &m,
        Some(&c),
        "/home/u",
        true,
    );
    assert_eq!((v.verdict, v.reason), ("allow", "no-write-in-main"));
    // a write standing in the mirror goes to the layout tree, and a cd into a layout tree in the same command is left as written
    let cmd = format!("cd {m}/.worktrees/b1 && ls; cd {m} && touch b");
    let v = judge(&input(&cmd, "/tmp"), &m, Some(&c), "/home/u", true);
    assert_eq!((v.verdict, v.reason), ("rewrite", "moved-to-clone"));
    assert_eq!(
        v.command.as_deref(),
        Some(format!("cd {m}/.worktrees/b1 && ls; cd {c} && touch b").as_str())
    );
    // standing in the mirror: `cd <tree>` prepended, the re-judged walk landing in the tree
    let v = judge(
        &input("touch c", &format!("{m}/sub")),
        &m,
        Some(&c),
        "/home/u",
        true,
    );
    assert_eq!((v.verdict, v.prepended), ("rewrite", Some(true)));
    assert_eq!(
        v.command.as_deref(),
        Some(format!("cd {c}/sub && touch c").as_str())
    );
}
