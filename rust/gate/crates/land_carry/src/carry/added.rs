// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped
// A conflict in a file that no rule of its own takes, resolved hunk by hunk. A hunk with base lines is one both sides changed: it stops,
// prose as code, since a merge by words once lost an edit (S1587). In a hunk with none, each side added whole lines at one place: where
// one side's lines hold the other's, the fuller side is taken ([`held`]), else both sides' blocks are kept, the clone's first, where the
// file's kind says what a block is:
//
// - a Makefile: each side's lines open at a block's first line (not a recipe's tab-indented one) and hold a target's line, and no
//   target is added by both. Ours, one blank line, theirs, with the blank line a side ended with kept at the end;
// - a Markdown file: each side's lines are list lines with their continuation lines, kept as a tasks.md's are ([`super::both`]): a
//   bullet of theirs that ours holds whole is not doubled, and one bullet with different lines under it on each side stops. Rows of a
//   table that lists code (each opening with a name in backquotes, no name on both sides) are kept from both too ([`rows`]);
// - an audit page, `docs/process/audits/`: whole paragraphs or sections too, each a dated finding that stands alone ([`findings`]).
//
// ONE HUNK WITH BASE LINES IS NO STOP: a Makefile's list of variable names (`FREE_TEXT`), where each side only added names. Their order
// says nothing, so the names of both are kept ([`names`]).
//
// In any file but a Markdown one, lines that each only name a rule, as a comment above a test or an item does, are kept from both
// sides, each once ([`rule_lines`]): what such a line says does not turn on its place among the others.
//
// Anything else both added at one place - two functions of a Rust source, two paragraphs - stops, since their order can matter.

use super::words::Prose;
use super::{both, Kind};

// The names of the targets `side` defines.
fn targets(side: &str) -> Vec<&str> {
    side.lines()
        .filter(|l| !l.starts_with(['\t', '#', '.', ' ']))
        .filter_map(|l| l.split_once(':'))
        .map(|(name, _)| name.trim())
        .collect()
}

// Two blocks of Makefile targets added at one place, kept both - or why not.
fn make_blocks(ours: &str, theirs: &str) -> Result<String, String> {
    let (mine, yours) = (targets(ours), targets(theirs));
    let opens = |side: &str| side.trim_start_matches('\n').starts_with('\t');
    if mine.is_empty() || yours.is_empty() || opens(ours) || opens(theirs) {
        return Err(
            "both sides added lines at one place, not each a target's whole block".to_owned(),
        );
    }
    if let Some(twice) = yours.iter().find(|name| mine.contains(name)) {
        return Err(format!("both sides added the target `{twice}`"));
    }
    let end = if ours.ends_with("\n\n") || theirs.ends_with("\n\n") {
        "\n\n"
    } else {
        "\n"
    };
    Ok(format!(
        "{}\n\n{}{end}",
        ours.trim_end_matches('\n'),
        theirs.trim_end_matches('\n')
    ))
}

// One hunk both sides only added to.
fn blocks(ours: &str, theirs: &str, kind: Prose) -> Result<String, String> {
    let marker = match kind {
        Prose::Makefile => Some("#"),
        Prose::Markdown | Prose::Audit => None,
        Prose::Rust => Some("//"),
    };
    if let Some(both) = marker.and_then(|m| rule_lines(ours, theirs, m)) {
        return Ok(both);
    }
    match kind {
        Prose::Makefile => make_blocks(ours, theirs),
        Prose::Markdown | Prose::Audit => both(&split(ours), &split(theirs), Kind::Tasks)
            .or_else(|why| rows(ours, theirs).ok_or(why))
            .or_else(|why| {
                let audit = Some((ours, theirs)).filter(|_| kind == Prose::Audit);
                audit.and_then(|(o, t)| findings(o, t)).ok_or(why)
            }),
        Prose::Rust => Err("both sides added lines at one place of a source file".to_owned()),
    }
}

