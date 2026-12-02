//! THE TEXT THE COMMIT PATTERN READS (451 T531): the command with each heredoc body blanked whose reader is KNOWN not to run it, every
//! other body kept, so a `git commit` only in a body that runs is still held as a commit, failing closed (451 T530's
//! `a_commit_in_a_heredoc_body_or_spelled_in_quotes_is_held`). WHY: T530 held a commit that was only a heredoc's TEXT - a note `cat`
//! writes to a file, a commit's `-F -` message - while a gate ran and the tree had moved, a false refusal; round 2 of its plan review
//! ruled a strip of every body but a shell's unbounded, since a body is run by a shell reading it, a pipe, a substitution, a wrapper,
//! an interpreter or a script a later segment runs.
//!
//! THE METHOD, a closed allowlist, anything outside it kept as at HEAD (the whole command unstripped):
//! - every heredoc parses as bash reads one: `<<`, `<<-`, a word delimiter bare, quoted or `\`-escaped, the body to the first line
//!   that is the delimiter exactly (tabs stripped for `<<-`); a `<<` the parse cannot read, or a second opener on one line, strips
//!   nothing;
//! - each opener stands outside quotes: the text before it, bodies removed, holds an even count of each quote and no backslash;
//! - the command less its bodies and terminators holds no substitution (`$(`, a backtick, `<(`, `>(`) and no variable (`$` then a
//!   name or `{`), and every segment of it (cut at `;`, `&`, `|`, a newline, a parenthesis or a brace) opens with a command of
//!   [`QUIET`] - none of which runs a file or its input - git only with a read or commit subcommand ([`GIT_SUBS`]) and no `-c` or
//!   `--config`: so no later segment runs what a `cat` wrote, by its name, a glob, a variable or an implicit file; `make`, which runs
//!   the repository's recipes, is quiet only beside a `cat` whose file is DATA ([`DATA`], never a program a recipe runs, as a `.rs`
//!   under `make rust-test` or a script is) and named nowhere else in the command; a `>&` redirect is no separator;
//! - a body is blanked only where its reader is `cat` alone, its output one plain file (no `$`, glob, `&`, `/dev/`, `/proc/`, `.git`
//!   or `hooks`), or a `git commit` reading its message from `-F -` or `--file=-`; neither fed from nor into a pipe; and an unquoted
//!   delimiter's body holds no `$(` or backtick, which the shell runs as it expands the body.
//! - (467 T25) before all of it, a variable the command surely holds as a literal ([`literals`]: `S=/tmp/x; cat > $S/f`) is read
//!   as that literal outside the bodies, so the rules above judge the path it names; a segment that only assigns such variables is
//!   quiet. Any other variable stays one, and the command is held.
//!
//! Re-measured 2026-12-02 (467 T25) over the `-diagram*` transcripts of the last twelve days, 5,136 unique commands holding `<<`
//! and a commit match: 18 held whose only commit was in a body and whose `cat` wrote to a variable's path. Each is now read through
//! its variable; 2 are freed (with `cut` and `rm` added to [`QUIET`], neither running a file it is handed) and 16 stay held for
//! what else they run - `python3` on the file written or another, `chmod`, `sed`, `export`, a `for` loop, `df`, `git clone` - 14
//! freed before, 16 after, none whose body runs.
//!
//! Measured 2026-11-27 over the `-diagram*` transcripts of the last four days (`t531-scan.py`, each unique Bash command holding
//! `<<`, and `t531-rule.py`, this method in Python over them): 23,311 commands, 153 whose only commit match was in a body; the
//! method frees 4 (a `cat` note or plan append, then `make` or nothing) and holds 149 - every `python3 -` body (about 80), and each
//! `cat` whose command also runs an interpreter (`python3 -c` reading the file it wrote, about 30), names a variable (`cat > $S/f`,
//! 18) or a program `make` runs (`cat >> tests.rs` then `make rust-test`). Those are held as at HEAD: telling a Python program that
//! only reads the file from one that runs it is the unbounded class round 2 ruled out.

/// The commands a segment may open with: none runs a file it is handed, its input, or a program its options name.
const QUIET: [&str; 14] = [
    "cat", "cd", "mkdir", "echo", "printf", "wc", "ls", "head", "tail", "grep", "true", "git",
    "cut", "rm",
];

