// The settings rule: a tooling setting added or changed says which process decision it follows, or that it is a guess, or that no
// decision lies behind it.
//
// What a setting is:
// - in `rust/gate/`, `rust/guard/` and the folders of the project's own tools (the list `tools` of `names.toml`), outside test files, a `const` or `static` item whose initializer holds a numeric literal,
//   whatever its type (`Duration::from_secs(160)`, an array, `256 * 1024`). One inside a function's body is a setting too, named after
//   its functions (`run.STEP`). The items are read with the claims crate's Rust reader. Its own walk of the tree passes over the
//   tooling crates and its reading does not enter a function's body, so this module does both. Neither enters an inline `mod`
//   block, so the items of a file's own `mod tests` are no settings;
// - in the root `Makefile`, a whole line `NAME = <number>`, and under `scripts/`, a whole line `NAME=<number>`;
// - in both of these, a default `${NAME:-<number>}` or `${NAME-<number>}`, its NAME upper-case, anywhere on its line: one setting for
//   each file, name and default, however often it is read.
//
// Its marker is `PROCESS: <IDENT>`, `PROCESS: GUESS` or `PROCESS: NONE` (`cite.rs`'s reading). For a Rust item it stands on the item's
// own lines, or in the comments and attributes directly above it; for a knob or a default, in a `#` comment on its line or a comment
// line directly above, beside any one place the default is read.
//
// The baseline (`rust/gate/crates/process_checks/process-citation-baseline.jsonl`) lists the settings that stood uncited when the rule was first checked.
// A listed one passes, and one not listed is refused. A line is keyed by file, name and initializer and not by line number: a Rust
// item's whole initializer, from its `=` to the item's ending `;` at depth 0, with its comments dropped and its white space collapsed; a
// knob's value; a default's default.
//
// The baseline only shrinks. A line that the merge base's copy lacks is refused, unless the base's own tree already held that setting
// uncited, with the same file, name and initializer: in that case this reader has changed, not the setting. A line whose setting now
// cites or is gone is refused until `--prune` drops it. A listed setting moved to another file with its name and initializer unchanged,
// or renamed in its file with its initializer unchanged, is carried by its old line, one for one, the longest-standing first
// ([`carried`]). `--seed` writes the list only where there is none.
//
// The value match: an `ident.json` value whose `at` names a setting (`<file>:<NAME>`, or `<file>:<NAME>#<n>` for the n-th numeric
// literal of several, from 1, in reading order) is refused where that literal differs from its `value`, or where `at` gives no `#<n>`
// on an initializer of more than one literal. An `at` that names no standing setting (a function, a JSON knob, a name no longer in its
// file) is passed over.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Value};

use super::{cite, DIR};
use crate::checks::git_text;
use karo_gate_core::word_origin::Search;
use karo_gate_process_claims::process::each::each;

// The list of settings that stood uncited when the rule was first checked.
pub const BASELINE: &str = super::checklist::BASELINE;
// The tooling crates whose `const` and `static` items are settings.
const RUST: [&str; 2] = ["rust/gate", "rust/guard"];
// The key of the project's list of the folders its own tools' crates stand in, read as those are.
const TOOLS: &str = "tools";
const MAKEFILE: &str = "Makefile";
const SCRIPTS: &str = "scripts";
const FORMS: &str = "PROCESS: <IDENT>, PROCESS: GUESS (no ident stands yet) or PROCESS: NONE (no process decision lies behind it)";

