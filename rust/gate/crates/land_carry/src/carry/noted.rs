// A task's own file where a note was folded in under its box on one side while the other filled its plan section: the notes stand directly
// above the section's heading, so git reads the two as one passage both changed. A note is a line `folded in: ...`, and stands alone: both
// sides' are kept, each once, and the rest of the passage is settled as if they were not there.

use super::added::hunks;

// The rule's name, as the carry's last line gives it.
pub const NOTES: &str = "both sides' folded-in notes";

fn note(line: &str) -> bool {
    line.starts_with(' ') && line.trim_start().starts_with("folded in: ")
}

// Whether `path` is one task's own file.
pub fn is_task(path: &str) -> bool {
    path.starts_with("specs/")
        && (path.contains("/tasks/") || path.contains("/standalone-tasks/"))
        && path.ends_with(".md")
}

// A side's notes, and the rest of its lines less the blank ones around them.
fn parted(side: &str) -> (Vec<&str>, &str) {
    let of: Vec<&str> = side.lines().filter(|l| note(l)).collect();
    let rest = side
        .split_inclusive('\n')
        .skip_while(|l| note(l) || l.trim().is_empty())
        .map(str::len)
        .sum::<usize>();
    (of, side[side.len() - rest..].trim_end())
}

// A diff3 merge of a task's file, each conflict of notes settled; `None` where any is of anything else.
pub fn merged(text: &str) -> Option<String> {
    hunks(text, &mut |[ours, base, theirs]| {
        let [(mine, a), (was, b), (yours, c)] = [ours, base, theirs].map(|side| parted(side));
        let rest = if c == b || c == a {
            a
        } else if a == b {
            c
        } else {
            return Err(String::new());
        };
        // a note among the other lines is no note laid under the box
        if [a, b, c].iter().any(|side| side.lines().any(note))
            || (mine.is_empty() && yours.is_empty())
        {
            return Err(String::new());
        }
        let left = |side: &[&str], n: &&str| was.contains(n) && !side.contains(n);
        let mut notes: Vec<&str> = mine.iter().copied().filter(|n| !left(&yours, n)).collect();
        for n in yours.iter().filter(|n| !left(&mine, n)) {
            if !notes.contains(n) {
                notes.push(n);
            }
        }
        let notes: String = notes.iter().flat_map(|n| [*n, "\n"]).collect();
        Ok(match (notes.is_empty(), rest.is_empty()) {
            (_, true) => notes,
            (true, false) => format!("{rest}\n"),
            (false, false) => format!("{notes}\n{rest}\n"),
        })
    })
    .ok()
}

#[cfg(test)]
mod tests;
