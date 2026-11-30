//! The FILES a command writes (461 T129; the body was the event log's `bash_writes`, 451 T93 and T96, moved here so the log's
//! `writes` and the coordinator guard's Bash rule are one reading): what the tree guards' walk ([`super::walk_judged`]) says the
//! command wrote - a redirect, `sed -i` or `perl -pi`'s files, a file tool's (`cp`, `mv`, `tee`, `touch`, `rm` and the rest),
//! `dd of=` - each an absolute path, once, in the walk's order, and after a Python program's target the files its literals name
//! (`super::program`), each a regular file on disk. Left out: a program that only reads (`how` "read"), a target the walk cannot
//! place, and a path that is a directory (a `make`, a `git` subcommand or a Python program writes where the shell stands).
//! A GIT WRITE BY THE FILES IT NAMES (461 T148: the coordinating session's clone took 4 held files through git the guard never
//! saw, `dev/measurements/2026-11-29/461-t92-t148/results.md`): `checkout <rev> -- <paths>` (or `checkout <rev> <paths>`,
//! `--ours`/`--theirs` on paths, a sole `checkout <path>` that is on disk), `restore <paths>` (not `--staged` alone, the index),
//! `apply <patch>`'s `---`/`+++` files (not `--check`, `--stat`, `--numstat`, `--summary` or `--cached`), each resolved where git
//! runs and kept even where it names a directory, since git writes the files under it; and `stash pop|apply`, and an `apply`
//! whose patch the hook cannot read or the same command writes first, whose files only git could read, as a write of where git
//! runs. A merge or cherry-pick names no file here: the coordinator reads it as a carry ([`git_args`]).
// GUARD_EDIT_OK: feature 461 T129 - adding a guard, the coordinator's: the event log's write reader shared with it
// GUARD_EDIT_OK: feature 461 T148 - the coordinator guard sees a git write of a held file

use std::path::Path;

/// A git command's subcommand and its words past it, from a walk target's `head` (461 T148): its global options (`-C <dir>`, `-c
/// <x>`, any flag) read past, its redirects left out; None where the head runs no git.
#[must_use]
pub fn git_args(head: &str) -> Option<(String, Vec<String>)> {
    let words = crate::shape::shlex(head)
        .unwrap_or_else(|| head.split_whitespace().map(str::to_owned).collect());
    let mut it = words
        .into_iter()
        .skip_while(|w| crate::spelled::name_of(w) != "git")
        .skip(1);
    let sub = loop {
        let w = it.next()?;
        if w == "-C" || w == "-c" {
            it.next();
        } else if !w.starts_with('-') {
            break w;
        }
    };
    let mut args = Vec::new();
    while let Some(w) = it.next() {
        let op = w.trim_start_matches(|c: char| c.is_ascii_digit() || c == '&');
        if op.starts_with(['<', '>']) {
            // a bare operator takes the next word as its file; `2>&1` and `>f` are whole
            if op.trim_start_matches(['<', '>', '&']).is_empty() {
                it.next();
            }
        } else {
            args.push(w);
        }
    }
    Some((sub, args))
}

/// `args`' operands (all past a `--`) and its flags, `valued`'s taking the next word unless written `--name=value`.
#[must_use]
pub fn git_operands<'a>(args: &'a [String], valued: &[&str]) -> (Vec<&'a str>, Vec<&'a str>) {
    let (mut ops, mut flags, mut dashed, mut it) = (Vec::new(), Vec::new(), false, args.iter());
    while let Some(a) = it.next() {
        if dashed || !a.starts_with('-') {
            ops.push(a.as_str());
        } else if a == "--" {
            dashed = true;
        } else {
            if valued.contains(&a.as_str()) {
                it.next();
            }
            flags.push(a.split('=').next().unwrap_or(a));
        }
    }
    (ops, flags)
}

