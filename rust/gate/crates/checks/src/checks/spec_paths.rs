// A new reference to a feature or a task by its path is refused, since features and tasks move between folders as they open and close: the
// reference is by number, `F498`, `F498/spec.md`, `F498.T06`, `S123` (498 FR-006, FR-007).
//
// Two forms are read. The numbered one names a feature's directory or a standalone task's file. The pattern one stands for any of them, a
// placeholder, a glob or a variable after the spec root, and in code as a regular expression too.
//
// Only what the change wrote is judged, and by the reference, not the line: one the change took out somewhere pays for the same one put in,
// so a ticked line, a paragraph wrapped again and a file or a section moved bring nothing new. The base is `delta_base`'s, or where this
// check first stands in the history if that is later, so what was written before it is not asked for.
//
// What is left as written ([`exempt_path`], [`exempt_spans`]), FR-009's exceptions and FR-007's: the historical records and what a command
// wrote, review records, the GM's words and other quotations, a test's made-up files, and the lookup's own code. A test's comments are judged,
// and its code where it names a feature this repository has ([`real`]) or, in a file that reads this repository's own tree, a pattern. A decision's `refs.json` is judged but for what it copies from a
// file left as written ([`copied`]), which no one could answer.
// Text added to a closed feature or to an archive is judged as any other line.
// PROCESS: FEATURE_NAMED_BY_NUMBER.number_not_path

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_comments::comment_form::text as rust_comment;
use karo_records::features::lookup::{features, read_in, same_number, task, At, Unit, Which};
use karo_records::features::numbered::{kind, numbered, Kind, Reader};
use karo_records::features::spec_dir::as_today;

use super::{git_text, Outcome};

pub(super) const USAGE_LOG_TOOL: &str = "check-spec-paths";
// This file, whose first commit is where the check begins.
const SELF: &str = "rust/gate/crates/checks/src/checks/spec_paths.rs";

// SC-004's three searches. Each is written so that this file holds none of the forms.
static NUMBERED: LazyLock<Regex> = LazyLock::new(|| {
    pattern(concat!(
        "specs",
        r"/(?:(?:open|closed)/(?:features|standalone-tasks)/)?(?:[0-9]{3}-|S[0-9]+)"
    ))
});
static PLACEHOLDER: LazyLock<Regex> = LazyLock::new(|| {
    pattern(concat!(
        "specs",
        r"/(?:<[^>]*>|\*|NNN|\[[^\]]*\]|\$\{?[A-Za-z_(]|\{[^}]*\})"
    ))
});
static IN_REGEX: LazyLock<Regex> =
    LazyLock::new(|| pattern(concat!("specs", r"/\)?\(?(?:\(|\\[a-z])")));
// Where the third search is asked: the code.
const CODE: [&str; 4] = ["rust/", "scripts/", "Makefile", ".claude/"];

fn pattern(text: &str) -> Regex {
    karo_text::regex::build(text).unwrap()
}

// Whether `path` is text left as written whole.
// PROCESS: FEATURE_NAMED_BY_NUMBER.left_as_written
fn exempt_path(path: &str) -> bool {
    static LEFT: LazyLock<Regex> = LazyLock::new(|| {
        pattern(concat!(
            // historical records, and what a command wrote
            r"^docs/(?:records|generated)/|^docs/process/(?:.*/)?(?:history\.md$|measurements/)|(?:^|/)fixtures/|^research/source-attempts\.jsonl$",
            // a feature's or the standalone tasks' measurements, a run's own files written once
            "|^specs",
            r"/(?:[^/]+/)*?measurements/\d{4}-\d{2}-\d{2}/",
            // a request is the GM's words, whole or in parts
            "|^specs",
            r"/(?:.*/)?(?:gm-)?request(?:\.md$|/[^/]+\.md$)",
            // review records
            "|^specs",
            r"/(?:.*/)?(?:plan-review(?:\.json$|/)|gm-review\.jsonl?$|arbiter\.jsonl$)",
            // the lookup
            r"|^rust/guard/shared/records/src/features/lookup(?:\.rs$|/)",
        ))
    });
    LEFT.is_match(path).unwrap_or(false)
}

