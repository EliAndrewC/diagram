// THE PROCESS RULE A TASK NAMES, in the field `rule` of its file: the rule of a process decision that it serves, one it changes, one it
// adds, or none and why. `make task-add RULE=` writes it and refuses a rule on no card ([`unknown`]); the builder's brief prints the rule
// from here; and the check of process idents reads a change of it.
//
// ITS FORM: `serves <IDENT>.<rule>`, `changes <IDENT>.<rule>` or `adds <IDENT>.<rule>: <the rule in a sentence>`, several with `;`, or
// `none: <why>`. A `;` inside a sentence is part of it, since a new rule opens with one of the three words. No square bracket: a reader of
// lines sees the field as the tag `[rule: ...]`. [`UNSETTLED`] is what a program writes that has nobody to ask, which its builder
// settles before `make decide`. A tooling task with no field is refused one at `make decide` (`questions/answers/change.rs`).
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.rule_named_at_filing

use std::collections::BTreeSet;
use std::path::Path;

use karo_base::escape::enough;

use super::lint::task_line::line_of;

// The field.
pub const FIELD: &str = "rule";
// The field a builder writes where the rule has changed since the filing and still fits: why it does.
pub const CONFIRMED: &str = "rule-confirmed";
// The field's value where a program filed the task.
pub const UNSETTLED: &str = "unsettled";
// The form, as a refusal or a note says it.
pub const FORM: &str = "serves <IDENT>.<rule>, changes <IDENT>.<rule>, adds <IDENT>.<rule>: <the rule in a sentence>, or none: <why>";
// Where the decisions stand.
pub const HOME: &str = "docs/process";

// How a task bears on a rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    Serves,
    Changes,
    Adds,
}

const WAYS: [(&str, Way); 3] = [
    ("serves", Way::Serves),
    ("changes", Way::Changes),
    ("adds", Way::Adds),
];

impl Way {
    #[must_use]
    pub fn word(self) -> &'static str {
        WAYS[self as usize].0
    }
}

// One rule a task names; `sentence` is a new rule's, "" for one that stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    pub way: Way,
    pub ident: String,
    pub rule: String,
    pub sentence: String,
}

impl Named {
    // The rule as it is cited, `<IDENT>.<rule>`.
    #[must_use]
    pub fn cited(&self) -> String {
        format!("{}.{}", self.ident, self.rule)
    }
}

// What the field says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    Rules(Vec<Named>),
    None(String),
    Unsettled,
}

// `<IDENT>.<rule>` as its two names, in backticks or not; none where it is not of that form.
#[must_use]
pub fn split(cited: &str) -> Option<(&str, &str)> {
    let (ident, rule) = cited.trim().trim_matches('`').split_once('.')?;
    let of = |name: &str, first: fn(&char) -> bool, rest: fn(&char) -> bool| {
        name.chars().next().is_some_and(|c| first(&c)) && name.chars().all(|c| rest(&c))
    };
    let upper = of(ident, char::is_ascii_uppercase, |c| {
        c.is_ascii_uppercase() || c.is_ascii_digit() || *c == '_'
    });
    let lower = of(rule, char::is_ascii_lowercase, |c| {
        c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_'
    });
    (upper && lower).then_some((ident, rule))
}

// The way `part` opens with, and what follows the word.
fn way(part: &str) -> Option<(Way, &str)> {
    let (word, rest) = part.trim().split_once(char::is_whitespace)?;
    let (_, way) = WAYS.iter().find(|(w, _)| *w == word)?;
    Some((*way, rest.trim()))
}

// The parts of `given`, one a rule: a part that opens with none of the three words is the end of the sentence before it.
fn parts(given: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for part in given.split(';') {
        match out.last_mut() {
            Some(last) if way(part).is_none() => *last = format!("{last};{part}"),
            _ => out.push(part.to_owned()),
        }
    }
    out
}

// The field's value `given` without the quotes a header's writer may put round it, since it holds a colon; quotes within it stay.
fn bare(given: &str) -> &str {
    let given = given.trim();
    let within = |q: char| given.strip_prefix(q)?.strip_suffix(q);
    within('"').or_else(|| within('\'')).unwrap_or(given).trim()
}

// What the field's value `given` says.
//
// # Errors
// Why it says nothing: not of the form, or a reason or a sentence left out.
pub fn read(given: &str) -> Result<Said, String> {
    let given = bare(given);
    if given == UNSETTLED {
        return Ok(Said::Unsettled);
    }
    if given.contains(['[', ']']) {
        return Err(format!(
            "`{given}` holds a square bracket, which its line's tag cannot: write it without"
        ));
    }
    if let Some(why) = given.strip_prefix("none").map(str::trim_start) {
        let why = why.strip_prefix(':').unwrap_or_default().trim();
        if !enough(why) {
            return Err("`none` wants its reason, of two words and eight characters: none: <why no rule bears on it>".to_owned());
        }
        return Ok(Said::None(why.to_owned()));
    }
    let named: Result<Vec<Named>, String> = parts(given).iter().map(|part| one(part)).collect();
    named.map(Said::Rules)
}