/// The extensions of a file no recipe runs: records, notes and data (a GUESS knob, from the measured shapes' targets).
const DATA: [&str; 8] = [
    ".md", ".json", ".jsonl", ".txt", ".tsv", ".csv", ".html", ".log",
];

/// The git subcommands a segment may run: reads, and the commit and add the pattern judges as commits wherever they stand.
const GIT_SUBS: [&str; 7] = [
    "status",
    "diff",
    "log",
    "show",
    "add",
    "commit",
    "rev-parse",
];

/// One heredoc as the shell reads it: where its opener's `<<` and its delimiter end, its opener line's end, its body and its
/// terminator line's end.
struct Doc {
    at: usize,
    delim_end: usize,
    line_end: usize,
    body: (usize, usize),
    term_end: usize,
    quoted: bool,
}

/// `cmd` with each inert heredoc body blanked, each variable [`literals`] knows read as its value; `cmd` itself where any part of
/// the method does not hold.
pub(super) fn text_read(cmd: &str) -> String {
    let Some(docs) = parse(cmd) else {
        return cmd.to_owned();
    };
    let known = expand(cmd, &docs);
    if known == cmd {
        return blank(cmd, &docs);
    }
    // the bodies and terminators are copied whole and a value holds no `<`, quote or backslash, so the expanded command parses to
    // the same heredocs; were it not to parse, no heredoc is blanked and `cmd` is returned
    let out = blank(&known, &parse(&known).unwrap_or_default());
    if out == known {
        cmd.to_owned()
    } else {
        out
    }
}

/// `cmd`, parsed into `docs`, with each inert body blanked; `cmd` itself where the method does not hold.
fn blank(cmd: &str, docs: &[Doc]) -> String {
    let rest = outside(cmd, docs);
    let Some(make) = quiet(&rest).filter(|_| !docs.is_empty()) else {
        return cmd.to_owned();
    };
    let mut out = String::new();
    let mut pos = 0;
    for d in docs
        .iter()
        .filter(|d| inert(cmd, d, make.then(|| unassigned(&rest)).as_deref()))
    {
        out.push_str(&cmd[pos..d.body.0]);
        pos = d.body.1;
    }
    out.push_str(&cmd[pos..]);
    out
}

/// Every heredoc of `cmd` in order, None where one cannot be read as the shell reads it or stands inside quotes.
fn parse(cmd: &str) -> Option<Vec<Doc>> {
    let b = cmd.as_bytes();
    let mut docs: Vec<Doc> = Vec::new();
    let mut from = 0;
    while let Some(off) = cmd[from..].find("<<") {
        let at = from + off;
        // a here-string; a `<` before the `<<` cannot be, since each search starts at a line's end
        if b.get(at + 2) == Some(&b'<') {
            return None;
        }
        let mut i = at + 2;
        let dash = b.get(i) == Some(&b'-');
        i += usize::from(dash);
        while matches!(b.get(i), Some(b' ' | b'\t')) {
            i += 1;
        }
        let open = b
            .get(i)
            .copied()
            .filter(|c| matches!(c, b'\'' | b'"' | b'\\'));
        i += usize::from(open.is_some());
        let start = i;
        while b
            .get(i)
            .is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_')
        {
            i += 1;
        }
        let delim = &cmd[start..i];
        if delim.is_empty() {
            return None;
        }
        if let Some(q @ (b'\'' | b'"')) = open {
            if b.get(i) != Some(&q) {
                return None;
            }
            i += 1;
        }
        let line_end = i + cmd[i..].find('\n')?;
        if cmd[i..line_end].contains("<<") || !balanced(&prefix(cmd, &docs, at)) {
            return None;
        }
        let body0 = line_end + 1;
        let mut k = body0;
        let (body1, term_end) = loop {
            let end = cmd[k..].find('\n').map_or(cmd.len(), |e| k + e);
            let line = &cmd[k..end];
            let line = if dash {
                line.trim_start_matches('\t')
            } else {
                line
            };
            if line == delim {
                break (k, end);
            }
            if end >= cmd.len() {
                return None;
            }
            k = end + 1;
        };
        docs.push(Doc {
            at,
            delim_end: i,
            line_end,
            body: (body0, body1),
            term_end,
            quoted: open.is_some(),
        });
        from = term_end;
    }
    Some(docs)
}

