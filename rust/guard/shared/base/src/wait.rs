// The shapes of a wait: a `sleep` inside a loop, the one permitted wait (backgrounded, watching a file) and its proof of life, a process
// pattern that matches its own command and its bracketing, the 90-minute ceiling, and a periodic report with the cron that keeps its
// schedule. A quoted string is read by `shape::shell_quoted_spans`, not by a pattern: a backtracking pattern takes exponential time on a quote
// that nothing closes.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};
use serde_json::Value;

use karo_text::shape::{
    blank_text_bodies, run_by_interpreter, shell_quoted_spans, strip_quotes, DELIMITER,
};

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("a guard's own pattern: {e}"))
}

macro_rules! pattern {
    ($name:ident, $p:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| re($p));
    };
}

pattern!(
    FILE_TEST,
    r"(?m)(?:^|\s)(?:test|\[)\s+[^;]*-(?:e|f|s|r|d|w|x)\s+\S"
);
pattern!(
    GREP_PATH,
    r"(?m)(?:^|\s)grep\b[^|;<>]*\s(?:\$\{?\w+\}?)?(?:(?:~?[\w.-]*/)+[\w.-]+|[\w.-]+\.[\w-]+)\s*$"
);
pattern!(
    GREP_VAR,
    r"(?m)(?:^|\s)grep\b[^|;<>]*?\s(?!-)\S+\s(?:\$\{?\w+\}?)\s*$"
);
pattern!(IN_REDIR, r"<\s*(?:\./|/|~/)?[\w./-]+");
// A loop's keyword at a command position: the text's start, after a separator, a group's opening, a `!`, a compound's own word or a
// shell's `-c` quote, escaped or not (`bash -c "bash -c \"until ...`), past any `NAME=value` words (an escape's, `SLOW_POLL_OK=x until
// ...`). Read anywhere, the word `until` in a `POLL_OK`'s reason would take a later `for` header's `; do` for its condition's end, and
// a ceiling written into that header is a bash syntax error.
macro_rules! at_command {
    ($kw:literal) => {
        concat!(
            r#"(?s)(?:\A|(?<=[;&|(\n{!`])|(?<=\bdo)|(?<=\bthen)|(?<=\belse)|(?<=\belif)|(?<=c )\\*["'])\s*"#,
            r#"(?:[A-Za-z_]\w*=(?:"(?:\\.|[^"\\])*"|'[^']*'|[^\s;&|"']*)\s+)*"#,
            $kw
        )
    };
}
pattern!(
    LOOP_HEAD,
    at_command!(r"\b(?P<kw>until|while)\b(?P<cond>.*?)(?:;\s*do\b|\bdo\b)")
);
// A `for` loop's head through its `do`, where its ceiling goes: before its body's first statement
pattern!(
    FOR_HEAD,
    at_command!(r"\bfor\s+[A-Za-z_]\w*(?:\s+in\b[^;\n]*)?\s*[;\n]\s*do\b")
);
pattern!(
    PROOF_OF_LIFE,
    r"(?:^|\s)!?\s*(?:\S*/)?(?:pgrep|pkill|_?writer-alive\.sh)\b|(?:^|\s)!?\s*kill\s+-0\b|(?:^|\s)!?\s*ps\s+-p\b"
);
pattern!(NULL_OUT, r"\s1?>\s*/dev/null");
pattern!(
    PATH_OPERAND,
    r"(?:\$\{?\w+\}?)(?:(?:~?[\w.-]*/)+[\w.-]+|[\w.-]+\.[\w-]+)?|(?:(?:~?[\w.-]*/)+[\w.-]+|[\w.-]+\.[\w-]+)"
);
pattern!(STDERR_NULL, r"\s2>\s*/dev/null");
pattern!(SINGLE_PIPE, r"(?<!\|)\|(?!\|)");
pattern!(JOIN, r"&&|\|\|");
// A quote mark, with the backslashes that escape it for the strings round it
pattern!(QUOTE_MARK, r#"\\*["']"#);
pattern!(QUOTE_PUNCT, r"[|<>;&]");
// A quoted pattern is read to its closing quote, a `|`, `;` or `&` in it included: otherwise `pkill -f 'paid|pay|fee'` would be no
// process pattern here, and would go on to match its own shell, and any gate running beside it, and end both.
// An unquoted one ends where the shell ends its words: at a `)`, a backtick, a redirect (its descriptor's number too), a line's end or
// an option after it. Read past that, `$(pgrep -f foo)` was bracketed with its `)` inside the quotes, and no longer parsed. A
// character behind a backslash is the word's own.
pattern!(
    PROCMATCH,
    concat!(
        r#"\b(pgrep|pkill)\b((?:\s+-[a-zA-Z]+)*\s+-[a-zA-Z]*f[a-zA-Z]*)\s+(['"]?)((?<=['"])[^'"]+(?=\3)|"#,
        r#"(?!\d+[<>])(?:\\[^'"\n]|[^\s\\'"|;&<>()`])+"#,
        r#"(?:[ \t]+(?![-#]|\d+[<>])(?:\\[^'"\n]|[^\s\\'"|;&<>()`])+)*)\3"#
    )
);
pattern!(
    MAKEWAIT,
    r#"\bpgrep\b(?:\s+-[a-zA-Z]+)*\s+-[a-zA-Z]*f[a-zA-Z]*(?:\s+-[a-zA-Z]+)*\s+(['"]?)(?:\[m\]|m)ake\s+([\w][\w .=/-]*?)\1(?=[\s|;&)]|$)"#
);
// The ceiling clause `add_ceiling` adds: its elapsed time [`ELAPSED_S`], or bash's `$SECONDS`, which a command carried over from an
// older session may still hold; plain, or escaped for the quotes it stands in
pattern!(
    CEILING_CLAUSE,
    r#"\s(?:\|\||&&) \{ \[ \\*"(?:\\*\$SECONDS|\\*\$\(\( \\*\$\(date \+%s\) - \\*\$\{KARO_WAIT_T0:=\\*\$\(date \+%s\)\} \)\))\\*" -(?:ge|lt) \d+ \] (?:&&|\|\|) \{ echo \\*"WAIT TIMED OUT[^"]*"; exit 4; \}; \}"#
);
// The proof-of-life clause `proof_of_life` adds, plain or escaped for the quotes it stands in. It is the guard's own, so a wait
// that has it is still a file watch: the guard's rewrite, given back as a new call, must not be refused as a busy-wait
pattern!(
    PROOF_CLAUSE,
    r#"\s(?:\|\||&&) \{ [^\s{}]+ \\*"(?:[^"\\]|\\+[^"\\])*\\*" \|\| exit 3;(?: false;)? \}"#
);
// A loop's keyword at a command position (`at_command!`), as `sleep_in_loop` and the pace reader
// (`rust/guard/command_rules/src/guards/no_poll_hooks/pace.rs`) read a loop: taken after any blank, it would read prose - `echo waiting
// until it lands; sleep 5` - as a loop head
pub static LOOP_KW: LazyLock<Regex> = LazyLock::new(|| re(at_command!(r"\b(?:while|until|for)\s")));
pattern!(DO_DONE, r"(?:^|[;\n&])\s*(do|done)(?=[\s;&|)]|$)");
// A `sleep` where a command can begin, the opening quote of a string a shell runs from its `-c` too (`bash -c "sleep 5"`)
pattern!(
    SLEEP_CALL,
    r#"(?:^|[;&|(`"'\s])\\?(?:(?:command|env|busybox)\s+)?(?:/(?:usr/)?bin/)?sleep\s+[0-9.]"#
);
pattern!(
    PERIOD_WORDS,
    r"(?i)\b(?:hourly|half-hourly|daily|periodic(?:ally)?|heartbeat|(?:progress|status)\s+(?:report|update)s?|every\s+(?:(?P<n>\d+)\s*(?P<unit>s|secs?|seconds?|m|mins?|minutes?|h|hrs?|hours?)\b|(?P<word>half[- ]hour|hour|minute)))"
);
// ESCAPE OWES NO RECORD: POLL_OK - reads the reason for the guard that records it
pattern!(POLL_REASON, r#"\bPOLL_OK=(?:"([^"]*)"|'([^']*)'|(\S+))"#);
pattern!(ELAPSED, r"\$\{?SECONDS\}?|date\s+\+%s");
pattern!(LIMIT, r"-(?:ge|gt|lt|le)\s+(\d+)");
pattern!(SLEEP_N, r"\bsleep\s+(\d+)");
pattern!(
    RUNS_FILE,
    r"(?:^|[;&|\s])(?:(?:bash|sh)\s+(?:-\w+\s+)*([^\s;&|-][^\s;&|]*)|(\./[^\s;&|]+))"
);
// A here-document's word, behind its `<<`
pattern!(
    HERE_WORD,
    &format!(r#"^(?<dash>-?)[ \t]*(?<quote>['"\\]?)(?<word>{DELIMITER})['"]?"#)
);
pattern!(STMT_SEP, r"[;\n]");
pattern!(LEAVES, r"\b(?:break|exit|return)\b");
pattern!(BARE_NUMBER, r"(?<![\w./=-])(\d+)(?![\w./])");

// PROCESS: `WAIT_BOUNDED_BY_PRODUCER.wait_ceiling`
//
// The deadline a wait's ceiling sets (s).
pub const WAIT_CEILING_S: u64 = 90 * 60;
const TIMED_OUT: &str = "WAIT TIMED OUT";
// The seconds since a ceiled wait's first loop test, in POSIX shell: bash's `$SECONDS` is empty under `sh -c` (dash), where a ceiling
// that used it would only print an error on every loop and never fire. `KARO_WAIT_T0` is set on the first test.
const ELAPSED_S: &str = "$(( $(date +%s) - ${KARO_WAIT_T0:=$(date +%s)} ))";

fn found(p: &Regex, text: &str) -> bool {
    p.is_match(text).unwrap_or(false)
}

fn caps<'t>(p: &Regex, text: &'t str) -> Vec<Captures<'t>> {
    p.captures_iter(text).map_while(Result::ok).collect()
}

fn group<'t>(c: &Captures<'t>, name: &str) -> &'t str {
    c.name(name).map_or("", |m| m.as_str())
}

