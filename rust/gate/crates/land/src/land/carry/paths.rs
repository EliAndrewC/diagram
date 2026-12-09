//! The carry's path classifiers: a feature's own file, its plan and its tasks, a rolled-over part of either taken as the file it
//! was cut from (477 T329, T330).

use l7r_shared::speckit::archive::{plan_parts, tasks_parts};

/// Is `path` `specs/<feature>/<name>`?
pub(in crate::land) fn spec_file(path: &str, name: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    parts.len() == 3 && parts[0] == "specs" && parts[2] == name
}

/// Is `path` a feature's plan: `specs/<feature>/plan.md`, or a rolled-over part of it, `specs/<feature>/plan/<name>.md`, whose
/// whole task sections merge by section as plan.md's do (477 T238, T329)?
pub(in crate::land) fn plan_file(path: &str) -> bool {
    let part = path.split('/').count() == 4 && plan_parts::is_part(path);
    spec_file(path, "plan.md") || part
}

/// Is `path` a feature's `specs/<feature>/tasks.md`, or a rolled-over part of it, `specs/<feature>/tasks/<name>.md`, whose boxes
/// merge as tasks.md's do (477 T330)?
#[must_use]
pub fn tasks_md(path: &str) -> bool {
    let part = path.split('/').count() == 4 && tasks_parts::is_part(path);
    spec_file(path, "tasks.md") || part
}

/// The feature directory of a feature's file or of a file one directory under it (`specs/<feature>/`, with its slash).
pub(in crate::land) fn feature_dir(path: &str) -> String {
    let mut parts = path.splitn(3, '/');
    format!(
        "{}/{}/",
        parts.next().unwrap_or(""),
        parts.next().unwrap_or("")
    )
}
