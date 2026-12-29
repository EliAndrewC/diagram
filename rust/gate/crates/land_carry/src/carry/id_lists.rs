// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped
// The lists in the header of a task's own file, `waits-on:` and `touches:`: each is one line of words, so two sides that each added a
// word changed one line, which git's text merge stops on. Such a list is a set: each side's additions are kept, and what either took out
// is gone. The merged list is laid on all three sides before the text merge, at one place, so that the sides differ in the rest alone and
// a neighboring field that one side changed is settled by git.

use karo_records::features::task_file::{split, written, TOUCHES};

// The rule's name, as the carry's last line gives it.
pub const LISTS: &str = "the lists of its header by entry";

const FIELDS: [&str; 2] = ["waits-on", TOUCHES];

// A list's words, parted by commas, spaces or both.
fn words(list: &str) -> Vec<&str> {
    let parted = list.split(|c: char| c == ',' || c.is_whitespace());
    parted.filter(|w| !w.is_empty()).collect()
}

// One list merged as a set, ours first, each word once; parted by commas where ours is, or theirs where ours has no word.
fn union(base: &str, ours: &str, theirs: &str) -> String {
    let [was, mine, yours] = [base, ours, theirs].map(words);
    let mut all: Vec<&str> = Vec::new();
    for word in mine.iter().chain(&yours) {
        let gone = was.contains(word) && !(mine.contains(word) && yours.contains(word));
        if !gone && !all.contains(word) {
            all.push(word);
        }
    }
    let style = if mine.is_empty() { theirs } else { ours };
    all.join(if style.contains(',') { ", " } else { " " })
}

// The three sides of a task's file - base, ours, theirs - with each list of [`FIELDS`] they differ in merged and laid on all of them;
// `None` where they differ in none, or a header does not read.
pub fn laid(sides: &[String]) -> Option<Vec<String>> {
    let mut parts = Vec::new();
    for side in sides {
        parts.push(split(side).ok()?);
    }
    let mut merged = Vec::new();
    for key in FIELDS {
        let of: Vec<&str> = parts
            .iter()
            .map(|(fields, _)| fields.iter().find(|(k, _)| *k == key).map_or("", |f| f.1))
            .collect();
        if of[0] != of[1] || of[0] != of[2] {
            merged.push((key, union(of[0], of[1], of[2])));
        }
    }
    if merged.is_empty() {
        return None;
    }
    // each list stands after the field it follows in ours, else in theirs, on every side that has that field
    for (key, list) in &merged {
        let after = [1, 2].into_iter().find_map(|n: usize| {
            let fields = &parts[n].0;
            let at = fields.iter().position(|(k, _)| k == key)?;
            Some(at.checked_sub(1).map_or("", |before| fields[before].0))
        });
        for (fields, _) in &mut parts {
            fields.retain(|(k, _)| k != key);
            let before = fields.iter().position(|(k, _)| Some(*k) == after);
            let at = before.map_or(fields.len(), |n| n + 1);
            fields.insert(at, (*key, list.as_str()));
        }
    }
    let texts = parts.iter();
    Some(
        texts
            .map(|(fields, rest)| written(fields, rest.strip_prefix('\n').unwrap_or(rest)))
            .collect(),
    )
}

#[cfg(test)]
mod tests;
