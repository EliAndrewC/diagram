// The guard on a main checkout in the develop branch layout (463 T013, FR-008; step 11's world, 476 T13): its `.git` the one
// registry, naming the coordinator's tree and a pool tree at `<checkout>/.worktrees/<role>` - a hand-made worktree refused, the
// pool's trees and caches kept, a mention and a scratch worktree passed.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::{decide, refusal, verb, ADD, REMOVE};
use crate::protocol::{Answer, Event};
use crate::shared::builder_pool::{write, Tree, COORDINATOR, LANE};
use crate::shared::session::Session;

// A registry entry for `<main>/.worktrees/<role>`, held by `tasks` (none: free).
fn held(main: &Path, role: &str, tasks: &[&str]) -> Tree {
    Tree {
        tree: main.join(".worktrees").join(role),
        feature: String::new(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        since: String::new(),
    }
}

// `trees` written to the main checkout's registry after the coordinator's entry, the layout's switch.
fn register(main: &Path, trees: &[Tree]) {
    let mut all = vec![held(main, "coordinator", &[COORDINATOR])];
    all.extend_from_slice(trees);
    write(&main.join(".git"), &all).unwrap();
}

// A main checkout `m` whose registry names the coordinator's tree and one free pool tree, `b1`, and a home with the cache; its
// `.clones/` holds only an old-shape leftover with a live reader (`.tools/`), no clone.
fn world(tag: &str) -> (crate::shared::tempdir::TempDir, PathBuf) {
    let dir = crate::shared::tempdir::TempDir::new(&format!("builder-pool-{tag}"));
    let main = dir.join("m");
    std::fs::create_dir_all(main.join(".git")).unwrap();
    std::fs::create_dir_all(main.join(".worktrees/coordinator")).unwrap();
    std::fs::create_dir_all(main.join(".clones/.tools")).unwrap();
    register(&main, &[held(&main, "b1", &[])]);
    (dir, main)
}

// The refusal `cmd` earns run from the coordinator's tree.
fn ask(cmd: &str, main: &Path) -> Option<&'static str> {
    let at = main.join(".worktrees/coordinator");
    refusal(
        cmd,
        &at.to_string_lossy(),
        main,
        "/h",
        Path::new("/h/.cache/l7r-cargo-target"),
    )
}

// States `BUILDER_TREES_FROM_POOL.made_by_pool`.
#[test]
fn a_worktree_made_by_hand_under_the_worktrees_directory_is_refused() {
    let (_d, main) = world("add");
    let m = main.to_string_lossy();
    for cmd in [
        format!("git -C {m} worktree add --detach {m}/.worktrees/b9 HEAD"),
        format!("git worktree add -q --detach {m}/.worktrees/land HEAD"),
        "git worktree add ../b9".to_owned(),
        format!("W={m}/.worktrees/x; cd /tmp && git -C {m} worktree add \"$W\""),
    ] {
        assert_eq!(ask(&cmd, &main), Some(ADD), "{cmd}");
    }
    for cmd in [
        "git worktree add --detach /tmp/t285/wt HEAD".to_owned(),
        format!("git log --grep 'git worktree add {m}/.worktrees/x'"),
        format!("echo git worktree add {m}/.worktrees/x"),
        // the directory itself is no tree under it
        format!("git worktree add {m}/.worktrees"),
        "git worktree list".to_owned(),
        "make builder-tree T=T285".to_owned(),
        "make land F=451 T=T285 NOTE=x".to_owned(),
    ] {
        assert_eq!(ask(&cmd, &main), None, "{cmd}");
    }
}

// States `BUILDER_TREES_FROM_POOL.removed_by_pool`.
#[test]
fn a_pool_tree_and_its_build_cache_are_not_removed_by_hand() {
    let (_d, main) = world("remove");
    let m = main.to_string_lossy();
    for cmd in [
        format!("git -C {m} worktree remove --force {m}/.worktrees/b1"),
        format!("git worktree move {m}/.worktrees/b1 {m}/.worktrees/b5"),
        "rm -rf ~/.cache/l7r-cargo-target/b1".to_owned(),
        "rm -rf $HOME/.cache/l7r-cargo-target".to_owned(),
        format!("rm -rf {m}/.worktrees/b1"),
        // the coordinator's tree is the registry's too, and a directory holding a pool tree
        format!("rm -rf {m}/.worktrees/coordinator"),
        format!("rm -rf {m}/.worktrees"),
    ] {
        assert_eq!(ask(&cmd, &main), Some(REMOVE), "{cmd}");
    }
    for cmd in [
        // not in the registry: a tree no pool adopted (membership is the registry), another cache, a file inside the cache
        format!("git -C {m} worktree remove --force {m}/.worktrees/b7"),
        "rm -rf ~/.cache/l7r-cargo-target/b7".to_owned(),
        "rm -f ~/.cache/l7r-cargo-target/b1/guard.failed".to_owned(),
        "git worktree remove /tmp/t285/wt".to_owned(),
        "git worktree prune".to_owned(),
        "grep -rn 'rm -rf ~/.cache/l7r-cargo-target/b1' docs".to_owned(),
    ] {
        assert_eq!(ask(&cmd, &main), None, "{cmd}");
    }
    assert_eq!((verb("ls x"), verb("git status")), (None, None));
}