fn build(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// A test file, which holds no setting.
static TEST_FILE: LazyLock<Regex> = LazyLock::new(|| build(r"(^|/)tests(/|\.rs$)|_tests\.rs$"));
// A `const` or `static` item's name, past `mut`.
static ITEM_NAME: LazyLock<Regex> =
    LazyLock::new(|| build(r"\b(?:const|static)\s+(?:mut\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*:"));
static MAKE_KNOB: LazyLock<Regex> = LazyLock::new(|| {
    build(r"^([A-Z_][A-Z0-9_]*)[ \t]*[:?+]?=[ \t]*([0-9]+(?:\.[0-9]+)?)[ \t]*(?:#.*)?$")
});
static SCRIPT_KNOB: LazyLock<Regex> = LazyLock::new(|| {
    build(
        r"^[ \t]*(?:(?:export|readonly|local|declare)[ \t]+)?([A-Z_][A-Z0-9_]*)=([0-9]+(?:\.[0-9]+)?)[ \t]*(?:#.*)?$",
    )
});
static DEFAULT: LazyLock<Regex> =
    LazyLock::new(|| build(r"\$\{([A-Z_][A-Z0-9_]*):?-([0-9]+(?:\.[0-9]+)?)\}"));
// An `at`'s setting name: upper snake case, after an `impl` target's `Type.` and the functions it stands in (`run.STEP`) where it has
// them.
static AT_NAME: LazyLock<Regex> =
    LazyLock::new(|| build(r"^(?:[A-Za-z_][A-Za-z0-9_]*\.)*[A-Z_][A-Z0-9_]*$"));

// One setting where it stands.
pub(super) struct Setting {
    pub file: String,
    pub line: usize,
    pub name: String,
    // `rust`, `knob` or `default`.
    pub kind: &'static str,
    // Its initializer, value or default, as its baseline line keys it.
    pub init: String,
    // Its numeric literals' texts, in reading order.
    pub literals: Vec<String>,
    pub cited: bool,
    // Its citations, their lines counted from its first comment.
    pub by: Vec<cite::Citation>,
    // Where it is uncited and a marker stands mid-line in its comments: that line, and the line of its own that would cite.
    pub stray: Option<(usize, String)>,
}

impl Setting {
    fn key(&self) -> Key {
        (self.file.clone(), self.name.clone(), self.init.clone())
    }

    // What the baseline is asked of it, its literals and citations left out.
    fn uncounted(&self) -> Self {
        Self {
            file: self.file.clone(),
            line: self.line,
            name: self.name.clone(),
            kind: self.kind,
            init: self.init.clone(),
            literals: Vec::new(),
            cited: self.cited,
            by: Vec::new(),
            stray: self.stray.clone(),
        }
    }
}

// (file, name, initializer).
type Key = (String, String, String);

// Whether `lines` hold a citation in the comment form of a file at `like`.
fn cites(like: &str, lines: &[&str]) -> bool {
    !citing(like, lines).is_empty()
}

// The citations `lines` hold, in the comment form of a file at `like`.
fn citing(like: &str, lines: &[&str]) -> Vec<cite::Citation> {
    cite::of(like, &lines.join("\n"))
}

// The first marker among `lines` (each with its line's number) standing mid-line, after a comment's words: its line and that marker
// on a line of its own in its comment's form, where it would cite there. `cite.rs` counts a marker only where it opens its comment
// line, so without this the refusal of a setting that seems to be cited would not say what is wrong.
fn stray(like: &str, lines: &[(usize, &str)]) -> Option<(usize, String)> {
    lines.iter().find_map(|&(at, line)| {
        let mark = line.find("PROCESS:")?;
        let opener = if std::path::Path::new(like)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("rs"))
        {
            let open = line[..mark].find("//")?;
            let next = line[open + 2..]
                .chars()
                .next()
                .filter(|c| *c == '/' || *c == '!');
            format!("//{}", next.map(String::from).unwrap_or_default())
        } else {
            "#".to_owned()
        };
        let own = format!("{opener} {}", line[mark..].trim_end());
        cites(like, &[&own]).then_some((at, own))
    })
}

// Whether the char at `at` continues an identifier or a number.
fn word(c: Option<&char>) -> bool {
    c.is_some_and(|c| c.is_alphanumeric() || *c == '_')
}

// Past a raw string literal (`r"..."`, `r#"..."#`, `br"..."`) opening at `at`, None where none opens there.
fn raw_end(c: &[char], at: usize) -> Option<usize> {
    if at > 0 && word(c.get(at - 1)) {
        return None;
    }
    let mut k = at + usize::from(c.get(at) == Some(&'b'));
    if c.get(k) != Some(&'r') {
        return None;
    }
    k += 1;
    let hashes = c[k..].iter().take_while(|&&h| h == '#').count();
    k += hashes;
    if c.get(k) != Some(&'"') {
        return None;
    }
    let close: Vec<char> = std::iter::once('"')
        .chain(std::iter::repeat_n('#', hashes))
        .collect();
    Some(
        (k + 1..c.len())
            .find(|&j| c[j..].starts_with(&close))
            .map_or(c.len(), |j| j + close.len()),
    )
}

