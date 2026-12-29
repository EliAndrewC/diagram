// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused
//
// The git writes of a command as git is given them, for a guard that asks git which files one takes: a write that names a directory, a
// stash or a patch does not say it in its words.

use std::path::Path;

use super::{git_args, git_operands, in_order, patched, Way};
use crate::tree::{normpath, walk_judged, GitRun};

// What the `git apply`s of a command that run at one place take, told from the words and the disk as they stand before it runs.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Applied {
    // The files the patches already on disk name, each from the repository's top.
    pub names: Vec<String>,
    // The command's own diffs, to ask git for their names, where a patch is one the command writes by `git diff|show > p`.
    pub diffs: Vec<DiffRun>,
    // The command adds files to the index, so a diff of it may name one git does not yet track.
    pub adds: bool,
}

// One `git diff` or `git show` to ask: where it runs, and its words.
#[derive(Debug, PartialEq, Eq)]
pub struct DiffRun {
    pub at: String,
    pub sub: String,
    pub args: Vec<String>,
}

// What the applies of `command` run at `at` take; None where it cannot be told: a patch named by what the walk cannot read, one something
// but a diff writes, a root or a prefix moved, or a revision moved before it. A loop's patches are each read.
#[must_use]
pub fn applied(command: &str, cwd: &str, home: &str, at: &str) -> Option<Applied> {
    let walk = walk_judged(command, Some(cwd).filter(|c| !c.is_empty()), "", home);
    let diffing = |head: &str| matches!(git_args(head), Some((s, _)) if s == "diff" || s == "show");
    // each file the command writes, with whether a diff's redirect writes it
    let made: Vec<(&str, bool)> = walk
        .targets
        .iter()
        .filter(|t| t.how != "read")
        // an appended diff leaves what the file held, which is not read
        .filter_map(|t| {
            let diff = t.redirect && !t.head.contains(">>") && diffing(&t.head);
            Some((t.path.as_deref()?, diff))
        })
        .collect();
    let (mut out, mut by_diff, mut seen) = (Applied::default(), false, false);
    for run in walk.gits.iter().filter(|g| g.sub == "apply") {
        if run.at.as_deref() != Some(at) {
            continue;
        }
        let (ops, flags) = git_operands(&run.args, &["--directory", "--include", "--exclude"]);
        if flags.contains(&"--directory") {
            return None;
        }
        let strip = flags
            .iter()
            .find_map(|f| f.strip_prefix("-p").and_then(|n| n.parse().ok()))
            .unwrap_or(1);
        for op in ops {
            if op.contains(['$', '`']) {
                return None;
            }
            let p = if op.starts_with('/') {
                normpath(op)
            } else {
                normpath(&format!("{at}/{op}"))
            };
            let writers: Vec<bool> = made.iter().filter(|m| m.0 == p).map(|m| m.1).collect();
            if writers.is_empty() {
                out.names
                    .extend(patched(&std::fs::read_to_string(&p).ok()?, strip));
            } else if strip == 1 && writers.iter().all(|diff| *diff) {
                by_diff = true;
            } else {
                return None;
            }
            seen = true;
        }
    }
    if by_diff {
        if moves_a_ref(command) || walk.gits.iter().any(moves_first) {
            return None;
        }
        for run in &walk.gits {
            out.adds |= run.sub == "add";
            out.diffs.extend(asked(run)?);
        }
    }
    seen.then_some(out)
}

// Whether a git run may change what a diff of the command says, past the files the diff is asked for now. An apply's own files are
// those of the patches judged here.
fn moves_first(run: &GitRun) -> bool {
    run.sub != "apply" && unsettles(&run.sub, &run.args, !run.args.iter().any(|a| a == "--"))
}

