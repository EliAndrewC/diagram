// A BUILDER'S CALL READS AT MOST THE BAR'S BYTES OF FILES, ALL ITS READS TOGETHER (499 T20's bar on one whole file, 501 T84's sum):
// the files one tool call shows - a Read's, whole or by its offset and limit, and each a Bash command's `cat`, `nl`, `sed`, `head`
// and `tail` print (no pipe after it, no redirect to a file) - are sized as the call would print them and added up; past the bar
// (`l7r_lane::tiers::read_bar`, the knob `builder-read-bar`, 8,000 bytes) the call is refused before it runs, naming each file's
// bytes read and its own size, and the ranged read that replaces it: `grep -n` for the place, then `sed -n '<a>,<b>p'`.
//
// WHY: 499 T16's estimate (`docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-20/499-t16-context-cut/results.md`) set the bar on one
// whole file. 501 T80 (`docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-22/501-t80-context-cap-causes/results.md`) found what it let
// through: in the 24 sessions past the cap that started 2026-12-21 on, 84,000 of 173,000 tokens of reads a session came in results over 8
// kB made of several reads in one call, and a `sed` range as long as the file passed too. At 8 kB a call, estimated: 72,000 tokens off a
// capped session's peak at the median, 36,000 with half read back.
//
// NOT COUNTED: a file the brief orders read whole (its `Read first` rules, its REPORT line's format; a file it names elsewhere is
// a working read, counted); an image or a PDF, which the Read tool shows, not prints; a read piped on or written to a file; a file
// that does not stand; what is not known before the call runs - a `sed` address by pattern, a name from `$(...)` or a variable the
// command does not set, what `grep` and `awk` print; `git show`, sized only by running git. Two calls sent together are two calls. The escapes, each recorded (`make
// guard-log GUARD=builder-confine`): `WHOLE_READ_OK="<reason>"` in a Bash command, and a brief line `WHOLE_READ_OK: <reason>` for
// the Read tool.
// GUARD_EDIT_OK: 499 T20 - adding an operation, a pool builder's whole read of a large file refused
// GUARD_EDIT_OK: 501 T84 - adding an operation, one call's reads counted together and a range counted by its bytes

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::{BufRead as _, BufReader, Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};

use serde_json::Value;

use l7r_base::shape::shlex;
use l7r_base::spelled::{command_at, name_of};
use l7r_base::state::field;
use l7r_tree_walk::tree::{fed_by, shown};

// The escape's token, in a Bash command or opening a line of the brief.
pub(crate) const TOKEN: &str = "WHOLE_READ_OK";

// The file kinds the Read tool shows rather than prints, read whole as their only form.
const SHOWN: [&str; 7] = ["png", "jpg", "jpeg", "gif", "webp", "bmp", "pdf"];

// The part of a file a read prints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    Whole,
    // the lines from the first to the second, both printed, counted from 1
    Lines(u64, u64),
    // so many bytes of either end
    Bytes(u64),
    // so many lines of the end
    Tail(u64),
}

// The reads the call `tool` with `input` prints, from the shell's directory `cwd`.
pub(crate) fn read(tool: &str, input: &Value, cwd: &str) -> Vec<(PathBuf, Part)> {
    match tool {
        "Read" => {
            let path = field(input, "file_path");
            let paged = input.get("pages").is_some_and(|v| !v.is_null());
            if path.is_empty() || paged {
                return Vec::new();
            }
            let number = |k: &str| input.get(k).and_then(Value::as_u64);
            let part = match (number("offset"), number("limit")) {
                (None, None) => Part::Whole,
                (from, count) => {
                    let from = from.unwrap_or(1).max(1);
                    Part::Lines(
                        from,
                        count.map_or(u64::MAX, |n| (from - 1).saturating_add(n)),
                    )
                }
            };
            vec![(PathBuf::from(path), part)]
        }
        "Bash" => printed(field(input, "command"), cwd),
        _ => Vec::new(),
    }
}

// The shell's words a command may stand after.
const KEYWORDS: [&str; 7] = ["do", "then", "else", "if", "while", "!", "{"];