// Past the comment, string or character literal opening at `at`, and whether it is a comment; None where none opens there (a
// lifetime's `'` opens none).
fn opaque(c: &[char], at: usize) -> Option<(usize, bool)> {
    let rest = &c[at..];
    if rest.starts_with(&['/', '/']) {
        return Some((
            (at..c.len()).find(|&k| c[k] == '\n').unwrap_or(c.len()),
            true,
        ));
    }
    if rest.starts_with(&['/', '*']) {
        let end = (at + 2..c.len())
            .find(|&k| c[k..].starts_with(&['*', '/']))
            .map_or(c.len(), |k| k + 2);
        return Some((end, true));
    }
    if let Some(end) = raw_end(c, at) {
        return Some((end, false));
    }
    if c[at] == '"'
        || (c[at] == '\'' && (c.get(at + 1) == Some(&'\\') || c.get(at + 2) == Some(&'\'')))
    {
        let quote = c[at];
        let mut k = at + 1;
        while k < c.len() && c[k] != quote {
            k += if c[k] == '\\' { 2 } else { 1 };
        }
        return Some(((k + 1).min(c.len()), false));
    }
    None
}

// The index of an item's ending `;` at depth 0 of `()`, `[]` and `{}`, in its chars from just past its name's `:`, or their number
// where it has none. A `;` or a bracket in a comment, string or character literal does not count. The claims reader's item ends at its
// first closing brace, which would key `if cfg!(test) { 8 } else { 20_000 }` as `if cfg!(test) { 8 }`, and a change to `20_000`
// would stay baselined.
fn to_semicolon(c: &[char]) -> usize {
    let (mut at, mut depth) = (0, 0i64);
    while at < c.len() {
        if let Some((end, _)) = opaque(c, at) {
            at = end;
            continue;
        }
        match c[at] {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ';' if depth == 0 => return at,
            _ => {}
        }
        at += 1;
    }
    c.len()
}

// A Rust initializer's text with its comments dropped and its white space collapsed, and its numeric literals in reading order: a
// digit inside a string, a character or a comment is none, nor a tuple field's index (`PAIR.0`).
pub(super) fn literals(init: &str) -> (String, Vec<String>) {
    let c: Vec<char> = init.chars().collect();
    let (mut out, mut found, mut at) = (String::new(), Vec::new(), 0);
    while at < c.len() {
        if let Some((end, comment)) = opaque(&c, at) {
            if comment {
                out.push(' ');
            } else {
                out.extend(&c[at..end]);
            }
            at = end;
        } else if c[at].is_ascii_digit()
            && !word(at.checked_sub(1).and_then(|p| c.get(p)))
            && !(at > 0 && c[at - 1] == '.' && c.get(at.wrapping_sub(2)) != Some(&'.'))
        {
            let start = at;
            while at < c.len() {
                let ch = c[at];
                let exponent = (ch == '+' || ch == '-')
                    && matches!(c[at - 1], 'e' | 'E')
                    && !c[start..at].starts_with(&['0', 'x']);
                if word(Some(&ch))
                    || exponent
                    || (ch == '.' && c.get(at + 1).is_some_and(char::is_ascii_digit))
                {
                    at += 1;
                } else {
                    break;
                }
            }
            let text: String = c[start..at].iter().collect();
            out.push_str(&text);
            found.push(text);
        } else {
            out.push(c[at]);
            at += 1;
        }
    }
    (out.split_whitespace().collect::<Vec<_>>().join(" "), found)
}

// A numeric literal's value: underscores and a type suffix dropped, a `0x`, `0o` or `0b` read in its radix.
pub(super) fn number(text: &str) -> Option<f64> {
    let t = text.replace('_', "");
    for (prefix, radix) in [("0x", 16), ("0o", 8), ("0b", 2)] {
        if let Some(digits) = t.strip_prefix(prefix) {
            let digits = digits.split(['u', 'i']).next().unwrap_or_default();
            // a radix literal is an integer, read whole as one
            #[expect(
                clippy::cast_precision_loss,
                reason = "compared with an ident's value, a JSON number, itself an f64"
            )]
            return u128::from_str_radix(digits, radix).ok().map(|n| n as f64);
        }
    }
    let suffixes = [
        "usize", "isize", "u128", "i128", "u64", "i64", "u32", "i32", "u16", "i16", "u8", "i8",
        "f64", "f32",
    ];
    let bare = suffixes
        .iter()
        .find_map(|s| t.strip_suffix(s))
        .unwrap_or(&t);
    bare.parse().ok()
}

// The Rust settings of one source text at `path`.
fn rust_settings(path: &str, text: &str, out: &mut Vec<Setting>) {
    if !may_hold(text) {
        return;
    }
    let lines: Vec<&str> = text.lines().collect();
    constants(path, &lines, text, 0, "", out);
}

// Whether `text` can hold a `const` or a `static`: one that writes neither word is not read into items, which takes a pattern a line
// and a copy of the text, for each function's body again.
fn may_hold(text: &str) -> bool {
    text.contains("const") || text.contains("static")
}

