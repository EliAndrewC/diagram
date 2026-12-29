// What a mark rests on, read by its form: a decision's rule (`<IDENT>.<rule>`) or the decision whole (`<IDENT>`), a question of a
// standing list (`checks.md#5`) or the list whole, a file by its path from the root, or a commit by its hash. One that cannot be found
// is refused when it is set. A file that has since moved is found where it went, as git shows the move, so that a mark outlives it.

use std::path::Path;

use karo_gate_core::spec_dir::found;

// Where the decisions and the lists stand.
const PROCESS: &str = "docs/process";
const LISTS: &str = "docs/process/question-lists";
// The moves of one file followed before it counts as lost. GUESS knob.
// PROCESS: NONE (how far one lookup goes, no decision of ours)
const MOVES: usize = 5;

// One piece of evidence, found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Evidence {
    // A decision, by its ident.
    Decision(String),
    // A question list, by its file's name.
    List(String),
    // Any other file, by the path it stands at now.
    File(String),
    // A commit, by its hash as given.
    Commit(String),
}

// An ident's form: upper snake case, two words or more.
fn ident_form(word: &str) -> bool {
    let own = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_';
    word.starts_with(|c: char| c.is_ascii_uppercase())
        && word.contains('_')
        && word.chars().all(own)
}

// Whether `card`, a decision's `CLAUDE.md`, states the rule `rule`: a bullet that opens with its name in backticks.
fn states(card: &str, rule: &str) -> bool {
    let name = format!("`{rule}`");
    card.lines().any(|l| {
        l.trim_start()
            .trim_start_matches(['-', '*', ' '])
            .starts_with(&name)
    })
}

// Where the file `path`, not in the tree, went: followed through the commits that moved it, none where it was taken out or never stood.
fn moved(root: &Path, path: &str) -> Option<String> {
    let mut at = path.to_owned();
    for _ in 0..MOVES {
        let gone = ["log", "-1", "--diff-filter=D", "--format=%H", "--", &at];
        let commit = super::super::git(root, &gone).filter(|c| !c.is_empty())?;
        let renames = [
            "show",
            "-M",
            "--diff-filter=R",
            "--name-status",
            "--format=",
            &commit,
        ];
        let said = super::super::git(root, &renames)?;
        let to = said.lines().find_map(|l| {
            let mut f = l.split('\t').skip(1);
            (f.next() == Some(at.as_str())).then(|| f.next()).flatten()
        })?;
        to.clone_into(&mut at);
        if root.join(&at).is_file() {
            return Some(at);
        }
    }
    None
}

// PROCESS: REVIEWER_NOTE_NEVER_LOST.marks_in_shared_store
// `word` found in the tree at `root`, or why it is not.
//
// # Errors
// What is missing: the decision, its rule, the question, the file or the commit.
pub fn find(root: &Path, word: &str) -> Result<Evidence, String> {
    let read = |p: String| std::fs::read_to_string(root.join(p)).ok();
    let (ident, rule) = word.split_once('.').unwrap_or((word, ""));
    if ident_form(ident) {
        let card = read(format!("{PROCESS}/{ident}/CLAUDE.md"))
            .ok_or_else(|| format!("{word}: no decision {PROCESS}/{ident}/"))?;
        if !rule.is_empty() && !states(&card, rule) {
            return Err(format!(
                "{word}: {PROCESS}/{ident}/CLAUDE.md states no rule `{rule}`"
            ));
        }
        return Ok(Evidence::Decision(ident.to_owned()));
    }
    if let Some((list, n)) = word.split_once('#') {
        let list = list
            .strip_prefix(LISTS)
            .map_or(list, |l| l.trim_start_matches('/'));
        let page = read(format!("{LISTS}/{list}"))
            .ok_or_else(|| format!("{word}: no list {LISTS}/{list}"))?;
        let heading = format!("## {n}. ");
        return if page.lines().any(|l| l.starts_with(&heading)) {
            Ok(Evidence::List(list.to_owned()))
        } else {
            Err(format!("{word}: {LISTS}/{list} has no question {n}"))
        };
    }
    let here = found(root, word);
    if root.join(&here).is_file() {
        return Ok(file(here));
    }
    let hash = word.len() >= 7 && word.len() <= 40 && word.chars().all(|c| c.is_ascii_hexdigit());
    if hash {
        let named = format!("{word}^{{commit}}");
        return super::super::git(root, &["rev-parse", "--verify", "--quiet", &named])
            .map(|_| Evidence::Commit(word.to_owned()))
            .ok_or_else(|| format!("{word}: no commit of that hash"));
    }
    moved(root, &here).map(file).ok_or_else(|| {
        format!("{word}: no such file, and no commit shows where it moved - evidence is <IDENT>.<rule>, a list's question (checks.md#5), a file or a commit")
    })
}

// A file as evidence: one of the lists is that list.
fn file(path: String) -> Evidence {
    match path.strip_prefix(LISTS).map(|l| l.trim_start_matches('/')) {
        Some(list) => Evidence::List(list.to_owned()),
        None => Evidence::File(path),
    }
}

// The page of a decision or a list on which its pointers to the notes stand; none for a file or a commit, which carries none.
#[must_use]
pub fn pointer_page(e: &Evidence) -> Option<String> {
    match e {
        Evidence::Decision(ident) => Some(format!("{PROCESS}/{ident}/history.md")),
        Evidence::List(list) => Some(format!("{LISTS}/{list}")),
        Evidence::File(_) | Evidence::Commit(_) => None,
    }
}