fn split<'t>(p: &Regex, text: &'t str) -> Vec<&'t str> {
    let mut out = Vec::new();
    let mut at = 0;
    for m in p.find_iter(text).map_while(Result::ok) {
        out.push(&text[at..m.start()]);
        at = m.end();
    }
    out.push(&text[at..]);
    out
}

// The condition as the grammar tests read it - quoted text neutralized, discarded stderr dropped - or None where it carries a command
// substitution.
fn cond_grammar(cond: &str) -> Option<String> {
    // the guard's own clauses are dropped before the substitution test, since the ceiling's carries `$(`
    let cond = CEILING_CLAUSE.replace_all(cond, " ");
    let cond = PROOF_CLAUSE.replace_all(&cond, " ");
    if cond.contains("$(") || cond.contains('`') {
        return None;
    }
    // each quoted string becomes its body, its punctuation dropped
    let (mut neutral, mut from) = (String::new(), 0);
    for (at, end) in shell_quoted_spans(&cond) {
        neutral.push_str(&cond[from..at]);
        neutral.push_str(&QUOTE_PUNCT.replace_all(&cond[at + 1..end], ""));
        from = end + 1;
    }
    neutral.push_str(&cond[from..]);
    Some(STDERR_NULL.replace_all(&neutral, " ").into_owned())
}