// The settings among the items of `text`, which opens on line `base + 1` of the file, its items' names after `outer`. A function's
// body is entered and its items read as the file's, named after it, since `rust_items` enters none.
fn constants(
    path: &str,
    lines: &[&str],
    text: &str,
    base: usize,
    outer: &str,
    out: &mut Vec<Setting>,
) {
    // each line's first byte in `text`, so an item is read from the text itself, past where the claims reader's item ends
    let starts: Vec<usize> = std::iter::once(0)
        .chain(text.match_indices('\n').map(|(i, _)| i + 1))
        .collect();
    for (qual, kind, here, last, _doc, body) in karo_gate_process_claims::items::rust_items(text) {
        let (first, last, qual) = (here + base, last + base, format!("{outer}{qual}"));
        if kind == "function" || kind == "method" {
            // a body-less declaration (`fn decl();`) has none to enter
            if let Some(open) = body.find('{').filter(|open| may_hold(&body[*open..])) {
                let inner = &body[open + 1..body.len() - 1];
                let at = first - 1 + body[..open].matches('\n').count();
                constants(path, lines, inner, at, &format!("{qual}."), out);
            }
            continue;
        }
        if kind != "constant" {
            continue;
        }
        // the name and its `:` from the claims reader's text, never searched further: an item with no `=` (an `extern` block's
        // static) or a `static ref` must not reach a later item's initializer
        let Some((name, colon)) = ITEM_NAME
            .captures(&body)
            .ok()
            .flatten()
            .map(|m| (m[1].to_owned(), m.get(0).map_or(0, |g| g.end())))
        else {
            continue;
        };
        // the item is read on to its ending `;` at depth 0 ([`to_semicolon`]); it can open mid-line (`impl S { const X: u8 = 1; }`),
        // so its text's first line is found in its line
        let line = text[starts[here - 1]..]
            .split('\n')
            .next()
            .unwrap_or_default();
        let head = body.split('\n').next().unwrap_or_default();
        let rest: Vec<char> = text
            [starts[here - 1] + line.find(head).unwrap_or_default() + colon..]
            .chars()
            .collect();
        let item: String = rest[..to_semicolon(&rest)].iter().collect();
        let Some(eq) = item.find('=') else {
            continue;
        };
        let last =
            last.max(first + body[..colon].matches('\n').count() + item.matches('\n').count());
        let (init, found) = literals(&item[eq + 1..]);
        if found.is_empty() {
            continue;
        }
        // above: the item's doc, comments and attributes, to a blank line or a line of code
        let mut top = first - 1;
        while top > 0 {
            let above = lines[top - 1].trim_start();
            if above.starts_with("//") || above.starts_with("#[") {
                top -= 1;
            } else {
                break;
            }
        }
        let prefix = qual
            .rsplit_once('.')
            .map_or(String::new(), |(p, _)| format!("{p}."));
        let span: Vec<(usize, &str)> = (top..last.min(lines.len()))
            .map(|i| (i + 1, lines[i]))
            .collect();
        let by = citing("x.rs", &span.iter().map(|s| s.1).collect::<Vec<_>>());
        let cited = !by.is_empty();
        out.push(Setting {
            file: path.to_owned(),
            line: first,
            name: format!("{prefix}{name}"),
            kind: "rust",
            init,
            literals: found,
            cited,
            by,
            stray: if cited { None } else { stray("x.rs", &span) },
        });
    }
}

