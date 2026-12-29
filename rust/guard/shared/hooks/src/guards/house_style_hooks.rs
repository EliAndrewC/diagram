// PROCESS: HOUSE_STYLE_CORRECTED
// `house-style-hooks`: the two house-style rules that a pattern can decide, hyphens only and American spellings. Each wrong form has
// exactly one right one, so the guard corrects the call. It refuses only an edit that still holds a wrong form once corrected, and
// an edit with one in a request file, whose words are the GM's and are never corrected. The files that must quote the rule, and a
// quotation of someone else's text, are exempt.
//
// A Bash command carries both text it writes and text it only names, so it is read in ranges: corrected by default, left alone where
// a word is only named (a search pattern, a path), and warned on where the command is itself a spelling fix.
//
// The word table is a file of its own, `house_style_words.tsv`, because the push's delta check reads it too, so that the two never
// disagree on a word.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use crate::protocol::{Answer, Event, Guard};
use karo_base::escape::{drop_search_segments, program_at, runs, searches, SEARCHERS};
use karo_base::state::field;
use karo_os::log;
use karo_os::session::Session;
use karo_text::regex::Lazy;
use karo_text::shape::{blank, blank_heredocs, shell_quoted_spans, DELIMITER, DELIMITER_END};
use karo_text::spelled::{before, program_of, wrapper_words, GIT_VALUED};
use karo_tree_walk::tree::{walk, walk_judged};

// PROCESS: HOUSE_STYLE_CORRECTED.corrected_not_refused
pub const GUARD: Guard = Guard {
    name: "house-style-hooks",
    events: &["PreToolUse"],
    matcher: "Bash|Edit|Write|NotebookEdit",
    decide,
};

const DASHES: &str = "\u{2014}\u{2013}";
const EM: &str = "\u{2014}";
const EN: &str = "\u{2013}";

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{pattern}: {e}"))
}

