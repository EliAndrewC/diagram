// Which git subcommands and options write a working tree, and which write git's own files or nothing.

use super::*;

// Git's writing options land where they name, relative to `-C` or the shell, and a read without one writes nothing. The options
// were found by searching each read-only subcommand's `--git-completion-helper` for one that names an output file or directory.
// Asserts SESSION_WRITES_IN_OWN_TREE.git_forms_read.
#[test]
fn a_git_option_that_writes_a_file_is_a_write_where_it_names() {
    let (_d, m, _c) = mirror("git-output");
    let h = "/home/u";
    let at = |cmd: &str| -> Vec<(Option<String>, &'static str)> {
        walk(cmd, Some(&m), &m, h)
            .targets
            .into_iter()
            .map(|t| (t.path, t.how))
            .collect()
    };
    let named = |p: &str| vec![(Some(p.to_owned()), "named")];
    let here = |p: &str| vec![(Some(format!("{m}{p}")), "shell")];
    assert_eq!(at("git diff --output=/tmp/x.patch"), named("/tmp/x.patch"));
    assert_eq!(at("git diff --output x.patch HEAD"), here("/x.patch"));
    assert_eq!(at("git -C /o log -p --output=l.txt"), named("/o/l.txt"));
    assert_eq!(at("git show --output=s.txt HEAD"), here("/s.txt"));
    assert_eq!(at("git diff-tree -p --output=/tmp/t HEAD"), named("/tmp/t"));
    assert_eq!(at("git range-diff --output=r a...b"), here("/r"));
    assert_eq!(at("git archive -o /tmp/a.tar HEAD"), named("/tmp/a.tar"));
    assert_eq!(at("git archive --output=a.tar HEAD"), here("/a.tar"));
    assert_eq!(at("git archive --output a.tar HEAD"), here("/a.tar"));
    assert_eq!(at("git format-patch -1"), here(""));
    assert_eq!(at("git format-patch -o /tmp/p -1"), named("/tmp/p"));
    assert_eq!(at("git format-patch --output-directory=p -1"), here("/p"));
    assert_eq!(
        at("git format-patch --output-directory /tmp/p -1"),
        named("/tmp/p")
    );
    assert_eq!(
        at("git format-patch --output=/tmp/one.patch -1"),
        named("/tmp/one.patch")
    );
    assert_eq!(at("git bundle create b.bundle HEAD"), here("/b.bundle"));
    assert_eq!(at("git bugreport"), here(""));
    assert_eq!(at("git diagnose -o /tmp/d"), named("/tmp/d"));
    // a stash still writes where git runs, save its `list` and `show`
    assert_eq!(at("git stash"), here(""));
    assert_eq!(at("git stash pop"), here(""));
    assert_eq!(at("git --config-env a.b=HOME stash"), here(""));
    for read in [
        "git stash list",
        "git stash show -p stash@{0}",
        "git diff",
        "git diff --stat HEAD",
        "git diff --output-indicator-new=+ HEAD",
        "git log --oneline -3",
        "git show HEAD:x",
        "git archive HEAD",
        "git format-patch --stdout -1",
        "git bundle verify b.bundle",
        "git bundle list-heads b.bundle",
        "git ls-files -o",
        "git status --porcelain",
        "git diff --outpu=/tmp/x",
    ] {
        assert!(at(read).is_empty(), "{read}");
    }
}

// A walk's writes as (path, how), standing in `m`, the home `/home/u`.
pub(super) fn git_writes(cmd: &str, m: &str) -> Vec<(Option<String>, &'static str)> {
    walk(cmd, Some(m), m, "/home/u")
        .targets
        .into_iter()
        .map(|t| (t.path, t.how))
        .collect()
}

// `git revert` writes the tree and commits, so it is a write where git runs, as `cherry-pick` is.
// Asserts SESSION_WRITES_IN_OWN_TREE.git_forms_read.
#[test]
fn a_git_revert_is_a_write_where_git_runs() {
    let (_d, m, _c) = mirror("git-revert");
    assert_eq!(
        git_writes("git revert --no-edit HEAD", &m),
        [(Some(m.clone()), "shell")]
    );
    assert_eq!(
        git_writes("git -C /o revert HEAD", &m),
        [(Some("/o".to_owned()), "named")]
    );
}

