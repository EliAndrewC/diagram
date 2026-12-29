// The builder's own plan section: a code builder's stop point may ask it to write its plan section before `make
// decide`, and it does so with the Edit tool, so the band lets that Edit through. The file must be the open plan of the
// brief's feature, in the tree the brief holds - `plan.md` or a part of it that it lists (`plan_parts::files`) - and
// every place the `old_string` stands must be inside a section of one of the brief's tasks. A section's unfilled stub
// counts as one. A task that is a file of its own (a standalone `S123.md`, a feature's `F498.T06.md`) has its section
// there and in no plan: the open file's text under its header and its folded notes, which the task tools write. Any
// other Edit stays refused.

use std::path::{Path, PathBuf};

use serde_json::Value;

use karo_base::state::field;
use karo_os::plan_text::section_places;
use karo_records::features::archive::plan_parts;
use karo_records::features::{task_file, task_view};

// What a builder's brief says it owns: the tree it works in, its feature's number and its tasks.
pub(in super::super) struct Own {
    pub tree: PathBuf,
    pub feature: String,
    pub tasks: Vec<String>,
}

impl Own {
    // The brief's marker read as what it owns (`T12,T13` a task each); None where the brief holds no marker.
    pub(in super::super) fn of(brief: &str) -> Option<Self> {
        let m = karo_lane_facts::builder_brief::parse(brief)?;
        Some(Self {
            tree: m.tree,
            feature: m.feature,
            tasks: m.task.split(',').map(|t| t.trim().to_owned()).collect(),
        })
    }
}

// Whether the Edit `ti` writes only inside `own`'s plan sections.
pub(super) fn own_section(ti: &Value, own: &Own) -> bool {
    let file = Path::new(field(ti, "file_path"));
    // The feature's directory: the file's own, or a listed part's parent.
    let feature_dir = file.ancestors().skip(1).take(2).find(|d| {
        let (tree, at) = karo_records::features::lookup::place_of(d);
        tree == own.tree && at.starts_with("specs/")
    });
    let Some(dir) = feature_dir.filter(|d| {
        d.file_name().is_some_and(|n| {
            n.to_string_lossy()
                .starts_with(&format!("{}-", own.feature))
        })
    }) else {
        return false;
    };
    let in_plan = plan_parts::files(dir).iter().any(|f| f == file);
    if !in_plan && !own_file(dir, file, &own.tasks) {
        return false;
    }
    let (old, text) = (field(ti, "old_string"), std::fs::read_to_string(file));
    let Ok(text) = text else { return false };
    if old.is_empty() {
        return false;
    }
    let places: Vec<(usize, usize)> = if in_plan {
        own.tasks
            .iter()
            .flat_map(|t| section_places(&text, t))
            .collect()
    } else {
        file_section(&text).into_iter().collect()
    };
    let mut found = text.match_indices(old).peekable();
    found.peek().is_some()
        && found.all(|(at, _)| places.iter().any(|&(a, b)| a <= at && at + old.len() <= b))
}

// Whether `file` is the open file that one of `tasks` is in the feature directory `dir`.
fn own_file(dir: &Path, file: &Path, tasks: &[String]) -> bool {
    tasks
        .iter()
        .filter_map(|t| task_view::file_of(dir, t))
        .any(|(at, open)| open && at == file)
}

// Where the section stands in the `text` of a task's own file: past its header and its folded notes, to its end. None
// where its header cannot be read.
fn file_section(text: &str) -> Option<(usize, usize)> {
    let (_, body) = task_file::split(text).ok()?;
    let (_, section) = task_view::notes_of(body);
    Some((text.len() - section.len(), text.len()))
}
