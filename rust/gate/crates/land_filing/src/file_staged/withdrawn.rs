// The move `make task-withdraw` stages: a task's open file taken out of the index, its closed one, with the field `withdrawn`, put in.
// The command commits nothing, so the filing's refusal of staged work spares that move and its commit takes both ends.

use std::path::Path;

use karo_gate_core::spec_dir;
use karo_records::features::{task_file, task_view};

use super::super::unfinished::git;

// The open and the closed path of the task whose file, open or closed, is `path`: a standalone task's or a feature's; none for any
// other path.
fn ends(path: &str) -> Option<(String, String)> {
    let (dir, name) = path.rsplit_once('/').filter(|(_, n)| n.ends_with(".md"))?;
    if let "specs/open/standalone-tasks" | "specs/closed/standalone-tasks" = dir {
        let at = |folder: &str| format!("specs/{folder}/standalone-tasks/{name}");
        return Some((at("open"), at("closed")));
    }
    let (_, file) = spec_dir::feature_of(path)?;
    let home = path.strip_suffix(file)?;
    let own = file.strip_suffix(name)?;
    matches!(own, "tasks/" | "tasks/closed/").then(|| {
        (
            format!("{home}tasks/{name}"),
            format!("{home}tasks/closed/{name}"),
        )
    })
}

// Whether a staged `path` is an end of such a move: HEAD holds the task's open file, the index does not, and the closed file there says
// it was withdrawn. A closed file edited later is none, nor is a deletion with no closed file beside it.
pub fn only(tree: &Path, path: &str) -> bool {
    let Some((open, closed)) = ends(path) else {
        return false;
    };
    let shown = |rev: &str, p: &str| {
        let (rc, out) = git(tree, &["show", &format!("{rev}:{p}")]).ok()?;
        (rc == 0).then_some(out)
    };
    let says = |text: String| {
        task_file::split(&text)
            .is_ok_and(|(f, _)| f.iter().any(|(k, _)| *k == task_view::WITHDRAWN))
    };
    shown("HEAD", &open).is_some()
        && shown("", &open).is_none()
        && shown("", &closed).is_some_and(says)
}
