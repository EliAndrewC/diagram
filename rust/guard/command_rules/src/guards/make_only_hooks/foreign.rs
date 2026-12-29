// A Perl, Ruby or Node program rewritten in Python's spelling, so that the one reader of a path joined from pieces
// (`karo_tree_walk::tree::program::joins`) reads theirs too: without it `perl -e '$G = "rust/guard/"; open(F, ">", $G . "a.rs")'` names
// no guard file in any one of its literals. The text made is read for its paths and never run.
//
// Read: Perl's `.` and `"$G/x"`, Ruby's `"#{G}/x"`, Node's `${G}/x` in backquotes, `+`, and the calls that join a path (`JOINS`). Not
// read: `q()` and `qq()`, `sprintf`, a list joined by its method, and Perl's `open` without parentheses where a piece is computed.
// PROCESS: GUARD_EDIT_STATES_REASON.shell_route

// The calls that join a path, each read as `join(`. CONVENTION: the languages' own names.
const JOINS: [&str; 4] = ["path.join(", "path.resolve(", "File.join(", "catfile("];
// The calls that write a file they are handed, each read as `copyfile(`, a writer `joins` knows. CONVENTION: the languages' own names.
const WRITERS: [&str; 13] = [
    "writeFileSync(",
    "writeFile(",
    "appendFileSync(",
    "appendFile(",
    "createWriteStream(",
    "copyFileSync(",
    "renameSync(",
    "File.write(",
    "IO.write(",
    "FileUtils.cp(",
    "FileUtils.mv(",
    "copy(",
    "rename(",
];
// The calls that write only where their statement holds a write mode.
const OPENS: [&str; 3] = ["File.open(", "openSync(", "open("];
const MODES: [&str; 7] = ["w", "a", "wb", "ab", "w+", "a+", "r+"];
// The words before a name being bound, which Python has none of.
pub(super) const DECLARES: [&str; 6] = ["my", "our", "local", "const", "let", "var"];

pub(super) fn word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

// The program of `lang` (`perl`, `ruby` or `node`) in Python's spelling. A block's braces end a statement, as its lines do.
pub(super) fn python(lang: &str, body: &str) -> String {
    let (perl, node) = (lang == "perl", lang == "node");
    let (mut out, mut at) = (String::with_capacity(body.len()), 0);
    while let Some(c) = body[at..].chars().next() {
        let rest = &body[at..];
        let comment = if node {
            rest.starts_with("//")
        } else {
            c == '#' && !out.ends_with(|b: char| !b.is_whitespace())
        };
        if comment {
            at += rest.find('\n').unwrap_or(rest.len());
        } else if matches!(c, '\'' | '"') || (node && c == '`') {
            let text = quoted(&rest[1..], c);
            out.push_str(&string(lang, c, text));
            at = (at + text.len() + 2).min(body.len());
        } else if word(c) {
            let (read, len) = named(rest);
            out.push_str(read);
            at += len;
        } else {
            match c {
                '$' if perl => {}
                '.' if perl => out.push('+'),
                '{' | '}' => out.push(';'),
                '#' => out.push(' '),
                _ => out.push(c),
            }
            at += c.len_utf8();
        }
    }
    out
}

// What the word a text starts with is read as, and how much of the text it takes.
fn named(rest: &str) -> (&str, usize) {
    let call = |calls: &[&'static str]| calls.iter().find(|c| rest.starts_with(**c)).copied();
    if let Some(join) = call(&JOINS) {
        return ("join(", join.len());
    }
    if let Some(writer) = call(&WRITERS).or_else(|| call(&OPENS).filter(|_| write_mode(rest))) {
        return ("copyfile(", writer.len());
    }
    let len = rest.find(|c| !word(c)).unwrap_or(rest.len());
    if DECLARES.contains(&&rest[..len]) {
        return ("", rest.len() - rest[len..].trim_start().len());
    }
    (&rest[..len], len)
}

// Whether the statement a text starts with holds a write mode: Perl's `>`, or a mode's letters as a string.
fn write_mode(rest: &str) -> bool {
    let statement = rest.split([';', '\n']).next().unwrap_or(rest);
    let spelled = |q: char| {
        statement
            .split(q)
            .skip(1)
            .step_by(2)
            .any(|s| MODES.contains(&s))
    };
    statement.contains('>') || spelled('\'') || spelled('"')
}

// The text of a string, up to the quote that closes it.
fn quoted(rest: &str, quote: char) -> &str {
    let mut escaped = false;
    let end = rest.find(|c| {
        let closes = c == quote && !escaped;
        escaped = c == '\\' && !escaped;
        closes
    });
    &rest[..end.unwrap_or(rest.len())]
}

// A string as Python spells it: an f-string where it holds a name, and a name nothing binds where it is no path. Perl's
// write mode in front of a path (`">$G/x"`) is dropped.
fn string(lang: &str, quote: char, text: &str) -> String {
    let path = text.trim_start_matches(['>', ' ']);
    let text = if lang == "perl" && text.starts_with('>') && !path.is_empty() {
        path
    } else {
        text
    };
    let opens = match (lang, quote) {
        ("perl", '"') => "$",
        ("ruby", '"') => "#{",
        ("node", '`') => "${",
        _ => "",
    };
    let (mut out, mut rest, mut prefix) = (String::new(), text, "");
    while let Some((before, after)) = rest.split_once(opens).filter(|_| !opens.is_empty()) {
        let (name, left) = if lang == "perl" {
            variable(after)
        } else {
            after.split_once('}').unwrap_or((after, ""))
        };
        let plain = name.chars().all(word) && !name.is_empty();
        out.push_str(&format!("{before}{{{}}}", if plain { name } else { "_" }));
        (rest, prefix) = (left, "f");
    }
    out.push_str(rest);
    if out.contains(|c: char| c.is_whitespace() || matches!(c, '\'' | '"' | '\\')) {
        return "_".to_owned();
    }
    format!("{prefix}'{out}'")
}

// The variable a Perl string holds after its `$`, and the text left: `name`, `{name}`, or an element (`h{x}`, `h->[0]`), which is no
// name this reads.
pub(super) fn variable(after: &str) -> (&str, &str) {
    if let Some(braced) = after.strip_prefix('{').and_then(|a| a.split_once('}')) {
        return braced;
    }
    let (name, left) = after.split_at(after.find(|c| !word(c)).unwrap_or(after.len()));
    let element = left.strip_prefix("->").unwrap_or(left);
    match element.chars().next().filter(|c| matches!(c, '[' | '{')) {
        Some(open) => {
            let close = if open == '[' { ']' } else { '}' };
            ("", element.split_once(close).map_or("", |(_, l)| l))
        }
        None => (name, left),
    }
}

#[cfg(test)]
mod tests;
