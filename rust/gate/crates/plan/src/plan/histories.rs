// The decisions' cards and histories of a tree as they are read: each file by its path, a history in its parts, the tasks a text names and a
// reviewer note's text. `rule_history.rs` finds a rule's earlier attempts in them; the check of the decisions (`process_idents`) reads the
// same.

use std::collections::BTreeMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_core::plan::git_line;
use karo_text::names::STANDALONE;

use super::rule::HOME;

const NOTES: &str = "docs/process/reviewer-notes";

// A feature and its task ids, `481 T10, T20` or `F481.T10` - a bare id after a comma continuing the feature before it - or a standalone
// task's, `S12`.
static IDS: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"\bF?(\d{3})[ .](T\d+[a-z]?(?:, T\d+[a-z]?)*)\b|\b(S\d+[a-z]?)\b")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// A task's number and its letter: a late note's task, `S12a`, is another than its host's `S12`.
pub type Number = (u32, Option<char>);

// The number of the task id `id`, `T06` or `S12a`; none for any other word.
pub fn number(id: &str) -> Option<Number> {
    let own = id.get(1..).filter(|_| karo_text::py_text::is_task(id))?;
    let digits = own.trim_end_matches(|c: char| c.is_ascii_lowercase());
    Some((digits.parse().ok()?, own[digits.len()..].chars().next()))
}

// One id `ids` reads: the feature, the number and the id as written.
pub type HistoryRow = (String, Number, String);

// What `IDS` found, as the feature and its list of ids: a standalone task's feature is the word `standalone`.
fn found<'t>(c: &fancy_regex::Captures<'t>) -> (&'t str, &'t str) {
    let group = |i: usize| c.get(i).map(|m| m.as_str());
    match group(3) {
        Some(id) => (STANDALONE, id),
        None => (group(1).unwrap_or_default(), group(2).unwrap_or_default()),
    }
}

// Each `<feature> T<n>` id of `text`, in order, each once by its number: the feature, the number and the id as written
// (`483 T06`); a standalone task's `S12` as `standalone S12`.
pub fn ids(text: &str) -> Vec<HistoryRow> {
    let mut out: Vec<HistoryRow> = Vec::new();
    for c in IDS.captures_iter(text).map_while(Result::ok) {
        let (feature, list) = found(&c);
        for t in list.split(", ") {
            let n = number(t).unwrap_or_default();
            if !out.iter().any(|(f, m, _)| f == feature && *m == n) {
                out.push((feature.to_owned(), n, format!("{feature} {t}")));
            }
        }
    }
    out
}

// The last `<feature> T<n>` id of `text`: the feature and the task, of a list its last.
pub fn last_id(text: &str) -> Option<(&str, &str)> {
    let c = IDS.captures_iter(text).map_while(Result::ok).last()?;
    let (feature, list) = found(&c);
    Some((feature, list.rsplit(", ").next()?))
}

// The `.md` files directly under `sub`, as paths from `root`, sorted; none where it is no directory.
pub fn md_files(root: &Path, sub: &str) -> Vec<String> {
    let mut parts: Vec<String> = std::fs::read_dir(root.join(sub))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|f| {
            Path::new(f)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("md"))
        })
        .map(|f| format!("{sub}/{f}"))
        .collect();
    parts.sort();
    parts
}

// The item `id` of the reviewer's notes: its `<!-- item: RN-<n> -->` line to the next item's.
pub fn note(root: &Path, id: &str) -> Option<(String, String)> {
    let mark = format!("<!-- item: {id} -->");
    md_files(root, NOTES).into_iter().find_map(|file| {
        let text = std::fs::read_to_string(root.join(&file)).ok()?;
        let from = &text[text.find(&mark)?..];
        let end = from[mark.len()..]
            .find("<!-- item: ")
            .map_or(from.len(), |at| at + mark.len());
        Some((file, from[..end].to_owned()))
    })
}

// The parts' directory beside history.md.
pub const PARTS: &str = "history";

