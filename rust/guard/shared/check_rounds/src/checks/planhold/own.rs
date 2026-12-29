// The held text that stands in a task's own file (a standalone `S123.md`, a feature's `F498.T06.md`): the whole plan a review reads has its
// text after plan.md's, so a hold that looked in plan.md and its parts alone would hold nothing of it.
//
// The files are found once, as the hold is taken, since that reads every task file of the feature or of the standalone tasks; each later
// call reads the hold's own files alone.

use std::path::Path;

use serde_json::{json, Value};

use karo_os::plan_text::{blocks, section_places};
use karo_records::features::archive::plan_parts::SERIES;
use karo_records::features::task_file::{self, Listed};
use karo_records::features::{lookup, task_view};

use super::text;

// The files of `root` that hold task `task`'s section, or the blocks `keys`, each an object: the `file` from the root and, for a block, its
// `key` in the whole plan and `within` the file, where a heading that an earlier file has too is numbered from the file's first.
pub(super) fn found(root: &Path, feature: &str, task: &str, keys: &[String]) -> Vec<Value> {
    let Some(dir) = lookup::dir_named(root, feature) else {
        return Vec::new();
    };
    let files = task_view::of_dir(&dir);
    if !task.is_empty() {
        let own = task_view::holding(&files, task).filter(|f| f.open);
        return own.map(|f| json!({"file": f.path})).into_iter().collect();
    }
    let mut whole = task_view::apart(&SERIES.full(&dir), &files);
    let mut out = Vec::new();
    let mut starts = Vec::new();
    for f in files.iter().filter(|f| f.open) {
        whole = task_view::with_sections(whole, std::slice::from_ref(f), true);
        let shown = task_view::section(f);
        starts.push((whole.len() - shown.len(), shown, &f.path));
    }
    for (key, _, at) in blocks(&whole) {
        let last = starts.partition_point(|(start, ..)| *start <= at);
        if last == 0 || !keys.contains(&key) {
            continue;
        }
        let (start, shown, path) = &starts[last - 1];
        let here = |(_, b, a): &(String, String, usize)| start + a == at && !b.is_empty();
        if let Some((within, ..)) = blocks(shown).into_iter().find(here) {
            out.push(json!({"file": path, "key": key, "within": within}));
        }
    }
    out
}

// The files hold `h` found its text in, each once.
pub(super) fn files(h: &Value) -> Vec<&str> {
    let mut out: Vec<&str> = entries(h).map(|e| text(e, "file")).collect();
    out.dedup();
    out
}

fn entries(h: &Value) -> impl Iterator<Item = &Value> {
    h.get("own").and_then(Value::as_array).into_iter().flatten()
}

// Whether the block `key` of hold `h` stands in a task's own file.
pub(super) fn has(h: &Value, key: &str) -> bool {
    entries(h).any(|e| text(e, "key") == key)
}

// The places hold `h`'s text stands in `body`, its task file `rel`'s text, as byte spans in document order. The review read the file's text
// trimmed, and under a heading made of its title where it has none of its own, so each place is moved to where the file has it.
pub(super) fn places(rel: &str, body: &str, h: &Value) -> Vec<(usize, usize)> {
    let name = rel.rsplit('/').next().unwrap_or_default();
    let listed = Listed {
        path: rel.to_owned(),
        open: true,
        task: task_file::read(name, body),
    };
    let shown = task_view::section(&listed);
    let own = listed
        .task
        .as_ref()
        .map_or("", |t| task_view::notes_of(&t.text).1.trim());
    let Some(start) = body.rfind(own).filter(|_| !shown.is_empty()) else {
        return Vec::new();
    };
    let heading = shown.trim_end().len() - own.len();
    let task = text(h, "task");
    let spans: Vec<(usize, usize)> = if task.is_empty() {
        let mine: Vec<&str> = entries(h)
            .filter(|e| text(e, "file") == rel)
            .map(|e| text(e, "within"))
            .collect();
        blocks(&shown)
            .into_iter()
            .filter(|(k, ..)| mine.contains(&k.as_str()))
            .map(|(_, b, at)| (at, at + b.len()))
            .collect()
    } else {
        section_places(&shown, task)
    };
    let moved = |at: usize| start + at.saturating_sub(heading).min(own.len());
    let spans = spans.into_iter().map(|(a, b)| (moved(a), moved(b)));
    spans.filter(|(a, b)| a < b).collect()
}

#[cfg(test)]
mod tests;