/// `cmd` up to `at`, the bodies and terminators of `docs` before it removed.
fn prefix(cmd: &str, docs: &[Doc], at: usize) -> String {
    outside(&cmd[..at], docs)
}

/// `text` with every body and terminator line of `docs` removed (each lies wholly before `text`'s end or past it).
fn outside(text: &str, docs: &[Doc]) -> String {
    let mut out = String::new();
    let mut pos = 0;
    for d in docs.iter().filter(|d| d.term_end <= text.len()) {
        out.push_str(&text[pos..d.body.0]);
        pos = d.term_end;
    }
    out.push_str(&text[pos..]);
    out
}

/// Whether the text before an opener leaves it outside quotes: an even count of each quote, and no backslash to escape one.
fn balanced(before: &str) -> bool {
    !before.contains('\\')
        && before.matches('\'').count() % 2 == 0
        && before.matches('"').count() % 2 == 0
}

/// Whether the command less its bodies runs nothing a body could be - no substitution, no variable, each segment a [`QUIET`] one
/// or `make` - and, where it is, whether a segment is `make`; None where it is not.
fn quiet(text: &str) -> Option<bool> {
    let b = text.as_bytes();
    let variable = b.windows(2).any(|w| {
        w[0] == b'$' && (w[1].is_ascii_alphabetic() || matches!(w[1], b'_' | b'{' | b'('))
    });
    if variable || ["`", "<(", ">("].iter().any(|s| text.contains(s)) {
        return None;
    }
    let mut make = false;
    // `2>&1` duplicates a stream: no separator, so its `&` is not cut at
    let text = text.replace(">&", "> ");
    text.split(['\n', ';', '&', '|', '(', ')', '{', '}'])
        .map(str::split_whitespace)
        .all(|mut words| match words.next() {
            None => true,
            Some("git") => git_quiet(words),
            Some("make") => {
                make = true;
                true
            }
            Some(head) => QUIET.contains(&head) || assigns(head) && words.all(assigns),
        })
        .then_some(make)
}

/// Whether a git segment's words, past `git`, name a [`GIT_SUBS`] subcommand, past `-C <dir>`, and no config of its own.
fn git_quiet<'a>(mut words: impl Iterator<Item = &'a str>) -> bool {
    while let Some(w) = words.next() {
        match w {
            "-C" => {
                words.next();
            }
            _ if w.starts_with('-') => return false,
            sub => {
                let rest: Vec<&str> = words.collect();
                return GIT_SUBS.contains(&sub)
                    && !rest
                        .iter()
                        .any(|w| *w == "-c" || w.starts_with("--config") || w.contains('!'));
            }
        }
    }
    false
}

/// Whether a heredoc's reader is known not to run its body: `cat` to one plain file, or a commit's `-F -` message. `made` is the
/// command less its bodies where it runs `make`, whose `cat` must write a [`DATA`] file named nowhere else in it.
fn inert(cmd: &str, d: &Doc, made: Option<&str>) -> bool {
    let body = &cmd[d.body.0..d.body.1];
    if !d.quoted && (body.contains("$(") || body.contains('`')) {
        return false;
    }
    let line = &cmd[cmd[..d.at].rfind('\n').map_or(0, |n| n + 1)..d.at];
    let cut = line.rfind([';', '&', '|']).map_or(0, |n| n + 1);
    if line[..cut].ends_with('|') && !line[..cut].ends_with("||") {
        return false;
    }
    let rest = &cmd[d.delim_end..d.line_end];
    let rest_cut = rest.find([';', '&', '|']).unwrap_or(rest.len());
    if rest[rest_cut..].starts_with('|') && !rest[rest_cut..].starts_with("||") {
        return false;
    }
    let words: Vec<&str> = line[cut..]
        .split_whitespace()
        .chain(rest[..rest_cut].split_whitespace())
        .collect();
    match words.first() {
        Some(&"cat") => cat_to_file(&words[1..]).is_some_and(|file| {
            made.is_none_or(|rest| {
                let name = file.rsplit('/').next().unwrap_or(file);
                DATA.iter().any(|x| name.ends_with(x)) && rest.matches(name).count() == 1
            })
        }),
        Some(&"git") => {
            words.contains(&"commit")
                && (words
                    .windows(2)
                    .any(|w| w == ["-F", "-"] || w == ["--file", "-"])
                    || words.iter().any(|w| *w == "-F-" || *w == "--file=-"))
        }
        _ => false,
    }
}

