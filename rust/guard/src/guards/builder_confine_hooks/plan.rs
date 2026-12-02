//! A BUILDER READS ITS PLAN BY `make plan-section` (472 T23): its Read of a plan file, its Grep tool's content search of one, and a
//! shell reader's (grep, rg, sed, awk, cat, head, tail) file operand naming one are refused, naming the `make plan-section` command
//! for its own task. A plan file is `plan.md`, `plan-done.md` or a file under `archive/plan-done/` (451's split, 2026-11-28).
//!
//! WHY: the brief says "plan-section only" and builders still read around it - on 2026-12-01 direct reads returned 337 KB of plan
//! lines to 249 builders (Read 192,117, grep 77,463, sed 67,011; 463 T001 alone Read 463's plan.md twice at 35,513 bytes), where
//! `make plan-section` prints a task's sections alone (472 T05, `dev/measurements/2026-12-01/472-t05-plan-reads/results.md`).
//!
//! ONLY WHERE `make plan-section` SERVES: the file is the builder's own feature's and one of its tasks has a heading there (`served`).
//! WHY (the replay of 2026-12-01's 249 builders before it landed): of the 88 calls the first cut refused, 63 were 463's builders,
//! whose tasks are units of a plan's `### Step <n>` sections with no task heading - plan-section printed "no section of its own"
//! (463 T024 tried `T="Step 2"` first) - and 9 searched another feature's archived plan for an earlier task's figure.
//!
//! NOT REFUSED: a grep that prints no line (`-c`, `-l`, `-L`, `-q`), only its matches (`-o`) or only headings (every pattern opening
//! `^#`, no context option); a `head` or `tail` of at most 5 lines or 1,000 bytes; a plan file holding a conflict's markers, which a
//! builder resolving its hand-in reads and plan-section cannot print. WHY: the replay of 2026-12-01 under the `served` cut left 9
//! refusals, among them 463 T92's two reads mid-resolution and 462 T645's `tail -c 300` and `grep -nE '^### T(326|...) '` after a
//! filing - correct reads, the reason T23 was parked on 2026-12-01. A Read with a `limit` while the review tier is `builder` (`make tiers`): a builder then writes its own plan section
//! with the Edit tool, which needs a Read of the file first - on 2026-11-28, at that tier, 214 of builders' Edits were of plan.md,
//! each after such a Read. A pattern, a sed script or an awk program naming a plan file (`grep -n plan.md`), a write (`sed -i`), a
//! heredoc body or a program's text, and git's own reads (`git diff -- plan.md`) read no plan lines here. The escapes, each
//! recorded (`make guard-log GUARD=builder-confine`): `PLAN_READ_OK="<reason>"` in a Bash command; a brief line `PLAN_READ_OK:
//! <reason>` for the Read and Grep tools - for a section `make plan-section` cannot print.
// GUARD_EDIT_OK: 472 T23 - a builder's plan reads go through make plan-section

use std::path::Path;

use serde_json::Value;

use crate::shared::plan_text::{leading_tasks, HEAD};

use crate::shared::shape::shlex;
use crate::shared::spelled::{command_at, name_of};
use crate::shared::state::field;
use crate::shared::tiers::review_tier_at;
use crate::shared::tree::{commands, shown};

/// The escape's token, in a Bash command or opening a line of the brief.
pub(crate) const TOKEN: &str = "PLAN_READ_OK";

/// Whether `path` names a plan file.
pub(crate) fn is_plan(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name == "plan.md" || name == "plan-done.md" || path.contains("archive/plan-done/")
}

/// The plan files the call `tool` with `input` reads into a builder's context.
pub(crate) fn read(tool: &str, input: &Value) -> Vec<String> {
    match tool {
        "Read" => {
            let file = field(input, "file_path");
            // asked only of a plan file: the tier is a file read
            let edits_next = || {
                !input["limit"].is_null() && review_tier_at(std::path::Path::new(file)).at_builder()
            };
            if is_plan(file) && !edits_next() {
                vec![file.to_owned()]
            } else {
                Vec::new()
            }
        }
        "Grep" => {
            let path = field(input, "path");
            let glob = field(input, "glob");
            let content = field(input, "output_mode") == "content";
            [path, glob]
                .into_iter()
                .filter(|p| content && is_plan(p))
                .map(str::to_owned)
                .collect()
        }
        "Bash" => {
            let cmd = field(input, "command");
            if !cmd.contains("plan") {
                return Vec::new();
            }
            commands(cmd)
                .iter()
                .filter_map(|seg| shlex(&shown(seg)))
                .flat_map(|words| operands(&words))
                .filter(|w| is_plan(w))
                .collect()
        }
        _ => Vec::new(),
    }
}

