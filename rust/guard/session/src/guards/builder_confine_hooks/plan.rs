// A BUILDER READS ITS PLAN BY `make plan-section` (472 T23): its Read of a plan file, its Grep tool's content search of one, and a
// shell reader's (grep, rg, sed, awk, cat, head, tail) file operand naming one are refused, naming the `make plan-section` command
// for its own task. A plan file is `plan.md`, `plan-done.md`, a file under `archive/plan-done/` (451's split, 2026-11-28) or a rolled-over part under `plan/` (477 T238, T329).
// 477 T139: a glob that may name one (`specs/481-x/*.md`), a recursive search of a feature's directory or of `specs/` (grep `-r`,
// rg, the Grep tool), and a heading grep any of whose alternatives opens elsewhere (`'^### D20\|D20\b.*:'`) read it too - 481
// T14's and T17's reads of 2026-12-07 passed so. A recursive search of a feature's `archive` or `archive/plan-done` reads its
// archived plans (477 T141), a Grep tool search there under any glob not ruling out `.md` (`013-*`, 477 T142). A recursive search of the whole tree (`grep -rn x .`) stays unrefused.
//
// WHY: the brief says "plan-section only" and builders still read around it - on 2026-12-01 direct reads returned 337 KB of plan
// lines to 249 builders (Read 192,117, grep 77,463, sed 67,011; 463 T001 alone Read 463's plan.md twice at 35,513 bytes), where
// `make plan-section` prints a task's sections alone (472 T05, `docs/records/measurements/2026-12-01/472-t05-plan-reads/results.md`).
//
// ONLY WHERE `make plan-section` SERVES: the file is the builder's own feature's and one of its tasks has a heading there (`served`).
// WHY (the replay of 2026-12-01's 249 builders before it landed): of the 88 calls the first cut refused, 63 were 463's builders,
// whose tasks are units of a plan's `### Step <n>` sections with no task heading - plan-section printed "no section of its own"
// (463 T024 tried `T="Step 2"` first) - and 9 searched another feature's archived plan for an earlier task's figure.
// And the file read must hold a task's section (497 T80): a plan.md that is only its map, a design or decisions part, is read freely.
// WHY: 16 of the 103 plan reads refused over 2026-12-19 01:35Z-13:35Z were of a file with no task section, the command named
// printing nothing of it (`docs/records/measurements/2026-12-20/494-t88-recovery-causes/results.md`). A builder's own unfilled stub
// stays refused: `make plan-section` prints it, with the lines to Read for the Edit.
//
// NOT REFUSED: a grep that prints no line (`-c`, `-l`, `-L`, `-q`), only its matches (`-o`) or only headings (every pattern opening
// `^#`, no context option); a `head` or `tail` of at most 5 lines or 1,000 bytes; a plan file holding a conflict's markers, which a
// builder resolving its hand-in reads and plan-section cannot print. WHY: the replay of 2026-12-01 under the `served` cut left 9
// refusals, among them 463 T92's two reads mid-resolution and 462 T645's `tail -c 300` and `grep -nE '^### T(326|...) '` after a
// filing - correct reads, the reason T23 was parked on 2026-12-01. A Read with a `limit` while the review tier is `builder` (`make tiers`): a builder then writes its own plan section
// with the Edit tool, which needs a Read of the file first - on 2026-11-28, at that tier, 214 of builders' Edits were of plan.md,
// each after such a Read. A pattern, a sed script or an awk program naming a plan file (`grep -n plan.md`), a write (`sed -i`), a
// heredoc body or a program's text, and git's own reads (`git diff -- plan.md`) read no plan lines here. The escapes, each
// recorded (`make guard-log GUARD=builder-confine`): `PLAN_READ_OK="<reason>"` in a Bash command; a brief line `PLAN_READ_OK:
// <reason>` for the Read and Grep tools - for a section `make plan-section` cannot print.
// GUARD_EDIT_OK: 472 T23 - a builder's plan reads go through make plan-section

use std::path::Path;

use serde_json::Value;

use l7r_base::plan_text::{leading_tasks, HEAD};

use l7r_base::shape::shlex;
use l7r_base::spelled::{command_at, name_of};
use l7r_base::state::field;
use l7r_lane::tiers::review_tier_at;
use l7r_records::features::archive::plan_parts::{self, is_part};
use l7r_tree_walk::tree::{commands, glob_is, shown};

// The escape's token, in a Bash command or opening a line of the brief.
pub(crate) const TOKEN: &str = "PLAN_READ_OK";

