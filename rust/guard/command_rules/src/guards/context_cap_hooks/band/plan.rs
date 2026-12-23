// THE BUILDER'S OWN PLAN SECTION (497 T82): at review-tier `builder` a code builder's stop point asks it to write its plan section
// before `make decide`, and it writes it with the Edit tool; 3 of the 54 band refusals of 2026-12-19 (494 T88) were that Edit. The
// band lets through an Edit of the open plan of the brief's feature in the tree its brief holds - `plan.md` or a rolled-over part
// `plan/<name>.md` that it lists (`plan_parts::files`), where 497's stubs stand (477 T329) - every place its `old_string`
// stands inside a section of one of the brief's tasks (`l7r_base::plan_text::section_places`, so its unfilled stub too). Any other
// Edit - a source file, another task's section, a text that is not there - stays refused.
// GUARD_EDIT_OK: 497 T82 - fixing a guard that fires on correct work: the band refused the builder's own plan-section Edit

use std::path::{Path, PathBuf};

use serde_json::Value;

use l7r_base::plan_text::section_places;
use l7r_base::state::field;
use l7r_records::features::archive::plan_parts;

// What a builder's brief says it owns: the tree it works in, its feature's number and its tasks.
pub(in super::super) struct Own {
    pub tree: PathBuf,
    pub feature: String,
    pub tasks: Vec<String>,
}

impl Own {
    // The brief's marker read as what it owns (`T12,T13` a task each); None where the brief holds no marker.
    pub(in super::super) fn of(brief: &str) -> Option<Self> {
        let m = l7r_lane::builder_brief::parse(brief)?;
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
    // the feature's directory: the file's own, or a rolled-over part's parent
    let feature_dir = file.ancestors().skip(1).take(2).find(|d| {
        let (tree, at) = l7r_records::features::lookup::place_of(d);
        tree == own.tree && at.starts_with("specs/")
    });
    let in_feature = feature_dir.is_some_and(|d| {
        d.file_name().is_some_and(|n| {
            n.to_string_lossy()
                .starts_with(&format!("{}-", own.feature))
        }) && plan_parts::files(d).iter().any(|f| f == file)
    });
    if !in_feature {
        return false;
    }
    let (old, text) = (field(ti, "old_string"), std::fs::read_to_string(file));
    let Ok(text) = text else { return false };
    if old.is_empty() {
        return false;
    }
    let places: Vec<(usize, usize)> = own
        .tasks
        .iter()
        .flat_map(|t| section_places(&text, t))
        .collect();
    let mut found = text.match_indices(old).peekable();
    found.peek().is_some()
        && found.all(|(at, _)| places.iter().any(|&(a, b)| a <= at && at + old.len() <= b))
}