// Each file of `dir`'s history, its path under `dir` and its text: the `.md` parts in name order, then history.md; a file that
// cannot be read is left out.
pub fn files(dir: &Path) -> Vec<(String, String)> {
    let mut parts: Vec<String> = std::fs::read_dir(dir.join(PARTS))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".md"))
        .map(|n| format!("{PARTS}/{n}"))
        .collect();
    parts.sort();
    parts.push("history.md".to_owned());
    parts
        .into_iter()
        .filter_map(|rel| Some((std::fs::read_to_string(dir.join(&rel)).ok()?, rel)))
        .map(|(text, rel)| (rel, text))
        .collect()
}

// Cards and histories, each by its path from the tree's root.
pub(super) type Texts = BTreeMap<String, String>;

fn names(dir: &Path) -> Vec<String> {
    let found = std::fs::read_dir(dir).into_iter().flatten().flatten();
    found
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect()
}

// The cards and histories of `tree`, read once in a call that holds its reads.
pub(super) fn of(tree: &Path) -> Rc<Texts> {
    super::once::made("cards and histories", tree, || read(tree))
}

fn read(tree: &Path) -> Texts {
    let mut out = Texts::new();
    for ident in names(&tree.join(HOME)) {
        let dir = tree.join(HOME).join(&ident);
        let card = std::fs::read_to_string(dir.join("CLAUDE.md"));
        out.extend(card.map(|text| (super::rule::card_path(&ident), text)));
        for (rel, text) in files(&dir) {
            out.insert(format!("{HOME}/{ident}/{rel}"), text);
        }
    }
    out
}

// The decision whose file `path` is, "" for any other.
pub(super) fn ident_of(path: &str) -> &str {
    let own = path.strip_prefix(HOME).and_then(|p| p.strip_prefix('/'));
    own.and_then(|p| p.split_once('/')).unwrap_or_default().0
}

// The decisions that stand under `place`, an empty directory's among them.
pub(super) fn idents(place: &Path) -> Vec<String> {
    let mut all = names(&place.join(HOME));
    all.sort();
    all
}

// Is `path` a card, or a file of a history, as `read` takes them?
fn is_one(path: &str) -> bool {
    let ident = ident_of(path);
    let own = path.strip_prefix(&format!("{HOME}/{ident}/"));
    own.is_some_and(|own| match own.split_once('/') {
        None => own == "CLAUDE.md" || own == "history.md",
        Some((dir, part)) => dir == PARTS && !part.contains('/') && part.ends_with(".md"),
    })
}

// The cards and histories of `tree` as its commit `rev` has them: what stands in the tree, and from git only the files that differ, since
// git took 0.9 s to give them all (2026-12-28). With no such commit, the tree's as they stand.
pub(super) fn at(tree: &Path, rev: &str) -> Texts {
    let mut out = of(tree).as_ref().clone();
    let moved = git_line(
        tree,
        &["diff", "--name-only", "--no-renames", rev, "--", HOME],
    );
    let new = git_line(
        tree,
        &["ls-files", "--others", "--exclude-standard", "--", HOME],
    );
    let moved: Vec<&str> = moved.lines().chain(new.lines()).collect();
    let moved: Vec<&str> = moved.into_iter().filter(|p| is_one(p)).collect();
    let names: Vec<String> = moved.iter().map(|p| format!("{rev}:{p}")).collect();
    for (path, was) in moved.iter().zip(super::blobs(tree, &names)) {
        out.remove(*path);
        out.extend(was.map(|text| ((*path).to_owned(), text)));
    }
    out
}

// The file of a review bundle's folder that names the commit its other decisions are read at.
pub(super) const COMMIT: &str = "commit.md";

// The commit that the bundle's folder `place` names, "" where it names none.
pub(super) fn commit_of(place: &Path) -> String {
    let named = std::fs::read_to_string(place.join(COMMIT)).unwrap_or_default();
    named.trim().to_owned()
}

// The tree's, those of each decision that stands under `place` taken from there; an empty directory there takes a decision out. The
// tree's are those of the commit `place` names: what its builder writes while the review runs is the answer to what is searched for (S2027).
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.own_entry_left_out
pub(super) fn laid_over(tree: &Path, place: &Path) -> Texts {
    let there = idents(place);
    let mut out = at(tree, &commit_of(place));
    out.retain(|path, _| !there.iter().any(|i| i == ident_of(path)));
    out.extend(read(place));
    out
}

#[cfg(test)]
mod tests;