// What one `&&`/`||` part of a condition is: a file read, a liveness test, or neither.
fn part_kind(part: &str) -> &'static str {
    let alive = found(&PROOF_OF_LIFE, part);
    let part = if alive {
        NULL_OUT.replace_all(part, " ").into_owned()
    } else {
        part.to_owned()
    };
    if found(&SINGLE_PIPE, &part) || part.contains('>') {
        return "";
    }
    if found(&FILE_TEST, &part)
        || found(&GREP_PATH, &part)
        || found(&GREP_VAR, &part)
        || found(&IN_REDIR, &part)
    {
        return "file";
    }
    if alive {
        "alive"
    } else {
        ""
    }
}

// `text` as the shell it is handed to is given it: the backslash before each of `escapes` taken off.
fn given(text: &str, escapes: &str) -> String {
    let (mut out, mut chars) = (String::new(), text.chars().peekable());
    while let Some(c) = chars.next() {
        let escaped = chars.next_if(|&n| c == '\\' && escapes.contains(n));
        out.push(escaped.unwrap_or(c));
    }
    out
}

// The neutralized condition where it is the permitted file-watching shape, else None. `round` is what [`escapes_round`] gives where it
// stands: it is judged as the shell that runs the loop is given it, since a backslash left before a path's quote or its `$` would hide
// the path (S2069).
fn watches_a_file(cond: &str, round: &[&str]) -> Option<String> {
    let given = round
        .iter()
        .fold(cond.to_owned(), |inner, escapes| given(&inner, escapes));
    let c = cond_grammar(&given)?;
    let kinds: Vec<&str> = split(&JOIN, &c).into_iter().map(part_kind).collect();
    (!kinds.is_empty() && !kinds.contains(&"") && kinds.contains(&"file")).then_some(c)
}

// What the end of a text stands in: code, with the parentheses open in it, or a quoted string or a here-document's body, with its value
// so far.
enum Open {
    Code(usize),
    Double(String),
    Single(String),
    Body(HereDoc, String),
}

// A here-document as its opener gives it: the word that ends it, whether tabs may stand before that word (`<<-`), and
// whether the shell expands its body (the word is unquoted).
struct HereDoc {
    word: String,
    dashed: bool,
    expands: bool,
}

// The here-document the text behind a `<<` opens, and the length of its word there - or None where that text names none.
fn here_doc(text: &str) -> Option<(HereDoc, usize)> {
    let c = HERE_WORD.captures(text).ok().flatten()?;
    let word = group(&c, "word").to_owned();
    let dashed = !group(&c, "dash").is_empty();
    let expands = group(&c, "quote").is_empty();
    let doc = HereDoc {
        word,
        dashed,
        expands,
    };
    Some((doc, c.get(0)?.end()))
}

// The length of the line start that ends the body of `doc`, where `text` opens with one.
fn body_end(doc: &HereDoc, text: &str) -> Option<usize> {
    let tabs = |c: char| doc.dashed && c == '\t';
    let after = text.trim_start_matches(tabs).strip_prefix(&doc.word)?;
    let ends = after.is_empty() || after.starts_with(['\n', ')', '`']);
    ends.then_some(text.len() - after.len())
}

// The length of the arithmetic `text` opens with, `((` through `))`, or 0: a `<<` in it is a shift and opens no here-document.
fn arithmetic(text: &str) -> usize {
    let mut depth = 0;
    let end = text.find(|c| {
        depth += i32::from(c == '(') - i32::from(c == ')');
        depth == 0
    });
    end.filter(|&end| text.starts_with("((") && text[..end].ends_with(')'))
        .map_or(0, |end| end + 1)
}