/// The files a git write names, relative to `at` where git runs (the module's head), `earlier` the files the command's
/// earlier targets write; empty for every other git command.
fn git_named(sub: &str, args: &[String], at: &str, earlier: &[String]) -> Vec<String> {
    let place = |p: &str| {
        (!p.contains('$')).then(|| {
            if p.starts_with('/') {
                super::normpath(p)
            } else {
                super::normpath(&format!("{at}/{p}"))
            }
        })
    };
    let has = |flags: &[&str], names: &[&str]| flags.iter().any(|f| names.contains(f));
    match sub {
        "checkout" => {
            let (ops, flags) = git_operands(args, &["-b", "-B", "--orphan"]);
            let paths: Vec<&str> = if args.iter().any(|a| a == "--") {
                let after = args.iter().position(|a| a == "--").map_or(0, |k| k + 1);
                args[after..].iter().map(String::as_str).collect()
            } else if has(&flags, &["--ours", "--theirs"]) {
                ops
            } else if let [sole] = ops[..] {
                // a sole operand naming a file or directory on disk where git runs is a path git discards to, as
                // `checkout -- <path>` does; the hook reads the disk, not the refs, so a branch named like a file is the rare
                // over-refusal (batch lane-24's review, f41)
                place(sole)
                    .filter(|p| Path::new(p).exists())
                    .map(|_| vec![sole])
                    .unwrap_or_default()
            } else {
                ops.into_iter().skip(1).collect()
            };
            paths.into_iter().filter_map(place).collect()
        }
        "restore" => {
            let (ops, flags) = git_operands(args, &["-s", "--source", "--pathspec-from-file"]);
            if has(&flags, &["--staged", "-S"]) && !has(&flags, &["--worktree", "-W"]) {
                return Vec::new();
            }
            ops.into_iter().filter_map(place).collect()
        }
        "apply" => {
            let (ops, flags) = git_operands(args, &[]);
            let reads = has(&flags, &["--check", "--stat", "--numstat", "--summary"])
                && !has(&flags, &["--apply"]);
            if reads || has(&flags, &["--cached"]) {
                return Vec::new();
            }
            let strip = flags
                .iter()
                .find_map(|f| f.strip_prefix("-p").and_then(|n| n.parse().ok()))
                .unwrap_or(1);
            // a patch the hook cannot read, or one an earlier target of the same command writes (`git diff > p; git apply
            // p`, read at PreToolUse before the redirect runs), is held as a write of where git runs, as stash pop is
            // (batch lane-24's review, f40)
            let mut texts = Vec::new();
            for op in ops {
                match place(op)
                    .filter(|p| !earlier.contains(p))
                    .and_then(|p| std::fs::read_to_string(p).ok())
                {
                    Some(text) => texts.push(text),
                    None => return vec![at.to_owned()],
                }
            }
            texts
                .iter()
                .flat_map(|text| patched(text, strip))
                .filter_map(|p| place(&p))
                .collect()
        }
        "stash" if matches!(args.first().map(String::as_str), Some("pop" | "apply")) => {
            vec![at.to_owned()]
        }
        _ => Vec::new(),
    }
}

/// The files a patch's `---` and `+++` lines name, `strip` leading components dropped (git apply's `-p`), `/dev/null` left out.
fn patched(text: &str, strip: usize) -> Vec<String> {
    text.lines()
        .filter_map(|l| l.strip_prefix("+++ ").or_else(|| l.strip_prefix("--- ")))
        .map(|name| name.split('\t').next().unwrap_or(name).trim())
        .filter(|name| *name != "/dev/null")
        // a name of fewer components than `-p` strips is one git refuses
        .filter_map(|name| name.splitn(strip + 1, '/').nth(strip).map(str::to_owned))
        .collect()
}

/// The files `command`, run where `cwd` stands ("" for nowhere known), writes.
#[must_use]
pub fn written(command: &str, cwd: &str, home: &str) -> Vec<String> {
    let walk = super::walk_judged(command, Some(cwd).filter(|c| !c.is_empty()), "", home);
    let mut paths: Vec<String> = Vec::new();
    for t in walk.targets.into_iter().filter(|t| t.how != "read") {
        // a git write's own files where it runs (461 T148), a directory it names kept
        let at = t
            .path
            .as_deref()
            .filter(|d| !t.redirect && d.starts_with('/'));
        for path in at
            .zip(git_args(&t.head))
            .map(|(dir, (sub, args))| git_named(&sub, &args, dir, &paths))
            .unwrap_or_default()
        {
            if !paths.contains(&path) {
                paths.push(path);
            }
        }
        // a Python program's own files after where it stands (451 T96): its literals, resolved where it runs, each a file on disk
        let named = t
            .program
            .as_deref()
            .zip(t.path.as_deref().filter(|d| d.starts_with('/')))
            .map(|(body, dir)| {
                super::program::all_program_names(body, Some(dir), true, true, &|p| {
                    Path::new(p).is_file()
                })
            })
            .unwrap_or_default();
        for path in t.path.into_iter().chain(named) {
            if path.starts_with('/') && !paths.contains(&path) && !Path::new(&path).is_dir() {
                paths.push(path);
            }
        }
    }
    paths
}