// The one rule `part` names.
fn one(part: &str) -> Result<Named, String> {
    let odd = || {
        format!(
            "`{}` is not of the form {FORM}; several are parted by `;`",
            part.trim()
        )
    };
    let (way, rest) = way(part).ok_or_else(odd)?;
    let (cited, sentence) = match way {
        Way::Adds => rest.split_once(':').unwrap_or((rest, "")),
        Way::Serves | Way::Changes => (rest, ""),
    };
    let (ident, rule) = split(cited).ok_or_else(odd)?;
    let sentence = sentence.trim();
    if way == Way::Adds && !enough(sentence) {
        return Err(format!(
            "`adds {ident}.{rule}` wants the rule in a sentence after a colon"
        ));
    }
    Ok(Named {
        way,
        ident: ident.to_owned(),
        rule: rule.to_owned(),
        sentence: sentence.to_owned(),
    })
}

// The rules that `text`, lines of code or of documents that cite them, names.
#[must_use]
pub fn cited(text: &str) -> BTreeSet<(String, String)> {
    let words = text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.'));
    words
        .filter_map(|w| split(w.trim_end_matches('.')))
        .map(|(ident, rule)| (ident.to_owned(), rule.to_owned()))
        .collect()
}

// The field's value on a task's `line`, where its file's fields stand as tags; none where it has none.
#[must_use]
pub fn of_line(line: &str) -> Option<&str> {
    let (_, rest) = line.split_once("[rule: ")?;
    rest.split_once(']').map(|(value, _)| bare(value))
}

// What `make decide` says that the hand-in will ask of those of `members`, by their lines in `tasks`, that name a rule, "" for none: told
// here, while the work is being written and not after its review.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.finished_change_recorded
pub(super) fn hand_in_owes(tasks: &str, members: &[String]) -> String {
    let named = |task: &&String| {
        let said = line_of(tasks, task).and_then(of_line).map(read);
        matches!(said, Some(Ok(Said::Rules(_))))
    };
    let named: Vec<&str> = members.iter().filter(named).map(String::as_str).collect();
    if named.is_empty() {
        return String::new();
    }
    format!("decide: the hand-in will ask of {}, for each rule named: a `PROCESS: <IDENT>.<rule>` line in a file it changes, and an entry in that decision's history.md naming the task, whose `Weighed` opens `a further attempt after <tasks>, not enough because <reason>` where it is one; and a `looks` trigger of the task in the `ident.json` of the first.\n", named.join(", "))
}

// The rules a card's `text` names, each with its text on one line, less its name.
#[must_use]
pub fn card(text: &str) -> Vec<(String, String)> {
    let mut rules: Vec<(String, String)> = Vec::new();
    let mut open = false;
    for line in text.lines() {
        let item = line.strip_prefix("- `").and_then(|r| r.split_once("`:"));
        if let Some((name, words)) = item {
            rules.push((name.to_owned(), words.trim().to_owned()));
            open = true;
        } else if !line.starts_with([' ', '\t']) {
            open = false;
        } else if let Some((_, words)) = rules.last_mut().filter(|_| open) {
            *words = format!("{words} {}", line.trim());
        }
    }
    rules
}

// Whether the field `said` has its task change a rule or add one. Words that do not read, and `unsettled`, cannot say that none is.
#[must_use]
pub fn alters(said: &str) -> bool {
    match read(said) {
        Ok(Said::Rules(named)) => named.iter().any(|n| n.way != Way::Serves),
        Ok(Said::None(_)) => false,
        Ok(Said::Unsettled) | Err(_) => true,
    }
}

// Whether `path` is a decision's card, where its rules stand.
#[must_use]
pub fn is_card(path: &str) -> bool {
    let under = path.strip_prefix(HOME).and_then(|p| p.strip_prefix('/'));
    let ident = under.and_then(|p| p.strip_suffix("/CLAUDE.md"));
    ident.is_some_and(|i| !i.contains('/'))
}

// The path of `ident`'s card from the root.
#[must_use]
pub fn card_path(ident: &str) -> String {
    format!("{HOME}/{ident}/CLAUDE.md")
}

// Why `said` names a rule wrongly for the decisions of `root`: a rule served or changed that is on no card, or one added that stands
// already. None where each is as it says; a new rule may name a decision that does not stand yet.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.rule_on_a_card
#[must_use]
pub fn unknown(root: &Path, said: &Said) -> Option<String> {
    let Said::Rules(named) = said else {
        return None;
    };
    named.iter().find_map(|n| {
        let text = std::fs::read_to_string(root.join(card_path(&n.ident)));
        let rules = text.as_deref().map(card).unwrap_or_default();
        let stands = rules.iter().any(|(name, _)| *name == n.rule);
        let cited = n.cited();
        match n.way {
            Way::Adds if stands => Some(format!("`{cited}` stands on its card already: say `changes {cited}`, or `serves {cited}`")),
            Way::Adds => None,
            _ if stands => None,
            _ if text.is_err() => Some(format!("`{cited}` is on no card: there is no decision {HOME}/{}/. Find the one that fits by docs/process/placement-checklist.md, or say `adds {cited}: <the rule in a sentence>`", n.ident)),
            _ => {
                let names: Vec<&str> = rules.iter().map(|(name, _)| name.as_str()).collect();
                Some(format!("`{cited}` is on no card: {} names {}. A new one: `adds {cited}: <the rule in a sentence>`", card_path(&n.ident), names.join(", ")))
            }
        }
    })
}

#[cfg(test)]
mod tests;