// The line numbers of `body` where a test makes its own repository: none where the file is no test's, from the first line in a file of
// tests, from its `mod` in a file that holds its own.
fn tests_from(path: &str, body: &str) -> Option<usize> {
    let rust = super::has_ext(path, "rs");
    let named = path.starts_with("tests/")
        || path
            .rsplit('/')
            .next()
            .is_some_and(|f| f.starts_with("test-"))
        || rust && path.split('/').any(|p| p == "tests" || p == "tests.rs");
    if named {
        return Some(1);
    }
    let lines: Vec<&str> = body.lines().collect();
    let own =
        |w: &[&str]| w[0] == "#[cfg(test)]" && w[1].starts_with("mod ") && w[1].ends_with('{');
    lines
        .windows(2)
        .position(own)
        .filter(|_| rust)
        .map(|i| i + 1)
}

fn is_comment(path: &str, line: &str) -> bool {
    if super::has_ext(path, "rs") {
        rust_comment(line).is_some()
    } else {
        line.trim_start().starts_with('#')
    }
}

// The byte ranges of `body` that are someone else's words: quotations, a source block, a review history. A straight-quoted span is a
// quotation where it holds a space, so a path in quotes is none; in code only a comment quotes, a string being the program's own.
fn exempt_spans(path: &str, body: &str) -> Vec<(usize, usize)> {
    static QUOTED: LazyLock<Regex> = LazyLock::new(|| {
        pattern(
            r"(?si)「[^」]*」|『[^』]*』|“[^”]*”|<q(?:\s[^>]*)?>.*?</q>|<blockquote(?:\s[^>]*)?>.*?</blockquote>|<!--\s*SOURCE: GM NOTES.*?<!--\s*END SOURCE\s*-->|(?m:^> .*?$)|(?m:^## Review history\b).*?(?=\n## |\z)",
        )
    });
    static STRAIGHT: LazyLock<Regex> = LazyLock::new(|| pattern("\"[^\"\n]*\""));
    let prose = ["md", "html", "txt"]
        .iter()
        .any(|e| super::has_ext(path, e));
    let mut out: Vec<(usize, usize)> = Vec::new();
    if prose {
        let found = QUOTED.find_iter(body).map_while(Result::ok);
        out.extend(found.map(|m| (m.start(), m.end())));
    }
    let mut at = 0;
    for line in body.split_inclusive('\n') {
        if prose || is_comment(path, line) {
            let found = STRAIGHT.find_iter(line).map_while(Result::ok);
            out.extend(
                found
                    .filter(|m| m.as_str().contains(' '))
                    .map(|m| (at + m.start(), at + m.end())),
            );
        }
        at += line.len();
    }
    out
}

// Whether `word` names a feature or a standalone task that `root` has: by its own name, so a test's made-up `498-x` is none.
fn real(root: &Path, word: &str) -> bool {
    read_in(word).is_some_and(|r| match r.unit {
        Unit::Feature(name) => {
            features(At::Tree(root), Which::All).is_ok_and(|all| all.iter().any(|f| f.name == name))
        }
        Unit::Standalone(id) => task(At::Tree(root), id).is_ok(),
    })
}

// What a test file that reads this repository's own tree writes to find it, cut so that this file is not taken for one.
const OWN_TREE: [&str; 2] = [concat!("CARGO_MANIFEST", "_DIR"), "show-toplevel"];

// Whether `word` stands for any feature rather than naming one.
fn by_pattern(word: &str) -> bool {
    !NUMBERED.is_match(word).unwrap_or(false)
}