/// The plain file `cat`'s words, past its name, redirect its output to, None where they are anything else.
fn cat_to_file<'a>(words: &[&'a str]) -> Option<&'a str> {
    let target = match words {
        [">" | ">>", file] => *file,
        [joined] => joined
            .strip_prefix(">>")
            .or_else(|| joined.strip_prefix('>'))
            .filter(|f| !f.is_empty())?,
        _ => return None,
    };
    (!target.contains(['$', '*', '?', '[', '&', '`', '\'', '"'])
        && !["/dev/", "/proc/"].iter().any(|p| target.starts_with(p))
        && !target.contains(".git")
        && !target.contains("hooks"))
    .then_some(target)
}

/// Whether a word assigns a shell variable a value that runs nothing, its name one [`plain`] admits (467 T25).
fn assigns(word: &str) -> bool {
    word.split_once('=')
        .is_some_and(|(name, value)| plain(name) && !value.contains(['$', '`', '~', '(', ')']))
}

/// Whether a variable's name is one no program the method lets through reads: an identifier of one character or holding a
/// lowercase letter, never an environment name such as `PATH` (which finds `cat` itself) or `GIT_PAGER` (a program git runs).
fn plain(name: &str) -> bool {
    let b = name.as_bytes();
    b.first()
        .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
        && b.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'_')
        && (b.len() == 1 || b.iter().any(u8::is_ascii_lowercase))
}