// Two sides' rows of a table that lists code, the clone's first; `None` where a line is no such row or both name one thing.
fn rows(ours: &str, theirs: &str) -> Option<String> {
    let named = |side: &str| -> Option<Vec<String>> {
        let name = |line: &str| Some(line.strip_prefix("| `")?.split_once('`')?.0.to_owned());
        side.lines().map(name).collect()
    };
    let (mine, yours) = (named(ours)?, named(theirs)?);
    (!yours.iter().any(|name| mine.contains(name))).then(|| format!("{ours}{theirs}"))
}

// Two sides' findings on an audit page, the clone's first; `None` where a side's lines are not whole paragraphs, set apart by the blank
// line they open or end with as the other's are, or where both wrote under one heading.
fn findings(ours: &str, theirs: &str) -> Option<String> {
    let apart = |side: fn(&str) -> bool| side(ours) && side(theirs);
    let whole = apart(|s| s.starts_with('\n')) || apart(|s| s.ends_with("\n\n"));
    let mut headings = theirs.lines().filter(|l| l.starts_with('#'));
    (whole && !headings.any(|h| ours.lines().any(|l| l == h))).then(|| format!("{ours}{theirs}"))
}

// A passage of a Makefile's list of variable names that both sides only added names to: ours, with the names of theirs it lacks at its
// end; `None` where the passage holds anything else, or a side took a name out or moved one.
fn names(ours: &str, base: &str, theirs: &str) -> Option<String> {
    let words = |side: &'_ str| -> Option<Vec<String>> {
        let all = side.split_whitespace().filter(|w| *w != "\\");
        let name = |w: &str| {
            w.starts_with(|c: char| c.is_ascii_uppercase())
                && w.chars()
                    .all(|c| c == '_' || c.is_ascii_uppercase() || c.is_ascii_digit())
        };
        all.map(|w| name(w).then(|| w.to_owned())).collect()
    };
    let (was, mine, yours) = (words(base)?, words(ours)?, words(theirs)?);
    let grown = |side: &[String]| {
        let mut rest = side.iter();
        was.iter().all(|w| rest.any(|s| s == w))
    };
    if was.is_empty() || !grown(&mine) || !grown(&yours) {
        return None;
    }
    let new = yours.iter().filter(|w| !mine.contains(w));
    let new: String = new.flat_map(|w| [" ", w.as_str()]).collect();
    let body = ours.trim_end_matches(['\n', '\\', ' ', '\t']);
    Some(format!("{body}{new}{}", &ours[body.len()..]))
}

// Is `line` a comment opened by `marker` that names rules and says nothing else: `Asserts`, or the citation's mark, then idents, each
// alone or with its rule (`AN_IDENT.a_rule`)? The labels that stand for no ident have no underscore, and are none.
fn names_rules(line: &str, marker: &str) -> bool {
    let said = line.trim().strip_prefix(marker).map(str::trim_start);
    let named = said.and_then(|s| {
        s.strip_prefix("Asserts ")
            .or_else(|| s.strip_prefix("PROCESS:"))
    });
    let ident = |word: &str| {
        let word = word.trim_end_matches(['.', ',']).trim_matches('`');
        let (name, rule) = word.split_once('.').unwrap_or((word, "a_rule"));
        let of = |text: &str, letter: fn(&char) -> bool| {
            !text.is_empty()
                && text
                    .chars()
                    .all(|c| c == '_' || c.is_ascii_digit() || letter(&c))
        };
        name.contains('_')
            && of(name, |c| c.is_ascii_uppercase())
            && of(rule, |c| c.is_ascii_lowercase())
    };
    named.is_some_and(|names| {
        let mut words = names.split_whitespace().filter(|w| *w != "and").peekable();
        words.peek().is_some() && words.all(ident)
    })
}

// The two sides' added lines, the clone's first and each distinct line once, where every line of both only names rules
// ([`names_rules`]); `None` where any does not.
fn rule_lines(ours: &str, theirs: &str, marker: &str) -> Option<String> {
    let mut kept: Vec<&str> = Vec::new();
    for line in ours.lines().chain(theirs.lines()) {
        if !names_rules(line, marker) {
            return None;
        }
        if !kept.contains(&line) {
            kept.push(line);
        }
    }
    Some(kept.join("\n") + "\n")
}