// The reads every `cat`, `nl`, `sed`, `head` and `tail` in `cmd` shows the call, each file resolved from where the shell stands
// after the `cd`s before it, a variable the command sets (`D=src`, `for f in a b`) read as each of its words.
fn printed(cmd: &str, cwd: &str) -> Vec<(PathBuf, Part)> {
    if !["cat", "nl", "sed", "head", "tail"]
        .iter()
        .any(|p| cmd.contains(p))
    {
        return Vec::new();
    }
    let pieces = fed_by(cmd);
    let mut dir = PathBuf::from(cwd);
    let mut vars = BTreeMap::new();
    let mut reads = Vec::new();
    for (i, (seg, _)) in pieces.iter().enumerate() {
        let Some(words) = shlex(&shown(seg)) else {
            continue;
        };
        if let [first, name, second, values @ ..] = words.as_slice() {
            if first == "for" && second == "in" {
                let values = values.iter().flat_map(|v| valued(v, &vars)).collect();
                vars.insert(name.clone(), values);
                continue;
            }
        }
        // a loop's or a condition's own words stand before its command's
        let own = words
            .iter()
            .take_while(|w| KEYWORDS.contains(&w.as_str()))
            .count();
        let at = own + command_at(&words[own..]);
        let Some(program) = words.get(at).map(|w| name_of(w)) else {
            for (name, value) in words.iter().filter_map(|w| w.split_once('=')) {
                let value = valued(value, &vars);
                vars.insert(name.to_owned(), value);
            }
            continue;
        };
        let args = &words[at + 1..];
        if program == "cd" {
            if let Some(to) = args.iter().find(|a| !a.starts_with('-')) {
                dir = dir.join(valued(to, &vars).concat());
            }
            continue;
        }
        // a read whose output a later command takes, or that writes it to a file, shows the call none of it
        let piped = pieces[i + 1..].iter().any(|(_, from)| from.contains(&i));
        let redirected = args
            .iter()
            .any(|a| a.starts_with('>') || a.starts_with("1>") || a.starts_with("&>"));
        if piped || redirected {
            continue;
        }
        let (parts, operands) = asked(program, args);
        let files: Vec<PathBuf> = operands
            .iter()
            .flat_map(|a| valued(a, &vars))
            .flat_map(|a| unbraced(&a))
            .flat_map(|a| globbed(&dir.join(a)))
            .collect();
        reads.extend(spread(program, &parts, &files));
    }
    reads
}

// The word `word` with each variable of `vars` in it put in, one word for each of its values; a variable not there stays written.
fn valued(word: &str, vars: &BTreeMap<String, Vec<String>>) -> Vec<String> {
    let Some((before, after)) = word.split_once('$') else {
        return vec![word.to_owned()];
    };
    let braced = after.strip_prefix('{');
    let body = braced.unwrap_or(after);
    let end = body
        .find(|c: char| !c.is_alphanumeric() && c != '_')
        .unwrap_or(body.len());
    let (name, rest) = body.split_at(end);
    let rest = if braced.is_some() {
        rest.strip_prefix('}')
    } else {
        Some(rest)
    };
    let (Some(values), Some(rest)) = (vars.get(name), rest) else {
        return vec![word.to_owned()];
    };
    let rests = valued(rest, vars);
    values
        .iter()
        .flat_map(|v| rests.iter().map(move |r| format!("{before}{v}{r}")))
        .collect()
}

// The word `word` with its first `{a,b}` or `{1..5}` spread out, one word for each, and so on through the rest; any other brace
// stays written.
fn unbraced(word: &str) -> Vec<String> {
    for (open, _) in word.match_indices('{') {
        let (mut depth, mut from, mut choices) = (0, open + 1, Vec::new());
        for (at, c) in word[open..].char_indices().map(|(i, c)| (open + i, c)) {
            match c {
                '{' => depth += 1,
                ',' if depth == 1 => {
                    choices.push(word[from..at].to_owned());
                    from = at + 1;
                }
                '}' if depth == 1 => {
                    let last = &word[from..at];
                    if choices.is_empty() {
                        choices = counted_up(last);
                    } else {
                        choices.push(last.to_owned());
                    }
                    if choices.is_empty() {
                        break;
                    }
                    let (before, after) = (&word[..open], &word[at + 1..]);
                    return choices
                        .iter()
                        .flat_map(|c| unbraced(&format!("{before}{c}{after}")))
                        .collect();
                }
                '}' => depth -= 1,
                _ => {}
            }
        }
    }
    vec![word.to_owned()]
}

// The most words a `{1..n}` is spread into.
// PROCESS: NONE - a cap on what one check of a call builds
const COUNTED: usize = 1000;

// The numbers of a brace's `1..5`; none for any other text.
fn counted_up(text: &str) -> Vec<String> {
    let ends = text.split_once("..");
    let Some((Ok(from), Ok(to))) = ends.map(|(a, b)| (a.parse::<u32>(), b.parse::<u32>())) else {
        return Vec::new();
    };
    (from.min(to)..=from.max(to))
        .take(COUNTED)
        .map(|n| n.to_string())
        .collect()
}

