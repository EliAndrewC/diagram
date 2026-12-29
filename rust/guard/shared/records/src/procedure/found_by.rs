// THE OPEN TASKS THAT MAY HOLD A CONVERSION'S CODE FAULTS, for its close-out: a fault one of them holds is not filed again. They are the
// tasks named to the close-out (its builder's report's, the session's) and those whose line says the conversion found them - in its own
// feature, in the successors that take its filings, or among the standalone tasks, where a builder files a find that serves no feature.
// Whoever filed it, an open task that names a file with a fault may hold that fault, so those are taken from every open feature: 509 T49
// held one of 519 T54's, and only the file they both named joined them (S1312).
// A task is read as a line of a `tasks.md` or as a file of its own, in either layout of `specs/`, with the findings folded into it: a fault
// filed so stands under the box, not in it, as one of the discard guard's did under 519 T85 (S1312).
// PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.faults_filed_not_fixed

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use karo_text::names::{key_of, STANDALONE};

use crate::features::lookup::{feature, features, standalone_home, word, At, Which, Word};
use crate::features::moved;
use crate::features::task_view::{FOLDED, MALFORMED, WAITS_ON};
use crate::features::tasks::{id_key, line_id, open_text};

use super::{close_out, OPEN};

// The open tasks under `root` that `named` names (`T65`, a task of `number`; `486 T3`; `F486.T3`; `S12`; a comma between), whose line
// has a file's path that `named` gives (`rust/x/src/y.rs`: a name with a `/`), or that say
// conversion `task` of feature `number` found them, a line each in order: `485 T65 <its line>`, `S12 <its line>`, its folded findings at the line's end. A task with a
// procedure, as the conversion and its close-out are, holds no fault and is left out; so is a name that is no open task's. A malformed
// file of those places is listed whatever it says: its line has its path in place of its title, and the reader opens it.
//
// # Errors
// Feature `number` is not in the tree, or an open task's list cannot be read: a list cut short would have its faults filed again.
pub fn open(root: &Path, (number, task): (&str, &str), named: &str) -> Result<String, String> {
    let homes = close_out::homes(root, number);
    if homes.first().is_none_or(|(home, _)| home != number) {
        return Err(format!("no feature {number} in this tree"));
    }
    let mut out = BTreeSet::new();
    let (paths, names): (Vec<&str>, Vec<&str>) = named
        .split(',')
        .map(str::trim)
        .partition(|n| n.contains('/'));
    for name in names {
        let Some((home, id)) = reference(root, number, name) else {
            continue;
        };
        if let Some(d) = directory(root, &home) {
            let key = id_key(&id);
            out.extend(lines(&d, &home, |own, _| id_key(own) == key)?);
        }
    }
    // a standalone task goes by its id alone, wherever the line that names it stands
    let far = if number == STANDALONE {
        [task.to_owned(), format!("{number} {task}")]
    } else {
        [format!("{number} {task}"), format!("F{number}.{task}")]
    };
    let near = [&far[..], &[format!("by {task}"), format!("in {task}")]].concat();
    // the standalone tasks are read below, for any conversion
    for (home, d) in homes.iter().filter(|(home, _)| home != STANDALONE) {
        let words = if home == number { &near[..] } else { &far[..] };
        out.extend(lines(d, home, |_, line| finds(line, words))?);
    }
    if let Some(d) = directory(root, STANDALONE) {
        out.extend(lines(&d, STANDALONE, |_, line| finds(line, &far))?);
    }
    if !paths.is_empty() {
        let paths: Vec<String> = paths.into_iter().map(str::to_owned).collect();
        let all = features(At::Tree(root), Which::Open)?;
        let all = all.iter().map(|f| (key_of(&f.name), root.join(&f.path)));
        for (home, d) in all.chain([(STANDALONE.to_owned(), root.join(standalone_home().path))]) {
            out.extend(lines(&d, &home, |_, line| whole(line, &paths))?);
        }
    }
    Ok(out.into_iter().collect())
}

// The feature's key and the id `name` names, where the task stands now; none where it names no task.
fn reference(root: &Path, number: &str, name: &str) -> Option<moved::Reference> {
    let whole = format!("{number} {name}");
    match word(name).or_else(|| word(&whole))? {
        Word::Task { feature, id } => Some(moved::resolve(root, &feature, &id)),
        Word::Standalone(id) => Some((STANDALONE.to_owned(), id)),
        Word::Feature { .. } => None,
    }
}

// The directory of the feature keyed `home`.
fn directory(root: &Path, home: &str) -> Option<PathBuf> {
    let found = feature(At::Tree(root), home).ok()?;
    Some(root.join(found.path))
}

// The open tasks of `d` that `wanted` takes by id and line, the findings folded into each on that line, as [`open`] prints it.
fn lines(d: &Path, home: &str, wanted: impl Fn(&str, &str) -> bool) -> Result<Vec<String>, String> {
    let text = open_text(d)?;
    let mut boxes: Vec<String> = Vec::new();
    for l in text.lines() {
        if l.starts_with("- [") {
            boxes.push(l.to_owned());
        } else if let (Some(task), true) = (boxes.last_mut(), l.starts_with(FOLDED)) {
            task.extend([" ", l.trim()]);
        }
    }
    let open = boxes.iter().filter(|l| l.starts_with("- [ ] "));
    let taken = open.filter(|l| !l.contains(OPEN) && line_id(l).is_some_and(|id| wanted(id, l)));
    // a standalone task goes by its id alone
    let home = match home {
        STANDALONE => String::new(),
        _ => format!("{home} "),
    };
    Ok(taken
        .map(|l| format!("{home}{}\n", &l["- [ ] ".len()..]))
        .collect())
}

// Whether `line` has one of `words` whole, or is a malformed file's. What the task waits on is no word that the conversion found it.
fn finds(line: &str, words: &[String]) -> bool {
    if line.contains(MALFORMED) {
        return true;
    }
    let (before, after) = line.split_once(WAITS_ON).unwrap_or((line, ""));
    let after = after.split_once(']').map_or("", |(_, rest)| rest);
    whole(before, words) || whole(after, words)
}

// Whether `text` has one of `words` with no letter, digit or `_` against either end.
fn whole(text: &str, words: &[String]) -> bool {
    let joins = |c: char| c.is_alphanumeric() || c == '_';
    words.iter().any(|w| {
        text.match_indices(w.as_str())
            .any(|(at, _)| !text[..at].ends_with(joins) && !text[at + w.len()..].starts_with(joins))
    })
}

#[cfg(test)]
mod tests;