// Whether `path` is a decision's list of what its own files name, and one of those that is left as written names `word`.
fn copied(root: &Path, path: &str, word: &str) -> bool {
    let dir = path.strip_suffix("refs.json").unwrap_or_default();
    dir.starts_with("docs/process/")
        && git_text(root, &["grep", "--untracked", "-lF", "-e", word, "--", dir])
            .lines()
            .any(exempt_path)
}

// Each reference by path in `line` of the file `path`: where it starts, and its text to the end of its word.
fn references<'l>(path: &str, line: &'l str) -> Vec<(usize, &'l str)> {
    let code = CODE.iter().any(|c| path.starts_with(c));
    let mut starts: Vec<usize> = [(&NUMBERED, true), (&PLACEHOLDER, true), (&IN_REGEX, code)]
        .iter()
        .filter(|(_, asked)| *asked)
        .flat_map(|(p, _)| p.find_iter(line).map_while(Result::ok))
        .map(|m| m.start())
        .collect();
    starts.sort_unstable();
    starts.dedup();
    let ends = |c: char| c.is_whitespace() || "`\"',;".contains(c);
    starts
        .into_iter()
        .map(|at| {
            let word = line[at..].split(ends).next().unwrap_or_default();
            (at, word.trim_end_matches(['.', ':', ')']))
        })
        .collect()
}

// What a change did: each path's added lines with their numbers, and each removed line with its path.
#[derive(Default)]
struct Delta {
    added: BTreeMap<String, Vec<(usize, String)>>,
    removed: Vec<(String, String)>,
}

fn delta(root: &Path, base: &str) -> Delta {
    let mut out = Delta::default();
    let (mut old, mut path, mut line_no) = (String::new(), String::new(), 0_usize);
    let mut in_hunk = false;
    // only the files whose changed lines name the spec root
    let args = [
        "-c",
        "core.quotePath=off",
        "diff",
        "-U0",
        "--no-color",
        "--no-ext-diff",
        "--no-renames",
        "-Gspecs/",
        base,
    ];
    for raw in git_text(root, &args).split('\n') {
        if raw.starts_with("diff --git ") {
            in_hunk = false;
        } else if let Some(hunk) = raw.strip_prefix("@@ ") {
            in_hunk = true;
            let new = hunk.split(' ').nth(1).unwrap_or_default();
            let first = new.trim_start_matches('+').split(',').next();
            line_no = first.and_then(|n| n.parse().ok()).unwrap_or(0);
        } else if !in_hunk {
            if let Some(name) = raw.strip_prefix("--- a/") {
                name.clone_into(&mut old);
            } else if let Some(name) = raw.strip_prefix("+++ b/") {
                name.clone_into(&mut path);
            }
        } else if let Some(text) = raw.strip_prefix('+') {
            let lines = out.added.entry(path.clone()).or_default();
            lines.push((line_no, text.to_owned()));
            line_no += 1;
        } else if let Some(text) = raw.strip_prefix('-') {
            out.removed.push((old.clone(), text.to_owned()));
        }
    }
    for name in karo_base::untracked::under(root, &[]) {
        let body = std::fs::read(root.join(&name)).unwrap_or_default();
        let body = String::from_utf8_lossy(&body);
        let lines = body.lines().enumerate().map(|(i, t)| (i + 1, t.to_owned()));
        out.added.insert(name, lines.collect());
    }
    out
}

// The commit the change is read from: `delta_base`'s, or the one that brought this check in where that is later.
fn base(root: &Path) -> String {
    let asked = karo_gate_core::delta_base::of(root);
    let began = git_text(
        root,
        &[
            "log",
            "--diff-filter=A",
            "--format=%H",
            "-1",
            "HEAD",
            "--",
            SELF,
        ],
    );
    let began = began.trim();
    let base = if asked.is_empty() { "HEAD" } else { &asked };
    let earlier = !began.is_empty() && git_text(root, &["merge-base", base, began]).trim() != began;
    if earlier { began } else { base }.to_owned()
}

