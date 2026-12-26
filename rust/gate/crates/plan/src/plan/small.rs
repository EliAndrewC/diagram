// A SMALL CHANGE, from one to nine code lines ([`UNDER`]), read from the tree's own diff and never from what anyone says of it. Its plan
// section says what changed and why, and owes no more: no answers to the question lists, no label on a figure or a count, no part A of the
// approach checklist. Its reviewer reads the diff itself (`bundle.rs`).
//
// WHEN IT IS READ. `make decide` and `make plan-delta` read the tree as it stands, and the hand-in reads it again as it is handed in: a
// change that grew past the bound since is asked all of it there. A tree with no code line changed yet is not small, since nothing shows how
// large the work will be; nor is work on documents alone, which has the filing checklist (`checklist.rs`).
//
// WHAT IS COUNTED: the lines added or those removed, whichever are more, in every file that lands code ([`lands_code`]) but tests, blank
// lines and comments, as the measurement behind the bound counted them. A file moved counts whole, on the careful side.
//
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_core::checks::git_text;

use super::checklist::{builders, lands_code};
use super::sections::re;

// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none
// GUESS knob: a change of this many code lines or more is not small. S1831 measured the changes under ten.
pub(super) const UNDER: usize = 10;

static TESTS: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?:^|/)(?:tests?|benches|fixtures)/|(?:^|/|_)tests?\.(?:rs|sh)$"));
static HUNK: LazyLock<Regex> = LazyLock::new(|| re(r"^@@ -\d+(?:,(\d+))? \+(\d+)(?:,(\d+))? @@"));

// A small change: how many code lines, and its whole diff, documents and tests with it, `specs/` apart.
pub(super) struct Small {
    pub(super) lines: usize,
    pub(super) diff: String,
}

// Whether `line` of the file `path` is code: neither blank nor a comment.
fn is_code(path: &str, line: &str) -> bool {
    let line = line.trim();
    let comment = if Path::new(path).extension().is_some_and(|e| e == "rs") {
        "//"
    } else {
        "#"
    };
    !line.is_empty() && !line.starts_with(comment)
}

// The line numbers of `text`, a Rust file's, that its `#[cfg(test)] mod` blocks hold, each block's first and last.
fn test_blocks(text: &str) -> Vec<(usize, usize)> {
    let lines: Vec<&str> = text.lines().collect();
    let opens = |i: usize| {
        lines[i] == "#[cfg(test)]"
            && lines
                .get(i + 1)
                .is_some_and(|l| l.contains("mod ") && l.ends_with('{'))
    };
    let ends = |i: usize| lines[i..].iter().position(|l| *l == "}");
    (0..lines.len())
        .filter(|i| opens(*i))
        .map(|i| (i + 1, ends(i).map_or(lines.len(), |n| i + n + 1)))
        .collect()
}

// The code lines `diff` changes, made with no context lines; `read` gives a file of the changed tree.
fn counted(diff: &str, read: &dyn Fn(&str) -> String) -> usize {
    let (mut added, mut removed) = (0, 0);
    let (mut path, mut counts, mut blocks) = (String::new(), false, Vec::new());
    // what the open hunk still holds of the old side and the new, and whether it stands in a test block
    let (mut old, mut new, mut tested) = (0_usize, 0_usize, false);
    for line in diff.lines() {
        if old + new > 0 {
            let side = match line.as_bytes().first() {
                Some(b'-') => (&mut old, &mut removed),
                Some(b'+') => (&mut new, &mut added),
                _ => continue,
            };
            *side.0 = side.0.saturating_sub(1);
            *side.1 += usize::from(counts && !tested && is_code(&path, &line[1..]));
        } else if let Some(hunk) = HUNK.captures(line).ok().flatten() {
            let of = |n: usize| hunk.get(n).map_or(1, |m| m.as_str().parse().unwrap_or(1));
            (old, new) = (of(1), of(3));
            let at = of(2);
            tested = blocks.iter().any(|(a, b)| (*a..=*b).contains(&at));
        } else if let Some(name) = line
            .strip_prefix("--- a/")
            .or_else(|| line.strip_prefix("+++ b/"))
        {
            name.trim_end_matches('\t').clone_into(&mut path);
            counts = lands_code(&path) && !TESTS.is_match(&path).unwrap_or(false);
            blocks = if counts && line.starts_with('+') {
                test_blocks(&read(&path))
            } else {
                Vec::new()
            };
        }
    }
    added.max(removed)
}

// The work of the tree `root` against its HEAD, where it is a small change: a builder commits nothing before the hand-in, so that is its
// whole work. A file git does not track yet is in it, written out as all added.
pub(super) fn work(root: &Path) -> Option<Small> {
    let read = |path: &str| {
        let bytes = std::fs::read(root.join(path)).unwrap_or_default();
        String::from_utf8_lossy(&bytes).into_owned()
    };
    let args = "-c core.quotepath=off diff --no-ext-diff --no-color --no-renames --src-prefix=a/ --dst-prefix=b/ -U0 HEAD -- . :(exclude)specs";
    let mut diff = git_text(root, &args.split(' ').collect::<Vec<_>>());
    for path in l7r_base::untracked::under(root, &[]) {
        if path.starts_with("specs/") {
            continue;
        }
        let text = read(&path);
        let body: String = text.lines().map(|l| format!("+{l}\n")).collect();
        let n = text.lines().count();
        diff += &format!("--- /dev/null\n+++ b/{path}\n@@ -0,0 +1,{n} @@\n{body}");
    }
    let lines = counted(&diff, &read);
    (1..UNDER).contains(&lines).then_some(Small { lines, diff })
}

// [`work`] of a tree of the builders' pool: the coordinator's holds several tasks' work, so its size says nothing of one of them.
pub(super) fn held(root: &Path) -> Option<Small> {
    builders(root).then(|| work(root)).flatten()
}

// The tasks the pool's log holds the tree `root` for, where its work is a small change; none where it is not.
pub(super) fn tasks(root: &Path) -> Vec<String> {
    let held = held(root).and_then(|_| l7r_text::layout::common_dir(root));
    let trees = held.map_or_else(Vec::new, |common| l7r_text::builder_pool::read(&common));
    trees
        .into_iter()
        .filter(|t| t.tree == root)
        .flat_map(|t| t.tasks)
        .collect()
}

#[cfg(test)]
mod tests;
