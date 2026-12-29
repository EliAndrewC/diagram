// A tree's own task starts, kept by the start log's growth. Every tool call files its line by them, and the log holds every tree's
// starts since the first, so until S2299 each call read and parsed the whole of it, most of what was left of a call's cost after it.
// What is kept is this tree's rows alone, with the offset read to, in the tree's own git directory; a call reads what was appended since.

use std::path::Path;

use karo_base::transcript::grown::{self, Kept};
use karo_records::features::marks;
use karo_text::layout::own_git_dir;
use serde_json::Value;

use super::{text_of, Start};

// The version of what is kept: a change to what [`Own`] keeps, or how, takes a new one, so that every older kept file reads as foreign.
const VERSION: &str = "own-starts-2";

// The starts that count for one tree, in file order, each with its tree ("" where the row names none).
#[derive(Clone, Default)]
struct Own(Vec<(Start, String)>);

impl Kept for Own {
    fn save(&self, out: &mut String) {
        for row in &self.0 {
            out.push_str(&serde_json::json!(row).to_string());
            out.push('\n');
        }
    }

    fn load(lines: &[&str]) -> Option<Self> {
        let rows = lines.iter().map(|l| serde_json::from_str(l).ok());
        rows.collect::<Option<Vec<_>>>().map(Self)
    }
}

// One line of the log folded in: a start of this tree, or of none, is added, and an `unstart` takes back every earlier start of its
// feature and task in its tree, as `marks::live_starts` reads them.
fn fold(own: &mut Own, line: &[u8], root: &Path) {
    let Ok(row) = serde_json::from_slice::<Value>(line) else {
        return;
    };
    let tree = text_of(row.get("tree"));
    let undone = &row["unstart"];
    if undone.is_object() {
        let (feature, task) = (text_of(undone.get("feature")), text_of(undone.get("task")));
        own.0.retain(|((f, t, _), at)| {
            *f != feature || *t != task || !(at.is_empty() || *at == tree)
        });
        return;
    }
    let (feature, task) = (text_of(row.get("feature")), text_of(row.get("task")));
    let named = !feature.is_empty() && !task.is_empty();
    if named && (tree.is_empty() || marks::same_tree(Path::new(&tree), root)) {
        let at = karo_os::iso::parse(&text_of(row.get("utc")));
        own.0.push(((feature, task, at), tree));
    }
}

// The starts made in the tree at `root`, whose git common directory is `common`, and the bytes of the log read for them; none where there is no log.
pub(super) fn read(root: &Path, common: &Path) -> (Vec<Start>, u64) {
    let log = common.join(marks::STARTS);
    let dir = own_git_dir(root);
    let kept = dir.is_dir().then(|| dir.join("karo-kept-starts"));
    let stamp = grown::stamp(&[VERSION, &root.to_string_lossy()]);
    let starts = |own: &Own| own.0.iter().map(|(start, _)| start.clone()).collect();
    let mut step = |own: &mut Own, line: &[u8]| fold(own, line, root);
    grown::folded(&log, kept.as_deref(), &stamp, &mut step, starts).unwrap_or_default()
}

#[cfg(test)]
mod tests;