// What the shell takes off the text of an open string or body before another shell reads it: one backslash before each of these.
const QUOTED: &str = "\\\"$`";
const EXPANDED: &str = "\\$`";
const NOTHING: &str = "";

// The value so far of the quoted string or here-document body `text` ends inside, and the characters a backslash escapes there - or
// None where it ends in code. A `$(...)` inside double quotes or an expanded body is code again; a comment's quotes open nothing.
fn open_string(text: &str) -> Option<(String, &'static str)> {
    let (mut open, mut docs) = (vec![Open::Code(0)], VecDeque::new());
    let (mut at, mut before) = (0, ' ');
    while let Some(c) = text[at..].chars().next() {
        at += c.len_utf8();
        let rest = &text[at..];
        let next = rest.chars().next();
        let nested = open.len() > 1;
        let top = open.last_mut()?;
        let escapes = escapes_in(top);
        match (top, c) {
            (Open::Single(_), '\'') | (Open::Double(_), '"') => drop(open.pop()),
            (Open::Code(0), ')') if nested => drop(open.pop()),
            (Open::Code(_), '\'') => open.push(Open::Single(String::new())),
            (Open::Code(_), '"') => open.push(Open::Double(String::new())),
            (Open::Code(_), '\\') => at += next.map_or(0, char::len_utf8),
            (Open::Code(_), '#') if before.is_whitespace() || before == ';' => {
                at += rest.find('\n').unwrap_or(rest.len());
            }
            (Open::Code(_), '<') if rest.starts_with("<<") => at += 2,
            (Open::Code(_), '<') if next == Some('<') => {
                let (doc, len) = here_doc(&rest[1..]).unzip();
                docs.extend(doc);
                at += 1 + len.unwrap_or(0);
            }
            (Open::Code(_), '\n') => {
                open.extend(docs.pop_front().map(|doc| Open::Body(doc, String::new())));
            }
            (Open::Code(parens), '(') => match arithmetic(&text[at - 1..]) {
                0 => *parens += 1,
                len => at += len - 1,
            },
            (Open::Code(parens), ')') => *parens = parens.saturating_sub(1),
            (Open::Code(_), _) => {}
            (_, '$') if !escapes.is_empty() && next == Some('(') => match arithmetic(rest) {
                0 => {
                    at += 1;
                    open.push(Open::Code(0));
                }
                len => at += len,
            },
            (Open::Double(value) | Open::Single(value) | Open::Body(_, value), _) => {
                let escaped = next.filter(|_| c == '\\' && !escapes.is_empty());
                at += escaped.map_or(0, char::len_utf8);
                match escaped {
                    Some('\n') => {}
                    Some(n) if escapes.contains(n) => value.push(n),
                    Some(n) => value.extend([c, n]),
                    None => value.push(c),
                }
            }
        }
        before = c;
        if let (Some(Open::Body(doc, _)), '\n') = (open.last(), c) {
            if let Some(len) = body_end(doc, &text[at..]) {
                open.pop();
                at += len;
            }
        }
    }
    let end = open.pop()?;
    let escapes = escapes_in(&end);
    match end {
        Open::Code(_) => None,
        Open::Double(value) | Open::Single(value) | Open::Body(_, value) => Some((value, escapes)),
    }
}

// The characters a backslash escapes in `open`: none in code, single quotes, or a body whose word is quoted.
const fn escapes_in(open: &Open) -> &'static str {
    match open {
        Open::Double(_) => QUOTED,
        Open::Body(HereDoc { expands: true, .. }, _) => EXPANDED,
        _ => NOTHING,
    }
}

// What each string and here-document body the end of `text` stands in, one inside another, asks escaped in a clause there, the outermost
// first: each one's value is read in turn as the shell it is handed to reads it.
fn escapes_round(text: &str) -> Vec<&'static str> {
    let (mut text, mut round) = (text.to_owned(), Vec::new());
    while let Some((value, escapes)) = open_string(&text) {
        round.push(escapes);
        text = value;
    }
    round
}

// Is byte `pos` of `cmd` inside a quote an assignment opened (`POLL_OK="... ; until ..."`), a value's words and never a command?
fn in_assigned_quote(cmd: &str, pos: usize) -> bool {
    let b = cmd.as_bytes();
    let (mut open, mut i) = (None, 0);
    while i < pos.min(b.len()) {
        let c = b[i];
        match open {
            Some(o) if b[o] == b'\'' => open = open.filter(|_| c != b'\''),
            _ if c == b'\\' => {
                i += 2;
                continue;
            }
            Some(_) => open = open.filter(|_| c != b'"'),
            None if c == b'\'' || c == b'"' => open = Some(i),
            None => {}
        }
        i += 1;
    }
    open.is_some_and(|o| o > 0 && b[o - 1] == b'=')
}

// Round a part of a clause copied from the command, which is written for the quotes it stands in already.
const COPIED: char = '\0';

