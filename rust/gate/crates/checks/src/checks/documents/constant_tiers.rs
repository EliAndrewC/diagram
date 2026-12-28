// No model and no effort is written into the Rust under `rust/` without saying why no one would move it.
//
// Which model runs and how hard it works is a choice someone moves to see how it goes, so it is a setting. Sweeps by hand (499 T83,
// S2635, S2655) each found more of them left as constants. Refused outside tests: a `const` or `static` whose value is a model's or an
// effort's word or holds one as a whole string, in a list, a tuple or a struct, and such a word written straight after `--model`, `--effort` or `--fallback-model`. A
// `// no setting: <why>` comment on it, or in the comment lines directly above it, lets it stand.
//
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.set_without_a_task

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{re, read, rel};

// The comment that lets a written model or effort stand, followed by its reason.
const MARK: &str = "// no setting:";
// The folders of `rust/` that are not read: what is built, what nothing compiles, and the tests.
const SKIPPED: [&str; 5] = ["target", "parked", "tests", "benches", "fixtures"];

// A model's or an effort's word, and it as a string literal.
const NAMES: &str = r"(?:haiku|sonnet|opus|fable|claude-(?:haiku|sonnet|opus|fable)[\w.-]*|low|medium|high|xhigh|max)";
// White space and whole comment lines.
const GAP: &str = r"(?:\s|//[^\n]*\n)*";
// The flags of the `claude` command that take one.
const FLAG: &str = "--(?:model|effort|fallback-model)";

