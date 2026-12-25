// A git write in the GM's repository is told by the repository each git command lands in. The commands are 522 T67's replay of
// 2026-12-24 and the forms beside them; the copies and remotes stand in a scratch mount with real repositories.

use std::path::Path;

use super::{write, HOST};
use l7r_base::tempdir::TempDir;
use l7r_base::tool;

fn at(cmd: &str, cwd: &str) -> Option<String> {
    write(cmd, Some(cwd), "/home/u", HOST).map(|h| format!("{} {}", h.sub, h.place))
}

fn refused(cmd: &str) -> bool {
    at(cmd, "/diagram").is_some()
}

fn git(dir: &str, args: &[&str]) {
    let id = ["-C", dir, "-c", "user.name=t", "-c", "user.email=t@t"];
    let said = tool::ask(Path::new("/"), "git", &[&id, args].concat(), "");
    assert!(said.ok(), "{args:?}: {}", said.err);
}

#[test]
fn every_git_write_there_is_refused_however_the_repository_is_named() {
    // Asserts HOST_REPO_NO_GIT_WRITES.git_write_refused.
    for cmd in [
        // verbs the old list lacked
        "git -C /host-l7r-repo pull",
        "git -C /host-l7r-repo fetch origin",
        "git -C /host-l7r-repo branch -D old",
        "git -C /host-l7r-repo update-ref refs/heads/x HEAD",
        "git -C /host-l7r-repo config user.name x",
        "git -C /host-l7r-repo worktree prune",
        "git -C /host-l7r-repo init",
        "git -C /host-l7r-repo gc",
        "git -C /host-l7r-repo a-verb-nobody-listed",
        // the repository named another way
        "git --git-dir=/host-l7r-repo/.git commit -m x",
        "git --git-dir /host-l7r-repo/.git commit -m x",
        "GIT_DIR=/host-l7r-repo/.git git commit -m x",
        "export GIT_DIR=/host-l7r-repo/.git; git commit -m x",
        "GIT_DIR=/host-l7r-repo/.git; export GIT_DIR; git commit -m x",
        "git -C \"/host-l7r-repo\" commit -m x",
        "cd '/host-l7r-repo' && git commit -m x",
        "pushd /host-l7r-repo && git commit -m x",
        "cd /host-l7r-repo\ngit commit -m x",
        "R=/host-l7r-repo; git -C $R/setting add x",
        "for r in /diagram /host-l7r-repo; do git -C $r pull; done",
        "git -C / -C host-l7r-repo commit -m x",
        "git -C /host-l7r-repo/$sub commit -m x",
        "git push /host-l7r-repo HEAD:main",
        "git push -o x file:///host-l7r-repo HEAD:main",
        "git push --repo=/host-l7r-repo",
        "git push --repo /host-l7r-repo",
        "git clone /tmp/x /host-l7r-repo/y",
        "git config -f /host-l7r-repo/.git/config a.b c",
        // in a text a shell runs
        "bash -c 'cd /host-l7r-repo && git pull'",
        "eval 'git -C /host-l7r-repo pull'",
        "bash <<'EOF'\ngit -C /host-l7r-repo pull\nEOF",
        // after a lone `&`
        "sleep 1 & git -C /host-l7r-repo commit -m x",
        "git -C /host-l7r-repo log & git -C /host-l7r-repo push",
        // the repositories beside it, and gm-assistant's main tree
        "git -C /host-l7r-repo/simulator commit -m x",
        "git -C /host-l7r-repo/gm-assistant commit -m x",
        "git -C /host-l7r-repo/diagram commit -m x",
        "git -C /host-l7r-repo worktree add /host-l7r-repo/gm-assistant/.worktrees/a",
    ] {
        assert!(refused(cmd), "{cmd}");
    }
    assert_eq!(
        at("git commit -m x", "/host-l7r-repo/setting").as_deref(),
        Some("commit /host-l7r-repo/setting")
    );
}

#[test]
fn a_command_that_writes_nothing_there_passes() {
    // Asserts HOST_REPO_NO_GIT_WRITES.read_only_passes.
    for cmd in [
        "git -C /host-l7r-repo stash list 2>&1",
        "git -C /host-l7r-repo tag -l > /tmp/tags",
        "git -C /host-l7r-repo merge-base HEAD main",
        "git -C /host-l7r-repo log --grep commit",
        "git -C /host-l7r-repo log -- setting/add",
        "git -C /host-l7r-repo commit --help",
        "git -C /host-l7r-repo --version",
        // a write elsewhere on the same line
        "cd /host-l7r-repo && git log; cd /diagram && git commit -m x",
        "(cd /host-l7r-repo && git log); git commit -m x",
        "git -C /host-l7r-repo log && git commit -m x",
        "export GIT_DIR=/host-l7r-repo/.git; git log; unset GIT_DIR; git commit -m x",
        "export A=1; git commit -m 'about /host-l7r-repo'",
        "GIT_DIR=/host-l7r-repo/.git git log; git commit -m x",
        // a mention
        "echo 'git -C /host-l7r-repo commit -m x'",
        "git commit -m 'never cd /host-l7r-repo && git push'",
        "git -c a.b=/host-l7r-repo commit -m x",
        "git fetch /host-l7r-repo main",
        "git clone /host-l7r-repo /tmp/y",
        "git -C /host-l7r-repo config --global a.b c",
        "git push https://github.com/o/host-l7r-repo main",
        // a place the walk cannot know
        "cat /host-l7r-repo/README.md; git -C $(somewhere) commit -m x",
    ] {
        assert_eq!(at(cmd, "/diagram"), None, "{cmd}");
    }
}