fn found(pattern: &Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

fn has_dash(text: &str) -> bool {
    text.contains(['\u{2014}', '\u{2013}'])
}

// (the spelling corrected, the house form), in the table's order.
// PROCESS: HOUSE_STYLE_CORRECTED.american_spellings
static PAIRS: LazyLock<Vec<(&'static str, &'static str)>> = LazyLock::new(|| {
    include_str!("house_style_words.tsv")
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .collect()
});
// Each whole word of a text, and each forbidden dash. The table is asked of a word read here, never a pattern a pair: a pattern with a
// word boundary is built as many engines (`karo_text::regex`), and the table's own took most of a corrected call (491 T78).
static WORD: LazyLock<Regex> = LazyLock::new(|| re(&format!(r"\w+|[{DASHES}]")));

// The table's row for a word, its case ignored: its place in the table and its house form.
fn listed(word: &str) -> Option<(usize, &'static str)> {
    PAIRS
        .iter()
        .enumerate()
        .find(|(_, (british, _))| word.eq_ignore_ascii_case(british))
        .map(|(row, (_, amer))| (row, *amer))
}

// Every whole word and forbidden dash of `text`, with where it starts.
fn words(text: &str) -> impl Iterator<Item = (usize, &str)> {
    WORD.find_iter(text)
        .map_while(Result::ok)
        .map(|m| (m.start(), m.as_str()))
}

// A name's word before the listed one, whatever opens it: a quote, a bracket, or a quote typed as an escape in a program.
static NAME_BEFORE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?:^|\W|\\u[0-9a-fA-F]{4}|\\[nrt])[A-Z][\w'-]*$"));
static NAME_AFTER: LazyLock<Regex> = LazyLock::new(|| re(r"^[A-Z][\w'-]*"));

// Whether `word`, `gap` away from the listed one, can be of one name with it. A name may run over one line's end, but there a word all
// in capitals is a heredoc's end or a constant and not part of a name.
fn joins(gap: &str, word: &str, shape: &Regex) -> bool {
    let breaks = gap.matches('\n').count();
    let written = breaks == 0 || (breaks == 1 && word.contains(char::is_lowercase));
    !gap.is_empty() && written && found(shape, word)
}

// Whether the word at `start..end` is a part of a hyphenated file name. A hyphenated word of prose (`centre-to-centre`, `5-storey`) is
// none: a file name has four parts or more, or a part after the word that opens on a digit (`catalogue-1883`).
fn in_a_file_name(text: &str, start: usize, end: usize) -> bool {
    let part = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
    let (before, after) = (&text[..start], &text[end..]);
    let head = &before[before.trim_end_matches(part).len()..];
    let tail = &after[..after.len() - after.trim_start_matches(part).len()];
    // two hyphens together are a dash or open an option, and join nothing
    let head = head.rsplit("--").next().unwrap_or_default();
    let tail = tail.split("--").next().unwrap_or_default();
    let parts = |side: &str| side.split('-').filter(|p| !p.is_empty()).count();
    let numbered = |p: &str| p.starts_with(|c: char| c.is_ascii_digit());
    tail.split('-').any(numbered) || parts(head) + parts(tail) >= 3
}

// Whether the word at `start..end` is part of a name, which keeps its spelling: a part of a file name, or a capitalized word with a
// capitalized word on each side, as a person's surname is.
// PROCESS: HOUSE_STYLE_CORRECTED.names_kept
#[must_use]
pub fn in_a_name(text: &str, start: usize, end: usize) -> bool {
    let (first, last) = (text[..start].trim_end(), text[end..].trim_start());
    let before = first.rsplit(char::is_whitespace).next().unwrap_or_default();
    let after = last.split(char::is_whitespace).next().unwrap_or_default();
    let person = text[start..end].starts_with(char::is_uppercase)
        && joins(&text[first.len()..start], before, &NAME_BEFORE)
        && joins(&text[end..text.len() - last.len()], after, &NAME_AFTER);
    person || in_a_file_name(text, start, end)
}

// The table's row and house form of the word of `text` at `at`, but none for a word that is part of a name.
fn listed_at(text: &str, at: usize, word: &str) -> Option<(usize, &'static str)> {
    listed(word).filter(|_| !in_a_name(text, at, at + word.len()))
}

// The table's rows that `text` holds a word of, names aside, in the table's order.
fn rows(text: &str) -> BTreeSet<usize> {
    words(text)
        .filter_map(|(at, w)| listed_at(text, at, w).map(|(row, _)| row))
        .collect()
}

// Every word of the table and every forbidden dash in `text`, in order, as written.
fn marks(text: &str) -> impl Iterator<Item = &str> {
    words(text)
        .map(|(_, w)| w)
        .filter(|w| [EM, EN].contains(w) || listed(w).is_some())
}

// Whether `text` holds a word of the table or a forbidden dash.
#[must_use]
pub fn has_mark(text: &str) -> bool {
    marks(text).next().is_some()
}

// git by its name however it is spelled, with a closing quote, and its own options: `\git grep`, `$(/usr/bin/git grep ...)` and
// `git -C <dir> grep` are searches too, and their patterns must not be corrected.
// PROCESS: HOUSE_STYLE_CORRECTED.names_left
static GIT: LazyLock<String> = LazyLock::new(|| {
    format!(
        r#"{}git\b["']?(?:\s+(?:{})\s+(?:"[^"\n]*"|'[^'\n]*'|\S+)|\s+-\S+)*"#,
        before("git"),
        GIT_VALUED.join("|")
    )
});
// PROCESS: HOUSE_STYLE_CORRECTED.names_left
// Each is built only for a command holding what every match of it holds: the search in `$(...)` alone took 28.7 ms
// to build, unoptimized (measured 2026-12-25, a probe timing each build, 491 T78).
static HELD_SHAPES: LazyLock<Vec<Lazy>> = LazyLock::new(|| {
    vec![
        Lazy::new(
            |c| c.contains("$("),
            || {
                re(&format!(
                    r"\$\(\s*(?:{}|{}\s+)*(?:{})\b[^)]*\)",
                    wrapper_words(),
                    *GIT,
                    SEARCHERS.join("|")
                ))
            },
        ),
        Lazy::new(
            |c| c.contains('|'),
            || re(r"[\w\\.?*+-]+(?:\\?\|[\w\\.?*+-]+)+"),
        ),
        Lazy::new(has_dash, || {
            re(&format!(
                r"\[[^\]\n]*[{DASHES}][^\]\n]*\]|\$'[^'\n]*[{DASHES}][^'\n]*'"
            ))
        }),
        Lazy::new(has_dash, || re(&format!(r#"(['"])[{DASHES}]\1"#))),
        Lazy::new(
            |c| c.contains(['/', '.']),
            || {
                re(
                    r"[\w.~$-]*/[\w./~$-]+|[\w-]+\.(?:md|py|sh|html|json|jsonl|txt|toml|js|css|ya?ml|csv)\b",
                )
            },
        ),
        Lazy::new(
            |c| c.contains(['\'', '"']),
            || re(r#"(['"])[\w\\.?*+()\[\]{}|-]{1,40}\1"#),
        ),
        // a quotation opened and not closed on its line: a page's edit often carries only the first part of one
        Lazy::new(
            |c| c.contains(['\u{300c}', '\u{300e}', '\u{201c}']),
            || re("(?m)[\u{300c}\u{300e}\u{201c}][^\u{300d}\u{300f}\u{201d}\\n]*$"),
        ),
    ]
});
// A Python `re` call up to the opening quote of its pattern argument. The argument itself is read by a scan (`re_call_patterns`),
// because a pattern that matches a quoted string backtracks: on a quote that nothing closes, followed by a long run of escapes, it
// ran for more than 30 seconds.
static RE_CALL: Lazy = Lazy::new(
    |c| c.contains("re."),
    || {
        re(
            r#"re\.(?:compile|search|match|fullmatch|split|sub|subn|findall|finditer)\(\s*[rbuf]{0,2}['"]"#,
        )
    },
);
static TOKEN: LazyLock<Regex> = LazyLock::new(|| re(r"\S+"));
static SEPARATOR: LazyLock<Regex> = LazyLock::new(|| re(r"&&|\|\||;|\||\n"));
static HEREDOC_TO: Lazy = Lazy::new(
    |c| c.contains("<<"),
    || {
        re(&format!(
            r#"(?:\b(?:cat|tee)\s+(?:-a\s+)?(?:>>?\s*)?(?P<p1>[^\s<>|;&]+)\s*<<(?P<d1>-)?+\s*['"\\]?(?P<t1>{DELIMITER})['"]?|\bcat\s*<<(?P<d2>-)?+\s*['"\\]?(?P<t2>{DELIMITER})['"]?\s*>>?\s*(?P<p2>[^\s<>|;&]+))[^\n]*\n"#
        ))
    },
);
// A name is a file, never a directory on the way to one: in `/tmp/t42/run.py8Q/karo/...` the letters `.py` are part of a
// temporary directory's random name, and reading `/tmp/t42/run.py` as the file would judge a write to the project as one outside it.
// The extension takes the word characters after it (`.jsonl`, `.pyc`), so that a longer extension is still read as a file's.
// The kinds are the text a session writes in this project. A `.log` or an `.out` is left out: it is a program's own output and, in a
// Python program, as often a call (`math.log`) as a file. `mk` takes no letter after it, or `os.mkdir` would be one.
// PROCESS: HOUSE_STYLE_CORRECTED.outside_left
static NAMED_PATH: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"[\w./-]+\.(?:(?:md|py|sh|toml|json|rs|tsv|html|txt|csv|css|js|svg|ya?ml|jinja)\w*|mk)(?![\w/])|[\w./-]*\bMakefile\b",
    )
});
// A Python name given a plain string, and that name joined to another: the two halves of `h='docs/a'; open(h+'/b.md')`.
static GIVEN: Lazy = Lazy::new(
    |c| c.contains("python"),
    || re(r#"(?m)(?:^|[;\s])(\w+)\s*=\s*[rf]?(['"])([^'"\n]*)\2"#),
);
static JOINED: LazyLock<Regex> = LazyLock::new(|| re(r#"\b(\w+)\s*\+\s*[rf]?(['"])([^'"\n]+)\2"#));

// A command's text with each path that its Python program builds from a name and a string written out whole (`h+'/b.md'`,
// `f'{h}/b.md'`), so that it is judged by the file it writes. A name given two different strings is left as typed.
// PROCESS: HOUSE_STYLE_CORRECTED.rule_files_exempt
fn paths_whole(cmd: &str) -> String {
    let mut given: BTreeMap<&str, Option<&str>> = BTreeMap::new();
    for m in GIVEN.captures_iter(cmd).map_while(Result::ok) {
        let (name, value) = (m.get(1), m.get(3).map(|v| v.as_str()));
        given
            .entry(name.map_or("", |n| n.as_str()))
            .and_modify(|v| *v = v.filter(|v| Some(*v) == value))
            .or_insert(value);
    }
    given.retain(|_, v| v.is_some());
    if given.is_empty() {
        return cmd.to_owned();
    }
    let (mut out, mut from) = (String::new(), 0);
    for m in JOINED.captures_iter(cmd).map_while(Result::ok) {
        let part = |n: usize| m.get(n).map_or("", |g| g.as_str());
        if let (Some(Some(value)), Some(whole)) = (given.get(part(1)), m.get(0)) {
            out += &cmd[from..whole.start()];
            out += &format!("'{value}{}'", part(3));
            from = whole.end();
        }
    }
    out += &cmd[from..];
    given.iter().fold(out, |text, (name, value)| {
        text.replace(&format!("{{{name}}}"), value.unwrap_or_default())
    })
}

// PROCESS: HOUSE_STYLE_CORRECTED.rule_files_exempt
static EXEMPT: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(^|/)(CLAUDE\.md|l7r-style\.md|house_style_hooks\.rs|house_style_words\.tsv|house_style_cases\.rs|test-house-style-hooks\.sh|house_style_cases\.rs|house_style_delta\.rs|house_style_delta/tests\.rs|test_guard_firing_log\.py|hm_house\.py|mimetypes\.tsv)$",
    )
});
// The GM's notes, held as a quotation is wherever text is corrected, so that neither an edit's correction nor a tool that writes
// through the helpers below changes the GM's words.
// PROCESS: HOUSE_STYLE_CORRECTED.quotations_held
const GM_NOTES: &str = r"(?si:<!--\s*SOURCE: GM NOTES.*?<!--\s*END SOURCE\s*-->)";
static SOURCE_BLOCK: LazyLock<Regex> = LazyLock::new(|| re(GM_NOTES));
static PROSE_FILE: LazyLock<Regex> = LazyLock::new(|| re(r"\.(?:md|html|txt)(\s|$)"));
// a request split into parts (`make request-split`) holds the GM's words in each part, as `request.md` does
// PROCESS: HOUSE_STYLE_CORRECTED.gm_words_reported
static GM_REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    re(&[
        karo_records::features::spec_dir::PATTERN,
        r"[^/\s]+/request(?:/[^/\s]+)?\.md",
    ]
    .concat())
});
// PROCESS: HOUSE_STYLE_CORRECTED.quotations_held
const CODE_AND_QUOTE: &str = "(?s)```.*?```|`[^`]*`|\u{300c}[^\u{300d}]*\u{300d}|\u{300e}[^\u{300f}]*\u{300f}|\u{201c}[^\u{201d}]*\u{201d}|<q\\b[^>]*>.*?</q>|<blockquote\\b[^>]*>.*?</blockquote>";
// The GM's notes first, so a span opening inside them never cuts one short.
static SPAN: LazyLock<Regex> = LazyLock::new(|| re(&format!("{GM_NOTES}|{CODE_AND_QUOTE}")));
static PROSE_SPAN: LazyLock<Regex> =
    LazyLock::new(|| re(&format!("{GM_NOTES}|{CODE_AND_QUOTE}|\"[^\"\\n]*\"")));