// A clause escaped to stand where [`escapes_round`] gives `round`: once for each, the innermost first, since every shell on the way in
// takes one level off; a part between two [`COPIED`] marks as it stands.
// PROCESS: `WAIT_BOUNDED_BY_PRODUCER.clause_escaped`
fn fit(clause: &str, round: &[&str]) -> String {
    let escaped = |part: &str| {
        round.iter().rev().fold(part.to_owned(), |inner, escapes| {
            let each = |c: char| escapes.contains(c).then_some('\\').into_iter().chain([c]);
            inner.chars().flat_map(each).collect()
        })
    };
    let parts = clause.split(COPIED).enumerate();
    parts
        .map(|(i, part)| {
            if i % 2 == 0 {
                escaped(part)
            } else {
                part.to_owned()
            }
        })
        .collect()
}

// The path `operand`, read from the condition `cond`, as `cond` writes it: with the backslashes before its `$`, which say the shell that
// expands it. The quote marks are left out, as the grammar leaves them out of `operand`: `\"\$F\"/a.log` is `\$F/a.log`.
fn as_written(cond: &str, operand: &str) -> String {
    let cond = QUOTE_MARK.replace_all(cond, "");
    let at = cond.rfind(operand);
    at.map_or(operand, |at| {
        &cond[cond[..at].trim_end_matches('\\').len()..at + operand.len()]
    })
    .to_owned()
}

// [`escapes_round`] where a head's condition stands in `cmd`.
fn cond_round(cmd: &str, c: &Captures<'_>) -> Vec<&'static str> {
    escapes_round(&cmd[..c.name("cond").map_or(0, |m| m.start())])
}

// `cmd` with each loop head given a clause built from its keyword, its condition and what stands round it, at the condition's
// end - or None where `make` adds none.
fn insert_at_heads(
    cmd: &str,
    make: impl Fn(&str, &str, &[&str]) -> Option<String>,
) -> Option<String> {
    let code = shell_code(cmd);
    let at = heads(&code)
        .iter()
        .filter_map(|c| {
            let clause = make(group(c, "kw"), group(c, "cond"), &cond_round(cmd, c))?;
            Some((cond_end(c), clause))
        })
        .collect();
    insert_all(cmd, at)
}

// `cmd` as the loop readers search it: the body of each here-document no shell runs blanked in place, since it is a file's or a
// message's text. A sentence there opening with `while` or `until`, a `do` after it, once took a clause into the file saved.
fn shell_code(cmd: &str) -> String {
    blank_text_bodies(cmd, false)
}

// Where a head's condition ends, the blanks and line ends after it left out: a clause behind a line's end (`while true`, `do` on the
// next line) would open a line with `&&`, a syntax error.
fn cond_end(c: &Captures<'_>) -> usize {
    c.name("cond")
        .map_or(0, |m| m.start() + m.as_str().trim_end().len())
}

// `cmd` with each clause inserted at its byte, fitted to the quotes and here-documents open there - or None where there is none.
fn insert_all(cmd: &str, mut at: Vec<(usize, String)>) -> Option<String> {
    at.sort_by_key(|(pos, _)| *pos);
    let (mut out, mut shift) = (cmd.to_owned(), 0);
    for (pos, clause) in &at {
        let clause = fit(clause, &escapes_round(&cmd[..*pos]));
        out.insert_str(pos + shift, &clause);
        shift += clause.len();
    }
    (!at.is_empty()).then_some(out)
}

// `cmd` with a proof-of-life clause added to each file-watching loop that lacks one, or None.
// PROCESS: `WAIT_BOUNDED_BY_PRODUCER.proof_of_life`
// PROCESS: `NO_POLLING.producer_elsewhere`
#[must_use]
pub fn proof_of_life(cmd: &str, helper: &str) -> Option<String> {
    insert_at_heads(cmd, |kw, cond, round| {
        // the condition read for its proof as given: the grammar drops the guard's own clause
        let c = watches_a_file(cond, round)
            .filter(|c| !found(&PROOF_OF_LIFE, c) && !found(&PROOF_CLAUSE, cond))?;
        let last = PATH_OPERAND
            .find_iter(&c)
            .map_while(Result::ok)
            .last()?
            .as_str()
            .to_owned();
        let file = as_written(cond, &last);
        let check = format!("{helper} \"{COPIED}{file}{COPIED}\" || exit 3");
        Some(if kw == "until" {
            format!(" || {{ {check}; false; }}")
        } else {
            format!(" && {{ {check}; }}")
        })
    })
}

// Would `cmd` be the permitted file-watching wait were it backgrounded?
// PROCESS: `NO_POLLING.file_waits`
#[must_use]
pub fn file_watching_loop(cmd: &str) -> bool {
    let code = shell_code(cmd);
    let heads = heads(&code);
    !heads.is_empty()
        && heads
            .iter()
            .all(|c| watches_a_file(group(c, "cond"), &cond_round(cmd, c)).is_some())
}

// Is this the one permitted wait - backgrounded, and watching a file?
// PROCESS: `NO_POLLING.file_waits`
#[must_use]
pub fn file_watching_wait(tool_input: &Value) -> bool {
    background(tool_input)
        && file_watching_loop(
            tool_input
                .get("command")
                .and_then(Value::as_str)
                .unwrap_or(""),
        )
}

// Whether the call runs in the background: `run_in_background` is true, or any value that is not empty, zero or null.
#[must_use]
pub fn background(tool_input: &Value) -> bool {
    match tool_input.get("run_in_background") {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Number(n)) => n.as_f64() != Some(0.0),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
        _ => false,
    }
}