// The diff to ask git for `run`'s files: Some(None) where it makes no patch, None where its names cannot be asked. A pathspec the
// walk cannot read drops them all, which names more files, never fewer.
fn asked(run: &GitRun) -> Option<Option<DiffRun>> {
    if run.sub != "diff" && run.sub != "show" {
        return Some(None);
    }
    let cut = run.args.iter().position(|a| a == "--");
    let (head, paths) = run.args.split_at(cut.unwrap_or(run.args.len()));
    let has = |names: &[&str]| head.iter().any(|a| names.iter().any(|n| a.starts_with(n)));
    // a `show` of `<rev>:<path>` prints a blob
    let blob = run.sub == "show" && head.iter().any(|a| !a.starts_with('-') && a.contains(':'));
    let listing = has(&[
        "--stat",
        "--numstat",
        "--shortstat",
        "--name-",
        "--quiet",
        "--check",
    ]);
    if blob || (listing && !head.iter().any(|a| a == "-p" || a == "--patch")) {
        return Some(None);
    }
    let moved = [
        "--output",
        "--relative",
        "--no-prefix",
        "--src-prefix",
        "--dst-prefix",
        "--no-index",
    ];
    let unread = |a: &String| a.contains(['$', '`']);
    if has(&moved) || head.iter().any(unread) {
        return None;
    }
    let at = run.at.clone().filter(|d| Path::new(d).is_dir())?;
    let shaping = ["-p", "-u", "--patch", "--binary", "--full-index", "--stat"];
    let mut args: Vec<String> = head
        .iter()
        .filter(|a| !shaping.contains(&a.as_str()))
        .cloned()
        .collect();
    if !paths.iter().any(unread) {
        args.extend_from_slice(paths);
    }
    Some(Some(DiffRun {
        at,
        sub: run.sub.clone(),
        args,
    }))
}

// One git write that brings text other than the committed one.
#[derive(Debug, PartialEq, Eq)]
pub struct GitWrite {
    // Where git runs.
    pub at: String,
    pub sub: String,
    pub args: Vec<String>,
    // The paths it names, a directory or a glob among them as written; where git runs, for a stash or a patch the walk cannot read.
    pub paths: Vec<String>,
    // The verb of each earlier `git stash` of the command that adds to the stashes or takes from them, so moves their numbers.
    pub stashes: Vec<String>,
    // An earlier git command of the command may move a revision or leave a conflict ([`unsettles`]), so what git answers before the
    // command runs is not what stands at this write.
    pub unsettled: bool,
}

// The git writes of `command`, run where `cwd` stands, in its order, a discard left out.
#[must_use]
pub fn git_writes(command: &str, cwd: &str, home: &str) -> Vec<GitWrite> {
    let mut out = Vec::new();
    let (mut stashes, mut unsettled) = (Vec::new(), moves_a_ref(command));
    for (t, files) in in_order(command, cwd, home) {
        let git = git_args(&t.head).filter(|_| !t.redirect);
        let Some((sub, args)) = git else {
            continue;
        };
        let moved = moves_stashes(&sub, &args);
        let unsettles = unsettles(&sub, &args, files.is_empty());
        let paths: Vec<String> = files
            .into_iter()
            .filter_map(|(path, way)| (way == Way::Change).then_some(path))
            .collect();
        // a write the walk cannot place names no path
        if let Some(at) = t.path.filter(|_| !paths.is_empty()) {
            out.push(GitWrite {
                at,
                sub,
                args,
                paths,
                stashes: stashes.clone(),
                unsettled,
            });
        }
        unsettled |= unsettles;
        stashes.extend(moved);
    }
    out
}

// Whether a git command somewhere in `command` moves a revision and writes no tree, so is none of the walk's targets: it is read from the
// command's words, wherever it stands among them.
fn moves_a_ref(command: &str) -> bool {
    command
        .split([';', '&', '|', '\n', '(', ')', '`'])
        .filter_map(git_args)
        .any(|(sub, _)| ["fetch", "remote", "symbolic-ref", "update-ref"].contains(&sub.as_str()))
}

// Whether a git command may move a revision or leave a conflict: a branch switched to does, a `checkout` of named files does not.
fn unsettles(sub: &str, args: &[String], no_files: bool) -> bool {
    match sub {
        "checkout" => no_files,
        "stash" => matches!(args.first().map(String::as_str), Some("pop" | "apply")),
        _ => [
            "am",
            "apply",
            "branch",
            "cherry-pick",
            "commit",
            "merge",
            "pull",
            "rebase",
            "reset",
            "revert",
            "switch",
            "tag",
        ]
        .contains(&sub),
    }
}

// The verb of a `git stash` that moves the stashes' numbers, `stash` alone or with flags alone being `push`; None for any other command.
fn moves_stashes(sub: &str, args: &[String]) -> Option<String> {
    let first = args.first().map_or("push", String::as_str);
    let verb = if first.starts_with('-') || first == "save" {
        "push"
    } else {
        first
    };
    (sub == "stash" && matches!(verb, "push" | "pop" | "drop" | "clear")).then(|| verb.to_owned())
}

