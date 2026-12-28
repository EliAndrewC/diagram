// The README that a merge, a patch or a stash brings, over a real repository.

use std::path::Path;

use serde_json::json;

use super::super::hit;
use super::patches;
use l7r_hooks::protocol::Event;
use l7r_os::tempdir::TempDir;

fn git(dir: &Path, args: &[&str]) -> String {
    let mut git = std::process::Command::new("git");
    git.args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE");
    let done = l7r_os::spawn::output(&mut git).unwrap();
    assert!(done.status.success(), "{args:?}: {done:?}");
    String::from_utf8_lossy(&done.stdout).into_owned()
}

// A commit on `branch`, begun from `from`, for each file and its text in turn.
fn branch(dir: &Path, branch: &str, from: &str, files: &[(&str, &str)]) {
    git(dir, &["checkout", "-q", "-B", branch, from]);
    for (name, text) in files {
        let path = dir.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
        git(dir, &["add", "-A"]);
        git(dir, &["commit", "-qm", name]);
    }
}

// A repository at `work`, whose `develop` holds the GM's `docs/README.md`: `his` stands where `develop` does, `task` holds a
// README of a session's with `a.md` after it, `undone` one written and put back, `takes` the GM's removed, and `clean` none.
fn repo(name: &str) -> TempDir {
    let dir = TempDir::new(name);
    let d = dir.path();
    git(d, &["init", "-q", "-b", "develop"]);
    std::fs::write(d.join("a.md"), "one\n").unwrap();
    git(d, &["add", "-A"]);
    git(d, &["commit", "-qm", "base"]);
    branch(
        d,
        "task",
        "HEAD",
        &[("sub/README.md", "a session's\n"), ("a.md", "two\n")],
    );
    branch(d, "clean", "develop", &[("b.md", "b\n")]);
    branch(d, "work", "develop", &[("c.md", "c\n")]);
    branch(d, "develop", "develop", &[("docs/README.md", "the GM's\n")]);
    git(d, &["branch", "his"]);
    branch(
        d,
        "undone",
        "develop",
        &[
            ("docs/README.md", "ours\n"),
            ("docs/README.md", "the GM's\n"),
        ],
    );
    branch(d, "takes", "develop", &[]);
    git(d, &["rm", "-q", "docs/README.md"]);
    git(d, &["commit", "-qm", "gone"]);
    git(d, &["checkout", "-q", "work"]);
    dir
}

// What the guard names in `cmd`, run in `cwd` of the repository: the README's path from its top.
fn at(dir: &TempDir, cwd: &str, cmd: &str) -> Option<String> {
    let main = dir.path().to_string_lossy().into_owned();
    let cwd = dir.path().join(cwd);
    let input = json!({"tool_name": "Bash", "tool_input": {"command": cmd}, "cwd": cwd});
    let event = Event {
        name: "PreToolUse".to_owned(),
        input,
    };
    let found = hit(&event, &main, "/home/u")?;
    let file = found.split(", which git ").next().unwrap_or(&found);
    Some(file.trim_start_matches(&format!("{main}/")).to_owned())
}

fn judged(dir: &TempDir, cwd: &str, refused: &[(&str, &str)], passed: &[&str]) {
    for (cmd, file) in refused {
        assert_eq!(at(dir, cwd, cmd).as_deref(), Some(*file), "{cmd}");
    }
    for cmd in passed {
        assert_eq!(at(dir, cwd, cmd), None, "{cmd}");
    }
}

