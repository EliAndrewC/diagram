// The guard on a main checkout in the develop branch layout: its `.git` is the one registry, naming the coordinator's tree and a
// pool tree under `.worktrees/`. A worktree made by hand is refused, the pool's trees and caches are kept, and a mention and a
// scratch worktree pass.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::{decide, refusal, verb, ADD, REMOVE};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;
use karo_text::builder_pool::{write, Tree, COORDINATOR, LANE};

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

// A main checkout `m` whose registry names the coordinator's tree and one free pool tree, `b1`, and a home with the cache. Its
// `.clones/` holds a tools directory and no clone.
fn world(tag: &str) -> (karo_os::tempdir::TempDir, PathBuf) {
    let dir = karo_os::tempdir::TempDir::new(&format!("builder-pool-{tag}"));
    let main = dir.join("m");
    std::fs::create_dir_all(main.join(".git")).unwrap();
    std::fs::create_dir_all(main.join(".worktrees/coordinator")).unwrap();
    std::fs::create_dir_all(main.join(".clones/.tools")).unwrap();
    register(&main, &[held(&main, "b1", &[])]);
    (dir, main)
}

// The add refusal names `.worktrees/`, a directory the guard refuses, and sends a scratch tree outside it and the clones directory,
// so that one moved elsewhere under `.worktrees/` is not refused again.
// Asserts BUILDER_TREES_FROM_POOL.made_by_pool.
#[test]
fn the_add_refusal_names_the_worktrees_directory_and_a_scratch_place_outside_both() {
    assert!(ADD.contains("main checkout's .worktrees/"), "{ADD}");
    assert!(ADD.contains("goes outside both, under /tmp"), "{ADD}");
    assert!(!ADD.contains("outside the clones directory"), "{ADD}");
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

// Asserts BUILDER_TREES_FROM_POOL.made_by_pool.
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

// Asserts BUILDER_TREES_FROM_POOL.removed_by_pool.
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
    // the cache a link to the external drive: its folder there is guarded too, and the link itself
    let caches = main.parent().unwrap().join("h/.cache/l7r-cargo-target");
    let _ = std::fs::remove_dir_all(caches.join("b1"));
    std::fs::create_dir_all(&caches).unwrap();
    std::os::unix::fs::symlink("/ext/builds/b1", caches.join("b1")).unwrap();
    let here = |cmd: &str| refusal(cmd, &m, &main, "/h", &caches);
    assert_eq!(here("rm -rf /ext/builds/b1"), Some(REMOVE));
    let link = format!("rm -rf {}/b1", caches.display());
    assert_eq!(here(&link), Some(REMOVE));
    assert_eq!(here("rm -rf /ext/builds/b7"), None);
}

// Asserts BUILDER_TREES_FROM_POOL.made_by_pool.
// Asserts BUILDER_TREES_FROM_POOL.removed_by_pool.
#[test]
fn the_guard_answers_logs_and_takes_its_escape_with_a_reason() {
    karo_os::log::quiet();
    let (dir, main) = world("decide");
    karo_text::env::set("HOME", dir.join("h"));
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
    let mv = format!("mv {} /tmp", cache.display());
    assert!(matches!(&run(&mv, &m)[..], [Answer::Refuse(t)] if t == REMOVE));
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
    karo_text::env::set("KARO_BUILDER_CACHE", "/elsewhere");
    assert!(run(&rm, &m).is_empty());
    assert!(matches!(
        &run("rm -rf /elsewhere/b1", &m)[..],
        [Answer::Refuse(_)]
    ));
}

// The lane's tree is the registry's too: a removal or move of it by hand, or an `rm` of its warm cache, is refused as a builder's
// tree is. `pools` leaves it out of the builders' count; the guard reads the registry whole.
// Asserts BUILDER_TREES_FROM_POOL.removed_by_pool.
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