#[cfg(test)]
mod tests {
    use super::{applied, git_writes, DiffRun};
    use karo_os::tempdir::TempDir;

    // Each write comes with where it runs and the paths it names, a discard, a read and a redirect left out, and each earlier
    // command that moved the stashes is told.
    // Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused.
    #[test]
    fn a_git_write_comes_with_its_place_its_words_and_its_paths() {
        let dir = TempDir::new("written-gits");
        std::fs::create_dir(dir.path().join("docs")).unwrap();
        let d = dir.path().to_string_lossy().into_owned();
        let docs = format!("{d}/docs");
        let read = |cmd: &str| -> Vec<(String, String, Vec<String>, String)> {
            git_writes(cmd, &d, "")
                .into_iter()
                .map(|w| (w.at, w.sub, w.paths, w.stashes.join(" ")))
                .collect()
        };
        let row = |at: &str, sub: &str, path: &str, stashes: &str| {
            let paths = vec![path.to_owned()];
            (at.to_owned(), sub.to_owned(), paths, stashes.to_owned())
        };
        assert_eq!(
            read("git checkout old -- docs > log; cd docs && git stash pop"),
            [
                row(&d, "checkout", &docs, ""),
                row(&docs, "stash", &docs, "")
            ]
        );
        for taken in [
            "git stash",
            "git stash -q -- a",
            "git stash push",
            "git stash save x",
        ] {
            let got = read(&format!("{taken}; make; git stash pop -q"));
            assert_eq!(got, [row(&d, "stash", &d, "push")], "{taken}");
        }
        assert_eq!(
            read("git stash list; git stash apply; git stash pop; git stash apply"),
            [
                row(&d, "stash", &d, ""),
                row(&d, "stash", &d, ""),
                row(&d, "stash", &d, "pop")
            ]
        );
        for (before, unsettled) in [
            ("git fetch -q", true),
            ("git -C /else update-ref refs/heads/x y", true),
            ("cd $D; git commit -qm x; cd -", true),
            ("git switch side", true),
            ("git branch -f x y", true),
            ("git merge side", true),
            ("git checkout side", true),
            ("git stash pop", true),
            ("git stash", false),
            ("git checkout old -- docs", false),
            ("git status", false),
        ] {
            let got = git_writes(&format!("{before}; git -C {d} checkout x -- docs"), &d, "");
            let last = got.last().map(|w| w.unsettled);
            assert_eq!(last, Some(unsettled), "{before}");
        }
        for none in ["git checkout -- docs", "git status", "sed -i d a.md"] {
            assert!(read(none).is_empty(), "{none}");
        }
    }

    // What an apply takes: the names of a patch on disk, or the command's own diffs to ask; None where neither tells.
    // Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused.
    #[test]
    fn an_apply_takes_a_patchs_names_or_the_commands_diffs() {
        let dir = TempDir::new("written-applied");
        let d = dir.path().to_string_lossy().into_owned();
        std::fs::write(dir.path().join("p1"), "--- a/x\n+++ b/x\n").unwrap();
        let read = |cmd: &str| applied(cmd, &d, "", &d);
        assert_eq!(
            read(&format!("git apply {d}/p1")).unwrap().names,
            ["x", "x"]
        );
        let got = read("git add -N .; git diff --binary HEAD -- $(ls) > p; git diff --stat; git -C /nowhere apply p; git apply p").unwrap();
        let asked = DiffRun {
            at: d.clone(),
            sub: "diff".to_owned(),
            args: vec!["HEAD".to_owned()],
        };
        assert_eq!(
            (got.diffs, got.adds, got.names.len()),
            (vec![asked], true, 0)
        );
        let shown = read("git show HEAD:a > q; git show HEAD > p; git apply p").unwrap();
        assert_eq!(
            (shown.diffs.len(), shown.diffs[0].sub.as_str()),
            (1, "show")
        );
        for none in [
            "git apply gone",
            "git apply $(ls)",
            "git apply --directory=a p1",
            "cp p1 p; git apply p",
            "git diff >> p1; git apply p1",
            "git diff > p; git apply -p0 p",
            "git fetch; git diff > p; git apply p",
            "git diff $(cat r) > p; git apply p",
            "git diff --output=p; git diff > p; git apply p",
            "git status",
        ] {
            assert_eq!(read(none), None, "{none}");
        }
    }
}
