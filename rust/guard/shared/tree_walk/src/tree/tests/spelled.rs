// The walk reads a program by its name however the command spells it: by a path (`/usr/bin/git`), with a `\` that skips an alias
// (`\git`), in quotes (`"git"`), or behind a wrapper itself spelled by a path (`/usr/bin/env git`). Read by its bare name alone,
// `/usr/bin/git worktree add <trees>/x` would be no write, and every guard that reads the walk would let it pass. A program whose
// name only ends in the one asked for (`/tmp/mygit`) is another program.

use super::{mirror, walk};
use crate::tree::command_head;

type Place = (Option<String>, &'static str, &'static str);

fn writes(cmd: &str, at: &str, m: &str) -> Vec<Place> {
    walk(cmd, Some(at), m, "/home/u")
        .targets
        .into_iter()
        .map(|t| (t.path, t.class, t.how))
        .collect()
}

const SPELLINGS: [&str; 16] = [
    "env -i ",
    "sudo -E -u x ",
    "nice -n 5 /usr/bin/",
    "timeout -k 5 60 ",
    "/usr/bin/",
    "\\",
    "command ",
    "env ",
    "/usr/bin/env ",
    "exec /usr/bin/",
    "sudo \\",
    "timeout 60 /usr/bin/",
    "A=1 /usr/local/bin/",
    // a program `xargs` runs, past its own options and their values
    "xargs -0 ",
    "xargs -I {} ",
    "/usr/bin/xargs -r -n 50 ",
];

#[test]
fn git_spelled_by_a_path_a_backslash_or_behind_a_wrapper_writes_what_git_writes() {
    let (_d, m, c) = mirror("spelled-git");
    for rest in [
        format!("git worktree add {m}/.worktrees/x HEAD"),
        format!("git -C {m} checkout -- a.py"),
        "git commit -m x".to_owned(),
    ] {
        let bare = writes(&rest, &c, &m);
        assert!(!bare.is_empty(), "{rest}");
        for s in SPELLINGS {
            assert_eq!(writes(&format!("{s}{rest}"), &c, &m), bare, "{s}{rest}");
        }
        let quoted = rest.replacen("git", "\"git\"", 1);
        assert_eq!(writes(&quoted, &c, &m), bare, "{quoted}");
    }
}

#[test]
fn a_file_tool_and_make_are_read_the_same_way() {
    let (_d, m, c) = mirror("spelled-tools");
    for rest in [
        format!("rm -rf {m}/.worktrees/x"),
        format!("cp /tmp/a {m}/b"),
        format!("sed -i s/a/b/ {m}/b"),
        "make static".to_owned(),
        format!("python3 -c 'open(\"{m}/b\", \"w\")'"),
    ] {
        let bare = writes(&rest, &c, &m);
        assert!(!bare.is_empty(), "{rest}");
        for s in SPELLINGS {
            assert_eq!(writes(&format!("{s}{rest}"), &c, &m), bare, "{s}{rest}");
        }
    }
}

// `sed`'s in-place switch is read in a cluster as it is alone, and a script or a file whose name only holds an `i` is not one.
#[test]
fn seds_in_place_switch_is_read_in_a_cluster() {
    let (_d, m, c) = mirror("spelled-sed");
    for sed in ["-i", "-i.bak", "-Ei", "-nEi.bak", "-E -i", "--in-place=.b"] {
        let cmd = format!("sed {sed} s/a/b/ {m}/b");
        assert!(!writes(&cmd, &c, &m).is_empty(), "{cmd}");
    }
    for sed in ["-n", "-E", "-ei", "-f i", "--silent"] {
        let cmd = format!("sed {sed} s/a/b/ {m}/b");
        assert!(writes(&cmd, &c, &m).is_empty(), "{cmd}");
    }
}

#[test]
fn a_program_whose_name_only_ends_in_git_is_not_git() {
    let (_d, m, c) = mirror("spelled-not");
    for cmd in [
        format!("/tmp/mygit worktree add {m}/.worktrees/x HEAD"),
        format!("mygit worktree add {m}/.worktrees/x HEAD"),
        format!("/tmp/git.sh worktree add {m}/.worktrees/x HEAD"),
        format!("legit worktree add {m}/.worktrees/x HEAD"),
        format!("/tmp/git/run worktree add {m}/.worktrees/x HEAD"),
        format!("/tmp/myrm -rf {m}/.worktrees/x"),
        // a lookup runs nothing
        "command -v git".to_owned(),
        "command -V make".to_owned(),
        format!("command -v rm {m}/.worktrees/x"),
    ] {
        assert_eq!(writes(&cmd, &c, &m), [], "{cmd}");
    }
}

#[test]
fn a_head_keeps_a_wrapper_spelled_by_its_path() {
    assert_eq!(
        command_head("A=1 /usr/bin/env B=2 /usr/bin/git status"),
        "/usr/bin/env /usr/bin/git status"
    );
    assert_eq!(
        command_head("/usr/bin/timeout 60 A=1 make x"),
        "/usr/bin/timeout 60 make x"
    );
}