// The knobs and defaults of one Makefile or script at `path`, a default read at several places one setting.
fn shell_settings(path: &str, text: &str, out: &mut Vec<Setting>) {
    let knob: &Regex = if karo_text::makefile::holds(path) {
        &MAKE_KNOB
    } else {
        &SCRIPT_KNOB
    };
    let lines: Vec<&str> = text.lines().collect();
    let mut defaults: BTreeMap<(String, String), usize> = BTreeMap::new();
    for (n, line) in lines.iter().enumerate() {
        let mut found = Vec::new();
        if let Ok(Some(m)) = knob.captures(line) {
            found.push(("knob", m[1].to_owned(), m[2].to_owned()));
        }
        // a default opens with `${`, and most lines hold none
        if line.contains("${") {
            for m in DEFAULT.captures_iter(line).map_while(Result::ok) {
                found.push(("default", m[1].to_owned(), m[2].to_owned()));
            }
        }
        if found.is_empty() {
            continue;
        }
        let above = n
            .checked_sub(1)
            .map(|p| lines[p])
            .filter(|l| l.trim_start().starts_with('#'));
        let by = || citing("x.sh", &[above.unwrap_or_default(), line]);
        let cited = !by().is_empty();
        let span: Vec<(usize, &str)> = above
            .map(|a| (n, a))
            .into_iter()
            .chain([(n + 1, *line)])
            .collect();
        let marked = if cited { None } else { stray("x.sh", &span) };
        for (kind, name, value) in found {
            if kind == "default" {
                if let Some(&at) = defaults.get(&(name.clone(), value.clone())) {
                    let had: &mut Setting = &mut out[at];
                    had.cited |= cited;
                    had.by.extend(by());
                    had.stray = had.stray.take().or_else(|| marked.clone());
                    continue;
                }
                defaults.insert((name.clone(), value.clone()), out.len());
            }
            out.push(Setting {
                file: path.to_owned(),
                line: n + 1,
                name,
                kind,
                init: value.clone(),
                literals: vec![value],
                cited,
                by: by(),
                stray: marked.clone(),
            });
        }
    }
}

// The folders whose Rust is read: the tooling crates and the project's own tools.
fn rust_dirs() -> impl Iterator<Item = &'static str> {
    RUST.into_iter().chain(karo_project::here().list(TOOLS))
}

// The paths that hold every setting, as git is asked for them.
fn specs() -> Vec<&'static str> {
    rust_dirs().chain([MAKEFILE, SCRIPTS]).collect()
}

// Every setting at `root`, in file order: the tooling crates' Rust, the root Makefile and every file under `scripts/`, tracked or
// untracked and not ignored.
pub(super) fn read(root: &Path) -> Vec<Setting> {
    #[cfg(test)]
    super::asked("settings");
    let paths = karo_base::untracked::with_tracked(root, &specs()).unwrap_or_default();
    in_files(root, &paths)
}

// The settings of `paths`, a file that cannot be read holding none.
fn in_files(root: &Path, paths: &[String]) -> Vec<Setting> {
    let read = |path: &String| {
        let mut out = Vec::new();
        if let Ok(text) = std::fs::read_to_string(root.join(path)) {
            of_file(path, &text, &mut out);
        }
        out
    };
    each(paths, read).into_iter().flatten().collect()
}

// The settings a builder's check holds the values to, `delta` the files its work changes: theirs and those `idents`, the changed
// decisions, state a value of; what the baseline is held to over them added to `problems`. The settings and lines that settle it are
// [`kin::of`]'s; every file's are read only where the baseline itself is changed.
pub(super) fn for_delta(
    root: &Path,
    delta: &[String],
    idents: &[&String],
    problems: &mut Vec<String>,
) -> Vec<Setting> {
    let is_baseline = |f: &String| karo_text::settings_dir::named(f) == BASELINE;
    if delta.iter().any(is_baseline) {
        return judged(root, problems);
    }
    let changed: Vec<String> = delta.iter().filter(|f| read_here(f)).cloned().collect();
    let listed = listed(root);
    let mut files: BTreeSet<String> = changed.iter().cloned().collect();
    for name in idents {
        files.extend(valued(root, name));
    }
    let found = in_files(root, &files.into_iter().collect::<Vec<_>>());
    let own = found.iter().filter(|s| changed.contains(&s.file));
    let (kin, lines) = kin::of(root, &listed, &changed, own.map(Setting::uncounted));
    held(root, &kin, &lines, problems);
    found
}

// The baseline's lines at `root`, by their keys.
fn listed(root: &Path) -> Vec<Key> {
    let at = karo_text::settings_dir::at(root, BASELINE);
    rows(&std::fs::read_to_string(at).unwrap_or_default())
}

// Whether a change of `path` can move what the baseline is held to: a file whose settings are read, or the baseline itself.
pub(super) fn judged_from(path: &str) -> bool {
    karo_text::settings_dir::named(path) == BASELINE || read_here(path)
}

// The files whose settings `ident`'s values name.
fn valued(root: &Path, ident: &str) -> BTreeSet<String> {
    let path = root.join(DIR).join(ident).join("ident.json");
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap_or_default())
        .unwrap_or_default();
    (v["values"].as_array().into_iter().flatten())
        .filter_map(|value| Some(value["at"].as_str()?.split_once(':')?.0))
        .filter(|file| settings_file(file))
        .map(str::to_owned)
        .collect()
}