// An unquoted word as the shell passes it on: each backslash dropped, the character behind it kept.
fn unescaped(word: &str) -> String {
    let mut out = String::new();
    let mut chars = word.chars();
    while let Some(c) = chars.next() {
        out.extend(if c == '\\' { chars.next() } else { Some(c) });
    }
    out
}

// `cmd` as the process-pattern readers search it: [`shell_code`] with the bodies an interpreter runs kept, since a `pkill -f` one runs
// can find the shell whose command text holds it.
fn run_code(cmd: &str) -> String {
    blank_text_bodies(cmd, true)
}

// `cmd` with every literal process-match pattern bracketed, or None.
// PROCESS: `NO_POLLING.patterns_bracketed`
#[must_use]
pub fn bracket_pattern(cmd: &str) -> Option<String> {
    let mut out = cmd.to_owned();
    for c in caps(&PROCMATCH, &run_code(cmd)).iter().rev() {
        let pat = c.get(4).map_or("", |m| m.as_str());
        // an empty pattern reads as a space, no letter, and is left alone
        let first = pat.chars().next().unwrap_or(' ');
        if pat.trim().is_empty()
            || pat.contains('[')
            || pat.contains('$')
            || !first.is_alphanumeric()
        {
            continue;
        }
        let rest = &pat[first.len_utf8()..];
        // the quotes added would keep a backslash the shell drops, so it is dropped here
        let (quoted, rest) = match c.get(3).map_or("", |m| m.as_str()) {
            "" => ("'", unescaped(rest)),
            q => (q, rest.to_owned()),
        };
        let whole = c.get(0).map_or(0..0, |m| m.range());
        let new = format!(
            "{}{} {quoted}[{first}]{rest}{quoted}",
            c.get(1).map_or("", |m| m.as_str()),
            c.get(2).map_or("", |m| m.as_str())
        );
        out.replace_range(whole, &new);
    }
    (out != cmd).then_some(out)
}

// `cmd` with every `pgrep -f "make <target>"` replaced by `<helper> <target>`, or None.
// PROCESS: `NO_POLLING.make_waits_scoped`
#[must_use]
pub fn scope_make_waits(cmd: &str, helper: &str) -> Option<String> {
    let mut out = cmd.to_owned();
    for c in caps(&MAKEWAIT, &run_code(cmd)).iter().rev() {
        // the pattern's target starts with a word character and holds no `$`, so it is never empty or a variable
        let target = c.get(2).map_or("", |m| m.as_str()).trim();
        out.replace_range(
            c.get(0).map_or(0..0, |m| m.range()),
            &format!("{helper} {target}"),
        );
    }
    (out != cmd).then_some(out)
}

// Every process-match pattern in `cmd` that matches `cmd`'s own text; one that does not compile as a pattern is skipped.
// PROCESS: `WAIT_BOUNDED_BY_PRODUCER.no_self_match`
// PROCESS: `NO_POLLING.producer_elsewhere`
#[must_use]
pub fn self_matching(cmd: &str) -> Vec<String> {
    caps(&PROCMATCH, &run_code(cmd))
        .iter()
        .map(|c| c.get(4).map_or("", |m| m.as_str()))
        .filter(|pat| !pat.contains('$') && !pat.trim().is_empty())
        .filter(|pat| karo_text::regex::build(pat).is_ok_and(|p| found(&p, cmd)))
        .map(str::to_owned)
        .collect()
}

// `cmd` with a deadline clause in every `while` and `until` head and at the start of every `for` body, or None where there is no loop or
// the ceiling is there.
// PROCESS: `WAIT_BOUNDED_BY_PRODUCER.wait_ceiling`
// PROCESS: `NO_POLLING.producer_elsewhere`
#[must_use]
pub fn add_ceiling(cmd: &str, seconds: u64) -> Option<String> {
    let code = shell_code(cmd);
    if code.contains(TIMED_OUT) {
        return None;
    }
    let note = format!(
        "echo \"{TIMED_OUT} after {} min (no-poll ceiling): what this waited for never came - look at the producer, and wait again if it is still working\"",
        seconds / 60
    );
    let mut at: Vec<(usize, String)> = heads(&code)
        .iter()
        .map(|c| {
            let clause = if group(c, "kw") == "until" {
                format!(" || {{ [ \"{ELAPSED_S}\" -ge {seconds} ] && {{ {note}; exit 4; }}; }}")
            } else {
                format!(" && {{ [ \"{ELAPSED_S}\" -lt {seconds} ] || {{ {note}; exit 4; }}; }}")
            };
            (cond_end(c), clause)
        })
        .collect();
    // a `for` header holds no test: its ceiling is its body's first statement
    at.extend(
        FOR_HEAD
            .find_iter(&code)
            .map_while(Result::ok)
            .filter(|m| !in_assigned_quote(&code, m.end()))
            .map(|m| {
                (
                    m.end(),
                    format!(" {{ [ \"{ELAPSED_S}\" -ge {seconds} ] && {{ {note}; exit 4; }}; }};"),
                )
            }),
    );
    insert_all(cmd, at)
}

