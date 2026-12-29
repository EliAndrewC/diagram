// The carry's path classifiers: a feature's own file, its plan and its tasks, a rolled-over part of the plan taken as the plan.

use karo_records::features::archive::plan_parts;

// Is `path` `specs/open/features/<feature>/<name>`?
#[must_use]
pub fn spec_file(path: &str, name: &str) -> bool {
    // in either layout of the spec directories
    karo_gate_core::spec_dir::feature_of(path).is_some_and(|(_, file)| file == name)
}

// Is `path` a feature's plan: `specs/open/features/<feature>/plan.md`, or a rolled-over part of it, `specs/open/features/<feature>/plan/<name>.md`, whose whole task
// sections merge by section as plan.md's do?
#[must_use]
pub fn plan_file(path: &str) -> bool {
    let part = one_down(path) && plan_parts::is_part(path);
    spec_file(path, "plan.md") || part
}

// Is `path` a feature's `specs/open/features/<feature>/tasks.md`?
#[must_use]
pub fn tasks_md(path: &str) -> bool {
    spec_file(path, "tasks.md")
}

// The feature directory of a feature's file or of a file one directory under it (`specs/open/features/<feature>/`, with its slash).
#[must_use]
pub fn feature_dir(path: &str) -> String {
    // where the path has it, in either layout
    if let Some(r) = karo_gate_core::spec_dir::read(path) {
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
    karo_gate_core::spec_dir::feature_of(path).is_some_and(|(_, file)| file.split('/').count() == 2)
}

#[cfg(test)]
mod tests;