// The settings of the files that `ident`'s values name, for a run that judges its values and no baseline.
pub(super) fn named_by(root: &Path, ident: &str) -> Vec<Setting> {
    let files: Vec<String> = valued(root, ident).into_iter().collect();
    in_files(root, &files)
}

// Whether `path` is a file whose settings and exits are read: no test file.
pub(super) fn read_here(path: &str) -> bool {
    if Path::new(path).extension().is_some_and(|e| e == "rs") {
        rust_dirs().any(|d| path.starts_with(&format!("{d}/")))
            && !TEST_FILE.is_match(path).unwrap_or(true)
    } else {
        path == MAKEFILE || path.starts_with(&format!("{SCRIPTS}/"))
    }
}

// The settings of one file's text at `path`, a test file's none.
pub(super) fn of_file(path: &str, text: &str, out: &mut Vec<Setting>) {
    if Path::new(path).extension().is_some_and(|e| e == "rs") {
        if !TEST_FILE.is_match(path).unwrap_or(true) {
            rust_settings(path, text, out);
        }
    } else if path == MAKEFILE || path.starts_with("scripts/") {
        shell_settings(path, text, out);
    }
}

// Whether a baseline line is the checklist rule's (`"kind": "checklist"`), which shares the file and is not this rule's.
fn checklist(v: &Value) -> bool {
    v["kind"] == "checklist"
}

// A baseline's lines that parse: this rule's and the checklist rule's alike.
fn lines(text: &str) -> Vec<Value> {
    text.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect()
}

fn key(v: &Value) -> Key {
    let s = |k: &str| v[k].as_str().unwrap_or_default().to_owned();
    (s("file"), s("name"), s("init"))
}

// A baseline's settings lines' keys, the checklist rule's lines passed over.
fn rows(text: &str) -> Vec<Key> {
    lines(text)
        .iter()
        .filter(|v| !checklist(v))
        .map(key)
        .collect()
}

fn row(s: &Setting) -> String {
    json!({"file": s.file, "name": s.name, "kind": s.kind, "init": s.init}).to_string() + "\n"
}

// The merge base and its baseline keys, where the base has the file; at a hand-in, the base it names.
fn base_keys(root: &Path) -> Option<(String, BTreeSet<Key>)> {
    let base = karo_gate_core::delta_base::of(root);
    let base = base.trim().to_owned();
    if base.is_empty() {
        return None;
    }
    let text = karo_gate_core::record::repo::git_show(root, &base, BASELINE)?;
    let keys = rows(&text).into_iter().collect();
    Some((base, keys))
}

// Whether `key`'s setting stood uncited in `base`'s own tree, file, name and initializer alike. A line for it that the base's baseline
// lacks comes from a change in this reader, and is no new setting excused.
fn stood_at(root: &Path, base: &str, key: &Key) -> bool {
    let spec = format!("{base}:{}", key.0);
    if git_text(root, &["cat-file", "-t", &spec]).trim() != "blob" {
        return false;
    }
    let mut then = Vec::new();
    of_file(&key.0, &git_text(root, &["show", &spec]), &mut then);
    then.iter().any(|s| !s.cited && s.key() == *key)
}

// PROCESS: SETTING_CITES_ITS_DECISION.old_settings_baseline_shrinks
// What the baseline carries: (each uncited setting's index it carries, each baseline line it uses). A line carries its own key, then
// one setting moved (same name and initializer) or renamed in its file (same file and initializer), one for one. Where more settings
// could take the lines than there are lines, the longest-standing take them (`since`, asked only then), so that the one refused is the
// new one: in reading order alone, a new uncited setting took the line of one moved long before and that one was refused in its place.
fn carried(
    found: &[Setting],
    listed: &[Key],
    since: &dyn Fn(&Setting) -> u64,
) -> (BTreeSet<usize>, BTreeSet<Key>) {
    let keys: BTreeSet<Key> = found.iter().map(Setting::key).collect();
    let mut used: BTreeSet<Key> = BTreeSet::new();
    let mut ok = BTreeSet::new();
    let listed_set: BTreeSet<&Key> = listed.iter().collect();
    for (n, s) in found.iter().enumerate().filter(|(_, s)| !s.cited) {
        if listed_set.contains(&s.key()) {
            ok.insert(n);
            used.insert(s.key());
        }
    }
    let spare: Vec<&Key> = listed.iter().filter(|k| !keys.contains(*k)).collect();
    let mut left: Vec<usize> = (0..found.len())
        .filter(|n| !found[*n].cited && !ok.contains(n))
        .filter(|n| spare.iter().any(|k| moved(&found[*n].key(), k)))
        .collect();
    let mut pairs = paired(found, &left, &spare);
    if pairs.len() < left.len() {
        left.sort_by_cached_key(|n| since(&found[*n]));
        pairs = paired(found, &left, &spare);
    }
    for (n, key) in pairs {
        used.insert(key.clone());
        ok.insert(n);
    }
    (ok, used)
}