// The `while` and `until` heads of `text`, past any inside a quote an assignment opened.
fn heads(text: &str) -> Vec<Captures<'_>> {
    caps(&LOOP_HEAD, text)
        .into_iter()
        .filter(|c| !in_assigned_quote(text, c.name("kw").map_or(0, |m| m.start())))
        .collect()
}

// Where the loop's matching `done` from `at` starts and ends (nested loops counted), or None where nothing closes it.
fn done_of(text: &str, at: usize) -> Option<(usize, usize)> {
    let mut depth = 1;
    let mut pos = at;
    while let Ok(Some(c)) = DO_DONE.captures_from_pos(text, pos) {
        let whole = c.get(0)?;
        depth += if c.get(1).map(|m| m.as_str()) == Some("do") {
            1
        } else {
            -1
        };
        if depth == 0 {
            return Some((
                c.get(1)
                    .map_or(whole.start(), |m| m.start())
                    .min(whole.start()),
                whole.end(),
            ));
        }
        pos = whole.end().max(pos + 1);
    }
    None
}

// Does a `sleep` run inside a `while`/`until`/`for` loop of `scan`, a sanitized command?
// PROCESS: `NO_POLLING.busy_waits`
#[must_use]
pub fn sleep_in_loop(scan: &str) -> bool {
    LOOP_KW.find_iter(scan).map_while(Result::ok).any(|m| {
        let end = done_from(scan, m.end()).unwrap_or(scan.len());
        SLEEP_CALL
            .find_from_pos(&scan[..end], m.start())
            .is_ok_and(|f| f.is_some())
    })
}

// The end of the `done` that closes the loop whose keyword ends at `at`, its own `do` still ahead.
fn done_from(text: &str, at: usize) -> Option<usize> {
    let mut depth = 0;
    let mut pos = at;
    while let Ok(Some(c)) = DO_DONE.captures_from_pos(text, pos) {
        let whole = c.get(0)?;
        depth += if c.get(1).map(|m| m.as_str()) == Some("do") {
            1
        } else {
            -1
        };
        if depth == 0 {
            return Some(whole.end());
        }
        pos = whole.end().max(pos + 1);
    }
    None
}

// The body of the loop whose `do` ends at `at`: up to its matching `done`, or the text's end.
fn body_of(text: &str, at: usize) -> &str {
    done_of(text, at).map_or(&text[at..], |(start, _)| &text[at..start])
}

fn numbers(p: &Regex, text: &str) -> Vec<u64> {
    caps(p, text)
        .iter()
        .filter_map(|c| c.get(1))
        .map(|m| m.as_str().parse().unwrap_or(u64::MAX))
        .collect()
}

// The period (s) of a time-only or endless loop in `text`: its largest time limit, else its longest `sleep`, or 0 where a time-only
// condition names no number; None where there is no such loop.
fn loop_period(text: &str) -> Option<u64> {
    for c in heads(text) {
        let cond = CEILING_CLAUSE
            .replace_all(group(&c, "cond"), " ")
            .trim()
            .trim_end_matches(';')
            .trim()
            .to_owned();
        let parts: Vec<&str> = split(&JOIN, &cond)
            .into_iter()
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect();
        let end = c.get(0).map_or(0, |m| m.end());
        let sleeps = numbers(&SLEEP_N, &text[end..]);
        if (cond == "true" || cond == ":") && group(&c, "kw") == "while" && !sleeps.is_empty() {
            let stmts = split(&STMT_SEP, body_of(text, end));
            let leaves = stmts.iter().enumerate().any(|(i, s)| {
                found(&LEAVES, s)
                    && !found(&ELAPSED, s)
                    && !(i > 0 && found(&ELAPSED, stmts[i - 1]))
            });
            if leaves {
                continue;
            }
            let limits: Vec<u64> = stmts
                .iter()
                .filter(|s| found(&ELAPSED, s))
                .flat_map(|s| numbers(&LIMIT, s))
                .collect();
            return limits.iter().max().or(sleeps.iter().max()).copied();
        }
        if !parts.is_empty() && parts.iter().all(|p| found(&ELAPSED, p)) {
            return Some(
                parts
                    .iter()
                    .flat_map(|p| numbers(&LIMIT, p))
                    .max()
                    .unwrap_or(0),
            );
        }
    }
    None
}

// The reason a `POLL_OK` gives in `cmd`, or "".
#[must_use]
pub fn poll_reason(cmd: &str) -> String {
    POLL_REASON
        .captures(cmd)
        .ok()
        .flatten()
        .and_then(|c| {
            (1..=3).find_map(|i| {
                c.get(i)
                    .map(|m| m.as_str().to_owned())
                    .filter(|g| !g.is_empty())
            })
        })
        .unwrap_or_default()
}