// The files the path `path` names: itself, or where a part of it holds a `*`, `?` or `[...]`, each standing path it matches.
fn globbed(path: &Path) -> Vec<PathBuf> {
    let mut found = vec![PathBuf::new()];
    for part in path.components() {
        let name = part.as_os_str().to_string_lossy().into_owned();
        if !name.contains(['*', '?', '[']) {
            for path in &mut found {
                path.push(&name);
            }
            continue;
        }
        let pattern: Vec<char> = name.chars().collect();
        found = found
            .iter()
            .filter_map(|dir| std::fs::read_dir(dir).ok())
            .flatten()
            .flatten()
            .filter(|e| {
                let file: Vec<char> = e.file_name().to_string_lossy().chars().collect();
                file.starts_with(&['.']) == name.starts_with('.') && takes(&pattern, &file)
            })
            .map(|e| e.path())
            .collect();
    }
    found
}

// Whether the shell's pattern `pattern` - its `*`, `?` and `[...]` - takes the name `name`.
fn takes(pattern: &[char], name: &[char]) -> bool {
    let Some((p, rest)) = pattern.split_first() else {
        return name.is_empty();
    };
    if *p == '*' {
        return (0..=name.len()).any(|at| takes(rest, &name[at..]));
    }
    let Some((n, name)) = name.split_first() else {
        return false;
    };
    // a `]` standing first in its set is one of the set
    let first = 1 + usize::from(matches!(rest.first(), Some('!' | '^')));
    let end = rest.iter().skip(first).position(|c| *c == ']');
    if let ('[', Some(end)) = (p, end) {
        let set = &rest[first - 1..first + end];
        let ranged = set
            .windows(3)
            .any(|w| w[1] == '-' && (w[0]..=w[2]).contains(n));
        let held = ranged || set.contains(n);
        return held == (first == 1) && takes(&rest[first + end + 1..], name);
    }
    (*p == '?' || p == n) && takes(rest, name)
}

// The parts the program `program` prints of each file under `args`, and its operands; no part for a program that prints none, or
// one this cannot size.
fn asked(program: &str, args: &[String]) -> (Vec<Part>, Vec<String>) {
    let mut options = Vec::new();
    let mut operands = Vec::new();
    // the options whose value is the next word
    let with_value: &[&str] = match program {
        "sed" => &["-e", "-ne", "-f"],
        "head" | "tail" => &["-n", "-c", "-s"],
        _ => &[],
    };
    let mut words = args.iter();
    while let Some(word) = words.next() {
        if with_value.contains(&word.as_str()) {
            options.push((word.as_str(), words.next().map_or("", String::as_str)));
        } else if word.len() > 1 && word.starts_with('-') {
            options.push((word.as_str(), ""));
        } else if let Some(file) = word.strip_prefix('<').filter(|f| !f.starts_with('<')) {
            operands.push(file.to_owned());
        } else if !word.starts_with('<') {
            operands.push(word.clone());
        }
    }
    let parts = match program {
        "cat" | "nl" => vec![Part::Whole],
        "head" | "tail" => ended(program == "tail", &options).into_iter().collect(),
        "sed" => addressed(&options, &mut operands),
        _ => Vec::new(),
    };
    (parts, operands)
}

// The part a `head` prints, or a `tail` where `tail`, under its `options`: ten lines where none says.
fn ended(tail: bool, options: &[(&str, &str)]) -> Option<Part> {
    let mut part = if tail {
        Part::Tail(10)
    } else {
        Part::Lines(1, 10)
    };
    for (option, value) in options {
        let (bytes, count) = if *option == "-n" || *option == "-c" {
            (*option == "-c", *value)
        } else if let Some(n) = ["-c", "--bytes="]
            .iter()
            .find_map(|o| option.strip_prefix(o))
        {
            (true, n)
        } else if let Some(n) = ["-n", "--lines="]
            .iter()
            .find_map(|o| option.strip_prefix(o))
        {
            (false, n)
        } else if option[1..].starts_with(|c: char| c.is_ascii_digit()) {
            (false, &option[1..])
        } else {
            continue;
        };
        let n = count.trim_start_matches('+').parse::<u64>().ok()?;
        part = match (bytes, tail, count.starts_with('+')) {
            (true, true, true) => return None,
            (true, _, _) => Part::Bytes(n),
            (false, true, true) => Part::Lines(n.max(1), u64::MAX),
            (false, true, false) => Part::Tail(n),
            (false, false, _) => Part::Lines(1, n),
        };
    }
    Some(part)
}

