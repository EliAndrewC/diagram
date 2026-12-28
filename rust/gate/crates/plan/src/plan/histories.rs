// The decisions' cards and histories of a tree as they are read: each file by its path, a history in its parts, the tasks a text names and a
// reviewer note's text. `rule_history.rs` finds a rule's earlier attempts in them; the check of the decisions (`process_idents`) reads the
// same.

use std::collections::BTreeMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_text::names::STANDALONE;

use super::rule::HOME;

const NOTES: &str = "docs/process/reviewer-notes";

// A feature and its task ids, `481 T10, T20` or `F481.T10` - a bare id after a comma continuing the feature before it - or a standalone
// task's, `S12`.
static IDS: LazyLock<Regex> = LazyLock::new(|| {
    l7r_text::regex::build(r"\bF?(\d{3})[ .](T\d+[a-z]?(?:, T\d+[a-z]?)*)\b|\b(S\d+[a-z]?)\b")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// A task's number and its letter: a late note's task, `S12a`, is another than its host's `S12`.
pub type Number = (u32, Option<char>);

// The number of the task id `id`, `T06` or `S12a`; none for any other word.
pub fn number(id: &str) -> Option<Number> {
    let own = id.get(1..).filter(|_| l7r_text::py_text::is_task(id))?;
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

// The tree's, those of each decision that stands under `place` taken from there; an empty directory there takes a decision out.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.own_entry_left_out
pub(super) fn laid_over(tree: &Path, place: &Path) -> Texts {
    let there = idents(place);
    let mut out = of(tree).as_ref().clone();
    out.retain(|path, _| !there.iter().any(|i| i == ident_of(path)));
    out.extend(read(place));
    out
}

#[cfg(test)]
mod tests;