// `text` with each match of `pattern` replaced by what `with` says of it.
fn sub_all(pattern: &Regex, text: &str, with: &dyn Fn(&str) -> String) -> String {
    let (mut out, mut from) = (String::new(), 0);
    for m in pattern.find_iter(text).map_while(Result::ok) {
        out.push_str(&text[from..m.start()]);
        out.push_str(&with(m.as_str()));
        from = m.end();
    }
    out + &text[from..]
}

fn cased(src: &str, dst: &str) -> String {
    if src.chars().all(char::is_uppercase) {
        return dst.to_uppercase();
    }
    if src.chars().next().is_some_and(char::is_uppercase) {
        let mut chars = dst.chars();
        return chars
            .next()
            .map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect());
    }
    dst.to_owned()
}

// What ends a line.
const BREAKS: [char; 7] = [
    '\n', '\r', '\u{b}', '\u{c}', '\u{85}', '\u{2028}', '\u{2029}',
];

// A space within a line. The separators U+001C to U+001F count as one, though Rust's own reading leaves them out.
fn inline_space(c: char) -> bool {
    (c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)) && !BREAKS.contains(&c)
}

// `text` with each `dash` a hyphen between single spaces, whatever spaces stood around it. At a line's edge the line break stays, and
// the line's indentation: taking the break would join two lines, and in a command run the second as part of the first.
// PROCESS: HOUSE_STYLE_CORRECTED.hyphens_only
fn hyphenated(text: &str, dash: &str) -> String {
    let mut parts = text.split(dash);
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let kept = out.trim_end_matches(inline_space).len();
        if !out[..kept].ends_with(BREAKS) {
            out.truncate(kept);
            out.push(' ');
        }
        out.push('-');
        let rest = part.trim_start_matches(inline_space);
        if !rest.starts_with(BREAKS) {
            out.push(' ');
        }
        out.push_str(rest);
    }
    out
}