// Whether `path` names a plan file, or a glob its last part holds may name one (`specs/481-x/*.md`, 477 T139): a rolled-over part
// of the open plan (`specs/<feature>/plan/*.md`, 477 T238) is one (477 T329).
pub(crate) fn is_plan(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    glob_is(name, "plan.md")
        || glob_is(name, "plan-done.md")
        || path.contains("archive/plan-done/")
        || is_part(path)
}

// The plan files a recursive search of the directory `dir` reaches (477 T139), a last `**` every file at any depth (497 T80: the
// parts and the archive, where plan.md is only their map): `<dir>/**` for a feature's directory under `specs/` or a glob taking its
// `plan/`, `<dir>/*/**` for `specs/` itself, and `<feature>/archive/plan-done/*` for a feature's `archive` or its
// `archive/plan-done` (477 T141); None for any other, so a search of the whole tree (`grep -rn x .`) is no read.
fn reached(dir: &str) -> Option<String> {
    let dir = dir.trim_end_matches('/');
    let parts: Vec<&str> = dir.split('/').collect();
    let last = parts.last().copied().unwrap_or_default();
    // `names` the last parts, a feature's directory before them and `specs` before that
    let under = |names: &[&str]| {
        parts.len() > names.len() + 1
            && parts[parts.len() - names.len() - 2] == "specs"
            && parts[parts.len() - names.len()..] == *names
    };
    if under(&["archive"]) {
        Some(format!("{dir}/plan-done/*"))
    } else if under(&["archive", "plan-done"]) || under(&[plan_parts::DIR]) {
        // the archive's parts, or the open plan's (477 T329)
        Some(format!("{dir}/*"))
    } else if last == "specs" {
        Some(format!("{dir}/*/**"))
    } else if glob_is(last, plan_parts::DIR)
        || (parts.len() > 1 && parts[parts.len() - 2] == "specs" && !last.contains('.'))
    {
        Some(format!("{dir}/**"))
    } else {
        None
    }
}

// A regular expression's top-level alternatives: split at a `|` or `\|` outside a group or a bracket (477 T139).
fn alternatives(pattern: &str) -> Vec<String> {
    let (mut out, mut cur, mut depth) = (Vec::new(), String::new(), 0usize);
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        let escaped = if c == '\\' { chars.next() } else { None };
        match (c, escaped) {
            ('\\', Some('|')) | ('|', _) if depth == 0 => {
                out.push(std::mem::take(&mut cur));
                continue;
            }
            ('\\', Some('(')) | ('(', _) => depth += 1,
            ('\\', Some(')')) | (')', _) => depth = depth.saturating_sub(1),
            ('[', _) => {
                // a bracket's characters, a `]` first among them one of them
                cur.push(c);
                let mut first = true;
                for b in chars.by_ref() {
                    cur.push(b);
                    if b == ']' && !first {
                        break;
                    }
                    first = matches!(b, '^' | '!') && first;
                }
                continue;
            }
            _ => {}
        }
        cur.push(c);
        cur.extend(escaped);
    }
    out.push(cur);
    out
}

// Whether the file-name glob `glob` (ripgrep's: a `{a,b}` set, a leading `!` excluding) may take a name ending `.md`, an
// archived plan's (477 T142): any glob naming one archived file (`013-*`, `*T17*`) does, `*.rs` does not. Ruled from the
// literal tail after its last wildcard, so `*.m?` counts: a doubt is a read.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "a glob fragment, not a path: ripgrep matches its `.md` case-sensitively, and a bare tail `.md` has no extension to Path"
)]
fn takes_md(glob: &str) -> bool {
    if let Some(rest) = glob.strip_prefix('!') {
        // excluded: every `.md` only by `*` and a tail of `.md` (`!*.md`, `!*md`)
        return !rest
            .strip_prefix('*')
            .is_some_and(|t| !t.contains(['*', '?', '[', '{']) && ".md".ends_with(t));
    }
    if let Some((pre, set)) = glob.split_once('{') {
        if let Some((set, post)) = set.split_once('}') {
            return set
                .split(',')
                .any(|alt| takes_md(&format!("{pre}{alt}{post}")));
        }
    }
    match glob.rfind(['*', '?', ']']) {
        None => glob.ends_with(".md"),
        Some(i) => {
            let tail = &glob[i + 1..];
            tail.ends_with(".md") || ".md".ends_with(tail)
        }
    }
}