// Git takes a worktree by its path's last whole components before it reads the operand as a path from where it runs
// (`find_worktree_by_suffix`), so `git worktree remove b1` removes a pool tree from any directory. A pool tree named so is refused
// wherever the call is made; a move's destination is read as a path alone.
// Asserts BUILDER_TREES_FROM_POOL.removed_by_pool.
#[test]
fn a_pool_tree_named_by_its_last_components_is_not_removed_by_hand() {
    let (_d, main) = world("suffix");
    let m = main.to_string_lossy();
    for cmd in [
        "git worktree remove b1".to_owned(),
        "git worktree remove --force .worktrees/b1".to_owned(),
        "cd /tmp && git worktree move b1 /tmp/b5".to_owned(),
        format!("git -C {m} worktree move -f b1 /tmp/b5"),
        "git worktree remove -- b1".to_owned(),
        format!(
            "git worktree remove {}",
            main.join(".worktrees/b1")
                .to_string_lossy()
                .trim_start_matches('/')
        ),
    ] {
        assert_eq!(ask(&cmd, &main), Some(REMOVE), "{cmd}");
    }
    for cmd in [
        // not on a component boundary, another tree, a move's destination, no operand
        "git worktree remove worktrees/b1",
        "git worktree remove 1",
        "git worktree remove b7",
        "git worktree move /tmp/x b1",
        "git worktree remove",
        "git worktree remove $W",
    ] {
        assert_eq!(ask(cmd, &main), None, "{cmd}");
    }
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

// Git and rm are read by name however the command spells them, by a path (`/usr/bin/git`) or behind a wrapper (`command git`), and
// a program whose name only ends in git is another program.
// Asserts BUILDER_TREES_FROM_POOL.made_by_pool.
// Asserts BUILDER_TREES_FROM_POOL.removed_by_pool.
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

// What leaves the next builder as cold as a removal does: a plain `mv` of a pool tree, its cache or a directory holding either, and
// an `rm` or `mv` of what the cache holds: a directory in it, or a glob taking one or every file of one. A single file of it, a
// glob of some files, and an `mv` whose destination alone is the pool's lose nothing warm.
// Asserts BUILDER_TREES_FROM_POOL.removed_by_pool.
#[test]
fn a_hand_move_and_an_emptied_cache_are_refused_as_a_removal_is() {
    let (dir, main) = world("chill");
    let m = main.to_string_lossy();
    let caches = dir.join("h/.cache/l7r-cargo-target");
    for d in ["b1/debug/deps", "b1/tool", "b7/debug"] {
        std::fs::create_dir_all(caches.join(d)).unwrap();
    }
    for f in [
        "guard.failed",
        "build.log",
        "tool/karo-gate.build.json",
        "debug/deps/liba-1.rlib",
        "debug/deps/libb-1.rlib",
    ] {
        std::fs::write(caches.join("b1").join(f), "").unwrap();
    }
    let home = dir.join("h");
    let ask = |cmd: &str| {
        let at = main.join(".worktrees/coordinator");
        refusal(
            cmd,
            &at.to_string_lossy(),
            &main,
            &home.to_string_lossy(),
            &caches,
        )
    };
    let c = "~/.cache/l7r-cargo-target";
    for cmd in [
        format!("mv {m}/.worktrees/b1 /tmp/b1"),
        format!("mv ../b1 {m}/.worktrees/b5"),
        format!("mv {c}/b1 {c}/b1.old"),
        format!("/usr/bin/mv -f {c} /tmp/caches"),
        format!("mv -t /tmp {c}/b7 {c}/b1"),
        format!("mv -ft /tmp {c}/b1"),
        format!("mv --target-directory /tmp {c}/b1"),
        format!("mv --target-directory=/tmp {c}/b1"),
        format!("mv -t/tmp {c}/b1"),
        format!("for t in b7 b1; do mv {c}/$t /tmp; done"),
        // a source an earlier turn of the loop named as its destination
        format!("for t in /tmp/x {c}/b1; do mv $t {c}/b1; done"),
        format!("mv {c}/b1/debug /tmp"),
        format!("rm -rf {c}/b1/*"),
        format!("cd {c}/b1 && rm -rf *"),
        format!("rm -rf {c}/b1/debug"),
        format!("rm -rf {c}/b1/debug/deps/"),
        format!("rm -rf {c}/b1/{{guard.failed,tool}}"),
        format!("rm -rf {c}/b{{1..3}}"),
        format!("rm -rf {c}/b1/de*"),
        format!("rm -rf {c}/b1/*/deps"),
        format!("rm -f {c}/b1/debug/deps/*"),
        // a glob over the trees or the caches themselves
        format!("rm -rf {c}/*"),
        format!("rm -rf {c}/b[0-9]"),
        format!("rm -rf {c}/b*/debug"),
        format!("rm -rf {m}/.worktrees/*"),
        format!("rm -rf {c}/{{b7,b1}}"),
        format!("rm -rf {m}/.work*"),
    ] {
        assert_eq!(ask(&cmd), Some(REMOVE), "{cmd}");
    }
    for cmd in [
        // the destination loses nothing
        format!("mv /tmp/x {c}"),
        format!("mv /tmp/x {m}/.worktrees/b1"),
        "mv /tmp/x ~".to_owned(),
        format!("mv -t {c}/b1 /tmp/x /tmp/y"),
        format!("mv {c}/b7 /tmp"),
        // one file, some files, what is not there, another tree's cache
        format!("rm -f {c}/b1/guard.failed"),
        format!("rm -f {c}/b1/tool/karo-gate.build.json"),
        format!("mv {c}/b1/build.log /tmp"),
        format!("rm -f {c}/b1/*.log"),
        format!("rm -f {c}/b1/debug/deps/liba-*"),
        format!("rm -rf {c}/b1/none {c}/b1/none/* {c}/b1/no*"),
        format!("rm -rf {c}/b7/*"),
        format!("rm -rf {c}/karo-file-staged-[0-9]*"),
        format!("rm -rf {m}/.worktrees/b1/target"),
        // a glob matches no hidden name: the home's `.cache`, the checkout's `.worktrees`
        "rm -rf ~/*".to_owned(),
        format!("rm -rf {m}/*"),
        format!("grep -n 'mv {c}/b1 /tmp' notes.md"),
        "mv".to_owned(),
    ] {
        assert_eq!(ask(&cmd), None, "{cmd}");
    }
}
