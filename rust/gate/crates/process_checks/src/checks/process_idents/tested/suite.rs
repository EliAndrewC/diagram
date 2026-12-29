// A guard suite's cases, as `tested_behaviors_stated` reads them. The suites count a pass in many words, so those words are read from
// the suite itself: a suite read only for the usual `check "<label>" ok` form would show few cases or none, and the rule would hold it
// to nothing. An asserting helper is `ok`, and each function of the suite whose body counts a pass (`pass=$((pass+1))`, a bare `ok`) or
// hands its own argument on as another helper's label (`ok "$1"`). A case is
// - a call of a helper, one a line (a `case` line's two arms are one case), by its first argument where that is one quoted string,
//   else by all its arguments;
// - a pass counted in place, by the words the line prints for it (`ok <label>`, else `FAIL: <label>`), else by the line;
// - a line in the form `check "<label>" <outcome>`, its helper the suite's own or a sourced one's.
// A helper's own body is no case, its callers are; a `case_<nn>` function is a part of the suite, its lines read as any others.
//
// A case's words are its section's heading and comments. Several suites have cases under no heading: such a case's words are the `#`
// comment lines directly above it.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::Listed;

fn built(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// A case line whose outcome is named: an optional environment, its check function, the quoted label and the outcome it expects.
static CASE: LazyLock<Regex> = LazyLock::new(|| {
    built(
        r#"^\s*(?:[A-Z_][A-Z0-9_]*=\S+\s+)*([a-z_]+)\s+"((?:[^"\\]|\\.)*)"\s+(ok|blocked|yes|no|pass|passes|refused)\b"#,
    )
});

// A section heading: `echo "<n>. ..."`, or the comment `# --- ...`.
static SECTION: LazyLock<Regex> =
    LazyLock::new(|| built(r#"^\s*(?:echo\s+"(\d+\.\s[^"]*)"|#\s-{3}\s*(.*))"#));

// A function's opening line: its indent and its name.
static FUNCTION: LazyLock<Regex> = LazyLock::new(|| built(r"^(\s*)(\w+)\(\)\s*\{"));

// A word standing where a command does.
static COMMAND: LazyLock<Regex> = LazyLock::new(|| {
    built(
        r"(?:^|&&|\|\||;|\{|\)|\b(?:do|then|else)\b)\s*(?:(?:do|then|else|if|!|\{)\s+)*(?:[A-Z_][A-Z0-9_]*=\S+\s+)*([A-Za-z_]\w*)(?=\s|;|$)",
    )
});

// A pass counted.
static COUNTED: LazyLock<Regex> =
    LazyLock::new(|| built(r"\b(?:pass|PASS)=\$\(\((?:pass|PASS) ?\+ ?1\)\)"));

// A label handing on the helper's own argument.
static HANDED_ON: LazyLock<Regex> = LazyLock::new(|| built(r#"^"[^"]*\$\{?\d"#));

// One quoted string opening the arguments.
static QUOTED: LazyLock<Regex> = LazyLock::new(|| built(r#"^(?:"((?:[^"\\]|\\.)+)"|'([^']+)')"#));

// The words a line prints for the pass it counts, and for the failure it tells of.
static SAID_OK: LazyLock<Regex> =
    LazyLock::new(|| built(r#"\becho\s+"\s*ok\s+((?:[^"\\]|\\.)+)""#));
static SAID_FAIL: LazyLock<Regex> =
    LazyLock::new(|| built(r#"(?:\b(?:bad|no)\s+"|\becho\s+"\s*FAIL:?\s*)((?:[^"\\]|\\.)+)""#));

// The first group `re` captured of `text`.
fn group(re: &Regex, text: &str) -> Option<String> {
    let c = re.captures(text).ok()??;
    let found = c.iter().skip(1).flatten().next()?;
    Some(found.as_str().to_owned())
}

// Whether `line` counts a pass.
fn counted(line: &str) -> bool {
    line.contains("=$((") && COUNTED.is_match(line).unwrap_or(false)
}

// The arguments of each call of one of `helpers` on `line`; none for an assignment spelled as awk's (`ok = 0`). A line that holds no
// helper's name calls none, and is not asked of the pattern.
fn calls<'a>(line: &'a str, helpers: &BTreeSet<String>) -> Vec<&'a str> {
    if !helpers.iter().any(|h| line.contains(h.as_str())) {
        return Vec::new();
    }
    COMMAND
        .captures_iter(line)
        .map_while(Result::ok)
        .filter_map(|c| c.get(1))
        .filter(|m| helpers.contains(m.as_str()))
        .map(|m| line[m.end()..].trim_start())
        .filter(|rest| !rest.starts_with('='))
        .collect()
}

// Whether a call's `rest` of the line gives it no argument.
fn bare(rest: &str) -> bool {
    rest.is_empty() || rest.starts_with(['|', ';', '&', '}'])
}

// Each function of the suite but its `case_` parts: its name and its lines, the first and the last.
fn functions(lines: &[&str]) -> Vec<(String, usize, usize)> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let from = at;
        at += 1;
        let Ok(Some(c)) = FUNCTION.captures(lines[from]) else {
            continue;
        };
        if c[2].starts_with("case_") {
            continue;
        }
        let code = lines[from].split(" #").next().unwrap_or_default();
        let one_line = [code, lines[from]]
            .iter()
            .any(|l| l.trim_end().ends_with('}'));
        let close = format!("{}}}", &c[1]);
        let to = if one_line {
            from
        } else {
            (at..lines.len())
                .find(|n| lines[*n].starts_with(&close))
                .unwrap_or(from)
        };
        out.push((c[2].to_owned(), from, to));
        at = to + 1;
    }
    out
}

// The suite's asserting helpers, a helper found through another taken too.
fn helpers(lines: &[&str], functions: &[(String, usize, usize)]) -> BTreeSet<String> {
    let mut found = BTreeSet::from(["ok".to_owned()]);
    loop {
        let before = found.len();
        for (name, from, to) in functions {
            let asserts = (*from..=*to).any(|n| {
                counted(lines[n])
                    || calls(lines[n], &found)
                        .iter()
                        .any(|rest| bare(rest) || HANDED_ON.is_match(rest).unwrap_or(false))
            });
            if asserts {
                found.insert(name.clone());
            }
        }
        if found.len() == before {
            return found;
        }
    }
}

// The label of the case `line` asserts; none where it asserts none.
fn case(line: &str, helpers: &BTreeSet<String>) -> Option<String> {
    if let Ok(Some(c)) = CASE.captures(line) {
        return (&c[1] != "echo").then(|| c[2].to_owned());
    }
    let call = calls(line, helpers).first().copied();
    if let Some(rest) = call.filter(|rest| !bare(rest)) {
        return Some(group(&QUOTED, rest).unwrap_or_else(|| rest.to_owned()));
    }
    (call.is_some() || counted(line)).then(|| {
        group(&SAID_OK, line)
            .or_else(|| group(&SAID_FAIL, line))
            .unwrap_or_else(|| line.trim().to_owned())
    })
}

// A case whose section is still open: its name, the comments directly above it and its line.
type Open<'a> = (String, Vec<String>, &'a str);

// A guard suite's cases, each with its section's heading and that section's comments, or under no heading the comment run
// directly above it; the header above the first section is no case's but where it stands directly above one.
pub(super) fn cases(rel: &str, text: &str, out: &mut Vec<Listed>) {
    let lines: Vec<&str> = text.lines().collect();
    let functions = functions(&lines);
    let helpers = helpers(&lines, &functions);
    let mut section: Option<String> = None;
    let mut open: Vec<Open> = Vec::new();
    let mut above: Vec<String> = Vec::new();
    let close = |section: &Option<String>, open: &mut Vec<Open>, out: &mut Vec<Listed>| {
        for (name, own, line) in open.drain(..) {
            let words: Vec<String> = section.iter().cloned().chain(own).collect();
            out.push(Listed::new(rel, name, words.join("\n"), &[line]));
        }
    };
    for (at, line) in lines.iter().enumerate() {
        if let Some(heading) = group(&SECTION, line) {
            close(&section, &mut open, out);
            section = Some(heading);
            above.clear();
        } else if let Some(said) = line.trim_start().strip_prefix('#') {
            // under a heading the section holds the comment; under none, the case below it does
            if let Some(s) = section.as_mut() {
                s.push('\n');
                s.push_str(said.trim());
            } else {
                above.push(said.trim().to_owned());
            }
        } else {
            let directly = std::mem::take(&mut above);
            if !functions
                .iter()
                .any(|(name, from, to)| helpers.contains(name) && (*from..=*to).contains(&at))
            {
                open.extend(case(line, &helpers).map(|name| (name, directly, *line)));
            }
        }
    }
    close(&section, &mut open, out);
}
