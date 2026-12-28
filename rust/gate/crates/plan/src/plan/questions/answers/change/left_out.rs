// WHAT THE REVIEWER OF A PROCESS RULE WOULD FIND LEFT OUT, told by `make decide` before the review is sent: an earlier attempt that answer 2
// does not name, and a `none: <why>` that was weighed against no rule.
//
// WHY: of the 90 first rounds of a rule judged alone that were kept by 2026-12-26, 39 were blocked, each for one or both, and the reviewer finds them by a command that the builder
// can run. "Another trouble" is an answer to an entry: which it is, the reviewer judges.
//
// Where the histories cannot be read nothing is refused, and the note says so: the review finds what it found before.

use std::fmt::Write as _;
use std::path::Path;

use super::super::super::super::bundle::rule_history;
use super::super::super::super::checklist;
use super::super::super::super::rule::{self, Named};
use super::super::super::super::rule_first::{alone, bundle};
use super::super::super::super::rule_history::same_files;

// How many rules of the changed files a refusal names, and entries near the rule a note does. Enough to choose from at a glance.
// PROCESS: GUESS
const SHOWN: usize = 12;

// `task` as a history entry's heading writes it: a feature's `529 T05`, a standalone task's `S12`.
pub(super) fn as_written(dir: &Path, task: &str) -> String {
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    let number = name.split('-').next().unwrap_or_default();
    if task.starts_with('S') {
        task.to_owned()
    } else {
        format!("{number} {task}")
    }
}

// What the answers of a task leave out of its rules' earlier attempts: the entries to read first, those near, those of any
// decision that name a file the work touches, and the rules not read.
#[derive(Default)]
pub(super) struct Left {
    first: Vec<String>,
    near: Vec<String>,
    beside: Vec<String>,
    unread: Vec<String>,
}

// What `said`, the answers of `task` on its `line`, leaves out for the rules `named`.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.block_asked
pub(super) fn attempts(
    root: &Path,
    dir: &Path,
    (task, line): (&str, &str),
    named: &[Named],
    said: &str,
) -> Left {
    let files = bundle::files(&[(task.to_owned(), line.to_owned())]);
    let own = as_written(dir, task);
    let mut left = Left::default();
    for cited in named.iter().map(Named::cited) {
        let Some(of) = rule_history::left_out(root, &cited, (&own, said), &files) else {
            left.unread.push(cited);
            continue;
        };
        for (to, of) in [(&mut left.first, of.first), (&mut left.near, of.near)] {
            for line in of {
                if !to.contains(&line) {
                    to.push(line);
                }
            }
        }
    }
    // one that a second rule brings to the front is not near as well
    let Left { first, near, .. } = &mut left;
    near.retain(|l| !first.contains(l));
    // a builder's tree holds this task's work alone
    let mut files = files;
    if checklist::builders(root) {
        files.extend(checklist::changed(root));
    }
    let told = |l: &String| {
        left.first
            .iter()
            .chain(&left.near)
            .any(|t| l.starts_with(t))
    };
    let mut beside = same_files(root, &files, (&own, said));
    beside.retain(|l| !told(l));
    left.beside = beside;
    left
}

// `lines` as they are printed: the newest, and how many more there are, found by `how`.
fn newest(lines: &[String], how: &str) -> String {
    let shown: Vec<String> = lines.iter().take(SHOWN).map(|l| format!("- {l}")).collect();
    let more = lines.len() - shown.len();
    let more = if more == 0 {
        String::new()
    } else {
        format!("\n({more} older: {how})")
    };
    format!("{}{more}", shown.join("\n"))
}

impl Left {
    fn nearby(&self) -> String {
        newest(&self.near, "in the same history")
    }

    // What is said of the entries that name the same files, "" for none.
    fn same_files(&self) -> String {
        if self.beside.is_empty() {
            return String::new();
        }
        format!("These name a file this work touches. One that met the same trouble goes in answer 2 too:\n{}\n", newest(&self.beside, "grep the file's name in docs/process"))
    }

    // Why `task` may not go to review; None where answer 2 names each entry that is to be read first.
    pub(super) fn refusal(&self, task: &str) -> Option<String> {
        if self.first.is_empty() {
            return None;
        }
        let mut md = format!("{task}'s answer 2 leaves out {} of the history entries to read first, which its reviewer reads too. Open each, and name it there by its task (its date, if it has none): as an earlier attempt, with its reason in answer 3, or after the words `another trouble:`\n{}", self.first.len(), self.first.iter().map(|l| format!("- {l}")).collect::<Vec<_>>().join("\n"));
        if !self.near.is_empty() {
            let _ = write!(md, "\nNear, in the same decision; name those that met the same trouble, or whose work this one takes out:\n{}", self.nearby());
        }
        Some(md + "\n" + &self.same_files())
    }

    // What is said beside the dispatch: the entries near that no answer names, and the rules whose histories were not read; "" for none.
    pub(super) fn note(&self, task: &str) -> String {
        let mut md = String::new();
        if !self.near.is_empty() {
            let _ = writeln!(md, "decide: before you send it, {task}'s answers name none of these entries of the same decision. One that met the same trouble, or whose work this one takes out, blocks the review: name it in answer 2 and run make decide again.\n{}", self.nearby());
        }
        if !self.beside.is_empty() {
            let _ = write!(md, "decide: {}", self.same_files());
        }
        for cited in &self.unread {
            let _ = writeln!(md, "decide: the earlier attempts at {cited} were NOT READ: run make rule-history RULE={cited}");
        }
        md
    }
}

// Why the reason `why` of a task that names no rule does not stand yet: the files of its `line` and those changed cite rules, and it names no
// rule of any card as the one it was weighed against.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.unnamed_refused
pub(super) fn unweighed(root: &Path, task: &str, line: &str, why: &str) -> Option<String> {
    let on_card = |(ident, name): &(String, String)| {
        let card = std::fs::read_to_string(root.join(rule::card_path(ident))).unwrap_or_default();
        rule::card(&card).iter().any(|(n, _)| n == name)
    };
    if rule::cited(why).iter().any(on_card) {
        return None;
    }
    let mut files = checklist::changed(root);
    files.extend(bundle::files(&[(task.to_owned(), line.to_owned())]));
    files.sort();
    files.dedup();
    // how many of the files cite each rule
    let mut cited: Vec<((String, String), usize)> = Vec::new();
    for file in files.iter().filter(|f| alone::shapes_process(f)) {
        let text = std::fs::read_to_string(root.join(file)).unwrap_or_default();
        let lines = text.lines().filter(|l| l.contains("PROCESS:"));
        for of in rule::cited(&lines.collect::<Vec<_>>().join("\n")) {
            match cited.iter_mut().find(|(c, _)| *c == of) {
                Some((_, n)) => *n += 1,
                None => cited.push((of, 1)),
            }
        }
    }
    cited.retain(|(of, _)| on_card(of));
    if cited.is_empty() {
        return None;
    }
    cited.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    let names = cited.iter().take(SHOWN);
    let names: Vec<String> = names.map(|((i, r), _)| format!("{i}.{r}")).collect();
    let more = cited.len() - names.len();
    let more = if more == 0 {
        String::new()
    } else {
        format!(" and {more} more")
    };
    Some(format!("{task} names no process rule, and its files cite {}{more}. A bug that broke what a rule says SERVES that rule, though no rule changes: read the nearest on its card and name it, `{}: serves <IDENT>.<rule>`. Where none bears on the work, say so of the nearest: `none: <IDENT>.<rule> does not speak of it, <why>`", names.join(", "), rule::FIELD))
}

#[cfg(test)]
mod tests;