// The mechanical corrections on text with no span held out: a dash to a hyphen, the table, case kept.
// PROCESS: HOUSE_STYLE_CORRECTED.hyphens_only
// PROCESS: HOUSE_STYLE_CORRECTED.american_spellings
fn correct_plain(text: &str) -> (String, Vec<String>) {
    let (mut text, mut notes) = (text.to_owned(), Vec::new());
    for (dash, name) in [(EM, "em-dash"), (EN, "en-dash")] {
        if text.contains(dash) {
            text = hyphenated(&text, dash);
            notes.push(format!("{name} -> hyphen"));
        }
    }
    // each word in a code span, which names it: a notice that quoted a British word bare would put it into every record that
    // keeps the notice (`.tooling/logs/guard-messages.tsv`), and the push's delta check reads those
    let rows = rows(&text);
    if rows.is_empty() {
        return (text, notes);
    }
    notes.extend(rows.into_iter().map(|row| {
        let (brit, amer) = PAIRS[row];
        format!("`{brit}` -> `{amer}`")
    }));
    let (mut out, mut from) = (String::new(), 0);
    for (at, w) in words(&text) {
        if let Some((_, amer)) = listed_at(&text, at, w) {
            out += &text[from..at];
            out += &cased(w, amer);
            from = at + w.len();
        }
    }
    (out + &text[from..], notes)
}

// The corrected text and what was corrected, the spans exactly as they are.
fn correct(text: &str, spans: &Regex) -> (String, Vec<String>) {
    let (mut out, mut notes, mut last) = (String::new(), Vec::new(), 0);
    for m in spans.find_iter(text).map_while(Result::ok) {
        let (piece, got) = correct_plain(&text[last..m.start()]);
        out += &piece;
        notes.extend(got);
        out += m.as_str();
        last = m.end();
    }
    let (piece, got) = correct_plain(&text[last..]);
    notes.extend(got);
    (out + &piece, notes)
}

// Text a tool writes from an agent's reply, in the house style. Code spans, quotations and the GM's notes keep their words, as they
// do when this hook corrects a prose file (`PROSE_SPAN`).
#[must_use]
// PROCESS: HOUSE_STYLE_CORRECTED.tool_writes_corrected
pub fn americanize(text: &str) -> String {
    correct(text, &PROSE_SPAN).0
}

// `text` with only its bytes `at..end` put in the house style, while the spans that [`americanize`] holds are read over the whole
// text. A tool's new words written inside a quoted sentence carry no quote mark of their own, so read alone they would lose the
// source's spelling. `at` and `end` are char bounds.
#[must_use]
// PROCESS: HOUSE_STYLE_CORRECTED.tool_writes_corrected
pub fn americanize_within(text: &str, at: usize, end: usize) -> String {
    let mut out = text[..at].to_owned();
    let mut from = at;
    for m in PROSE_SPAN.find_iter(text).map_while(Result::ok) {
        let (s, e) = (m.start().max(from), m.end().min(end));
        if m.start() >= end {
            break;
        }
        if s >= e {
            continue;
        }
        out += &correct_plain(&text[from..s]).0;
        out += &text[s..e];
        from = e;
    }
    out += &correct_plain(&text[from..end]).0;
    out + &text[end..]
}

// Every British spelling of the table in `text`, with its byte offset and its house form, outside the spans that keep another's
// spelling: a code span, 「」, 『』, curly quotes, `<q>`, `<blockquote>`, a `SOURCE: GM NOTES` block and, in a prose file (`prose`), a
// straight-quoted span on one line. They are the spans that the push's delta check (`checks/house_style_delta.rs`) holds, so that a
// spec agent's commit, read through this function (`spec_commit_hooks::style`), is judged as the push will judge it.
#[must_use]
// PROCESS: HOUSE_STYLE_CORRECTED.spec_commit_read
pub fn british_outside_quotes(text: &str, prose: bool) -> Vec<(usize, String, String)> {
    let held: Vec<(usize, usize)> = (if prose { &PROSE_SPAN } else { &SPAN })
        .find_iter(text)
        .map_while(Result::ok)
        .chain(SOURCE_BLOCK.find_iter(text).map_while(Result::ok))
        .map(|m| (m.start(), m.end()))
        .collect();
    words(text)
        .filter_map(|(at, w)| listed(w).map(|(_, amer)| (at, w.to_owned(), cased(w, amer))))
        .filter(|(at, _, _)| !held.iter().any(|(a, b)| a <= at && at < b))
        .collect()
}