// The parts a `sed` prints under its `options`, its script taken out of `operands` where no `-e` gives it: with `-n` each `<a>p`
// and `<a>,<b>p` by line number, without it a substitution's whole file or `<n>q`'s first lines; any other script is not sized.
fn addressed(options: &[(&str, &str)], operands: &mut Vec<String>) -> Vec<Part> {
    let mut scripts: Vec<String> = options
        .iter()
        .filter(|(o, _)| matches!(*o, "-e" | "-ne"))
        .map(|(_, v)| (*v).to_owned())
        .collect();
    let short = |c: char| {
        options
            .iter()
            .any(|(o, _)| !o.starts_with("--") && o.contains(c))
    };
    if options.iter().any(|(o, _)| o.starts_with("--in-place")) || short('i') || short('f') {
        return Vec::new();
    }
    if scripts.is_empty() && !operands.is_empty() {
        scripts.push(operands.remove(0));
    }
    let quiet = short('n')
        || options
            .iter()
            .any(|(o, _)| matches!(*o, "--quiet" | "--silent"));
    let commands = scripts
        .iter()
        .flat_map(|s| s.split([';', '\n']))
        .map(|c| c.replace(' ', ""));
    if quiet {
        return commands
            .filter_map(|c| lines(c.strip_suffix('p')?))
            .collect();
    }
    commands
        .take(1)
        .filter_map(|c| match c.strip_suffix('q') {
            Some(n) => n.parse().ok().map(|n| Part::Lines(1, n)),
            None => c.starts_with('s').then_some(Part::Whole),
        })
        .collect()
}

// The lines the `sed` address `address` names by number: `<a>`, `<a>,<b>`, `<a>,+<n>` or `<a>,$`.
fn lines(address: &str) -> Option<Part> {
    let (from, to) = address.split_once(',').unwrap_or((address, address));
    if from == "$" {
        return Some(Part::Tail(1));
    }
    let from: u64 = from.parse().ok()?;
    let to = match to.strip_prefix('+') {
        Some(more) => from.saturating_add(more.parse().ok()?),
        None if to == "$" => u64::MAX,
        // an end before the start prints the start's line
        None => to.parse::<u64>().ok()?.max(from),
    };
    Some(Part::Lines(from, to))
}

// Each of `parts` of each of `files`; a `sed` counts its lines on from one file to the next.
fn spread(program: &str, parts: &[Part], files: &[PathBuf]) -> Vec<(PathBuf, Part)> {
    let mut reads = Vec::new();
    let mut before = 0;
    for file in files {
        for part in parts {
            let part = match part {
                Part::Lines(from, to) => Part::Lines(
                    from.saturating_sub(before).max(1),
                    to.saturating_sub(before),
                ),
                other => *other,
            };
            reads.push((file.clone(), part));
        }
        if program == "sed" && files.len() > 1 {
            before += line_count(file);
        }
    }
    reads
}

// The lines the file `path` holds; 0 for one that does not read.
fn line_count(path: &Path) -> u64 {
    #[expect(
        clippy::naive_bytecount,
        reason = "one count of one file's lines, not worth the bytecount dependency"
    )]
    let lines = std::fs::read(path)
        .map(|b| b.iter().filter(|c| **c == b'\n').count())
        .unwrap_or_default();
    lines as u64
}

// The end of a file a `tail` is sized in: past it the count stops, far over any bar.
// PROCESS: NONE - a cap on what one check of a call reads
const TAIL_WINDOW: u64 = 1 << 20;

// The bytes the part `part` of the file `path`, `len` bytes long, prints.
fn size(path: &Path, part: Part, len: u64) -> std::io::Result<u64> {
    Ok(match part {
        Part::Whole => len,
        Part::Bytes(n) => n.min(len),
        Part::Lines(from, to) => {
            let mut file = BufReader::new(std::fs::File::open(path)?);
            let (mut line, mut at, mut bytes) = (Vec::new(), 0, 0);
            while at < to {
                line.clear();
                let read = file.read_until(b'\n', &mut line)? as u64;
                if read == 0 {
                    break;
                }
                at += 1;
                if at >= from {
                    bytes += read;
                }
            }
            bytes
        }
        Part::Tail(n) => {
            let mut file = std::fs::File::open(path)?;
            file.seek(SeekFrom::Start(len.saturating_sub(TAIL_WINDOW)))?;
            let mut end = Vec::new();
            file.read_to_end(&mut end)?;
            let lines = end.split_inclusive(|c| *c == b'\n').rev();
            lines
                .take(usize::try_from(n).unwrap_or(usize::MAX))
                .map(|l| l.len() as u64)
                .sum()
        }
    })
}

