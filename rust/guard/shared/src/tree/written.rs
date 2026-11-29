//! The FILES a command writes (461 T129; the body was the event log's `bash_writes`, 451 T93 and T96, moved here so the log's
//! `writes` and the coordinator guard's Bash rule are one reading): what the tree guards' walk ([`super::walk_judged`]) says the
//! command wrote - a redirect, `sed -i` or `perl -pi`'s files, a file tool's (`cp`, `mv`, `tee`, `touch`, `rm` and the rest),
//! `dd of=` - each an absolute path, once, in the walk's order, and after a Python program's target the files its literals name
//! (`super::program`), each a regular file on disk. Left out: a program that only reads (`how` "read"), a target the walk cannot
//! place, and a path that is a directory (a `make`, a `git` subcommand or a Python program writes where the shell stands).
// GUARD_EDIT_OK: feature 461 T129 - adding a guard, the coordinator's: the event log's write reader shared with it

use std::path::Path;

/// The files `command`, run where `cwd` stands ("" for nowhere known), writes.
#[must_use]
pub fn written(command: &str, cwd: &str, home: &str) -> Vec<String> {
    let walk = super::walk_judged(command, Some(cwd).filter(|c| !c.is_empty()), "", home);
    let mut paths: Vec<String> = Vec::new();
    for t in walk.targets.into_iter().filter(|t| t.how != "read") {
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
}
