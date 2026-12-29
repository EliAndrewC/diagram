// The lines a fix took away, and the commits that wrote them.
//
// They are read at the commit before the fix by `git blame -w -M -C`, which follows a line through a change of layout, a move in its file
// and a copy from a file of the same commit. An ejection takes lines out and writes the older ones back, so it and what it took out are both
// passed over (`--ignore-rev`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use karo_gate_core::checks::git_text;
use karo_gate_plan::plan::code_lines;

// A line of an earlier commit that the fix took away: its file and number in that commit, and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub path: String,
    pub at: usize,
    pub text: String,
}

// The lines taken away, by the commit that wrote them.
pub type Written = BTreeMap<String, Vec<Line>>;

// The old and the new range of a hunk's head, each by its first line and its length.
fn hunk(line: &str) -> Option<((usize, usize), (usize, usize))> {
    let mut words = line.strip_prefix("@@ -")?.split(' ');
    let range = |word: &str| {
        let (from, n) = word.split_once(',').unwrap_or((word, "1"));
        Some((from.parse().ok()?, n.parse().ok()?))
    };
    let old = range(words.next()?)?;
    Some((old, range(words.next()?.strip_prefix('+')?)?))
}

// The lines a diff with no context takes away, by the file as it was named before.
fn taken(diff: &str) -> BTreeMap<String, BTreeSet<usize>> {
    let (mut out, mut path) = (BTreeMap::<String, BTreeSet<usize>>::new(), "");
    let mut left = 0;
    for line in diff.lines() {
        if left > 0 && line.starts_with(['-', '+']) {
            left -= 1;
        } else if let Some(((from, n), (_, added))) = hunk(line) {
            left = n + added;
            if n > 0 {
                out.entry(path.to_owned())
                    .or_default()
                    .extend(from..from + n);
            }
        } else if let Some(named) = line.strip_prefix("--- a/") {
            path = named.trim_end_matches('\t');
        }
    }
    out
}

// `git diff` of `sha` against the commit before it, with no line of context and layout left out.
fn diff(root: &Path, sha: &str, more: &[&str]) -> String {
    let args = "-c core.quotepath=off diff --no-ext-diff --no-color --src-prefix=a/ --dst-prefix=b/ -w -M -U0";
    let before = format!("{sha}^");
    let mut args: Vec<&str> = args.split(' ').collect();
    args.extend([before.as_str(), sha, "--"]);
    args.extend(more);
    git_text(root, &args)
}

// Whether a line of a file is read where the fix holds no code: any line with words in it, in a file no tool writes.
fn is_text(path: &str, line: &str) -> bool {
    !path.ends_with("refs.json") && line.chars().any(char::is_alphanumeric)
}

// The lines the commit `sha` took away, by who wrote them: its lines of code, or any of its lines where the fix has no `code`.
pub fn written(root: &Path, sha: &str, code: bool, undone: &[String]) -> Written {
    let mut out = Written::new();
    let before = format!("{sha}^");
    for (path, lines) in taken(&diff(root, sha, &[".", ":(exclude)specs"])) {
        let text = git_text(root, &["show", &format!("{before}:{path}")]);
        let read: BTreeSet<usize> = if code {
            code_lines(&path, &text)
        } else {
            let numbered = (1..).zip(text.lines());
            numbered
                .filter(|(_, l)| is_text(&path, l))
                .map(|(n, _)| n)
                .collect()
        };
        let wanted: BTreeSet<usize> = lines.intersection(&read).copied().collect();
        if wanted.is_empty() {
            continue;
        }
        let ranges = ranges(&wanted)
            .into_iter()
            .map(|(a, b)| format!("-L{a},{b}"));
        let ignored = undone.iter().map(|e| format!("--ignore-rev={e}"));
        let more: Vec<String> = ranges.chain(ignored).collect();
        let mut args = vec!["blame", "-w", "-M", "-C", "--line-porcelain"];
        args.extend(more.iter().map(String::as_str));
        args.extend([before.as_str(), "--", &path]);
        for (by, at, line) in blamed(&git_text(root, &args)) {
            if wanted.contains(&at) {
                out.entry(by).or_default().push(line);
            }
        }
    }
    out
}

// The lines `wanted` as few ranges, a gap of up to three lines taken in: git looks for the copies of each range by itself, so a range a
// line costs as many searches as there are lines.
pub fn ranges(wanted: &BTreeSet<usize>) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for n in wanted {
        match out.last_mut() {
            Some((_, end)) if *n <= *end + 4 => *end = *n,
            _ => out.push((*n, *n)),
        }
    }
    out
}

// Each line of a `--line-porcelain` blame: the commit that wrote it, its number in the file blamed, and the line as that commit had it.
fn blamed(porcelain: &str) -> Vec<(String, usize, Line)> {
    let (mut out, mut head, mut path) = (Vec::new(), None, "");
    for line in porcelain.lines() {
        if let Some(text) = line.strip_prefix('\t') {
            if let Some((sha, at, now)) = head.take() {
                let line = Line {
                    path: path.to_owned(),
                    at,
                    text: text.to_owned(),
                };
                out.push((sha, now, line));
            }
        } else if let Some(named) = line.strip_prefix("filename ") {
            path = named;
        } else if head.is_none() {
            let words: Vec<&str> = line.split(' ').collect();
            let at = |n: usize| words.get(n).and_then(|w| w.parse::<usize>().ok());
            head = at(1)
                .zip(at(2))
                .map(|(at, now)| (words[0].to_owned(), at, now));
        }
    }
    out
}

// What stood where `lines` are, all of the commit `sha`, before it: the lines its own change took away there.
pub fn stood_before(root: &Path, sha: &str, lines: &[Line]) -> Vec<String> {
    let mut by_path: BTreeMap<&str, BTreeSet<usize>> = BTreeMap::new();
    for line in lines {
        by_path.entry(&line.path).or_default().insert(line.at);
    }
    let mut out = Vec::new();
    for (path, at) in by_path {
        let mut ours = false;
        for line in diff(root, sha, &[path]).lines() {
            if let Some((_, (from, n))) = hunk(line) {
                ours = at.range(from..from + n).next().is_some();
            } else if let Some(text) = line.strip_prefix('-').filter(|_| ours) {
                out.push(text.to_owned());
            }
        }
    }
    out
}

// The fix's own change as its reader is shown it: of one that holds `code`, its code without the documents and the tests, which come first
// in a diff and would fill what the reader is given; all of it where that leaves nothing.
pub fn shown(root: &Path, sha: &str, code: bool) -> String {
    const ALL: [&str; 3] = [".", ":(exclude)specs", ":(exclude,glob)**/refs.json"];
    const CODE: [&str; 5] = [
        ":(exclude)docs",
        ":(exclude,glob)**/*.md",
        ":(exclude,glob)**/tests/**",
        ":(exclude,glob)**/tests.rs",
        ":(exclude,glob)**/Cargo.lock",
    ];
    let of = |more: &[&str]| {
        let args = "show --format= --no-color --no-ext-diff -w -M -U2";
        let mut args: Vec<&str> = args.split(' ').collect();
        args.extend([sha, "--"]);
        args.extend(ALL);
        args.extend(more);
        git_text(root, &args)
    };
    let narrow = if code { of(&CODE) } else { String::new() };
    if narrow.is_empty() {
        of(&[])
    } else {
        narrow
    }
}
