// A decision's named rules. A new-layout ident's CLAUDE.md names each rule on a list line `` - `<name>`: ``, the name lowercase
// letters, digits and underscores opening with a letter, unique within its decision but not across decisions; no item is lettered.
// Outside the decision's own files a rule is written `<IDENT>.<rule>`, on a `PROCESS:` line too; inside them it is bare.
//
// Refused:
// - a rule name not of the form, a name used twice, a list line opening `- (<one letter>)`;
// - an `<IDENT>.<rule>` that names no rule of the ident, anywhere in the tree outside `specs/`, in a file git tracks or would
//   (`refs.rs`'s one `git grep` a run finds them);
// - an `<IDENT>.<rule>` inside the ident's own directory, `refs.json` aside, which lists them in full; the delta form writes it bare
//   itself in a file the change holds (`own_rules.rs`).
//
// Not asked: the process claims' index, whose rows are recorded verdicts. Each quotes the citation it judged, by the rule's name of that day, and
// only the next claims round writes it again, so a rule renamed would be refused where no builder may mend it. The citation itself is asked
// where it stands. Nor the records of the looks (`looks/take.rs`), for the same reason: each quotes a figure's words and what an agent said of
// it on its day, a rule since retired among them, and a refusal there held back every later look and reading (S2713).
//
// A bare name is not checked: it cannot be told from any other word in backticks. A reference that ends in a file's extension
// (`<IDENT>.json`) is a file's name and is not read, so no rule may take such a name (`EXTENSIONS`). An old-layout ident names no rules
// and is not scanned.

use std::path::Path;

use super::refs::{Scan, FILE};
use super::{place, DIR};

// Whether `name` has the form of a rule's name.
fn form(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

// The file extensions the tree's files carry, so that `<IDENT>.json` is a file's name and never a rule: no rule takes one of these
// names, and a reference ending in one is not read.
// PROCESS: GUESS
const EXTENSIONS: [&str; 16] = [
    "csv", "html", "json", "jsonl", "log", "md", "png", "py", "rs", "sh", "svg", "toml", "tsv",
    "txt", "yaml", "yml",
];

// The rules `name`'s CLAUDE.md names, each with its line, its card's problems pushed.
pub(super) fn card(root: &Path, name: &str, problems: &mut Vec<String>) -> Vec<(String, usize)> {
    let at = format!("{}CLAUDE.md", place(name));
    let text = std::fs::read_to_string(root.join(&at)).unwrap_or_default();
    let mut rules: Vec<(String, usize)> = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let n = n + 1;
        let Some(item) = line.trim_start().strip_prefix("- ") else {
            continue;
        };
        let lettered = item.strip_prefix('(').and_then(|r| r.split_once(')'));
        if let Some((letter, _)) =
            lettered.filter(|(l, _)| l.len() == 1 && l.chars().all(|c| c.is_ascii_alphabetic()))
        {
            problems.push(format!("{at}:{n}: a lettered item, ({letter}) - name it as a rule, - `<name>`: ..., lowercase letters, digits and underscores, cited {name}.<name> outside its directory (483 plan D11)"));
            continue;
        }
        let Some((rule, _)) = item.strip_prefix('`').and_then(|r| r.split_once("`:")) else {
            continue;
        };
        if !form(rule) {
            problems.push(format!("{at}:{n}: the rule name `{rule}` is not a rule's form - lowercase letters, digits and underscores, opening with a letter (483 plan D11)"));
        } else if EXTENSIONS.contains(&rule) {
            problems.push(format!("{at}:{n}: the rule name `{rule}` is a file's extension, so {name}.{rule} would read as a file's name - rename it (483 plan D11)"));
        } else if let Some((_, first)) = rules.iter().find(|(r, _)| r == rule) {
            problems.push(format!("{at}:{n}: the rule `{rule}` is named twice, first at line {first} - a rule's name is unique within its decision; rename one (483 plan D11)"));
        } else {
            rules.push((rule.to_owned(), n));
        }
    }
    rules
}

// One `<IDENT>.<rule>` written in the tree: its file, its line and the rule as written.
pub(super) struct Reference {
    pub file: String,
    pub line: String,
    pub rule: String,
}

// Each `name.<rule>` written in `text`, one line, as `git grep -o -w -E '<name>\.[a-z][a-z0-9_]*'` would find it: a whole word, no
// letter, digit or `_` either side, its rule every lowercase letter, digit and `_` that follows. It is found here because one grep
// serves every ident of a run. A file's name, `<IDENT>.json`, is no rule.
pub(super) fn in_line(name: &str, text: &str) -> Vec<String> {
    spans(name, text)
        .into_iter()
        .map(|s| text[s].to_owned())
        .collect()
}

// Where each of [`in_line`]'s stands in `text`, in order.
pub(super) fn spans(name: &str, text: &str) -> Vec<std::ops::Range<usize>> {
    let part = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    for (at, _) in text.match_indices(&format!("{name}.")) {
        let start = at + name.len() + 1;
        let end = start
            + bytes[start..]
                .iter()
                .take_while(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || **b == b'_')
                .count();
        let rule = &text[start..end];
        if (at == 0 || !part(bytes[at - 1]))
            && rule.starts_with(|c: char| c.is_ascii_lowercase())
            && !bytes.get(end).is_some_and(|b| part(*b))
            && !EXTENSIONS.contains(&rule)
        {
            found.push(at..end);
        }
    }
    found
}

// The rules `known` of a card, in words.
pub(super) fn listed(known: &[&str]) -> String {
    if known.is_empty() {
        return "it names none".to_owned();
    }
    format!("its rules are {}", known.join(", "))
}

// The recorded verdicts of the process claims, whose names of rules are not asked.
pub(super) const VERDICTS: &str = "docs/process/claims-index.json";

// The records of the looks at a decision's changes, in its directory.
pub(super) const RECORDS: &str = "measurements/looks.jsonl";

// Whether `file` is a record that quotes what was said on its day, so that no rule it names is asked: the verdicts, or a decision's looks.
pub(super) fn quotes(file: &str) -> bool {
    let of_looks = |f: &str| f.split_once('/').is_some_and(|(_, f)| f == RECORDS);
    let own = file.strip_prefix(DIR).and_then(|f| f.strip_prefix('/'));
    file == VERDICTS || own.is_some_and(of_looks)
}

// A new-layout ident's rules: its card's names, and each reference to it in the tree (`scan`'s) against them and against its own
// directory.
pub(super) fn check(root: &Path, name: &str, scan: &Scan<'_>, problems: &mut Vec<String>) {
    let rules = card(root, name, problems);
    let own = place(name);
    let mut known: Vec<&str> = rules.iter().map(|(r, _)| r.as_str()).collect();
    known.sort_unstable();
    for r in scan.rules(name) {
        if quotes(&r.file) || r.file == format!("{own}{FILE}") {
            continue;
        }
        let bare = r.rule.split_once('.').map_or("", |(_, b)| b);
        if !known.contains(&bare) {
            let its = listed(&known);
            problems.push(format!("{}:{} names {}, no rule of {name} - {its} ({own}CLAUDE.md); name one of them, or add the rule to its card (483 plan D11)", r.file, r.line, r.rule));
        } else if r.file.starts_with(&own) && karo_text::measurements::unit(&r.file).is_none() {
            // a saved measurement's files stay as its run wrote them, a patch among them
            problems.push(format!("{}:{} names {} in its own decision's files - write it bare there, `{bare}`; the full form is for files outside {own} (483 plan D11)", r.file, r.line, r.rule));
        }
    }
}
