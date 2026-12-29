// A SMALL CHANGE: from one to nine code lines ([`UNDER`]), or up to the setting `small-change-lines` where its section holds the
// `**Small change.**` line, for which no plan review runs. The lines are read from the tree's own diff, never from what anyone says of them.
// Its plan section says what changed and why, and owes no label on a figure or a count, no part A of the approach checklist and no answers
// to the question lists but the three aims, where no review rules on them (`questions/answers.rs`). Under ten lines without the line its
// reviewer reads the diff itself (`bundle.rs`); from ten on without it the review reads the answers, so all of them are owed (S1912: from
// ten lines on all were owed with the line too, and nobody read them).
//
// WHEN IT IS READ. `make decide` and `make plan-delta` read the tree as it stands, and the hand-in reads it again as it is handed in: a
// change that grew past the bound since is asked all of it there. A tree with no code line changed yet is not small, since nothing shows how
// large the work will be. A tree that changed tests (S1966), documents or comments alone (S2009) has begun and counts none, so it is small
// where its section holds the line, as its hand-in reads it; without the line it is asked everything, or its filing checklist
// (`checklist.rs`). `specs/` shows no work begun: the section itself is written there.
//
// WHAT IS COUNTED: the lines added or those removed, whichever are more, in every file that lands code ([`lands_code`]) but tests, blank
// lines and comments, as the measurement behind the bound counted them. A file moved counts whole, on the careful side.
//
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;
use std::rc::Rc;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_core::checks::git_text;
use karo_lane_facts::knobs;
use karo_os::plan_text::task_sections;

use super::checklist::{builders, lands_code, says_small_change};
use super::questions::AIMS_FORM;
use super::sections::re;

// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none
// GUESS knob: a change of this many code lines or more is small only by its section's word. S1831 measured the changes under ten.
pub(super) const UNDER: usize = 10;

// What [`counted`] counts, in words.
const COUNTED: &str =
    "the added or the removed, whichever are more; tests, comments, blank lines and `specs/` apart";

static TESTS: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?:^|/)(?:tests?|benches|fixtures)/|(?:^|/|_)tests?\.(?:rs|sh)$"));
static HUNK: LazyLock<Regex> = LazyLock::new(|| re(r"^@@ -\d+(?:,(\d+))? \+(\d+)(?:,(\d+))? @@"));

// A small change: how many code lines, and its whole diff, documents and tests with it, `specs/` apart.
#[derive(Clone)]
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
    let (mut path, mut lands, mut test, mut blocks) = (String::new(), false, false, Vec::new());
    // what the open hunk still holds of the old side and the new, and the new file's line it stands at
    let (mut old, mut new, mut at) = (0_usize, 0_usize, 0_usize);
    for line in diff.lines() {
        if old + new > 0 {
            let side = match line.as_bytes().first() {
                Some(b'-') => (&mut old, &mut removed),
                Some(b'+') => (&mut new, &mut added),
                _ => continue,
            };
            *side.0 = side.0.saturating_sub(1);
            // a line taken out stands where its hunk does, an added one on its own line of the new file, since one hunk can hold a new
            // file's code and its tests
            let tested = test || blocks.iter().any(|(a, b)| (*a..=*b).contains(&at));
            let code = lands && is_code(&path, &line[1..]);
            *side.1 += usize::from(code && !tested);
            at += usize::from(line.starts_with('+'));
        } else if let Some(hunk) = HUNK.captures(line).ok().flatten() {
            let of = |n: usize| hunk.get(n).map_or(1, |m| m.as_str().parse().unwrap_or(1));
            (old, new) = (of(1), of(3));
            at = of(2);
        } else if let Some(name) = line
            .strip_prefix("--- a/")
            .or_else(|| line.strip_prefix("+++ b/"))
        {
            name.trim_end_matches('\t').clone_into(&mut path);
            lands = lands_code(&path);
            test = TESTS.is_match(&path).unwrap_or(false);
            blocks = if lands && !test && line.starts_with('+') {
                test_blocks(&read(&path))
            } else {
                Vec::new()
            };
        }
    }
    added.max(removed)
}

// The numbers of the lines of `text`, the file `path`, that are code as [`counted`] counts it: in a file that lands code, no test, blank line
// or comment.
#[must_use]
pub fn code_lines(path: &str, text: &str) -> BTreeSet<usize> {
    if !lands_code(path) || TESTS.is_match(path).unwrap_or(false) {
        return BTreeSet::new();
    }
    let blocks = test_blocks(text);
    let numbered = (1..).zip(text.lines());
    numbered
        .filter(|(n, line)| {
            is_code(path, line) && !blocks.iter().any(|(a, b)| (*a..=*b).contains(n))
        })
        .map(|(n, _)| n)
        .collect()
}