// Whether `key` could be the line of `s` before it moved to another file, or was renamed in its own.
fn moved(s: &Key, (file, name, init): &Key) -> bool {
    *init == s.2 && (*file == s.0 || *name == s.1)
}

// Each setting of `left`, in its order, with the first line of `spare` it could have moved from that none before it took.
fn paired<'a>(found: &[Setting], left: &[usize], spare: &[&'a Key]) -> Vec<(usize, &'a Key)> {
    let mut spare = spare.to_vec();
    left.iter()
        .filter_map(|n| {
            let at = spare.iter().position(|k| moved(&found[*n].key(), k))?;
            Some((*n, spare.remove(at)))
        })
        .collect()
}

// When `s` came to its file, in seconds: the oldest commit that changed how often the file holds it. One no commit holds is the newest.
// `--follow` is not asked, since it reads a new file like an older one as its copy, and would date a new setting by the older's; so one
// in a renamed file is dated by the rename. The search is bounded ([`Search`]); one that gives no answer leaves `s` the newest.
fn since(root: &Path, s: &Setting) -> u64 {
    let name = s.name.rsplit('.').next().unwrap_or_default();
    let item = if s.kind == "rust" {
        format!("(const|static)( mut)? +{name} *:")
    } else {
        format!("(^|[^A-Z0-9_]){name}([^A-Z0-9_]|$)")
    };
    let pick = format!("-S{item}");
    let args = ["--format=%ct", "--pickaxe-regex", &pick, "--", &s.file];
    let oldest = Search::of(root)
        .and_then(|search| search.log(&args))
        .unwrap_or_default();
    oldest
        .lines()
        .last()
        .and_then(|l| l.trim().parse().ok())
        .unwrap_or(u64::MAX)
}

// PROCESS: SETTING_CITES_ITS_DECISION.new_setting_cites, SETTING_CITES_ITS_DECISION.old_settings_baseline_shrinks
// Every setting at `root`, the settings rule's refusals over them and the whole baseline added to `problems`.
pub(super) fn judged(root: &Path, problems: &mut Vec<String>) -> Vec<Setting> {
    let found = read(root);
    let listed = listed(root);
    held(root, &found, &listed, problems);
    gained(root, &listed, problems);
    found
}

// The refusals of the settings `found` that no line of `listed` carries, and of the lines that carry none.
fn held(root: &Path, found: &[Setting], listed: &[Key], problems: &mut Vec<String>) {
    let (ok, used) = carried(found, listed, &|s| since(root, s));
    for (_, s) in found
        .iter()
        .enumerate()
        .filter(|(n, s)| !s.cited && !ok.contains(n))
    {
        let fix = s.stray.as_ref().map_or_else(
            || format!("write {FORMS} in its doc comment or the comment beside it (docs/process/process-idents.md, plan D13)"),
            |(at, own)| format!("its PROCESS: on line {at} stands mid-line, and a marker counts only opening its comment line: move it to a line of its own, `{own}`"),
        );
        problems.push(format!(
            "{}:{}: the setting {} ({}) cites no process decision - {fix}",
            s.file, s.line, s.name, s.init
        ));
    }
    let cited: BTreeSet<Key> = found.iter().filter(|s| s.cited).map(Setting::key).collect();
    let mut said = BTreeSet::new();
    for key in listed {
        if used.contains(key) || !said.insert(key) {
            continue;
        }
        let why = if cited.contains(key) {
            "which now cites"
        } else {
            "no longer found (changed or gone)"
        };
        problems.push(format!(
            "{BASELINE} lists {} {} ({}), {why} - drop it: scripts/gates/karo-gate.sh check process-idents --prune",
            key.0, key.1, key.2
        ));
    }
}

// PROCESS: SETTING_CITES_ITS_DECISION.old_settings_baseline_shrinks
// The refusals of the lines of `listed` that the merge base's copy lacks.
fn gained(root: &Path, listed: &[Key], problems: &mut Vec<String>) {
    if let Some((base, keys)) = base_keys(root) {
        for key in listed
            .iter()
            .filter(|k| !keys.contains(*k) && !stood_at(root, &base, k))
            .collect::<BTreeSet<_>>()
        {
            problems.push(format!(
                "{BASELINE} gained {} {} ({}), which the merge base's copy does not list - the baseline only shrinks: take the line out and give the setting {FORMS}",
                key.0, key.1, key.2
            ));
        }
    }
}