// The subcommands outside `GIT_WRITES`, each form by what git 2.53.0 writes with it. A form that changes a work tree writes where
// it lands: the new, removed or moved tree a `worktree`, `clone` or `init <dir>` names, or `config --file`'s file. Otherwise it
// writes where git runs (`switch`, `bisect`, `sparse-checkout`, `submodule`, a bare `init` of no directory). `config --global`
// writes the home's config. A form that writes only `.git` or nothing is no write.
// Asserts SESSION_WRITES_IN_OWN_TREE.git_forms_read.
#[test]
fn a_git_subcommand_writes_where_a_tree_changes_and_not_for_git_alone() {
    let (_d, m, _c) = mirror("git-tree");
    let at = |cmd: &str| git_writes(cmd, &m);
    let named = |p: &str| vec![(Some(p.to_owned()), "named")];
    let here = |p: &str| vec![(Some(format!("{m}{p}")), "shell")];
    assert_eq!(at("git worktree add --detach -q /tmp/w"), named("/tmp/w"));
    assert_eq!(at("git worktree add -b nb -q wt main"), here("/wt"));
    assert_eq!(at("git -C /o worktree add --detach w"), named("/o/w"));
    assert_eq!(at("git worktree remove --force /tmp/w"), named("/tmp/w"));
    assert_eq!(
        at("git worktree move /tmp/w w2"),
        [named("/tmp/w"), here("/w2")].concat()
    );
    assert_eq!(at("git clone -q /src/y /tmp/c"), named("/tmp/c"));
    assert_eq!(at("git clone -q -b other --depth 1 /src/y c"), here("/c"));
    assert_eq!(at("git clone -q -- /src/y d"), here("/d"));
    assert_eq!(at("git clone -q /src/y/"), here("/y"));
    assert_eq!(at("git clone -q --shared /src/y/.git"), here("/y"));
    assert_eq!(at("git clone -q https://h/o/r.git"), here("/r"));
    assert_eq!(at("git clone -q --bare /src/y"), here("/y.git"));
    assert_eq!(at("git clone --mirror h:o/r.git"), here("/r.git"));
    // a repository the walk cannot read: the clone lands where git runs. `$R` unassigned is empty, a `git clone` with no
    // repository, which git refuses, so a substitution stands here for the name the walk cannot read
    assert_eq!(at("git clone $(cat url)"), here(""));
    assert!(at("git clone $R").is_empty());
    assert_eq!(at("git init -q /tmp/i"), named("/tmp/i"));
    assert_eq!(at("git init -q -b main --template /t d"), here("/d"));
    assert_eq!(at("git init -q --bare /tmp/b.git"), named("/tmp/b.git"));
    assert_eq!(at("git init --bare"), here(""));
    assert_eq!(at("git -C /o switch main"), named("/o"));
    for cmd in [
        "git switch other",
        "git switch -",
        "git switch -c nb other",
        "git switch --detach other",
        "git switch --orphan nb",
        "git bisect start HEAD HEAD~7",
        "git bisect start --term-new fixed HEAD v1",
        "git bisect good",
        "git bisect skip",
        "git bisect reset",
        "git sparse-checkout set --cone d",
        "git sparse-checkout add e",
        "git sparse-checkout disable",
        "git submodule add /src/y sm",
        "git submodule --quiet update --init",
        "git submodule deinit -f sm",
        "git submodule foreach 'git pull'",
    ] {
        assert_eq!(at(cmd), here(""), "{cmd}");
    }
    assert_eq!(at("git config -f f.cfg a.b c"), here("/f.cfg"));
    assert_eq!(
        at("git config --file=/tmp/g.cfg --unset a.b"),
        named("/tmp/g.cfg")
    );
    assert_eq!(at("git config set --file x.cfg a.b c"), here("/x.cfg"));
    assert_eq!(at("git config -f x.cfg -e"), here("/x.cfg"));
    assert_eq!(
        at("git config --system --add a.b c"),
        named("/etc/gitconfig")
    );
}

// The forms of the same subcommands that write only `.git` or nothing are no write.
// Asserts SESSION_WRITES_IN_OWN_TREE.git_forms_read.
#[test]
fn a_git_subcommand_that_writes_only_git_or_nothing_is_no_write() {
    let (_d, m, _c) = mirror("git-none");
    for none in [
        "git worktree list",
        "git worktree list --porcelain",
        "git worktree prune -n --expire 1.day",
        "git worktree lock --reason x /tmp/w",
        "git worktree unlock /tmp/w",
        "git worktree repair",
        "git worktree add",
        "git clone",
        "git init",
        "git init -q",
        "git init -q .",
        "git -C /tmp/x init -q -b main",
        "git switch",
        "git switch -c nb",
        "git switch -C nb",
        "git switch --detach",
        "git bisect",
        "git bisect start",
        "git bisect start HEAD",
        "git bisect start HEAD -- d",
        "git bisect start --no-checkout HEAD v1",
        "git bisect log",
        "git bisect view",
        "git bisect visualize",
        "git bisect terms",
        "git sparse-checkout list",
        "git sparse-checkout check-rules --rules-file r",
        "git submodule",
        "git submodule status",
        "git submodule --quiet init",
        "git submodule sync --recursive",
        "git submodule summary",
        "git submodule absorbgitdirs",
        "git config user.name x",
        "git config set user.name x",
        "git config --local a.b c",
        "git config --worktree a.b c",
        "git config user.name",
        "git config --get user.name",
        "git config get user.name",
        "git config --list --show-origin",
        "git config --global -l",
        "git config --system --list",
        "git config -f f.cfg --get a.b",
        "git config get --file f.cfg a.b",
        "git config --blob HEAD:f a.b c",
        "git config --global --get-regexp x",
        "git fetch -q origin",
        "git fetch --dry-run origin",
        "git -C /o fetch -q",
        "git fetch origin main:main",
        "git notes add -m x",
        "git notes show",
        "git update-ref refs/heads/x HEAD",
        "git -C /o update-ref -d refs/x",
        "git symbolic-ref HEAD",
        "git symbolic-ref --short HEAD",
        "git symbolic-ref HEAD refs/heads/other",
    ] {
        assert!(git_writes(none, &m).is_empty(), "{none}");
    }
}