// States `BUILDER_TREES_FROM_POOL.made_by_pool`.
// States `BUILDER_TREES_FROM_POOL.removed_by_pool`.
#[test]
fn the_guard_answers_logs_and_takes_its_escape_with_a_reason() {
    crate::shared::log::quiet();
    let (dir, main) = world("decide");
    crate::shared::env::set("HOME", dir.join("h"));
    let m = main.to_string_lossy();
    let run = |cmd: &str, cwd: &str| {
        let input = json!({"cwd": cwd, "tool_input": {"command": cmd}});
        let mut s = Session::from_input(&input);
        s.main_seam = Some(m.clone().into_owned());
        decide(
            &Event {
                name: "PreToolUse".to_owned(),
                input,
            },
            &s,
        )
    };
    let add = format!("git worktree add {m}/.worktrees/x");
    assert!(
        matches!(&run(&add, "")[..], [Answer::Refuse(t)] if t.contains("make builder-tree T=<task>"))
    );
    let cache = dir.join("h/.cache/l7r-cargo-target/b1");
    let rm = format!("rm -rf {}", cache.display());
    assert!(
        matches!(&run(&rm, &m)[..], [Answer::Refuse(t)] if t.contains("make builder-tree-drop TREE=<path> REASON="))
    );
    assert!(run(
        &format!("{add}  # BUILDER_TREE_OK: a fixture for a guard test"),
        ""
    )
    .is_empty());
    assert!(
        matches!(&run(&format!("{add}  # BUILDER_TREE_OK"), "")[..], [Answer::Refuse(t)] if t.contains("with no reason"))
    );
    assert!(
        run("ls", "").is_empty() && run("rm -rf /tmp/x", "").is_empty() && run("", "").is_empty()
    );
    // the cache's root named by its seam
    crate::shared::env::set("L7R_BUILDER_CACHE", "/elsewhere");
    assert!(run(&rm, &m).is_empty());
    assert!(matches!(
        &run("rm -rf /elsewhere/b1", &m)[..],
        [Answer::Refuse(_)]
    ));
}

// 461 T45: the lane's tree, held by `lane` (461 T13), is the registry's too: a hand removal or move of it, or an `rm` of its warm
// cache, is refused as a builder's tree is - `pools` leaves it out of the builders' counting, the guard reads the registry whole.
// States `BUILDER_TREES_FROM_POOL.removed_by_pool`.
#[test]
fn the_lane_s_tree_and_its_warm_cache_are_not_removed_by_hand() {
    let (_d, main) = world("lane");
    let m = main.to_string_lossy();
    register(&main, &[held(&main, "land", &[LANE])]);
    for cmd in [
        format!("git -C {m} worktree remove --force {m}/.worktrees/land"),
        format!("git worktree move {m}/.worktrees/land {m}/.worktrees/b5"),
        format!("rm -rf {m}/.worktrees/land"),
        "rm -rf ~/.cache/l7r-cargo-target/land".to_owned(),
    ] {
        assert_eq!(ask(&cmd, &main), Some(REMOVE), "{cmd}");
    }
    assert_eq!(ask("rm -rf ~/.cache/l7r-cargo-target/b1", &main), None);
}

// What a command's head does to a tree: a worktree verb that changes none is no verb, and a head the shell's quoting rules
// cannot split is still read by its words.
#[test]
fn a_head_is_read_by_its_verb() {
    assert_eq!(super::verb("git worktree list"), None);
    assert_eq!(super::verb("git status"), None);
    assert_eq!(super::verb("git worktree move a b"), Some("remove"));
    assert_eq!(super::verb("rm -rf 'unclosed"), Some("rm"));
    assert_eq!(super::verb("ls"), None);
}

// 451 T295: git and rm are read by name however the command spells them - `/usr/bin/git worktree add` passed (the walk read git
// by its bare name alone), `command git` too (the head keeps its wrapper, read as the program) - and a program whose name only
// ends in git is another program.
// States `BUILDER_TREES_FROM_POOL.made_by_pool`.
// States `BUILDER_TREES_FROM_POOL.removed_by_pool`.
#[test]
fn every_spelling_of_git_and_rm_is_refused_where_the_bare_one_is() {
    let (_d, main) = world("spelled");
    let m = main.to_string_lossy();
    for s in [
        "/usr/bin/",
        "\\",
        "command ",
        "env ",
        "/usr/bin/env ",
        "sudo /usr/bin/",
        "timeout 60 ",
        "sudo -u x env -i ",
        "nice \"",
        "xargs -0 ",
        "xargs -I {} ",
    ] {
        let close = if s.ends_with('"') { "\"" } else { "" };
        let add = format!("{s}git{close} worktree add --detach {m}/.worktrees/b9 HEAD");
        assert_eq!(ask(&add, &main), Some(ADD), "{add}");
        let remove = format!("{s}git{close} worktree remove --force {m}/.worktrees/b1");
        assert_eq!(ask(&remove, &main), Some(REMOVE), "{remove}");
        let rm = format!("{s}rm{close} -rf {m}/.worktrees/b1");
        assert_eq!(ask(&rm, &main), Some(REMOVE), "{rm}");
    }
    for cmd in [
        format!("/tmp/mygit worktree add --detach {m}/.worktrees/b9 HEAD"),
        format!("legit worktree add {m}/.worktrees/b9"),
        format!("/tmp/git/tool worktree add {m}/.worktrees/b9"),
        format!("/tmp/myrm -rf {m}/.worktrees/b1"),
    ] {
        assert_eq!(ask(&cmd, &main), None, "{cmd}");
    }
}
