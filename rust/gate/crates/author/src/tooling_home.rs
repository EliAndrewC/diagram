// `l7r-gate tooling-home` (`make tooling-home`, feature 496 T17, plan D7): the mirror's shared state moved out of `.specify/` to
// `.tooling/`, each name by one exchange that leaves a link at the old path (`l7r_base::tooling_home`, which says why no taker of a
// number ever meets two files). It works on the main checkout of the repository holding the working directory, whichever tree asks.
//
// WHAT IT MOVES: every name `git status --ignored` lists under `.specify/` there - state no commit holds. A tracked file moves by
// `git mv` (496 T18), never here.
//
// WHAT IT REFUSES, before it moves anything: a name git would show or take in a commit once moved - the new path not ignored, or the
// old one ignored by a line ending in a slash, which matches a directory and no link - and a name that cannot be swapped
// (`tooling_home::conflict`). It copies and deletes nothing and can be run again: a name moved already is said to be, and one first
// created at the old path since is moved.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use l7r_base::tooling_home::{conflict, relocate, Moved, NEW, OLD};
use l7r_gate_core::record::repo::{flock_within, mirror_of};
use l7r_gate_core::Reply;

use super::reply;

const LOCK: &str = "tooling-home.lock";

fn refused(why: &str) -> Reply {
    reply(String::new(), format!("tooling-home: {why}\n"), 2)
}

// git's output in `mirror`, or what it said.
fn git(mirror: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(mirror)
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_owned())
    }
}

// The names under the old home that no commit holds, as the status lists them. One inside a tracked directory is named by its path,
// and its ignore line then says whether it may move.
fn names(mirror: &Path) -> Result<BTreeSet<String>, String> {
    let said = git(
        mirror,
        &["status", "--porcelain", "-z", "--ignored", "--", OLD],
    )?;
    let home = format!("{OLD}/");
    let mut out = BTreeSet::new();
    for path in said
        .split('\0')
        .filter_map(|l| l.strip_prefix("!! ").or_else(|| l.strip_prefix("?? ")))
    {
        match path.strip_prefix(&home) {
            // the whole directory listed as one, nothing in it tracked
            Some("") => out.extend(
                std::fs::read_dir(mirror.join(OLD))
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned()),
            ),
            Some(name) => {
                out.insert(name.trim_end_matches('/').to_owned());
            }
            None => {}
        }
    }
    Ok(out)
}

// Why git would show `path` once it is what the move makes of it, "" where a line ignores it: `link` for the old path, which no
// line ending in a slash matches.
fn shown(mirror: &Path, path: &str, link: bool) -> String {
    // the exit is 1 where no line matches; `-v` prints the line, a `!` one among them
    let said = git(mirror, &["check-ignore", "-v", "--", path]).unwrap_or_default();
    let line = said.split('\t').next().unwrap_or_default();
    let pattern = line.splitn(3, ':').nth(2).unwrap_or_default();
    if pattern.is_empty() || pattern.starts_with('!') {
        format!("{path} is ignored by no line of .gitignore")
    } else if link && pattern.ends_with('/') {
        format!("{path} is ignored as a directory alone ({line}), and a link there would show: write the line without its closing slash")
    } else {
        String::new()
    }
}

// `l7r-gate tooling-home` from `cwd`.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    if !args.is_empty() {
        return refused("takes no argument - `make tooling-home`");
    }
    run(&mirror_of(cwd), 10.0)
}

fn run(mirror: &Path, timeout: f64) -> Reply {
    let names = match names(mirror) {
        Ok(names) => names,
        Err(why) => return refused(&format!("{}: {why}", mirror.display())),
    };
    let mut why: Vec<String> = Vec::new();
    for name in &names {
        if name.contains('/') {
            why.push(format!(
                "{OLD}/{name} stands inside a directory git tracks: move it by hand"
            ));
            continue;
        }
        why.extend([
            shown(mirror, &format!("{NEW}/{name}"), false),
            shown(mirror, &format!("{OLD}/{name}"), true),
            conflict(mirror, name),
        ]);
    }
    why.retain(|w| !w.is_empty());
    if !why.is_empty() {
        return refused(&format!("nothing moved - {}", why.join("\n  ")));
    }
    // one run at a time: a second swap of a name would put it back
    let lock = mirror.join(NEW).join(LOCK);
    let _held = match flock_within(&lock, timeout) {
        Ok(Some(held)) => held,
        Ok(None) => {
            return refused(&format!(
                "nothing moved - another run holds {}",
                lock.display()
            ))
        }
        Err(e) => return refused(&format!("nothing moved - {}: {e}", lock.display())),
    };
    let mut said = String::new();
    for name in &names {
        match relocate(mirror, name) {
            Ok(Moved::Now) => {
                let _ = writeln!(said, "moved   {NEW}/{name}, {OLD}/{name} a link to it");
            }
            Ok(Moved::Already) => {
                let _ = writeln!(said, "already {NEW}/{name}");
            }
            Err(e) => {
                return reply(said, format!("tooling-home: stopped at {name} - {e}; the names above are moved, the rest are not: run it again\n"), 1)
            }
        }
    }
    reply(
        said + &format!(
            "tooling-home: {} name(s) in {}\n",
            names.len(),
            mirror.join(NEW).display()
        ),
        String::new(),
        0,
    )
}

#[cfg(test)]
mod tests;
