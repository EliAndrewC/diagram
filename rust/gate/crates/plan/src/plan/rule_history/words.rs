// THE SEARCH OF THE HISTORIES IN ONE'S OWN WORDS: `make rule-history WORDS="<words>|<words>"`. Each entry that holds them is printed under its
// heading, with the lines it stands on, and each rule of a card that does.
//
// WHY: a rule's reviewer was sent to `git grep`, which prints a line without the entry it is of, while its verdict names each attempt by the
// entry's task or date. 14 of 37 opened the histories while still searching, each after a grep, and what grep printed was the most of what
// they read (S2688).
//
// The entries that hold the rarest of the words come first, so that one common word does not bury them; what there is no room for is counted.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.reviewer_finds_the_rule_first

use std::path::Path;
use std::rc::Rc;

use fancy_regex::Regex;

use super::super::histories;
use super::super::rule::{card, card_path};
use super::{all, Entry};

// How many entries, and how many rules, are printed: GUESS, some four times the attempts a verdict names.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.reviewer_finds_the_rule_first
const ROOM: usize = 40;
// How many lines are printed of one entry: GUESS.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.reviewer_finds_the_rule_first
const LINES: usize = 2;
// How many characters are printed of a line: GUESS, near what the reviewers' own greps cut at.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.reviewer_finds_the_rule_first
const WIDE: usize = 200;

// The words of `asked`, each a pattern of its own whatever its case, parted at each `|` that stands in no group. grep's `\|` is read as `|`.
fn patterns(asked: &str) -> Result<Vec<Regex>, String> {
    let mut depth = 0;
    let asked = asked.replace("\\|", "|");
    let parts = asked.split(|c: char| {
        depth += i32::from(c == '(') - i32::from(c == ')');
        c == '|' && depth == 0
    });
    let parts = parts.map(str::trim).filter(|p| !p.is_empty());
    let all = parts.map(|p| karo_text::regex::build(&format!("(?i){p}")));
    all.collect::<Result<_, _>>().map_err(|e| e.to_string())
}

fn holds(pattern: &Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

fn cut(line: &str) -> String {
    line.trim().chars().take(WIDE).collect()
}

// Those of `of`, each a head and the text under it, whose text holds any of the words, those with the rarest word first: how many under
// `title`, as many as there is room for, each with the first lines past its text's own first that hold a word, and how many are left out.
fn found(title: &str, of: &[(String, String)], words: &[Regex]) -> String {
    let held = |w: &Regex| of.iter().filter(|(_, text)| holds(w, text)).count();
    let counts: Vec<(usize, &Regex)> = words.iter().map(|w| (held(w), w)).collect();
    let rarest = |text: &str| {
        let own = counts.iter().filter(|(_, w)| holds(w, text));
        own.map(|(n, _)| *n).min()
    };
    let hits = of.iter().filter_map(|t| Some((rarest(&t.1)?, t)));
    let mut hits: Vec<(usize, &(String, String))> = hits.collect();
    hits.sort_by_key(|(rare, _)| *rare);
    let mut md = format!("\n{title}: {}\n", hits.len());
    for (_, (head, text)) in hits.iter().take(ROOM) {
        md += &format!("- {head}\n");
        let hit = |l: &&str| words.iter().any(|w| holds(w, l));
        let lines = text.lines().skip(1).filter(hit).take(LINES);
        md.extend(lines.map(|l| format!("  > {}\n", cut(l))));
    }
    if hits.len() > ROOM {
        md += &format!("({} more, of commoner words alone, are not shown: search for narrower ones to see them)\n", hits.len() - ROOM);
    }
    md
}

// The entry `e` with its head: its decision, its heading and the lines it stands on.
fn headed(e: &Entry) -> (String, String) {
    let (_, from) = e.at.rsplit_once(':').unwrap_or_default();
    let last = from.parse().unwrap_or(1) + e.text.trim_end().matches('\n').count();
    let head = format!("{}: {} {}-{last}", e.ident, e.heading, e.at);
    (head, e.text.clone())
}

// The rules of the card `path`, none for a history; each head its text's own opening.
fn rules((path, text): (&String, &String)) -> Vec<(String, String)> {
    let ident = histories::ident_of(path);
    let own = card(text).into_iter().filter(|_| *path == card_path(ident));
    let own = own.map(|(name, said)| format!("{ident}.{name}: {said}"));
    own.map(|rule| (cut(&rule), rule)).collect()
}

// What is printed of the words `asked`, the decisions under `from` read in place of the tree's where it is another folder.
pub(super) fn search(root: &Path, from: &Path, asked: &str) -> String {
    let words = match patterns(asked) {
        Ok(words) => words,
        Err(why) => return format!("rule-history: WORDS not read: {why}\n"),
    };
    let texts = if from == root {
        histories::of(root)
    } else {
        Rc::new(histories::laid_over(root, from))
    };
    let rules: Vec<_> = texts.iter().flat_map(rules).collect();
    let entries: Vec<_> = all(&texts).iter().map(headed).collect();
    let rules = found("RULES ON A CARD that hold them", &rules, &words);
    let entries = found("ENTRIES that hold them", &entries, &words);
    format!("rule-history: {asked}\n{rules}{entries}")
}

#[cfg(test)]
mod tests;