// One file of a call's reads: the bytes the call prints of it, and its own bytes and lines.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Counted {
    pub(crate) path: PathBuf,
    read: u64,
    bytes: u64,
    lines: u64,
}

// The files of the call's reads `reads`, the most read first, where together they print over `bar` bytes; none where they do not. A
// file the brief `brief` orders read whole, an image and a file that does not stand count nothing.
pub(crate) fn over(reads: &[(PathBuf, Part)], bar: u64, brief: &str) -> Vec<Counted> {
    let mut files: BTreeMap<&Path, (u64, u64)> = BTreeMap::new();
    for (path, part) in reads {
        let meta = std::fs::metadata(path)
            .ok()
            .filter(std::fs::Metadata::is_file);
        let shown_whole = path
            .extension()
            .is_some_and(|e| SHOWN.contains(&e.to_string_lossy().to_ascii_lowercase().as_str()));
        let Some(meta) = meta.filter(|_| !shown_whole && !named(path, brief)) else {
            continue;
        };
        let read = size(path, *part, meta.len()).unwrap_or_default();
        files.entry(path).or_insert((0, meta.len())).0 += read;
    }
    if files.values().map(|f| f.0).sum::<u64>() <= bar {
        return Vec::new();
    }
    let mut over: Vec<Counted> = files
        .into_iter()
        .filter(|(_, (read, _))| *read > 0)
        .map(|(path, (read, bytes))| Counted {
            path: path.to_path_buf(),
            read,
            bytes,
            lines: line_count(path),
        })
        .collect();
    over.sort_by_key(|f| std::cmp::Reverse(f.read));
    over
}

// The brief's lines that order a file read whole: its launch rules (`Read first: ...`) and its report's format (`REPORT to ...
// as <format> says`). A file the brief names elsewhere - the task's sources, results, scripts - is a working read, which the bar
// is for (499 T20's plan review).
const ORDERED: [&str; 2] = ["Read first", "REPORT"];

// Whether the brief `brief` orders the file `path` read whole: its name stands as a word, after a space, a slash or a quote, on
// one of the `ORDERED` lines.
fn named(path: &Path, brief: &str) -> bool {
    // a path with no file name (`/`, `..`) names nothing
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    !name.is_empty()
        && brief
            .lines()
            .filter(|l| ORDERED.iter().any(|o| l.trim_start().starts_with(o)))
            .any(|line| {
                line.match_indices(&name).any(|(at, _)| {
                    let before = line[..at].chars().next_back();
                    let after = line[at + name.len()..].chars().next();
                    before.is_none_or(|c| !c.is_alphanumeric() && !matches!(c, '-' | '_' | '.'))
                        && after.is_none_or(|c| !c.is_alphanumeric() && !matches!(c, '-' | '_'))
                })
            })
}

// The files a refusal names; the rest it counts.
const NAMED: usize = 5;

// The refusal of a call whose reads of the files `over` print more than `bar` bytes, `shell` whether a Bash command made them.
pub(crate) fn refusal(over: &[Counted], bar: u64, shell: bool) -> String {
    let total: u64 = over.iter().map(|f| f.read).sum();
    let mut text = format!(
        "BLOCKED (builder-confine): a builder's call reads at most {bar} bytes of files, all its reads together; this one reads {total}:\n"
    );
    for f in over.iter().take(NAMED) {
        // a write to a String cannot fail
        let _ = writeln!(
            text,
            "  {}: {} of its {} bytes, {} lines",
            f.path.display(),
            f.read,
            f.bytes,
            f.lines
        );
    }
    if over.len() > NAMED {
        let _ = writeln!(
            text,
            "  and {} more (`wc -c <files>` sizes them)",
            over.len() - NAMED
        );
    }
    // the Read tool carries no command, so its escape is the brief's line alone
    let (part, escape) = if shell {
        ("", format!("{TOKEN}=\"<reason>\" in the command"))
    } else {
        (
            "the Read tool's offset and limit or ",
            format!("the brief line `{TOKEN}: <reason>`"),
        )
    };
    let _ = write!(
        text,
        "Find the place with `grep -n '<words>' <file>`, then read only the lines you need with {part}`sed -n '<a>,<b>p' <file>`. All of it truly needed: {escape}, the reason two words or more and eight characters."
    );
    text
}