// The report period (s) where a backgrounded command is a periodic report, else None; a script the command runs is read from `dir`.
// PROCESS: `NO_POLLING.periodic_reports`
#[must_use]
pub fn periodic(tool_input: &Value, dir: &str) -> Option<u64> {
    if !background(tool_input) {
        return None;
    }
    let cmd = tool_input
        .get("command")
        .and_then(Value::as_str)
        .unwrap_or("");
    let reason = poll_reason(cmd);
    if let Ok(Some(w)) = PERIOD_WORDS.captures(&reason) {
        if let Some(n) = w.name("n") {
            let unit = group(&w, "unit").to_lowercase();
            let mult = match unit.chars().next() {
                Some('s') => 1,
                Some('m') => 60,
                _ => 3600,
            };
            return Some(
                n.as_str()
                    .parse::<u64>()
                    .unwrap_or(u64::MAX)
                    .saturating_mul(mult),
            );
        }
        let word = w
            .name("word")
            .map_or_else(|| w.get(0).map_or("", |m| m.as_str()), |m| m.as_str())
            .to_lowercase();
        return Some(if word.contains("half") {
            1800
        } else if word.contains("minute") {
            60
        } else if word.contains("daily") {
            86_400
        } else {
            3600
        });
    }
    let bare = strip_quotes(cmd);
    let mut texts = vec![shell_code(cmd)];
    let dir = if dir.is_empty() { "." } else { dir };
    for c in caps(&RUNS_FILE, &bare) {
        let name = c.get(1).or_else(|| c.get(2)).map_or("", |m| m.as_str());
        let path = Path::new(dir).join(name);
        if path.is_file() && std::fs::metadata(&path).is_ok_and(|m| m.len() < 200_000) {
            texts.push(script_code(&String::from_utf8_lossy(
                &std::fs::read(&path).unwrap_or_default(),
            )));
        }
    }
    texts.iter().find_map(|t| loop_period(t)).map(|period| {
        let args: Vec<u64> = numbers(&BARE_NUMBER, &bare)
            .into_iter()
            .filter(|n| *n >= 60)
            .collect();
        if period > 0 {
            period
        } else {
            args.iter().max().copied().unwrap_or(3600)
        }
    })
}

// A script's text with each single-quoted string emptied, unless an interpreter's `-c` runs it: bash expands nothing in single quotes,
// so a loop there is data - an argument, a fixture, a `printf` - and never the script's own. Otherwise a run of a test suite whose
// fixtures hold such loops would be refused as a periodic report. Double quotes are kept: a watcher's own `until [ "$SECONDS" -ge "$N"
// ]` sits in them.
//
// Its comments go too, read in the same one pass as bash reads them: an apostrophe in a comment (`# the suite's`) opens no quote, where
// `shell_quoted_spans`, blind to comments, would pair it with the next quote of the code and empty the wrong spans.
fn script_code(text: &str) -> String {
    let b = text.as_bytes();
    let (mut out, mut from, mut at) = (String::new(), 0, 0);
    let mut double = false;
    while at < b.len() {
        match b[at] {
            b'\\' => at += 1,
            b'"' => double = !double,
            b'\'' if !double => {
                let end = text[at + 1..].find('\'').map_or(b.len(), |k| at + 1 + k);
                if !run_by_interpreter(&text[..at]) {
                    out.push_str(&text[from..at]);
                    out.push_str("''");
                    from = (end + 1).min(b.len());
                }
                at = end;
            }
            b'#' if !double
                && (at == 0 || b[at - 1].is_ascii_whitespace() || b[at - 1] == b';') =>
            {
                let end = text[at..].find('\n').map_or(b.len(), |k| at + k);
                out.push_str(&text[from..at]);
                from = end;
                at = end;
                continue;
            }
            _ => {}
        }
        at += 1;
    }
    out + &text[from.min(b.len())..]
}

// `x` to the nearest whole number, a half to the even one, as Python's `round`.
fn round_even(x: f64) -> u64 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a period in minutes, small and positive"
    )]
    let floor = x.floor() as u64;
    let past = x - x.floor();
    if (past - 0.5).abs() < 1e-9 {
        floor + floor % 2
    } else if past > 0.5 {
        floor + 1
    } else {
        floor
    }
}

// The recurring cron for a period: `*/m` under an hour, else the given minute (0 and 30 moved seven later) every h hours.
// PROCESS: `NO_POLLING.periodic_reports`
#[must_use]
pub fn cron_for(period: u64, minute: u64) -> String {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a period in seconds, far below f64's exact range"
    )]
    let mins = round_even(period as f64 / 60.0).max(1);
    if mins < 60 {
        let m = [1, 2, 3, 4, 5, 6, 10, 12, 15, 20, 30]
            .into_iter()
            .filter(|d| *d <= mins)
            .min_by_key(|d| mins - d)
            .unwrap_or(1);
        return format!("*/{m} * * * *");
    }
    let minute = if minute == 0 || minute == 30 {
        minute + 7
    } else {
        minute
    };
    #[expect(
        clippy::cast_precision_loss,
        reason = "minutes, far below f64's exact range"
    )]
    let hours = round_even(mins as f64 / 60.0).max(1);
    if hours == 1 {
        format!("{minute} * * * *")
    } else {
        format!("{minute} */{} * * *", hours.min(23))
    }
}

#[cfg(test)]
mod tests;