/// Whether `make plan-section` prints a section of one of `tasks` from `path`: a plan file of the feature's own directory under
/// `home`'s `specs/`, where a heading of its plan, plan-done or archive opens with one of them.
pub(crate) fn served(path: &str, home: &Path, feature: &str, tasks: &[&str]) -> bool {
    // a conflict mid-resolution: its lines are what the builder must read, and no section plan-section prints shows them
    let file = if path.starts_with('/') {
        Path::new(path).to_path_buf()
    } else {
        home.join(path)
    };
    if conflicted(&std::fs::read_to_string(file).unwrap_or_default()) {
        return false;
    }
    let Some(dir) = std::fs::read_dir(home.join("specs"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .find(|d| {
            d.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with(&format!("{feature}-")))
        })
    else {
        return false;
    };
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    if !format!("/{path}").contains(&format!("/specs/{name}/")) {
        return false;
    }
    let archive = std::fs::read_dir(dir.join("archive/plan-done"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path());
    [dir.join("plan.md"), dir.join("plan-done.md")]
        .into_iter()
        .chain(archive)
        .any(|f| {
            let text = std::fs::read_to_string(f).unwrap_or_default();
            HEAD.captures_iter(&text).map_while(Result::ok).any(|c| {
                let title = c.get(2).map_or("", |m| m.as_str());
                leading_tasks(title).iter().any(|t| tasks.contains(t))
            })
        })
}

/// Whether `text` holds a merge conflict's markers.
fn conflicted(text: &str) -> bool {
    text.lines().any(|l| l.starts_with("<<<<<<< "))
        && text.lines().any(|l| l.starts_with(">>>>>>> "))
}

/// Whether a `head` or `tail` given `args` prints at most 5 lines or 1,000 bytes: the shape of a file's end or start. A count from
/// the start (`+100`) or with a suffix (`2K`), and no count at all (10 lines), are not small.
fn small(args: &[String]) -> bool {
    let mut seen = false;
    let mut words = args.iter();
    while let Some(w) = words.next() {
        let (bytes, value) = match w.as_str() {
            "-n" | "--lines" => (false, words.next().map_or("", String::as_str)),
            "-c" | "--bytes" => (true, words.next().map_or("", String::as_str)),
            _ => {
                if let Some(v) = w.strip_prefix("--lines=").or(w.strip_prefix("-n")) {
                    (false, v)
                } else if let Some(v) = w.strip_prefix("--bytes=").or(w.strip_prefix("-c")) {
                    (true, v)
                } else if let Some(v) = w
                    .strip_prefix('-')
                    .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
                {
                    (false, v)
                } else {
                    continue;
                }
            }
        };
        let Ok(count) = value.parse::<u64>() else {
            return false;
        };
        seen = true;
        if count > if bytes { 1000 } else { 5 } {
            return false;
        }
    }
    seen
}

/// A grep's options that print no line of the file, or only the matched part of one.
const NO_LINES: [&str; 9] = [
    "--count",
    "--files-with-matches",
    "--files-without-match",
    "--quiet",
    "--silent",
    "--only-matching",
    "-c",
    "-l",
    "-q",
];

/// A reader's file operands in a command's `words`: none for a command that is no reader, or a sed that writes in place.
fn operands(words: &[String]) -> Vec<String> {
    let at = command_at(words);
    let Some(program) = words.get(at).map(|w| name_of(w)) else {
        return Vec::new();
    };
    let args = &words[at + 1..];
    // the options that take a value, and those that give the pattern or program (so every positional is a file)
    let (valued, given): (&[&str], &[&str]) = match program {
        "grep" | "egrep" | "fgrep" | "rg" => (
            &[
                "-e", "-f", "-m", "-A", "-B", "-C", "-g", "-t", "-T", "--regexp", "--file",
                "--glob",
            ],
            &["-e", "-f", "--regexp", "--file"],
        ),
        "sed" => (
            &["-e", "-f", "-l", "--expression", "--file"],
            &["-e", "-f", "--expression", "--file"],
        ),
        "awk" | "gawk" | "mawk" => (&["-f", "-v", "-F"], &["-f"]),
        "head" | "tail" if small(&words[at + 1..]) => return Vec::new(),
        "cat" | "head" | "tail" => (&["-n", "-c"], &[""]),
        _ => return Vec::new(),
    };
    let short = |w: &str, set: &[&str]| -> bool {
        // a cluster `-rne`, its last letter the one that takes the next word
        !w.starts_with("--")
            && w.len() > 1
            && set.iter().any(|o| o.len() == 2 && w.ends_with(&o[1..]))
    };
    let grep = matches!(program, "grep" | "egrep" | "fgrep" | "rg");
    let quiet = |w: &str| {
        NO_LINES.contains(&w)
            || (!w.starts_with("--") && !short(w, valued) && w.contains(['c', 'l', 'L', 'q', 'o']))
    };
    let mut files = Vec::new();
    // a grep's patterns, and whether it prints context lines under a match
    let mut patterns: Vec<&str> = Vec::new();
    let mut context = false;
    let mut pattern_given = given.contains(&"");
    let mut options_end = false;
    let mut skip = false;
    let mut next_is_pattern = false;
    for w in args {
        if skip {
            skip = false;
            if next_is_pattern {
                patterns.push(w);
                next_is_pattern = false;
            }
            continue;
        }
        if !options_end && w == "--" {
            options_end = true;
        } else if !options_end && w.starts_with('-') && w.len() > 1 {
            if program == "sed"
                && (w.starts_with("-i") || w == "--in-place" || w.starts_with("--in-place="))
            {
                return Vec::new();
            }
            if grep && quiet(w) {
                return Vec::new();
            }
            let names_pattern = given.contains(&w.as_str()) || short(w, given);
            pattern_given |= names_pattern;
            skip = valued.contains(&w.as_str()) || short(w, valued);
            next_is_pattern = names_pattern && skip;
            context |= ["--context", "--after", "--before"]
                .iter()
                .any(|o| w.starts_with(o))
                || (!w.starts_with("--") && w.contains(['A', 'B', 'C']));
        } else if pattern_given {
            files.push(w.clone());
        } else {
            pattern_given = true;
            patterns.push(w);
        }
    }
    // its headings alone: every pattern anchored at a heading's `#`, no line of context under one
    if grep && !context && !patterns.is_empty() && patterns.iter().all(|p| p.starts_with("^#")) {
        return Vec::new();
    }
    files
}

#[cfg(test)]
mod tests;