// Catches a session's README brought by the commits of a branch, and the GM's own, which an integration branch holds, refused with it.
// Asserts README_WRITTEN_BY_GM.readme_refused.
#[test]
fn a_readme_of_commits_no_integration_branch_holds_is_refused() {
    let dir = repo("readme-by-merge");
    let (ours, his) = ("sub/README.md", "docs/README.md");
    let refused = [
        ("git merge task", ours),
        ("git merge -s ort --no-edit -m 'the merge' clean task", ours),
        ("bash -c 'git merge task'", ours),
        ("git cherry-pick task~1", ours),
        ("git cherry-pick -s develop..task", ours),
        ("git cherry-pick takes", his),
        ("git revert develop", his),
    ];
    let passed = [
        "git merge develop",
        "git merge his",
        "git merge clean",
        "git merge undone",
        "git merge",
        "git merge --abort",
        "git merge $NONE",
        "git merge nosuch",
        "git pull",
        "git pull origin develop",
        "git cherry-pick task",
        "git cherry-pick develop",
        "git revert clean",
        "git -C /tmp merge task",
        "git log task",
    ];
    // a pull's remote branch is asked for by the name it was fetched under
    git(dir.path(), &["update-ref", "refs/remotes/o/task", "task"]);
    judged(&dir, "", &[("git pull o task:x", ours)], &[]);
    judged(&dir, "", &refused, &passed);
    // a HEAD moved before the merge is not the one that holds the README now
    git(dir.path(), &["checkout", "-q", "--detach", "task"]);
    judged(
        &dir,
        "",
        &[("git switch --detach develop && git merge task", ours)],
        &["git merge task"],
    );
    git(dir.path(), &["checkout", "-q", "work"]);
    // the strategy `ours` keeps none of the GM's text
    let dropped = [
        ("git merge -s ours develop", his),
        ("git merge --strategy=ours develop", his),
    ];
    judged(&dir, "", &dropped, &["git merge -X ours develop"]);
    // the GM's README taken away where it stands, and one that a branch without it never had
    judged(&dir, "", &[], &["git merge takes"]);
    git(dir.path(), &["checkout", "-q", "develop"]);
    judged(&dir, "", &[("git merge takes", his)], &["git merge clean"]);
    git(dir.path(), &["checkout", "-q", "work"]);
    // a merge of the upstream names nothing
    git(dir.path(), &["branch", "-q", "--set-upstream-to=task"]);
    judged(&dir, "", &[("git merge", ours), ("git pull -q", ours)], &[]);
}

// Catches a README that a patch changes, removes or renames, from a file, its stdin or a heredoc.
// Asserts README_WRITTEN_BY_GM.readme_refused.
#[test]
fn a_readme_a_patch_names_is_refused() {
    let dir = repo("readme-by-patch");
    let d = dir.path();
    let save = |name: &str, args: &[&str]| std::fs::write(d.join(name), git(d, args)).unwrap();
    save("ours.patch", &["diff", "develop~1", "task"]);
    save("mail", &["format-patch", "--stdout", "develop~1..task"]);
    save("clean.patch", &["diff", "develop~1", "clean"]);
    git(d, &["checkout", "-q", "develop"]);
    git(d, &["mv", "docs/README.md", "docs/old.md"]);
    save("moved.patch", &["diff", "-M", "HEAD"]);
    git(d, &["reset", "-q", "--hard"]);
    let (ours, his) = ("sub/README.md", "docs/README.md");
    let text = std::fs::read_to_string(d.join("ours.patch")).unwrap();
    let heredoc = format!("git apply <<'E'\n{text}E");
    let made = format!("cat > p <<'E'\n{text}E\ngit apply p");
    let whole = format!("git apply {}/ours.patch", d.display());
    let refused = [
        ("git apply ours.patch", ours),
        ("git apply --index -p1 ours.patch", ours),
        ("git apply --stat --apply ours.patch", ours),
        ("git apply < ours.patch", ours),
        ("cat ours.patch | git apply -", ours),
        ("git apply moved.patch", his),
        ("git apply -R moved.patch", his),
        ("git am mail", ours),
        ("git am -3 < mail", ours),
        (whole.as_str(), ours),
        (heredoc.as_str(), ours),
        (made.as_str(), ours),
    ];
    let passed = [
        "git apply clean.patch",
        "git apply --check ours.patch",
        "git apply --exclude=sub/README.md ours.patch",
        "git apply --exclude sub/README.md ours.patch",
        "git apply $NONE",
        "git am --abort",
        "cat ours.patch",
    ];
    judged(&dir, "", &refused, &passed);
    // an `apply` in a directory leaves out the files outside it, and an `am` takes them
    judged(
        &dir,
        "docs",
        &[("git am ../mail", ours)],
        &["git apply ../ours.patch"],
    );
}