// The number form of the reference `word` of the file `path`, as the refusal gives it: the landing's own ([`numbered`]).
fn by_number(root: &Path, path: &str, word: &str) -> String {
    let shared = |n: &str| {
        features(At::Tree(root), Which::All)
            .is_ok_and(|all| all.iter().filter(|f| same_number(&f.name, n)).count() > 1)
    };
    let reader = match kind(path) {
        Some(Kind::Code { reader, .. }) => reader,
        _ => Reader::Human,
    };
    let new = numbered(word, reader, &shared);
    if new == word {
        "its number".to_owned()
    } else {
        new
    }
}

// Every new reference by path, as `path:line: <the reference> - write <its number form>`.
fn findings(root: &Path) -> Vec<String> {
    let delta = delta(root, &base(root));
    // each reference taken out, the files it left: one put back is paid for by its own file's first, then by any other's. A path that
    // differs by its folder alone is the same reference: a feature that closes takes its rows of the md-size baseline along (498 T10)
    let mut out_of: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (path, line) in &delta.removed {
        for (_, word) in references(path, line) {
            out_of.entry(as_today(word)).or_default().push(path.clone());
        }
    }
    let mut new: Vec<(&String, usize, String)> = Vec::new();
    for (path, lines) in delta.added.iter().filter(|(p, _)| !exempt_path(p)) {
        if !lines.iter().any(|(_, t)| !references(path, t).is_empty()) {
            continue;
        }
        let body = std::fs::read(root.join(path)).unwrap_or_default();
        let body = String::from_utf8_lossy(&body);
        let (spans, tests) = (exempt_spans(path, &body), tests_from(path, &body));
        let reaches = OWN_TREE.iter().any(|w| body.contains(w));
        let starts: Vec<usize> = std::iter::once(0)
            .chain(body.match_indices('\n').map(|(i, _)| i + 1))
            .collect();
        for (n, text) in lines {
            let made_up = tests.is_some_and(|t| *n >= t) && !is_comment(path, text);
            let line_at = starts.get(n.saturating_sub(1)).copied().unwrap_or(0);
            for (at, word) in references(path, text) {
                let at = line_at + at;
                let left = spans.iter().any(|(a, b)| *a <= at && at < *b)
                    || made_up && !(reaches && by_pattern(word) || real(root, word))
                    || copied(root, path, word);
                if !left {
                    new.push((path, *n, word.to_owned()));
                }
            }
        }
    }
    for own in [true, false] {
        new.retain(|(path, _, word)| {
            let left = out_of.get_mut(&as_today(word));
            let paid = left.and_then(|l| {
                let i = l.iter().position(|p| !own || p == *path)?;
                Some(l.swap_remove(i))
            });
            paid.is_none()
        });
    }
    new.iter()
        .map(|(path, n, word)| {
            format!(
                "{path}:{n}: `{word}` - write {}",
                by_number(root, path, word)
            )
        })
        .collect()
}

// `karo-gate check spec-paths --delta [ROOT]`.
pub(super) fn cli(args: &[String]) -> Outcome {
    if args.first().map(String::as_str) != Some("--delta") {
        return Outcome::usage("usage: karo-gate check spec-paths --delta [ROOT]\n");
    }
    let root = std::fs::canonicalize(args.get(1).map_or(".", String::as_str)).unwrap_or_default();
    let bad = findings(&root);
    if bad.is_empty() {
        return Outcome::out("check-spec-paths: no new reference by path\n".to_owned());
    }
    Outcome::refuse(format!(
        "{}\n\ncheck-spec-paths: {} new reference(s) to a feature or a task by its path, which breaks when it moves (498 FR-007). Write \
         each as its line says. Left as written: a quotation (in double quotes), a request, a record, a test's made-up files.\n",
        bad.join("\n"),
        bad.len()
    ))
}

#[cfg(test)]
mod tests;