// What any refused form holds, asked first: most files hold none, and the searches cost far more than this one.
static ANY: LazyLock<Regex> = LazyLock::new(|| re(&format!(r#""{NAMES}"|{FLAG}="#)));
// A string literal that is such a word and no more.
static ALONE: LazyLock<Regex> = LazyLock::new(|| re(&format!("^{NAMES}$")));
// Where a `const` or a `static` item opens.
static ITEM: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?m)^[ \t]*(?:pub(?:\([^)]*\))?\s+)?(?:const|static)\s+(?:mut\s+)?\w+\s*:")
});
// A word written straight after a flag, and a flag and its word in one literal; each one's first group is what is written.
static ARGUMENTS: LazyLock<[Regex; 2]> = LazyLock::new(|| {
    let owned = r"(?:\.(?:to_owned|to_string|into)\(\))?";
    let next = format!(r#""{FLAG}"{owned}{GAP}(?:,|\){GAP}\.arg\(){GAP}("{NAMES}")"#);
    let joined = format!(r#"("{FLAG}={NAMES}")"#);
    [re(&next), re(&joined)]
});

// The first string literal of the item whose type begins at `from` that is a model's or an effort's word, with where it stands: in a
// list, a tuple or a struct as much as alone. The item ends at its `;` outside every bracket; comments and character literals are
// stepped over.
fn written_in(text: &str, from: usize) -> Option<(usize, String)> {
    let bytes = text.as_bytes();
    let find = |at: usize, what: &str| text[at..].find(what).map_or(text.len(), |n| at + n);
    let (mut depth, mut i) = (0_usize, from);
    while i < bytes.len() {
        match bytes[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth = depth.saturating_sub(1),
            b';' if depth == 0 => return None,
            b'/' if bytes.get(i + 1) == Some(&b'/') => i = find(i, "\n"),
            b'/' if bytes.get(i + 1) == Some(&b'*') => i = find(i + 2, "*/") + 1,
            b'\'' if bytes.get(i + 1) == Some(&b'\\') => i = find(i + 3, "'"),
            b'\'' if bytes.get(i + 2) == Some(&b'\'') => i += 2,
            b'r' if text[i + 1..].trim_start_matches('#').starts_with('"') => {
                let hashes = text[i + 1..].len() - text[i + 1..].trim_start_matches('#').len();
                let close = format!("\"{}", "#".repeat(hashes));
                i = find(i + hashes + 2, &close) + hashes;
            }
            b'"' => {
                let mut end = i + 1;
                while end < bytes.len() && bytes[end] != b'"' {
                    end += if bytes[end] == b'\\' { 2 } else { 1 };
                }
                let said = text.get(i + 1..end).unwrap_or_default();
                if ALONE.is_match(said).unwrap_or(false) {
                    return Some((i, format!("\"{said}\"")));
                }
                i = end;
            }
            _ => {}
        }
        i += 1;
    }
    None
}

// Whether line `at` (0 on) of `lines` says why, on itself or in the comment and attribute lines directly above it.
fn marked(lines: &[&str], at: usize) -> bool {
    let says = |line: &str| {
        line.split_once(MARK)
            .is_some_and(|(_, why)| !why.trim().is_empty())
    };
    let above = lines[..at]
        .iter()
        .rev()
        .take_while(|l| l.trim_start().starts_with("//") || l.trim_start().starts_with("#["));
    std::iter::once(&lines[at]).chain(above).any(|l| says(l))
}

// `source` with the lines of each `#[cfg(test)] mod` block emptied, every other line where it was.
fn without_tests(source: &str) -> String {
    let mut out = String::new();
    // the line that closes the open block
    let mut end: Option<String> = None;
    let mut gated = false;
    for line in source.lines() {
        let trimmed = line.trim_start();
        if let Some(close) = &end {
            if line == close {
                end = None;
            }
        } else if gated && trimmed.contains("mod ") && trimmed.ends_with('{') {
            end = Some(format!("{}}}", &line[..line.len() - trimmed.len()]));
            gated = false;
        } else {
            gated = trimmed == "#[cfg(test)]" || gated && trimmed.starts_with("#[");
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}

// Each refused word of one source file, named by `name` and its line, with its fix.
fn of_source(name: &str, source: &str) -> Vec<String> {
    if !ANY.is_match(source).unwrap_or(true) {
        return Vec::new();
    }
    let text = without_tests(source);
    let lines: Vec<&str> = text.lines().collect();
    let line_of = |at: usize| text[..at].matches('\n').count();
    // where the item or the flag opens, and where the word stands, with the word
    let items = ITEM
        .find_iter(&text)
        .map_while(Result::ok)
        .filter_map(|m| written_in(&text, m.end()).map(|(at, said)| (m.start(), at, said)));
    let arguments = ARGUMENTS.iter().flat_map(|form| {
        let hits = form.captures_iter(&text).map_while(Result::ok);
        hits.filter_map(|hit| {
            let (whole, value) = (hit.get(0)?, hit.get(1)?);
            Some((whole.start(), value.start(), value.as_str().to_owned()))
        })
    });
    let mut found: Vec<(usize, String)> = Vec::new();
    for (opens, stands, said) in items.chain(arguments) {
        let (from, at) = (line_of(opens), line_of(stands));
        let commented = lines[from].trim_start().starts_with("//");
        if !(commented || marked(&lines, from) || marked(&lines, at)) {
            found.push((at, said));
        }
    }
    found.sort();
    found.dedup();
    found
        .iter()
        .map(|(at, said)| format!("{name}:{}: {said} is a model or an effort written in the code: make it a setting (a row of `.settings/knobs.json`, moved by `make tiers SET=`), or say why no one would move it in a `{MARK} <why>` comment above it", at + 1))
        .collect()
}

// The Rust files under `dir` that are no test's, sorted.
fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    for path in entries {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if path.is_dir() {
            if !path.is_symlink() && !SKIPPED.contains(&name.as_ref()) {
                sources(&path, out);
            }
        } else if name.ends_with(".rs") && name != "tests.rs" && !name.ends_with("_tests.rs") {
            out.push(path);
        }
    }
}

// The scan: every refused word under the tree's `rust/`.
pub(in crate::checks) fn scan(root: &Path) -> Vec<String> {
    let mut files = Vec::new();
    sources(&root.join("rust"), &mut files);
    if files.is_empty() {
        return vec![
            "no Rust source found under rust/ - the repository root resolved wrong".to_owned(),
        ];
    }
    files
        .iter()
        .flat_map(|p| of_source(&rel(p, root), &read(p)))
        .collect()
}

#[cfg(test)]
mod tests;