// Text a recorder writes into a JSON record, in the house style: as [`americanize`], but a straight-quoted span is corrected too. The
// push's delta check (`checks/house_style_delta.rs`) holds straight quotes only in a prose file, so a reviewer's straight-quoted
// British word left in a record would turn `make quick` red. A quotation keeps its words in the spans that check holds everywhere: a
// code span, 「」, 『』, curly quotes, `<q>`, `<blockquote>`.
#[must_use]
// PROCESS: HOUSE_STYLE_CORRECTED.tool_writes_corrected
pub fn americanize_record(text: &str) -> String {
    correct(text, &SPAN).0
}

// Every string of a JSON value through [`americanize_record`], at any depth. Keys stay as written, since they name a field.
#[must_use]
// PROCESS: HOUSE_STYLE_CORRECTED.tool_writes_corrected
pub fn americanize_json(value: &Value) -> Value {
    match value {
        Value::String(s) => Value::String(americanize_record(s)),
        Value::Array(items) => Value::Array(items.iter().map(americanize_json).collect()),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(k, v)| (k.clone(), americanize_json(v)))
                .collect(),
        ),
        other => other.clone(),
    }
}

// `cmd` with heredoc bodies and the insides of quoted strings blanked, at the same length, so that a separator inside quotes is not
// taken for one.
fn masked(cmd: &str) -> String {
    let blanked = blank_heredocs(cmd);
    // read by a scan and not a pattern, which backtracks for tens of seconds on a quote that nothing closes (`RE_CALL`)
    let quotes: Vec<_> = shell_quoted_spans(&blanked)
        .into_iter()
        .map(|(at, end)| (at + 1, end))
        .collect();
    blank(&blanked, &quotes, ' ')
}

fn split_segments(cmd: &str) -> Vec<(usize, usize)> {
    let (mut out, mut start) = (Vec::new(), 0);
    // a line continued by a backslash is one line
    let joined = masked(cmd).replace("\\\n", "  ");
    for m in SEPARATOR.find_iter(&joined).map_while(Result::ok) {
        out.push((start, m.start()));
        start = m.end();
    }
    out.push((start, cmd.len()));
    out
}

// What opens a command with no space after it: a subshell, a group, a `$(...)`, a backtick or a `!`.
const GLUED: [&str; 5] = ["$(", "(", "`", "!", "{"];

