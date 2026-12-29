// PROCESS: PLAN_READ_BY_SECTION.direct_read_refused
//
// A BUILDER READS ITS PLAN BY `make plan-section`: that prints its task's sections alone, where a direct read brings in much of a long
// file it does not need. Refused, naming the command for its own task, are its Read of a plan file, its Grep tool's content search of one,
// and a shell reader (grep, rg, sed, awk, cat, head, tail) given one as a file operand. A plan file is `plan.md`, `plan-done.md`, a file
// under `archive/plan-done/` or a rolled-over part under `plan/`.
//
// These read a plan file too, though none names it plainly:
// - a glob that may name one (`F481/*.md`);
// - a recursive search of a feature's directory or of `specs/` (grep `-r`, rg, the Grep tool);
// - a recursive search of a feature's `plan/`, `archive` or `archive/plan-done`; where the Grep tool gives a glob, any that does not rule
//   out `.md` (`013-*`).
// A recursive search of the whole tree (`grep -rn x .`) is not refused.
//
// ONLY WHERE `make plan-section` SERVES (`served`), or the refusal names a command that prints nothing of what the builder looks for: the
// file is its own feature's, one of its tasks has a heading in that feature's plan, and the file read holds some task's section. So a
// builder whose tasks are units of `### Step <n>` sections, or who searches another feature's plan for an earlier figure, is not refused,
// and a plan.md that is only its map, a design or a decisions part is read freely. A builder's own unfilled stub stays refused:
// `make plan-section` prints it, with the lines to Read for the Edit.
//
// NOT REFUSED EITHER:
// - a grep that prints no line (`-c`, `-l`, `-L`, `-q`), only its matches (`-o`) or only headings (every alternative of every pattern
//   opening `^#`, no context option; `'^### D20\|D20\b.*:'` is refused, since its second alternative matches any line);
// - a `head` or `tail` of at most 5 lines or 1,000 bytes, which shows the shape of a file just changed;
// - a plan file that holds a conflict's markers, which a builder resolving its hand-in must read and plan-section cannot print;
// - a Read with a `limit` while the review tier is `builder` (`make tiers`): a builder then writes its own plan section with the Edit
//   tool, which needs a Read of the file first;
// - a plan file named where no plan line is read: by a pattern, a sed script or an awk program (`grep -n plan.md`), a write (`sed -i`), a
//   heredoc's body or a program's text, and git's own reads (`git diff -- plan.md`).
//
// The escapes, each recorded (`make guard-log GUARD=builder-confine`), are for a section `make plan-section` cannot print:
// `PLAN_READ_OK="<reason>"` in a Bash command, and a brief line `PLAN_READ_OK: <reason>` for the Read and Grep tools.

use std::path::Path;

use serde_json::Value;

use karo_os::plan_text::{leading_tasks, HEAD};

use karo_base::state::field;
use karo_lane_facts::knobs::review_tier_at;
use karo_records::features::archive::plan_parts::{self, is_part};
use karo_text::braces::spread;
use karo_text::shape::shlex;
use karo_text::spelled::{command_at, name_of};
use karo_tree_walk::tree::{commands, glob_is, shown};

// The escape's token, in a Bash command or opening a line of the brief.
// ESCAPE RECORDED ELSEWHERE: PLAN_READ_OK
pub(crate) const TOKEN: &str = "PLAN_READ_OK";

// Whether `path` names a plan file, a rolled-over part of the open plan (`specs/open/features/<feature>/plan/*.md`) among them, or is a glob whose last
// part may name one (`F481/*.md`).
pub(crate) fn is_plan(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    glob_is(name, "plan.md")
        || glob_is(name, "plan-done.md")
        || path.contains("archive/plan-done/")
        || is_part(path)
}

// The plan files a recursive search of the directory `dir` reaches, as a path whose last `**` is every file at any depth (the parts and
// the archive too, where plan.md is only their map): `<dir>/**` for a feature's directory under `specs/` or a glob that takes its `plan/`,
// `specs/open/features/*/**`, in today's layout, for `specs/` itself or a folder of features (`specs/open/features`), `<dir>/*` for a feature's `plan/`
// or `archive/plan-done`, and `<dir>/plan-done/*` for its `archive`. None for any other directory, so a search of the whole tree
// (`grep -rn x .`) is no read.
fn reached(dir: &str) -> Option<String> {
    let dir = dir.trim_end_matches('/');
    let today = karo_records::features::spec_dir::as_today(dir);
    let parts: Vec<&str> = today.split('/').collect();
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
        // the archive's parts, or the open plan's
        Some(format!("{dir}/*"))
    } else if last == "specs" {
        Some(format!("{today}/*/**"))
    } else if glob_is(last, plan_parts::DIR)
        || (parts.len() > 1 && parts[parts.len() - 2] == "specs" && !last.contains('.'))
    {
        Some(format!("{dir}/**"))
    } else {
        None
    }
}

// A regular expression's top-level alternatives: split at a `|` or `\|` outside a group or a bracket.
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

// Whether the file-name glob `glob` (ripgrep's: a `{a,b}` set, a leading `!` excluding) may take a name ending `.md`, an archived plan's.
// Any glob that names one archived file (`013-*`, `*T17*`) does; `*.rs` does not. It is judged by the literal tail after its last
// wildcard, so `*.m?` counts: a doubt is a read.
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
    // a set of one name, `*.{md}`, is that name to ripgrep and stays written in a shell's word
    if glob.contains('{') {
        let plain = |n: &String| n.replace(['{', '}'], "");
        return spread(glob).iter().any(|n| takes_md(&plain(n)));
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
            // a search of a spec directory reaches its plan where the glob, if any, takes plan.md
            let found = if is_plan(path) {
                Some(path.to_owned())
            } else if let Some(plan) = reached(path) {
                // over the archive or the plan's parts, a glob that does not rule out `.md`
                let last = glob.rsplit('/').next().unwrap_or(glob);
                let taken = if plan.ends_with("/*") {
                    takes_md(last)
                } else {
                    is_plan(glob)
                };
                (glob.is_empty() || taken).then(|| match plan.strip_suffix("**") {
                    // a glob naming one file reaches no other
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

// Whether `make plan-section` prints what `path` reads for a builder of `tasks`: `path` takes a plan file of the feature's own directory
// under `home`'s `specs/` that holds a task's section, and a heading of the feature's plan, plan-done or archive opens with one of `tasks`.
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
    let Some(dir) = karo_records::features::spec_dir::matching(home, feature)
        .into_iter()
        .next()
    else {
        return false;
    };
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    // a part `specs`, then one naming the feature's directory or a glob that matches it, then a file under it
    let today = karo_records::features::spec_dir::as_today(path);
    let parts: Vec<&str> = today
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
    // plan.md, its rolled-over parts and the archived plan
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
    // a recursive search, whose spec directory operand reaches its plan: rg always, grep by `-r`, `-R` or the long form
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
    // its headings alone: every alternative of every pattern anchored at a heading's `#`, no line of context under one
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