#[cfg(test)]
mod tests {
    use super::written;
    use crate::tempdir::TempDir;

    #[test]
    fn a_commands_files_are_named_once_and_a_read_a_directory_and_an_unplaced_write_are_not() {
        let dir = TempDir::new("written");
        let d = dir.path().to_string_lossy().into_owned();
        std::fs::write(dir.path().join("p.md"), "x").unwrap();
        let got = written("echo a >> f.md; echo b >> f.md; cat g.md; make x", &d, "");
        assert_eq!(got, [format!("{d}/f.md")]);
        // a Python program's literal, a file on disk, after where it stands (a directory, left out)
        let program = "python3 - <<'PY'\nopen('p.md','w').write('y')\nPY";
        assert_eq!(written(program, &d, ""), [format!("{d}/p.md")]);
        // nowhere known: a relative write is placed nowhere
        assert!(written("echo a > f.md", "", "").is_empty());
    }

    /// 461 T148: a git write's files, where git runs; a directory it names kept; a merge, a switch and a read name none.
    #[test]
    fn a_git_write_names_the_files_it_takes_where_git_runs() {
        let dir = TempDir::new("written-git");
        let d = dir.path().to_string_lossy().into_owned();
        std::fs::create_dir_all(dir.path().join("sub")).unwrap();
        let at = |cmd: &str| written(cmd, &d, "/home/u");
        let both = [format!("{d}/a.md"), format!("{d}/b/c.md")];
        assert_eq!(at("git checkout staging -- a.md b/c.md 2> /dev/null"), both);
        assert_eq!(at("git checkout HEAD~1 a.md b/c.md"), both);
        assert_eq!(
            at("git checkout --theirs a.md  # a comment"),
            [format!("{d}/a.md")]
        );
        assert_eq!(
            at(&format!("git -c x=y -C {d}/sub restore -s HEAD ../a.md")),
            [format!("{d}/a.md")]
        );
        assert_eq!(
            at("git restore --staged --worktree sub"),
            [format!("{d}/sub")]
        );
        assert_eq!(at("git stash apply"), [d.clone()]);
        std::fs::write(
            dir.path().join("p.patch"),
            "--- /dev/null\n+++ b/new.md\t2026\n--- a/b/c.md\n+++ b/b/c.md\n",
        )
        .unwrap();
        assert_eq!(
            at("git apply --index p.patch"),
            [format!("{d}/new.md"), format!("{d}/b/c.md")]
        );
        assert_eq!(at("git apply -p2 p.patch"), [format!("{d}/c.md")]);
        assert_eq!(at("git apply --stat --apply p.patch").len(), 2);
        // f40: a patch the hook cannot read, or one the same command writes first, is a write of where git runs
        assert_eq!(at("git apply missing.patch"), [d.clone()]);
        assert_eq!(at("git apply $p"), [d.clone()]);
        let fresh = at("git diff -- a.md > p.patch; git apply p.patch");
        assert!(fresh.contains(&d), "{fresh:?}");
        // f41: a sole checkout operand on disk where git runs is a path, a file's or a directory's; one not on disk a branch
        std::fs::write(dir.path().join("a.md"), "x").unwrap();
        assert_eq!(at("git checkout a.md"), [format!("{d}/a.md")]);
        assert_eq!(at("git checkout sub"), [format!("{d}/sub")]);
        // an absolute path is placed as itself; a global flag before the subcommand is read past
        assert_eq!(at("git checkout HEAD -- /x/../y.md"), ["/y.md".to_owned()]);
        assert_eq!(
            super::git_args("git --no-pager diff").map(|(s, _)| s),
            Some("diff".to_owned())
        );
        for none in [
            "git checkout main",
            "git checkout -b x",
            "git merge --no-edit staging",
            "git restore -S a.md",
            "git apply --check p.patch",
            "git apply --cached p.patch",
            "git stash",
            "git checkout -- $f",
            "git > out.txt",
        ] {
            assert!(at(none).iter().all(|p| p.ends_with("out.txt")), "{none}");
        }
        assert_eq!(super::git_args("echo git"), None);
        assert_eq!(super::git_args("git -C"), None);
        let (sub, args) = super::git_args("timeout 5 git -C /x merge 'a b' < in 2>&1 >f").unwrap();
        assert_eq!((sub.as_str(), args), ("merge", vec!["a b".to_owned()]));
        assert_eq!(
            super::git_args("git log 'open").map(|(s, _)| s),
            Some("log".to_owned())
        );
    }
}
