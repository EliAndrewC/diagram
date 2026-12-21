// `l7r-gate find ...` (498 T02, FR-006): THE LOOKUP FOR THE SHELL SCRIPTS AND THE MAKEFILE. They build no path to a feature or a task and
// take none apart; they ask here, and `l7r_records::features::lookup` answers, as it does the guards and the gate's crates.
//
// - `find [--root <dir>] [--rev <rev>] <reference> [<file>]` - the path, from the root, of what the reference names (`498`,
//   `498 T06`, `S123`, an old path), or of `<file>` inside the feature it names. A task that is a line gives the file it stands in.
// - `find --paths` - for each changed path on stdin that belongs to a feature or a standalone task, a line of three fields, a tab
//   between: its name (`498-standalone-tasks`, `S123`), its own path, and the file inside it. Any other path prints nothing.
//
// Exit 0 with the answer; 1 found nowhere; 3 found twice or more, so a caller can tell a missing feature from an unclear one; 2 a
// usage error, a reference in no known form, or a revision git cannot read. The reason goes to stderr.

use std::fmt::Write as _;
use std::io::Read;
use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_records::features::lookup::{self, At, Missed};

const USAGE: &str = "usage: l7r-gate find [--root <dir>] [--rev <rev>] <feature or task> [<file in the feature>] | l7r-gate find --paths (changed paths on stdin)\n";

// What is asked, the root first.
struct Asked<'a> {
    root: PathBuf,
    rev: Option<&'a str>,
    reference: &'a str,
    file: &'a str,
}

fn parse<'a>(args: &'a [String], root: &Path) -> Option<Asked<'a>> {
    let mut asked = Asked {
        root: root.to_path_buf(),
        rev: None,
        reference: "",
        file: "",
    };
    let mut words: Vec<&str> = Vec::new();
    let mut rest = args.iter().map(String::as_str);
    while let Some(word) = rest.next() {
        match word {
            "--root" => asked.root = PathBuf::from(rest.next()?),
            "--rev" => asked.rev = Some(rest.next()?),
            _ => words.push(word),
        }
    }
    match words[..] {
        [reference] => asked.reference = reference,
        [reference, file] => (asked.reference, asked.file) = (reference, file),
        _ => return None,
    }
    (!words.iter().any(|w| w.starts_with("--"))).then_some(asked)
}

fn refused(why: &str, code: i32) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: why.to_owned(),
        code,
    }
}

fn printed(stdout: String) -> Reply {
    Reply {
        stdout,
        stderr: String::new(),
        code: 0,
    }
}

// The command line. `root` is the tree it runs in.
#[must_use]
pub fn cli(args: &[String], stdin: &mut dyn Read, root: &Path) -> Reply {
    if args == ["--paths"] {
        let mut text = Vec::new();
        return match stdin.read_to_end(&mut text) {
            Ok(_) => printed(paths(&String::from_utf8_lossy(&text))),
            Err(why) => refused(&format!("l7r-gate find: cannot read stdin: {why}\n"), 2),
        };
    }
    let Some(asked) = parse(args, root) else {
        return refused(USAGE, 2);
    };
    let at = match asked.rev {
        Some(rev) => At::Rev(&asked.root, rev),
        None => At::Tree(&asked.root),
    };
    let found = if asked.file.is_empty() {
        lookup::path(at, asked.reference)
    } else {
        lookup::file(at, asked.reference, asked.file)
    };
    match found {
        Ok(path) => printed(format!("{path}\n")),
        Err(missed) => {
            let code = match missed {
                Missed::Nowhere(_) => 1,
                Missed::Many(..) => 3,
                Missed::NotOne(_) | Missed::Unread(_) => 2,
            };
            refused(&format!("l7r-gate find: {missed}\n"), code)
        }
    }
}

// `--paths`' lines for the paths of `text`, one a line.
fn paths(text: &str) -> String {
    let mut out = String::new();
    for read in text.lines().filter_map(lookup::read) {
        let _ = writeln!(out, "{}\t{}\t{}", read.unit.name(), read.home, read.file);
    }
    out
}

#[cfg(test)]
mod tests;