// Each subcommand that both reads and writes, by its forms.
#[test]
fn a_subcommand_that_does_both_is_ruled_by_its_form() {
    // Asserts HOST_REPO_NO_GIT_WRITES.git_write_refused.
    // Asserts HOST_REPO_NO_GIT_WRITES.read_only_passes.
    for (sub, reads, writes) in [
        ("add", "-n a|--dry-run a", "a"),
        ("apply", "--check p|--stat p", "p|--stat --apply p"),
        ("bisect", "log", "start|good"),
        (
            "branch",
            "|-avv|--contains x|--sort x|-l x|--show-current",
            "x|-d x|-vD x|--move a b|--track x",
        ),
        ("bundle", "create f HEAD|verify f", "unbundle f"),
        ("commit", "--dry-run", "-m --dry-run|-n"),
        (
            "config",
            "a.b|get a.b|list|-l|--get a.b c",
            "a.b c|set a.b c|--unset a.b|-e|--file f a.b c",
        ),
        ("fsck", "", "--lost-found"),
        ("hash-object", "f", "-w f"),
        ("notes", "|show", "add -m x"),
        ("reflog", "|show HEAD", "expire --all"),
        ("remote", "|-v|show origin", "add x y|prune origin"),
        ("sparse-checkout", "list", "set a"),
        ("stash", "show", "|pop"),
        ("submodule", "|status", "update"),
        ("symbolic-ref", "HEAD", "HEAD refs/heads/x|-d HEAD"),
        (
            "tag",
            "|-n3|--contains x|--verify v1",
            "v1|-d v1|-am x v1|--message=x v1",
        ),
        ("worktree", "list", "add /tmp/x|lock x"),
    ] {
        for args in reads.split('|') {
            let cmd = format!("git -C /host-l7r-repo {sub} {args}");
            assert!(!refused(&cmd), "{cmd}");
        }
        for args in writes.split('|') {
            let cmd = format!("git -C /host-l7r-repo {sub} {args}");
            assert!(refused(&cmd), "{cmd}");
        }
    }
}

// A copy of gm-assistant takes the git of its own tree; a linked one shares its refs and config with the main tree, and a push goes
// where its remote is.
#[test]
fn a_gm_assistant_copy_takes_its_own_git_and_no_more() {
    // Asserts HOST_REPO_NO_GIT_WRITES.gm_assistant_copy_passes.
    let dir = TempDir::new("host-mount");
    let host = dir.path().to_string_lossy().into_owned();
    let gm = format!("{host}/gm-assistant");
    std::fs::create_dir(&gm).unwrap();
    git(&gm, &["init", "-q", "-b", "main"]);
    git(&gm, &["commit", "-q", "--allow-empty", "-m", "a"]);
    git(&gm, &["worktree", "add", "-q", "--detach", ".worktrees/w"]);
    git(&gm, &["clone", "-q", &gm, ".clones/c"]);
    git(&gm, &["update-ref", "refs/remotes/o/far", "HEAD"]);
    let hit = |cmd: &str| write(cmd, Some("/"), "/home/u", &host).map(|h| h.place);
    for cmd in [
        format!("git -C {gm} worktree add --detach .worktrees/n"),
        format!("git -C {gm} worktree remove .worktrees/w"),
        format!("git clone {gm} {gm}/.clones/n"),
        format!("git -C {gm}/.worktrees/w add a"),
        format!("cd {gm}/.worktrees/w/setting && git commit -m x"),
        format!("git -C {gm}/.worktrees/w switch --detach main"),
        format!("git -C {gm}/.worktrees/w checkout main"),
        format!("git -C {gm}/.worktrees/w checkout -- far"),
        format!("git -C {gm}/.worktrees/n commit -m x"),
        format!("git -C {gm}/.clones/c config a.b c"),
        format!("git -C {gm}/.clones/n branch -D x"),
        format!("git -C {gm}/.clones/c push https://github.com/o/r HEAD:main"),
    ] {
        assert_eq!(hit(&cmd), None, "{cmd}");
    }
    for cmd in [
        format!("git -C {gm}/.worktrees/w branch -D x"),
        format!("git -C {gm}/.worktrees/w config a.b c"),
        format!("git -C {gm}/.worktrees/w update-ref refs/heads/main HEAD"),
        format!("git -C {gm}/.worktrees/w switch -c x"),
        // a branch of this name made from the remote's
        format!("git -C {gm}/.worktrees/w checkout far"),
        format!("git -C {gm} worktree add -B main .worktrees/n"),
        format!("git -C {gm}/.worktrees/n tag v1"),
        format!("git -C {gm} worktree prune"),
        // its `origin` is the main tree it was cloned from, named or not
        format!("git -C {gm}/.clones/c push origin HEAD:x"),
        format!("git -C {gm}/.clones/c push"),
        format!("git -C {gm}/.clones/c push {gm} HEAD:x"),
        format!("git -C {gm}/.clones/c push ../.. HEAD:x"),
    ] {
        assert_eq!(hit(&cmd), Some(gm.clone()), "{cmd}");
    }
}