fn split(side: &str) -> Vec<&str> {
    side.split_inclusive('\n').collect()
}

// One side's added lines that hold the other's whole, in their order: the fuller side is then the union of the two, nothing either
// added lost and nothing laid twice. A deliberate deviation from reading "holds" as a set: lines held out of order have no one order
// both sides agree on, so they stop.
pub fn held<'a>(ours: &'a str, theirs: &'a str) -> Option<&'a str> {
    let within = |small: &str, big: &str| {
        let mut rest = big.split_inclusive('\n');
        small
            .split_inclusive('\n')
            .all(|line| rest.any(|l| l == line))
    };
    if within(ours, theirs) {
        Some(theirs)
    } else {
        within(theirs, ours).then_some(ours)
    }
}

// The rule's name in a resolved file's line.
pub const HELD: &str = "one side's added lines holding the other's";
// The name in a file with no kind of its own, where a hunk's lines each only name a rule.
const RULE_LINES: &str = "both sides' lines naming a rule";

// A diff3 merge (`git merge-file -p --diff3`) of a file no other rule takes: its text, where both sides only added to each conflict and
// one side holds the other's lines ([`held`]) or every line only names a rule ([`rule_lines`], a shell script's comments and the like),
// else [`super::NOT_HELD`].
pub(super) fn held_only(text: &str) -> Result<(String, &'static str), String> {
    let mut rule = HELD;
    let out = hunks(text, &mut |[ours, base, theirs]| {
        if !base.is_empty() {
            return Err(super::NOT_HELD.to_owned());
        }
        if let Some(fuller) = held(ours, theirs) {
            return Ok(fuller.to_owned());
        }
        rule = RULE_LINES;
        ["#", "//"]
            .iter()
            .find_map(|marker| rule_lines(ours, theirs, marker))
            .ok_or_else(|| super::NOT_HELD.to_owned())
    })?;
    Ok((out, rule))
}

// `text`, a diff3 merge, with each conflict replaced by what `each` makes of its three sides (ours, base, theirs), or its error.
pub fn hunks(
    text: &str,
    each: &mut dyn FnMut(&[String; 3]) -> Result<String, String>,
) -> Result<String, String> {
    let mut out = String::new();
    // 0 outside a conflict, 1 in ours, 2 in the base, 3 in theirs
    let mut part = 0;
    let mut sides = [String::new(), String::new(), String::new()];
    for line in text.split_inclusive('\n') {
        match (part, line.get(..7)) {
            (0, Some("<<<<<<<")) => part = 1,
            (1, Some("|||||||")) => part = 2,
            (2, Some("=======")) => part = 3,
            (3, Some(">>>>>>>")) => {
                part = 0;
                out += &each(&sides)?;
                sides = [String::new(), String::new(), String::new()];
            }
            (0, _) => out += line,
            (n, _) => sides[n - 1] += line,
        }
    }
    Ok(out)
}

// Why a hunk both sides changed stops, its first line opening the passage named.
fn changed(base: &str) -> String {
    let short: String = base
        .trim()
        .lines()
        .take(1)
        .flat_map(|l| l.chars().take(60))
        .collect();
    format!("both sides changed the passage at `{short}`")
}

// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped
// A diff3 merge (`git merge-file -p --diff3`) with every conflict resolved by its hunk's rule, and the rule used - or why not.
pub fn merged(text: &str, kind: Prose) -> Result<(String, &'static str), String> {
    let mut rule = HELD;
    let out = hunks(text, &mut |[ours, base, theirs]| {
        if !base.is_empty() {
            let list = Some(base).filter(|_| kind == Prose::Makefile);
            let Some(text) = list.and_then(|b| names(ours, b, theirs)) else {
                return Err(changed(base));
            };
            rule = "both sides' names";
            return Ok(text);
        }
        if let Some(fuller) = held(ours, theirs) {
            return Ok(fuller.to_owned());
        }
        rule = "both sides' added blocks";
        blocks(ours, theirs, kind)
    })?;
    Ok((out, rule))
}