// The plan files the call `tool` with `input` reads into a builder's context.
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
            if field(input, "output_mode") != "content" {
                return Vec::new();
            }
            // a search of a spec directory reaches its plan where the glob, if any, takes plan.md (477 T139)
            let found = if is_plan(path) {
                Some(path.to_owned())
            } else if let Some(plan) = reached(path) {
                // over the archive, a glob that does not rule out `.md` (477 T141, T142)
                let last = glob.rsplit('/').next().unwrap_or(glob);
                let taken = if plan.ends_with("/*") {
                    takes_md(last)
                } else {
                    is_plan(glob)
                };
                (glob.is_empty() || taken).then(|| match plan.strip_suffix("**") {
                    // a glob naming one file reaches no other (497 T80)
                    Some(under) if matches!(last, "plan.md" | "plan-done.md") => {
                        format!("{under}{last}")
                    }
                    _ => plan,
                })
            } else {
                is_plan(glob).then(|| glob.to_owned())
            };
            found.into_iter().collect()
        }
        "Bash" => {
            let cmd = field(input, "command");
            if !cmd.contains("plan") && !cmd.contains("specs") {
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

// Whether the file `parts` (its path's, below the feature's directory) is one the read `glob` takes: each part by its own, a last
// `**` any number of them.
fn takes(glob: &[&str], parts: &[&str]) -> bool {
    let (glob, deep) = match glob {
        [above @ .., "**"] => (above, true),
        _ => (glob, false),
    };
    (parts.len() == glob.len() || (deep && parts.len() > glob.len()))
        && glob.iter().zip(parts).all(|(g, p)| glob_is(g, p))
}

// The tasks whose own headings stand in `text`, a plan file's.
fn headed(text: &str) -> Vec<&str> {
    HEAD.captures_iter(text)
        .map_while(Result::ok)
        .flat_map(|c| leading_tasks(c.get(2).map_or("", |m| m.as_str())))
        .collect()
}

// Whether `make plan-section` prints what `path` reads for a builder of `tasks`: `path` takes a plan file of the feature's own
// directory under `home`'s `specs/` that holds a task's section (497 T80), and a heading of the feature's plan, plan-done or
// archive opens with one of `tasks`.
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
    // a part `specs`, then one naming (or a glob matching, 477 T139) the feature's directory, then a file under it
    let parts: Vec<&str> = path
        .split('/')
        .filter(|p| !matches!(*p, "" | "."))
        .collect();
    let Some(at) = parts
        .windows(3)
        .position(|w| w[0] == "specs" && glob_is(w[1], &name))
    else {
        return false;
    };
    let under = &parts[at + 2..];
    let listed = |sub: &str| {
        std::fs::read_dir(dir.join(sub))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
    };
    // plan.md, its rolled-over parts (477 T329) and the archived plan
    let (mut read, mut own) = (false, false);
    for f in ["plan.md", "plan-done.md"]
        .map(|f| dir.join(f))
        .into_iter()
        .chain(listed(plan_parts::DIR))
        .chain(listed("archive/plan-done"))
    {
        let text = std::fs::read_to_string(&f).unwrap_or_default();
        let led = headed(&text);
        let rel = f.strip_prefix(&dir).unwrap_or(&f).to_string_lossy();
        own |= led.iter().any(|t| tasks.contains(t));
        read |= !led.is_empty() && takes(under, &rel.split('/').collect::<Vec<_>>());
    }
    read && own
}

// Whether `text` holds a merge conflict's markers.
fn conflicted(text: &str) -> bool {
    text.lines().any(|l| l.starts_with("<<<<<<< "))
        && text.lines().any(|l| l.starts_with(">>>>>>> "))
}

// Whether a `head` or `tail` given `args` prints at most 5 lines or 1,000 bytes: the shape of a file's end or start. A count from
// the start (`+100`) or with a suffix (`2K`), and no count at all (10 lines), are not small.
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

// A grep's options that print no line of the file, or only the matched part of one.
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

// A reader's file operands in a command's `words`: none for a command that is no reader, or a sed that writes in place.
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
    // a recursive search, whose spec directory operand reaches its plan (477 T139): rg always, grep by `-r`, `-R` or the long form
    let mut recursive = program == "rg";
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
            recursive |= grep
                && (w.ends_with("recursive") || (!w.starts_with("--") && w.contains(['r', 'R'])));
        } else if pattern_given {
            files.push(w.clone());
        } else {
            pattern_given = true;
            patterns.push(w);
        }
    }
    // its headings alone: every alternative of every pattern anchored at a heading's `#`, no line of context under one (477 T139)
    let heading = |p: &&str| alternatives(p).iter().all(|a| a.starts_with("^#"));
    if grep && !context && !patterns.is_empty() && patterns.iter().all(heading) {
        return Vec::new();
    }
    files
        .into_iter()
        .map(|f| recursive.then(|| reached(&f)).flatten().unwrap_or(f))
        .collect()
}

#[cfg(test)]
mod tests;
