// What a reviewer's bundle holds of the process rule: the criterion, first; the task's answers, its rule's card and that rule's earlier
// attempts, in the file opened last; and the words of the MANIFEST that say so.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.reviewer_finds_the_rule_first

use std::collections::BTreeSet;
use std::path::Path;

use l7r_records::features::task_view::touches_of;

use super::super::bundle::rule_history::printed;
use super::super::histories;
use super::super::rule::{card, card_path, of_line, read, split, Said, HOME};
use super::alone::named::FORM;
use super::cut::{copy, Own};
use super::{form, marked, CRITERION, LAST};

// Where the criterion is kept.
pub(in crate::plan) const KEPT: &str = "docs/process/PROCESS_CHANGE_NAMES_ITS_RULE/criteria.md";

// What is judged: each task with its line, or the one fix; what each answered; and what an earlier round's text answered.
pub(in crate::plan) struct Subject<'s> {
    pub tree: &'s Path,
    pub tasks: &'s [(String, String)],
    pub answers: String,
    // the rules that a marker of the judged text names
    pub marks: BTreeSet<String>,
    pub earlier: String,
    // is this a look at the answers to the verdict in `earlier` alone?
    pub later: bool,
    pub own: Own,
}

// The files the lines of `tasks` name, each once; `none`, for a task whose files are not known, is no file.
pub(in crate::plan) fn files(tasks: &[(String, String)]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (_, line) in tasks {
        let named = touches_of(line).unwrap_or_default();
        for file in named
            .split([',', ' '])
            .filter(|f| !f.is_empty() && *f != "none")
        {
            if out.iter().all(|f| f != file) {
                out.push(file.to_owned());
            }
        }
    }
    out
}

// The rules that `s` names: in each field, and by a marker of its line or of its section.
fn named(s: &Subject<'_>) -> BTreeSet<String> {
    let mut out = s.marks.clone();
    for (_, line) in s.tasks {
        out.extend(marked(line));
        if let Some(Ok(Said::Rules(all))) = of_line(line).map(read) {
            out.extend(all.iter().map(super::super::rule::Named::cited));
        }
    }
    out
}

// The rule `cited` as its card in `tree` has it, with what the change wrote there: the search is over once this is read.
fn on_card(tree: &Path, cited: &str) -> String {
    let (ident, rule) = split(cited).unwrap_or_default();
    let text = std::fs::read_to_string(tree.join(card_path(ident))).unwrap_or_default();
    let found = card(&text).into_iter().find(|(name, _)| name == rule);
    found.map_or_else(
        || "It stands on no card.".to_owned(),
        |(_, words)| format!("On its card: {words}"),
    )
}

// The text of the file opened last.
fn last(s: &Subject<'_>, place: &Path) -> String {
    let mut md =
        "# What was answered, and what was tried before at the rule it names: opened last\n"
            .to_owned();
    for (task, line) in s.tasks {
        let field = of_line(line).unwrap_or("none written");
        md += &format!("\n## {task}'s `rule` field\n\n{field}\n");
    }
    let none = "(none written)\n";
    let or_none = |t: &str| {
        if t.trim().is_empty() {
            none.to_owned()
        } else {
            t.to_owned()
        }
    };
    md += &format!(
        "\n## The answers to the questions on a process change\n\n{}",
        or_none(&s.answers)
    );
    if !s.earlier.trim().is_empty() {
        md += &format!("\n## What they were when last judged\n\n{}", s.earlier);
    }
    let files = files(s.tasks);
    for cited in named(s) {
        md += &format!(
            "\n## The rule {cited}\n\n{}\n\n{}",
            on_card(s.tree, &cited),
            printed(s.tree, place, &cited, &files)
        );
    }
    md
}

// What a block for an attempt left out must say, by which it may be settled with no second review.
fn left_out() -> String {
    format!("A decision `Attempts` that is NOT LEGITIMATE says of each attempt left out whether it asks more of the work, as `{CRITERION}` has it, or it is refused: {FORM}.")
}