/// `text` less every segment that only assigns variables, so the file a `cat` wrote is not counted as named again in the
/// assignment that gave its path.
fn unassigned(text: &str) -> String {
    text.split(['\n', ';', '&', '|', '(', ')', '{', '}'])
        .filter(|seg| {
            let mut words = seg.split_whitespace().peekable();
            words.peek().is_none() || !words.all(assigns)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `cmd` with each variable [`literals`] knows replaced by its value outside the heredoc bodies, which are copied whole.
fn expand(cmd: &str, docs: &[Doc]) -> String {
    let known = literals(&outside(cmd, docs));
    if known.is_empty() {
        return cmd.to_owned();
    }
    let mut out = String::new();
    let mut pos = 0;
    for d in docs {
        out.push_str(&substitute(&cmd[pos..d.body.0], &known));
        out.push_str(&cmd[d.body.0..d.term_end]);
        pos = d.term_end;
    }
    out.push_str(&substitute(&cmd[pos..], &known));
    out
}

/// One segment of a command less its bodies: its span, the separators either side of it and its depth in parentheses and braces.
struct Seg {
    start: usize,
    end: usize,
    before: &'static str,
    after: &'static str,
    depth: i32,
}

/// The segments of `text`, cut at each separator outside quotes (`;`, a newline, `&&`, `||`, `|`, `&` but in `>&`, a parenthesis
/// or a brace); a `${...}`, a quoted or escaped character and a newline that only continues an `&&`, `||` or `|` cut nothing.
fn segments(text: &str) -> Vec<Seg> {
    let b = text.as_bytes();
    let mut segs = Vec::new();
    let (mut start, mut before, mut depth, mut quote) = (0, "", 0, None);
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if let Some(q) = quote {
            if c == q {
                quote = None;
            } else if c == b'\\' && q == b'"' {
                i += 1;
            }
            i += 1;
            continue;
        }
        let next = b.get(i + 1).copied();
        let (sep, width, inward): (&'static str, usize, i32) = match c {
            b'\\' => {
                i += 2;
                continue;
            }
            b'\'' | b'"' => {
                quote = Some(c);
                i += 1;
                continue;
            }
            b'$' if next == Some(b'{') => {
                i = text[i..].find('}').map_or(b.len(), |e| i + e + 1);
                continue;
            }
            b';' => (";", 1, 0),
            // a newline after `&&`, `||` or `|` (blanks or a comment between) only carries the command on: no new start
            b'\n'
                if matches!(before, "&&" | "||" | "|")
                    && text[start..i].trim_start().split('#').next() == Some("") =>
            {
                i += 1;
                continue;
            }
            b'\n' => ("\n", 1, 0),
            b'&' if i > 0 && matches!(b[i - 1], b'>' | b'<') => {
                i += 1;
                continue;
            }
            b'&' if next == Some(b'&') => ("&&", 2, 0),
            b'&' => ("&", 1, 0),
            b'|' if next == Some(b'|') => ("||", 2, 0),
            b'|' => ("|", 1, 0),
            b'(' | b'{' => ("(", 1, 1),
            b')' | b'}' => (")", 1, -1),
            _ => {
                i += 1;
                continue;
            }
        };
        segs.push(Seg {
            start,
            end: i,
            before,
            after: sep,
            depth,
        });
        depth += inward;
        before = sep;
        i += width;
        start = i;
    }
    segs.push(Seg {
        start,
        end: b.len(),
        before,
        after: "",
        depth,
    });
    segs
}

/// The variables `text` (a command less its bodies) surely holds as a literal from where it assigns them on: each assigned once,
/// in a segment of assignments alone outside any parenthesis or brace that runs whenever what follows it does (opening the command
/// or after `;` or a newline, and not into a pipe or the background), to a value of plain characters (a variable known before it
/// read as its value), its name [`plain`], read nowhere before and named as a word nowhere else (`for S`, `read S`, a second
/// `S=`). Anything else stays a variable, which the method holds (fail closed, 451 T530).
fn literals(text: &str) -> Vec<(String, String)> {
    let mut known: Vec<(String, String)> = Vec::new();
    if text.contains("$(") || text.contains('`') {
        return known;
    }
    let tokens: Vec<&str> = text
        .split(|c: char| c.is_whitespace() || ";&|()".contains(c))
        .collect();
    for seg in segments(text) {
        let sure = seg.depth == 0
            && matches!(seg.before, "" | ";" | "\n")
            && matches!(seg.after, "" | ";" | "\n" | "&&" | "||");
        let words: Vec<&str> = text[seg.start..seg.end].split_whitespace().collect();
        if !sure
            || words.is_empty()
            || !words
                .iter()
                .all(|w| w.split_once('=').is_some_and(|(n, _)| plain(n)))
        {
            continue;
        }
        for word in words {
            let (name, raw) = word.split_once('=').unwrap_or((word, ""));
            let named = |t: &&str| {
                *t == name
                    || [format!("{name}="), format!("{name}+="), format!("{name}[")]
                        .iter()
                        .any(|p| t.starts_with(p.as_str()))
            };
            let value = ['"', '\'']
                .iter()
                .find_map(|q| raw.strip_prefix(*q).and_then(|v| v.strip_suffix(*q)))
                .unwrap_or(raw);
            let value = substitute(value, &known);
            let literal = !value.is_empty()
                && value
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"_./+:,@%-".contains(&c));
            if literal
                && tokens.iter().filter(|t| named(t)).count() == 1
                && !reads(&text[..seg.start], name)
            {
                known.push((name.to_owned(), value));
            }
        }
    }
    known
}

/// Whether `text` reads the variable `name` (`$name`, or `${name` in any form).
fn reads(text: &str, name: &str) -> bool {
    text.match_indices('$').any(|(i, _)| {
        let rest = &text[i + 1..];
        rest.strip_prefix('{')
            .unwrap_or(rest)
            .strip_prefix(name)
            .is_some_and(|after| {
                !after.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
            })
    })
}

/// `text` with each `$name` and `${name}` of a `known` variable replaced by its value; an escaped `\$` and every other form
/// (`${name:-x}`) kept.
fn substitute(text: &str, known: &[(String, String)]) -> String {
    let mut out = String::new();
    let mut pos = 0;
    for (i, _) in text.match_indices('$') {
        if i < pos || text[..i].ends_with('\\') {
            continue;
        }
        let rest = &text[i + 1..];
        let (inner, braced) = rest.strip_prefix('{').map_or((rest, false), |r| (r, true));
        let len = inner
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(inner.len());
        let name = &inner[..len];
        if braced && !inner[len..].starts_with('}') {
            continue;
        }
        if let Some((_, value)) = known.iter().find(|(n, _)| n == name) {
            out.push_str(&text[pos..i]);
            out.push_str(value);
            pos = i + 1 + usize::from(braced) * 2 + len;
        }
    }
    out.push_str(&text[pos..]);
    out
}
