// | karo-gate find --found-by <feature> <task> <named tasks> `karo-gate find ...`: the lookup for the shell scripts and the Makefile. They build no path to a feature or a task and take none apart;
// they ask here, and `karo_records::features::lookup` answers, as it does the guards and the gate's crates.
//
// - `find [--root <dir>] [--rev <rev>] <reference> [<file>]` - the path, from the root, of what the reference names (`498`,
//   `498 T06`, `S123`, an old path), or of `<file>` inside the feature it names. A task that is a line gives the file it stands in.
// - `find --paths` - for each changed path on stdin that belongs to a feature or a standalone task, a line of three fields, a tab
//   between: its name (`498-standalone-tasks`, `S123`), its own path, and the file inside it. Any other path prints nothing.
// - `find --holders` - the directories whose started tasks a push of the changed paths on stdin asks after, each once: the features' whose
//   files they are, and the standalone tasks' home for theirs (`lookup::holder_of`).
// - `find --found-by <feature> <task> <named>` - the open tasks that may hold a code fault of the conversion `<task>`: those `<named>`
//   names, a comma between, and those whose line says the conversion found them, a line each (`procedure::found_by`).
// - `find --tasks [<feature>]` - every task that is a file of its own: the feature's, or with none the standalone ones and every
//   feature's. A line each, a tab between: its id, `open` or `closed`, its title. A malformed file is in its place, `MALFORMED` and its
//   path and faults for the title, so none drops out unseen.
//
// Exit 0 with the answer; 1 found nowhere; 3 found twice or more, so a caller can tell a missing feature from an unclear one; 2 a
// usage error, a reference in no known form, or a revision git cannot read. The reason goes to stderr.

use std::fmt::Write as _;
use std::io::Read;
use std::path::{Path, PathBuf};

use karo_gate_core::Reply;
use karo_records::features::lookup::{self, At, Feature, Missed, Which};
use karo_records::features::task_file;
use karo_records::procedure::found_by;

const USAGE: &str = "usage: karo-gate find [--root <dir>] [--rev <rev>] <feature or task> [<file in the feature>] | karo-gate find --paths (changed paths on stdin) | karo-gate find --holders (the same) | karo-gate find --tasks [<feature>]\n";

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
    if args == ["--paths"] || args == ["--holders"] {
        let answer = if args == ["--paths"] { paths } else { holders };
        let mut text = Vec::new();
        return match stdin.read_to_end(&mut text) {
            Ok(_) => printed(answer(&String::from_utf8_lossy(&text))),
            Err(why) => refused(&format!("karo-gate find: cannot read stdin: {why}\n"), 2),
        };
    }
    if let Some(("--tasks", of)) = args.split_first().map(|(a, rest)| (a.as_str(), rest)) {
        return match of {
            [] => said(tasks(root, None)),
            [feature] => said(tasks(root, Some(feature))),
            _ => refused(USAGE, 2),
        };
    }
    if args.first().is_some_and(|a| a == "--found-by") {
        let [_, number, task, named] = args else {
            return refused(USAGE, 2);
        };
        return match found_by::open(root, (number, task), named) {
            Ok(lines) => printed(lines),
            Err(why) => refused(&format!("karo-gate find: {why}\n"), 2),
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
    said(found.map(|path| format!("{path}\n")))
}

// The reply to what was found: the text, or the miss with its exit code.
fn said<T>(found: Result<String, Missed<T>>) -> Reply {
    match found {
        Ok(text) => printed(text),
        Err(missed) => {
            let code = match missed {
                Missed::Nowhere(_) => 1,
                Missed::Many(..) => 3,
                Missed::NotOne(_) | Missed::Unread(_) => 2,
            };
            refused(&format!("karo-gate find: {missed}\n"), code)
        }
    }
}

// `--tasks`' lines for the tree `root`: the feature `of`'s task files, or with none every one.
fn tasks(root: &Path, of: Option<&String>) -> Result<String, Missed<Feature>> {
    let at = At::Tree(root);
    let homes = if let Some(reference) = of {
        vec![Some(lookup::feature(at, reference)?)]
    } else {
        let features = lookup::features(at, Which::All).map_err(Missed::Unread)?;
        let each = features.into_iter().map(Some);
        std::iter::once(None).chain(each).collect()
    };
    let mut out = String::new();
    for home in &homes {
        for t in task_file::listed(at, home.as_ref()).map_err(Missed::Unread)? {
            let title = match &t.task {
                Ok(task) => task.title.clone(),
                Err(faults) => format!("MALFORMED {}: {}", t.path, faults.join("; ")),
            };
            let folder = if t.open { "open" } else { "closed" };
            let _ = writeln!(out, "{}\t{folder}\t{title}", t.id());
        }
    }
    Ok(out)
}

// `--paths`' lines for the paths of `text`, one a line.
fn paths(text: &str) -> String {
    let mut out = String::new();
    for read in text.lines().filter_map(lookup::read) {
        let _ = writeln!(out, "{}\t{}\t{}", read.unit.name(), read.home, read.file);
    }
    out
}

// `--holders`' lines for the changed paths `given`, in name order.
fn holders(given: &str) -> String {
    let dirs: std::collections::BTreeSet<String> =
        given.lines().filter_map(lookup::holder_of).collect();
    dirs.into_iter().map(|d| d + "\n").collect()
}

#[cfg(test)]
mod tests;