// What git prints for `words`, None where it failed: read as "", a failure would be a change of no lines.
fn printed(root: &Path, words: &[&str]) -> Option<String> {
    let done = karo_gate_core::spawn::output(Command::new("git").arg("-C").arg(root).args(words));
    let done = done.ok().filter(|o| o.status.success())?;
    Some(String::from_utf8_lossy(&done.stdout).into_owned())
}

// The diff [`counted`] reads, `specs/` apart: of `revs`, or of the tree against the one named.
fn diff_of(root: &Path, revs: &[&str]) -> Option<String> {
    diff_in(root, revs, &["--", ".", ":(exclude)specs"])
}

fn diff_in(root: &Path, revs: &[&str], paths: &[&str]) -> Option<String> {
    let args = "-c core.quotepath=off diff --no-ext-diff --no-color --no-renames --src-prefix=a/ --dst-prefix=b/ -U0";
    let words: Vec<&str> = args
        .split(' ')
        .chain(revs.iter().copied())
        .chain(paths.iter().copied())
        .collect();
    printed(root, &words)
}

// Each file git tracks that the tree `root` changes against its HEAD, `specs/` too, with its part of the one diff that a call asks git for
// (S2304: its names, its size and the histories it wrote in were a diff each); None where git gives none.
type Parts = Vec<(String, String)>;

fn parts(root: &Path) -> Rc<Option<Parts>> {
    super::once::made("tree's diff", root, || {
        let since = karo_base::untracked::since(root, "HEAD");
        let since: Vec<&str> = since.iter().map(String::as_str).collect();
        diff_in(root, &since, &[]).map(|d| by_file(&d))
    })
}

// `diff` cut at each file's head, `diff --git a/<path> b/<path>`, whose two paths are one, renames being off.
fn by_file(diff: &str) -> Parts {
    let mut out = Parts::new();
    for line in diff.split_inclusive('\n') {
        if let Some(both) = line.strip_prefix("diff --git a/") {
            let path = both
                .trim_end()
                .get(..both.trim_end().len().saturating_sub(3) / 2);
            out.push((path.unwrap_or_default().to_owned(), String::new()));
        }
        if let Some((_, text)) = out.last_mut() {
            text.push_str(line);
        }
    }
    out
}

// The paths of the tracked files the tree `root` changes against its HEAD, none where git gives no diff.
pub(super) fn tracked(root: &Path) -> Vec<String> {
    let parts = parts(root);
    let all = parts.iter().flatten();
    all.map(|(path, _)| path.clone()).collect()
}

// The whole work of the tree `root` against its HEAD and its code lines, None where git gives no diff. A file git does not track yet is in
// it, written out as all added.
//
// In a call that holds its reads it is made once: a tick asks it from several places, each a `git diff` and a `git status` of every file.
fn whole(root: &Path) -> Option<Small> {
    super::once::made("tree's work", root, || read_whole(root))
        .as_ref()
        .clone()
}

// [`whole`], asked of git.
fn read_whole(root: &Path) -> Option<Small> {
    let read = |path: &str| {
        let bytes = std::fs::read(root.join(path)).unwrap_or_default();
        String::from_utf8_lossy(&bytes).into_owned()
    };
    let parts = parts(root);
    let kept = parts.as_ref().as_ref()?.iter();
    let kept = kept.filter(|(path, _)| !path.starts_with("specs/"));
    let mut diff: String = kept.map(|(_, text)| text.as_str()).collect();
    for path in karo_base::untracked::under(root, &[]) {
        // a diff against a tree read whole holds the new files itself
        let held = parts.iter().flatten().any(|(p, _)| *p == path);
        if held || path.starts_with("specs/") {
            continue;
        }
        let text = read(&path);
        let body: String = text.lines().map(|l| format!("+{l}\n")).collect();
        let n = text.lines().count();
        diff += &format!("--- /dev/null\n+++ b/{path}\n@@ -0,0 +1,{n} @@\n{body}");
    }
    let lines = counted(&diff, &read);
    Some(Small { lines, diff })
}

// The code lines of the tree `root`'s work, None where git gives no diff.
#[must_use]
pub fn tree_lines(root: &Path) -> Option<usize> {
    whole(root).map(|w| w.lines)
}

// The code lines of the commit `sha` against its first parent, None where git gives no diff.
#[must_use]
pub fn commit_lines(root: &Path, sha: &str) -> Option<usize> {
    let read = |path: &str| git_text(root, &["show", &format!("{sha}:{path}")]);
    let diff = diff_of(root, &[&format!("{sha}^"), sha])?;
    Some(counted(&diff, &read))
}

// The code lines from which a change owes its plan review whatever its section says: the setting `small-change-lines`, 0 where its record
// does not read, so that every change is reviewed.
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none
#[must_use]
pub fn reviewed_from(root: &Path) -> usize {
    knobs::common_of(root).map_or(0, |c| knobs::count(&c, knobs::SMALL_CHANGE_LINES, 0))
}