// `--seed` (the list written only where there is none) or `--prune` (the lines no longer needed dropped, none added).
pub(super) fn write(root: &Path, seed: bool) -> Result<String, String> {
    let have = std::fs::read_to_string(karo_text::settings_dir::at(root, BASELINE)).ok();
    let found = read(root);
    let text = match (seed, have) {
        (true, Some(_)) => {
            return Err(format!(
                "{BASELINE} exists and only shrinks - --prune drops the lines no longer needed"
            ))
        }
        (true, None) => found
            .iter()
            .filter(|s| !s.cited)
            .map(row)
            .collect::<String>(),
        (false, None) => return Ok(format!("no {BASELINE} to prune")),
        (false, Some(have)) => {
            let (_, used) = carried(&found, &rows(&have), &|s| since(root, s));
            // every kept line's text stays as it stands, never re-serialized, so a prune changes no line it keeps; the checklist rule's
            // lines are kept whole, since they are its to prune
            have.lines()
                .filter(|l| {
                    serde_json::from_str::<Value>(l)
                        .is_ok_and(|v| checklist(&v) || used.contains(&key(&v)))
                })
                .map(|l| l.to_owned() + "\n")
                .collect()
        }
    };
    let lines = text.lines().count();
    if let Some(dir) = karo_text::settings_dir::at(root, BASELINE).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    std::fs::write(karo_text::settings_dir::at(root, BASELINE), text)
        .map_err(|e| format!("cannot write {BASELINE}: {e}"))?;
    Ok(format!("{BASELINE}: {lines} line(s)"))
}

// Whether `file` is one whose settings this module reads.
fn settings_file(file: &str) -> bool {
    file == MAKEFILE
        || file.starts_with("scripts/")
        || (Path::new(file).extension().is_some_and(|e| e == "rs")
            && rust_dirs().any(|r| file.starts_with(&format!("{r}/"))))
}

// PROCESS: SETTING_CITES_ITS_DECISION.stated_value_matches_code
// Each value of each ident whose `at` names a setting, checked against that setting's literal.
pub(super) fn values(
    root: &Path,
    idents: &[&String],
    found: &[Setting],
    problems: &mut Vec<String>,
) {
    for name in idents {
        let path = format!("{DIR}/{name}/ident.json");
        // an ident.json that does not parse is the ident check's to refuse, and holds no value here
        let v: Value =
            serde_json::from_str(&std::fs::read_to_string(root.join(&path)).unwrap_or_default())
                .unwrap_or_default();
        for (n, value) in v["values"].as_array().into_iter().flatten().enumerate() {
            let Some(at) = value["at"].as_str() else {
                continue;
            };
            let Some((file, item)) = at.split_once(':') else {
                continue;
            };
            let (item, nth) = item
                .split_once('#')
                .map_or((item, None), |(i, k)| (i, Some(k)));
            if !settings_file(file) || !AT_NAME.is_match(item).unwrap_or(false) {
                continue;
            }
            let place = format!("{path}: value {} (at {at})", n + 1);
            let lits: Vec<&String> = found
                .iter()
                .filter(|s| s.file == file && s.name == item)
                .flat_map(|s| &s.literals)
                .collect();
            let literal = match (lits.len(), nth) {
                (0, _) => continue,
                (1, None) => lits[0],
                (k, None) => {
                    problems.push(format!("{place}: {item}'s initializer holds {k} numeric literals - name the one as {file}:{item}#<n>, the n-th in reading order, 1 on"));
                    continue;
                }
                (k, Some(nth)) => {
                    if let Some(i) = nth.parse::<usize>().ok().filter(|i| (1..=k).contains(i)) {
                        lits[i - 1]
                    } else {
                        problems.push(format!("{place}: #{nth} is not one of {item}'s {k} numeric literal(s) - #1 to #{k}"));
                        continue;
                    }
                }
            };
            let want = value["value"]
                .as_f64()
                .or_else(|| value["value"].as_str().and_then(|s| s.trim().parse().ok()));
            if want.is_none() || want != number(literal) {
                let mut said = String::new();
                let _ = write!(said, "{place}: the value {} differs from the literal {literal} in the code - make them agree: measure again and record it, or set the code to the value", value["value"]);
                problems.push(said);
            }
        }
    }
}

mod kin;
#[cfg(test)]
mod tests;