// Catches a README that a stash holds, one git did not track among them, and the command's own stash taken for another's.
// Asserts README_WRITTEN_BY_GM.readme_refused.
#[test]
fn a_readme_a_stash_holds_is_refused() {
    let dir = repo("readme-by-stash");
    let d = dir.path();
    std::fs::write(d.join("README"), "ours\n").unwrap();
    git(d, &["stash", "-q", "-u"]);
    judged(
        &dir,
        "",
        &[
            ("git stash pop -q", "README"),
            ("git stash apply stash@{0}", "README"),
        ],
        &["git stash", "git stash list", "git stash apply $NONE"],
    );
    std::fs::write(d.join("a.md"), "three\n").unwrap();
    git(d, &["stash", "-q"]);
    judged(
        &dir,
        "",
        &[("git stash pop stash@{1}", "README")],
        &["git stash pop", "git stash; make; git stash pop"],
    );
}

// Catches a repository named by its git directory, where git knows no work tree, passed unseen.
// Asserts README_WRITTEN_BY_GM.tree_bounds.
#[test]
fn a_repository_named_by_its_git_directory_is_judged() {
    let dir = repo("readme-by-git-dir");
    let d = dir.path();
    git(d, &["worktree", "add", "-q", "--detach", "linked", "work"]);
    std::fs::write(d.join("README"), "ours\n").unwrap();
    git(d, &["stash", "-q", "-u", "--", "README"]);
    let top = d.display();
    let ours = "sub/README.md";
    let whole = format!("git --git-dir={top}/.git merge task");
    let linked = format!("git --git-dir={top}/.git/worktrees/linked merge task");
    let refused = [
        ("GIT_DIR=.git git merge task", ours),
        ("export GIT_DIR=.git; git cherry-pick task~1", ours),
        ("git --git-dir .git stash pop", "README"),
        (whole.as_str(), ours),
        (linked.as_str(), "linked/sub/README.md"),
    ];
    judged(&dir, "", &refused, &["GIT_DIR=.git git merge develop"]);
}

// The refusal says how the rest is brought, for each of the three sources.
// Asserts README_WRITTEN_BY_GM.readme_refused.
#[test]
fn the_refusal_names_the_way_to_the_rest() {
    let dir = repo("readme-by-way");
    let d = dir.path();
    let main = d.to_string_lossy().into_owned();
    std::fs::write(d.join("ours.patch"), git(d, &["diff", "develop~1", "task"])).unwrap();
    std::fs::write(d.join("README"), "ours\n").unwrap();
    git(d, &["stash", "-q", "-u", "--", "README"]);
    for (cmd, said) in [
        ("git merge task", "sub/README.md, which git merge brings; for the rest, `git checkout <commit> -- <other files only that side changed>`"),
        ("git apply ours.patch", "sub/README.md, which git apply brings; for the rest, add `--exclude=<its path as the patch names it>`"),
        ("git stash pop", "README, which git stash brings; for the rest, `git checkout <stash> -- <other files with no edits of yours>`"),
    ] {
        let input = json!({"tool_name": "Bash", "tool_input": {"command": cmd}, "cwd": main});
        let found = hit(&Event { name: "PreToolUse".to_owned(), input }, &main, "/home/u");
        assert_eq!(found, Some(format!("{main}/{said}")));
    }
}

// Catches a patch that another program makes, which nothing reads beforehand, left unmarked for the look after the command.
// Asserts README_WRITTEN_BY_GM.script_judged_after.
#[test]
fn a_command_that_applies_a_patch_is_looked_at_after() {
    for cmd in [
        "git show x | git apply",
        "git -C d am $P",
        "(git apply p)",
        "cd d && patch -p1 < p",
    ] {
        assert!(patches(cmd), "{cmd}");
    }
    for cmd in ["git stash apply", "git commit -m 'git apply'", "make apply"] {
        assert!(!patches(cmd), "{cmd}");
    }
}
