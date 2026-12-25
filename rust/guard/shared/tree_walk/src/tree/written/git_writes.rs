// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused
//
// The git writes of a command as git is given them, for a guard that asks git which files one takes: a write that names a directory, a
// stash or a patch does not say it in its words.

use super::{git_args, in_order, Way};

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
    use super::git_writes;
    use l7r_base::tempdir::TempDir;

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
}