// A segment's words from its command on, past the brackets and shell words that open it. A quoted string is one word, its spaces
// with it, and the backslash that continues a line is none.
fn command_words(seg: &str) -> Vec<&str> {
    let quotes: Vec<_> = shell_quoted_spans(seg)
        .into_iter()
        .map(|(at, end)| (at + 1, end))
        .collect();
    let solid = blank(seg, &quotes, 'x');
    let mut words: Vec<&str> = TOKEN
        .find_iter(&solid)
        .map_while(Result::ok)
        .map(|m| &seg[m.start()..m.end()])
        .filter(|w| *w != "\\")
        .collect();
    loop {
        words.drain(..program_at(&words));
        let Some(bare) = words
            .first()
            .and_then(|w| GLUED.iter().find_map(|g| w.strip_prefix(g)))
        else {
            return words;
        };
        if bare.is_empty() {
            words.remove(0);
        } else {
            words[0] = bare;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Mention,
    Warn,
}

type Held = (usize, usize, Kind);

// The GM's setting notes, and a request file under its older name.
fn gm_notes(path: &str) -> bool {
    path.contains("/host-l7r-repo") || path.ends_with("l7r.md") || path.contains("gm-request.md")
}

// Whether the guard leaves `path` unread: the GM's notes, a fixture, a file that must quote the rule.
// PROCESS: HOUSE_STYLE_CORRECTED.rule_files_exempt
fn unread(path: &str) -> bool {
    gm_notes(path) || format!("/{path}").contains("/tests/hooks/fixtures/") || found(&EXEMPT, path)
}

// PROCESS: HOUSE_STYLE_CORRECTED.outside_left
fn outside(path: &str) -> bool {
    path.starts_with("/tmp/") || path.contains("/.claude/projects/")
}

// The body of each heredoc held whole: one whose file lands outside the project, since a reply recorded there is a quotation, and one
// that writes a file the guard leaves unread, beside another write that it corrects.
// PROCESS: HOUSE_STYLE_CORRECTED.names_left
fn held_heredocs(cmd: &str) -> Vec<Held> {
    let mut out = Vec::new();
    for m in HEREDOC_TO.captures_iter(cmd).map_while(Result::ok) {
        let named = |a: &str, b: &str| m.name(a).or_else(|| m.name(b)).map_or("", |g| g.as_str());
        let (path, tag) = (named("p1", "p2"), named("t1", "t2"));
        if !outside(path) && !unread(path) {
            continue;
        }
        let from = m.get(0).map_or(0, |g| g.end());
        let tabs = if named("d1", "d2").is_empty() {
            ""
        } else {
            r"\t*"
        };
        let line = format!("(?m)^{tabs}{}{DELIMITER_END}", fancy_regex::escape(tag));
        let end = re(&line).find_from_pos(cmd, from).ok().flatten();
        out.push((from, end.map_or(cmd.len(), |e| e.start()), Kind::Mention));
    }
    out
}

// Each dash that stands in a program's list of punctuation (`',.?!:;-'` with a dash in it), told from a dash of prose by three
// different marks of a sentence in the same run of signs.
// PROCESS: HOUSE_STYLE_CORRECTED.names_left
fn listed_dashes(cmd: &str) -> Vec<Held> {
    let marks = |run: &str| ".,;:!?".chars().filter(|m| run.contains(*m)).count();
    cmd.split(|c: char| c.is_alphanumeric() || c.is_whitespace())
        .filter(|run| has_dash(run) && marks(run) >= 3)
        .map(|run| {
            let at = run.as_ptr() as usize - cmd.as_ptr() as usize;
            (at, at + run.len(), Kind::Mention)
        })
        .collect()
}

// PROCESS: HOUSE_STYLE_CORRECTED.names_left
// PROCESS: HOUSE_STYLE_CORRECTED.fix_warned
fn held_ranges(cmd: &str) -> Vec<Held> {
    let mut held = held_heredocs(cmd);
    for (a, b) in split_segments(cmd) {
        let words = command_words(&cmd[a..b]);
        if runs(&words, "sed") {
            held.push((a, b, Kind::Warn));
        } else if searches(&words) {
            held.push((a, b, Kind::Mention));
        }
    }
    for pattern in HELD_SHAPES.iter() {
        held.extend(
            pattern
                .find_iter(cmd)
                .map_while(Result::ok)
                .map(|m| (m.start(), m.end(), Kind::Mention)),
        );
    }
    held.extend(re_call_patterns(cmd));
    held.extend(listed_dashes(cmd));
    held
}

// The pattern argument of each Python `re` call, held from its `re.` through the quote that closes it. A call whose quote nothing
// closes holds nothing, and the search goes on just past the start of that call.
fn re_call_patterns(cmd: &str) -> Vec<Held> {
    let (mut out, mut from) = (Vec::new(), 0);
    let Some(call) = RE_CALL.on(cmd) else {
        return out;
    };
    while let Ok(Some(m)) = call.find_from_pos(cmd, from) {
        let quote = m.end() - 1;
        if let Some(&(0, close)) = karo_text::shape::quoted_spans(&cmd[quote..]).first() {
            out.push((m.start(), quote + close + 1, Kind::Mention));
            from = quote + close + 1;
        } else {
            from = m.start() + 1;
        }
    }
    out
}

// The held ranges as one sorted, non-overlapping list; a range the sed shape covers stays a warning.
fn merged(mut held: Vec<Held>) -> Vec<Held> {
    held.sort_unstable();
    let mut out: Vec<Held> = Vec::new();
    for (a, b, kind) in held {
        match out.last_mut() {
            Some(last) if a <= last.1 => {
                last.1 = last.1.max(b);
                last.2 = last.2.max(kind);
            }
            _ => out.push((a, b, kind)),
        }
    }
    out
}

fn unique(items: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    items
        .into_iter()
        .filter(|i| seen.insert(i.clone()))
        .collect()
}

// (the command to run, the corrections made, the words warned on and left as typed).
// PROCESS: HOUSE_STYLE_CORRECTED.fix_warned
fn plan(cmd: &str, spans: &Regex) -> (String, Vec<String>, Vec<String>) {
    if !has_mark(cmd) {
        return (cmd.to_owned(), Vec::new(), Vec::new());
    }
    // Both spellings in one command make it a fix however it is written, as a `sed` is, and correcting a fix could make it do nothing.
    let typed: HashSet<String> = words(cmd).map(|(_, w)| w.to_ascii_lowercase()).collect();
    let mut both: Vec<String> = PAIRS
        .iter()
        .filter(|(w, a)| typed.contains(*w) && typed.contains(*a))
        .map(|(w, _)| (*w).to_owned())
        .collect();
    if !both.is_empty() {
        both.sort_unstable();
        return (cmd.to_owned(), Vec::new(), both);
    }
    let mut held: Vec<Held> = spans
        .find_iter(cmd)
        .map_while(Result::ok)
        .map(|m| (m.start(), m.end(), Kind::Mention))
        .collect();
    held.extend(held_ranges(cmd));
    let mut ranges = merged(held);
    ranges.push((cmd.len(), cmd.len(), Kind::Mention));
    let (mut out, mut notes, mut warned, mut last) = (String::new(), Vec::new(), Vec::new(), 0);
    for (a, b, kind) in ranges {
        let piece = &cmd[last..a];
        if has_mark(piece) {
            let (fixed, got) = correct_plain(piece);
            out += &fixed;
            notes.extend(got);
        } else {
            out += piece;
        }
        if kind == Kind::Warn {
            warned.extend(marks(&cmd[a..b]).map(str::to_ascii_lowercase));
        }
        out += &cmd[a..b];
        last = b;
    }
    (out, unique(notes), unique(warned))
}

// What the guard says of a call.
#[derive(Debug, PartialEq)]
pub(crate) enum Report {
    Silent,
    Corrected(Value, String, &'static str),
    Warned(String),
    // what it found, and the rule that refuses it
    Refused(String, &'static str),
}

fn first_six(items: &[String]) -> String {
    items.iter().take(6).cloned().collect::<Vec<_>>().join(", ")
}

// Each word in a code span, as a notice names it (see `correct_plain`'s notes).
fn spans(words: &[String]) -> Vec<String> {
    words.iter().map(|w| format!("`{w}`")).collect()
}

// Whether the call lands wholly outside the project: decided by where the write lands, the paths it merely mentions the fall-back.
fn lands_outside(cmd: &str, is_bash: bool, start: Option<&str>, path: &str) -> bool {
    let home = std::env::var("HOME").unwrap_or_default();
    let targets: Vec<Option<String>> = if is_bash {
        walk(cmd, start, &home, &home)
            .targets
            .into_iter()
            .map(|t| t.path)
            .collect()
    } else {
        Vec::new()
    };
    let judged = if targets.is_empty() {
        path.split_whitespace()
            .map(|p| Some(p.to_owned()))
            .collect()
    } else {
        targets
    };
    !judged.is_empty() && judged.iter().all(|p| p.as_deref().is_some_and(outside))
}

// The files a command writes, by which it is exempt or not: those the walk places, and those it may write by their names. A Python program's files are the ones the command names, since the walk
// places it only where the shell stands; so are those of a write the walk cannot resolve, and of a command with none it knows. A
// `git` or a `make` run beside a write names no file of its own and is passed over.
// PROCESS: HOUSE_STYLE_CORRECTED.rule_files_exempt
fn written(cmd: &str, start: Option<&str>, names: &[String]) -> (Vec<String>, Vec<String>) {
    let home = std::env::var("HOME").unwrap_or_default();
    let targets = walk_judged(cmd, start, &home, &home).targets;
    let (mut files, mut by_name) = (Vec::new(), targets.is_empty());
    for t in targets {
        let program = program_of(&t.head);
        if !t.redirect && ["git", "make"].contains(&program) {
            continue;
        }
        match t.path {
            Some(path) if t.redirect || !program.starts_with("python") => files.push(path),
            _ => by_name = true,
        }
    }
    let maybe = if by_name { names.to_vec() } else { Vec::new() };
    (files, maybe)
}

// PROCESS: HOUSE_STYLE_CORRECTED.bash_corrected
fn bash_report(input: &Value, cmd: &str, hits: &[String], gm: bool) -> Report {
    let (new_cmd, notes, warned) = if gm {
        (None, Vec::new(), hits.to_vec())
    } else {
        let (c, n, w) = plan(cmd, &SPAN);
        (Some(c), n, w)
    };
    if let Some(new) = new_cmd.filter(|c| !notes.is_empty() && c != cmd) {
        let mut payload = input.clone();
        payload["command"] = Value::String(new);
        let tail = if warned.is_empty() {
            String::new()
        } else {
            format!(" Left as typed and NOT corrected, because this command carries both spellings and is therefore a fix: {}.", first_six(&spans(&warned)))
        };
        // a command is corrected because a write through Bash reaches a file just as an Edit does; the notice leaves that out, since
        // its reader does not need it
        return Report::Corrected(payload, format!("House style was applied to this command for you ({}). What the command only NAMES was left as typed: a search pattern, a path, a code span and a quotation of someone else's text.{tail}", first_six(&notes)), "corrected-command");
    }
    if warned.is_empty() {
        return Report::Silent;
    }
    if gm {
        // no word of the gate here, since its delta check exempts the GM's files
        return Report::Warned(format!("House style, in this command payload: {}. Not corrected: this file records the GM speaking, so leave their words as written.", first_six(&spans(&warned))));
    }
    let why = "this command carries BOTH spellings of a word (or is the sed shape), which is how a replacement pair looks - correcting it could replace a word with itself and make the fix silently do nothing. If it is not a fix, the word is yours to correct";
    Report::Warned(format!("House style, in this command payload: {}. Not corrected for you: {why}. `make quick` fails on a British spelling in the delta, so it is cheaper to fix now than at the gate.", first_six(&spans(&warned))))
}

fn word_hits(visible: &str) -> Vec<String> {
    let mut hits = Vec::new();
    if visible.contains(EM) {
        hits.push("em-dash (U+2014)".to_owned());
    }
    if visible.contains(EN) {
        hits.push("en-dash (U+2013)".to_owned());
    }
    hits.extend(rows(visible).into_iter().map(|row| PAIRS[row].0.to_owned()));
    hits
}

// Whether lower-cased input text holds a word of the table or a forbidden dash at all.
fn can_hit(text: &str) -> bool {
    has_dash(text) || PAIRS.iter().any(|(british, _)| text.contains(british))
}

// The keys a non-Bash call carries its text in: an Edit's, a Write's and a NotebookEdit cell's.
const TEXT_KEYS: [&str; 3] = ["new_string", "content", "new_source"];

// PROCESS: HOUSE_STYLE_CORRECTED.corrected_not_refused
// PROCESS: HOUSE_STYLE_CORRECTED.rule_files_exempt
pub(crate) fn report(event: &Event) -> Report {
    let null = Value::Null;
    let input = event.input.get("tool_input").unwrap_or(&null);
    // with no listed word and no dash anywhere in the input, stop before any pattern is compiled: that took 2.5 ms of a plain Bash call
    if !can_hit(&input.to_string().to_lowercase()) {
        return Report::Silent;
    }
    let is_bash = event.tool() == "Bash";
    let cmd = field(input, "command");
    let names: Vec<String> = NAMED_PATH
        .find_iter(&paths_whole(cmd))
        .map_while(Result::ok)
        .map(|m| m.as_str().to_owned())
        .collect();
    let path = Some(format!(
        "{}{}",
        field(input, "file_path"),
        field(input, "notebook_path")
    ))
    .filter(|p| !p.is_empty())
    .unwrap_or(if is_bash {
        names.join(" ")
    } else {
        String::new()
    });
    let body = if is_bash {
        drop_search_segments(cmd)
    } else {
        TEXT_KEYS
            .iter()
            .map(|k| field(input, k))
            .collect::<String>()
    };
    if body.is_empty() {
        return Report::Silent;
    }
    let start = Some(field(&event.input, "cwd")).filter(|c| !c.is_empty());
    if lands_outside(cmd, is_bash, start, &path) {
        return Report::Silent;
    }
    let (placed, maybe) = if is_bash {
        written(cmd, start, &names)
    } else {
        (vec![path.clone()], Vec::new())
    };
    let files = placed.iter().chain(&maybe);
    if files.clone().any(|f| unread(f)) && files.clone().all(|f| unread(f) || outside(f)) {
        return Report::Silent;
    }
    let body = sub_all(&SOURCE_BLOCK, &body, &|_| " ".to_owned());
    let prose = !is_bash && found(&PROSE_FILE, &path);
    let spans: &Regex = if prose { &PROSE_SPAN } else { &SPAN };
    let hits = word_hits(&sub_all(spans, &body, &|_| " ".to_owned()));
    if hits.is_empty() {
        return Report::Silent;
    }
    let gm_in = |files: &[String]| files.iter().any(|f| found(&GM_REQUEST, f) || gm_notes(f));
    // a command that only names the GM's writing mostly reads it, so it counts only where the command holds a word to correct
    let gm = gm_in(&placed) || (gm_in(&maybe) && !plan(cmd, &SPAN).1.is_empty());
    if is_bash {
        return bash_report(input, cmd, &hits, gm);
    }
    let (mut payload, mut notes, mut written) = (input.clone(), Vec::new(), String::new());
    for key in TEXT_KEYS {
        if let Some(text) = input.get(key).and_then(Value::as_str) {
            let (got, more) = correct(text, spans);
            written += &got;
            payload[key] = Value::String(got);
            notes.extend(more);
        }
    }
    let still_bad = !word_hits(&sub_all(spans, &written, &|_| " ".to_owned())).is_empty();
    if !notes.is_empty() && !still_bad && !gm {
        return Report::Corrected(payload, format!("House style was applied to this edit for you ({}). Both rules are exact substitutions from CLAUDE.md, so the correction is made rather than the edit refused - a refusal costs a model round trip to say the same thing. Text inside backticks was left alone: a word in a code span is being named, not used. Text inside quotation marks was left alone too: a quotation is someone else's text (GM 2026-09-06).", first_six(&notes)), "corrected-edit");
    }
    // a word it names goes in a code span, as in the notices: the record of guard messages keeps this text, and the push's delta check
    // refuses a bare British word there. A dash is named in words, so it stands bare
    let span = |h: &String| {
        if h.contains("(U+") {
            h.clone()
        } else {
            format!("`{h}`")
        }
    };
    let shown: Vec<String> = hits.iter().take(6).map(span).collect();
    let (tail, rule) = if gm {
        (
            " [the GM own words - not corrected, only reported]",
            "gm-words",
        )
    } else {
        ("", "uncorrected-edit")
    };
    Report::Refused(format!("{}{tail}", shown.join(" | ")), rule)
}

// The refusal. It says how to keep a quotation, because text that quotes someone must keep its own spelling, and the guard leaves a
// marked quotation alone.
fn refusal(report: &str) -> String {
    let forbidden = concat!("deme", "sne");
    format!(
        "BLOCKED: house style ({report}). Everything here takes hyphens only (\" - \", never an em-dash or en-dash) and American spellings (color, center, gray, license, judgment; \"domain\", never \"{forbidden}\"): write those. Text quoting someone else - the GM's own words above all - keeps its own: put it in quotation marks (\u{201c}\u{201d} or \u{300c}\u{300d}), <q> or <blockquote>, or the GM's notes in a SOURCE block; this guard leaves those, and code spans, alone."
    )
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let input = event.input.get("tool_input");
    let text = input.map_or("", |t| {
        Some(field(t, "command"))
            .filter(|c| !c.is_empty())
            .unwrap_or(field(t, "file_path"))
    });
    let shown: String = text.chars().take(200).collect();
    match report(event) {
        Report::Silent => Vec::new(),
        Report::Corrected(payload, note, rule) => {
            log::fire(
                "house-style",
                "rewrote",
                &shown,
                rule,
                &event.input,
                session,
            );
            vec![Answer::Rewrite(payload), Answer::Notice(note)]
        }
        Report::Warned(note) => {
            log::fire(
                "house-style",
                "warned",
                &shown,
                "bash-payload",
                &event.input,
                session,
            );
            vec![Answer::Notice(note)]
        }
        // PROCESS: HOUSE_STYLE_CORRECTED.corrected_not_refused
        // PROCESS: HOUSE_STYLE_CORRECTED.gm_words_reported
        Report::Refused(what, rule) => {
            log::fire(
                "house-style",
                "blocked",
                &shown,
                rule,
                &event.input,
                session,
            );
            vec![Answer::Refuse(refusal(&what))]
        }
    }
}

// Whether `file` is a name the rule's own text must quote in (a seam for the tests).
#[cfg(test)]
fn exempt(file: &str) -> bool {
    found(&EXEMPT, file)
}

#[cfg(test)]
mod tests;
