// WHAT KIND OF WORK EACH OPEN TASK IS, by the marks its filing left: its kind and domain, its types, and what its `research:` field says.
// A hold of a whole category of tasks (`karo_lane::pool_hold::category`) is judged on these, so that it covers a task filed after it.
//
// The `research:` field is a list of words. `sources` says that the task's own work searches for sources or reads them, which is what
// costs; `physical` that it decides how something real was made and owes the research boxes; `rendering` that nothing is searched.

use super::lookup::{features, is_task_id, standalone_home, At, Which};
use super::{task_file, tasks};
use karo_os::change_kind;
use karo_text::names::STANDALONE;

// The word of the `research:` field that says a task's own work is an internet search for new sources.
// PROCESS: RESEARCH_WAITS_ON_SWITCH.tasks_passed_over
pub const SOURCES: &str = "sources";
// The field.
pub const RESEARCH: &str = "research";

// An open task and its marks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpenWork {
    // As the holds name it: `468 T108`, `standalone S12`.
    pub name: String,
    // Its kind's tag as written, `docs/map`; "" where it has none that reads.
    pub kind: String,
    pub types: Vec<String>,
    // The words of its `research:` field.
    pub research: Vec<String>,
}

// The words of a field's list, parted by commas.
fn listed(value: &str) -> Vec<String> {
    let words = value.split(',').map(str::trim).filter(|w| !w.is_empty());
    words.map(str::to_owned).collect()
}

// The kind's tag that `line` carries, as written; "" for none.
fn kind_of(line: &str) -> String {
    let tag = change_kind::of(line).and_then(Result::ok);
    tag.map_or_else(String::new, |t| t.written())
}

// The marks of the task the file `rel` holds in `text`; none where it cannot be read as one, or is finished.
fn of_file(rel: &str, text: &str) -> Option<OpenWork> {
    let name = rel.rsplit('/').next()?;
    let read = task_file::read(name, text).ok();
    let task = read.filter(|t| !t.finished())?;
    // a task moved out of a list may carry the tag in its title still
    let tag = task.other("kind").map_or_else(
        || task.title.clone(),
        |k| format!("{}{k}]", change_kind::OPEN),
    );
    let of_feature = task.id.strip_prefix('F').and_then(|id| id.split_once('.'));
    Some(OpenWork {
        name: of_feature.map_or_else(
            || format!("{STANDALONE} {}", task.id),
            |(feature, id)| format!("{feature} {id}"),
        ),
        kind: kind_of(&tag),
        types: listed(task.work_type.as_deref().unwrap_or_default()),
        research: listed(task.other(RESEARCH).unwrap_or_default()),
    })
}

// Every open task at `at`, the features' and the standalone ones, each with its marks.
//
// # Errors
// The revision that cannot be read.
pub fn open_work(at: At) -> Result<Vec<OpenWork>, String> {
    let mut homes = features(at, Which::Open)?;
    homes.push(standalone_home());
    let dirs: Vec<String> = homes.iter().map(|h| format!("{}/", h.path)).collect();
    // a revision's files, by one `git ls-tree` for them all; none for a tree
    let all = at.under(&dirs)?;
    let mut rels: Vec<String> = Vec::new();
    for (home, own) in homes.iter().zip(&dirs) {
        let mut files: Vec<String> = all
            .iter()
            .filter_map(|p| Some(p.strip_prefix(own.as_str())?.to_owned()))
            .collect();
        if matches!(at, At::Tree(_)) {
            files = at.files_of(&home.path)?;
            let parts = at.files_of(&format!("{own}{}", tasks::DIR))?;
            files.extend(parts.iter().map(|n| format!("{}/{n}", tasks::DIR)));
        }
        let open = files.iter().filter(|rel| holds_open(rel));
        // read from the spec root, where git reads many files by their ids in one call
        let root = own.trim_start_matches("specs/");
        rels.extend(open.map(|rel| format!("{root}{rel}")));
    }
    let mut texts = at.texts("specs", &rels);
    let read = rels.iter().filter_map(|rel| {
        let text = texts.remove(rel).flatten()?;
        of_file(rel, &text)
    });
    Ok(read.collect())
}

// Whether the path `rel` names a task's own file, `S12.md` or `F498.T06.md`.
fn own_file(rel: &str) -> bool {
    let name = rel.rsplit('/').next().unwrap_or_default();
    name.strip_suffix(".md").is_some_and(is_task_id)
}

// Whether the file `rel` of a home, by its path from it, may be an open task's own.
fn holds_open(rel: &str) -> bool {
    match rel.rsplit_once('/') {
        None => own_file(rel),
        Some((dir, _)) => dir == tasks::DIR && own_file(rel),
    }
}

#[cfg(test)]
mod tests;