// The words of the MANIFEST on a later round: the answers to the verdict before, and no new search.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review
fn again(ids: &str) -> String {
    format!("THE PROCESS RULE OF {ids} WAS JUDGED BEFORE, whatever `earlier.md` says: this round judges what was done about that verdict, and nothing else.\n1. Read `{CRITERION}`, its part on a later round above all, then `{LAST}`: it holds the answers as they stand, the verdict before and the section that verdict judged.\n2. For each point that verdict blocked on: is it answered? The history entry a point or a new answer names is open to you, in the tree's `{HOME}/`. Search for nothing more.\n3. For each answer changed since: is it wrong by the criterion?\nThe search of the round before stands, so the verdict's JSON holds none.\n{}\n\n", left_out())
}

// How the cards and histories are searched: those of `tree` at the commit the folder `place` names, never as they stand, since the builder may
// be writing the answer there; and in `place` the decisions the change wrote in, which the first search passes over.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.own_entry_left_out
fn searches(tree: &str, place: &Path) -> String {
    let commit = histories::commit_of(place);
    let held = histories::idents(place);
    let without: String = held.iter().map(|i| format!(" ':!{HOME}/{i}'")).collect();
    let mut md = format!("by `git -C {tree} grep -n -e <words> {commit} -- {HOME}{without}`");
    if !held.is_empty() {
        md += &format!(" and, for the decisions it passes over, in which this same change wrote, by `grep -rn <words> {}`: two searches, never one", place.join(HOME).display());
    }
    md + &format!(". Read a file it finds by `git -C {tree} show {commit}:<path>`, never in the tree itself, where the change's own words may be written while you read.")
}

// The words of the MANIFEST: the order of work, the one place outside the bundle that is open, and what the verdict must hold.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.histories_open_to_the_reviewer
fn order(s: &Subject<'_>, place: &Path) -> String {
    let ids: Vec<&str> = s.tasks.iter().map(|(t, _)| t.as_str()).collect();
    if s.later {
        return again(&ids.join(", "));
    }
    let tree = s.tree.display();
    let files = files(s.tasks);
    let beside = if files.is_empty() {
        String::new()
    } else {
        format!(" FILES=\"{}\"", files.join(" "))
    };
    let search = searches(&tree.to_string(), place);
    format!("THE PROCESS RULE COMES FIRST, for {}. Keep to this order:\n1. Read `{CRITERION}`, the criterion, and what this bundle says the work changes. Leave `{LAST}` closed, and `change.diff` where there is one: they hold the answers.\n2. Find the rule the work serves, changes or adds to, or that none does. Run `make -C {tree} rule-history RULE=<IDENT>.<rule>{beside} HISTORIES={}` on it, and on each further rule you will ask the task to name, and search the cards and histories in your own words {search} Judge by the headings and the lines found, and open no entry yet: `{LAST}` holds whole those to read first. This is the one thing outside the bundle that is open to you: the task's own file and `plan.md` stay closed, for they hold the answers.\n3. Write down the rule, the words you searched for and the earlier attempts you found.\n4. Only then open `{LAST}`, compare, and rule as the criterion says, on every entry it prints under TO READ FIRST: each stands there whole, so open no history for it, only for one you found that is not there. Name all that blocks in this one verdict: the next round judges the answers to it alone.\nThe verdict's JSON holds step 3 as it stood before step 4, or it is refused: {}\n{}\n\n", ids.join(", "), place.display(), form(s.tasks), left_out())
}

// Write the criterion and the file opened last into the bundle `out`, and return the MANIFEST's words on them.
pub(in crate::plan) fn write(out: &Path, s: &Subject<'_>) -> String {
    let criterion = std::fs::read_to_string(s.tree.join(KEPT))
        .unwrap_or_else(|_| format!("NOT READ: {KEPT} is not in the tree this was built from.\n"));
    let place = copy(s.tree, out, &s.own);
    let _ = std::fs::write(out.join(CRITERION), criterion);
    let _ = std::fs::write(out.join(LAST), last(s, &place));
    order(s, &place)
}

#[cfg(test)]
mod tests;
