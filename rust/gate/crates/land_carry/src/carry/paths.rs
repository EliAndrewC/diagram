// The carry's path classifiers: a feature's own file, its plan and its tasks, a rolled-over part of either taken as the file it was cut
// from.

use std::path::Path;

use l7r_records::features::archive::{plan_parts, tasks_parts};
use l7r_records::features::lookup;

use super::RECORD;

// Is `path` `specs/open/features/<feature>/<name>`?
#[must_use]
pub fn spec_file(path: &str, name: &str) -> bool {
    // in either layout of the spec directories
    l7r_gate_core::spec_dir::feature_of(path).is_some_and(|(_, file)| file == name)
}

// Is `path` a plan review record: a feature's, or the one beside the standalone tasks, which [`spec_file`] takes for no feature's file?
#[must_use]
pub fn record_file(path: &str) -> bool {
    let home = |dir: &str| lookup::is_home_dir(Path::new(dir));
    spec_file(path, RECORD) || path.strip_suffix(RECORD).is_some_and(home)
}

// Is `path` a feature's plan: `specs/open/features/<feature>/plan.md`, or a rolled-over part of it, `specs/open/features/<feature>/plan/<name>.md`, whose whole task
// sections merge by section as plan.md's do?
#[must_use]
pub fn plan_file(path: &str) -> bool {
    let part = one_down(path) && plan_parts::is_part(path);
    spec_file(path, "plan.md") || part
}

// Is `path` a feature's `specs/open/features/<feature>/tasks.md`, or a rolled-over part of it, `specs/open/features/<feature>/tasks/<name>.md`, whose boxes merge as
// tasks.md's do?
#[must_use]
pub fn tasks_md(path: &str) -> bool {
    let part = one_down(path) && tasks_parts::is_part(path);
    spec_file(path, "tasks.md") || part
}

// The feature directory of a feature's file or of a file one directory under it (`specs/open/features/<feature>/`, with its slash).
#[must_use]
pub fn feature_dir(path: &str) -> String {
    // where the path has it, in either layout
    if let Some(r) = l7r_gate_core::spec_dir::read(path) {
        return format!("{}/", r.home);
    }
    let mut parts = path.splitn(3, '/');
    format!(
        "{}/{}/",
        parts.next().unwrap_or(""),
        parts.next().unwrap_or("")
    )
}

// Whether `path` is a feature's file one directory under it (`plan/<name>.md`), either layout.
fn one_down(path: &str) -> bool {
    l7r_gate_core::spec_dir::feature_of(path).is_some_and(|(_, file)| file.split('/').count() == 2)
}

#[cfg(test)]
mod tests;