// The work of the tree `root` against its HEAD, where it is a small change by its lines and `section`, its plan section: a builder commits
// nothing before the hand-in, so that is its whole work.
pub(super) fn work(root: &Path, section: &str) -> Option<Small> {
    let said = says_small_change(section);
    let under = if said {
        reviewed_from(root).max(UNDER)
    } else {
        UNDER
    };
    whole(root)
        .filter(|w| (1..under).contains(&w.lines) || (said && w.lines == 0 && !w.diff.is_empty()))
}

// Whether the work of the tree `root`, planned in `section`, is a small change, as its hand-in's own tick asks, that tree holding the
// work of the one hand-in.
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none
#[must_use]
pub fn small_change(root: &Path, section: &str) -> bool {
    work(root, section).is_some()
}

// [`work`] of a tree of the builders' pool: the coordinator's holds several tasks' work, so its size says nothing of one of them.
pub(super) fn held(root: &Path, section: &str) -> Option<Small> {
    builders(root).then(|| work(root, section)).flatten()
}

// Why `section`'s word `**Small change.**` lets nothing go in the tree `root`, None where it does, where it does not stand, and in a tree that
// is no builder's, whose size says nothing of one task. Without it a refusal asks for the whole section and never says that the size is why,
// so that its builder guesses at the bound and trims code to meet it (S2212).
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none
#[must_use]
pub fn not_small(root: &Path, section: &str) -> Option<String> {
    if !says_small_change(section) || !builders(root) || small_change(root, section) {
        return None;
    }
    Some(why_not(tree_lines(root), reviewed_from(root).max(UNDER)))
}

// What [`not_small`] says of a tree of `lines` code lines, None where git gave no diff, only one under `most` being small.
fn why_not(lines: Option<usize>, most: usize) -> String {
    match lines {
        None => "its section says small change, but git gave no diff to count its lines in - run the same command again".to_owned(),
        Some(n) if n < most => "its section says small change, but nothing outside `specs/` is changed yet, so nothing shows how large the work is - make the change first, then ask again".to_owned(),
        Some(n) => format!("its section says small change, but the tree changes {n} code lines ({COUNTED}) and only one under {most} (`small-change-lines`) is small, so the whole section and its plan review are owed - take the `**Small change.**` line out and answer what is asked below; the stub's blocks you deleted stand in `git show HEAD:<the task's file>`. Trim no code to pass"),
    }
}

// What is said of the size of the work in the tree `root` before its section is written, "" where nothing outside `specs/` is changed; with
// the form of a small change's section where the size allows one and `said`, that a section says so already, does not hold.
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none
#[must_use]
pub fn size_note(root: &Path, said: bool) -> String {
    let Some(work) = whole(root).filter(|w| !w.diff.is_empty()) else {
        return String::new();
    };
    let (n, most) = (work.lines, reviewed_from(root).max(UNDER));
    let form = if said || n >= most {
        String::new()
    } else {
        format!("; {}", form())
    };
    format!("this tree changes {n} code lines ({COUNTED}); a section may say `**Small change.**` under {most} (`small-change-lines`){form}")
}

// The section of a small change, for a builder whose work is one and whose section does not say so yet. It stood in every fix builder's page
// (S2535); what a process rule asks beside it, `make decide` says.
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.aims_answered_unreviewed
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.new_guard_asked_two
// PROCESS: BUILDER_STEP_WEIGHED.row_judged
fn form() -> String {
    format!("such a section owes no plan review and is two lines, a blank line between, in place of the stub's Approach block and question lists (keep and answer `Questions: Process change` where the task's `rule` names a rule):\n`**Small change.** <what changed and why>`\n{AIMS_FORM}\nand where it applies: a new guard or refusal, `**Guard.** (4) <...> (6) <...>` by docs/process/question-lists/hooks.md; a speed-up, `**Should take.** <each thing with its size or count and its rate, and the sum in processor seconds>; <n> times above`")
}

// The tasks the pool's log holds the tree `root` for whose work is a small change, each by its own section of `plan`.
pub(super) fn tasks(root: &Path, plan: &str) -> Vec<String> {
    let common = builders(root).then(|| karo_text::layout::common_dir(root));
    let trees = common.flatten();
    let trees = trees.map_or_else(Vec::new, |common| karo_text::builder_pool::read(&common));
    let sections = task_sections(plan);
    trees
        .into_iter()
        .filter(|t| t.tree == root)
        .flat_map(|t| t.tasks)
        .filter(|t| small_change(root, sections.get(t).map_or("", String::as_str)))
        .collect()
}

#[cfg(test)]
mod tests;
