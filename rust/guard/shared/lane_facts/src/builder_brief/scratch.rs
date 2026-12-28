// Where a builder's scratch files go, in the one form that the brief prints and the guard opens.

use std::path::{Path, PathBuf};

// How the path of a builder's scratch files opens for its task `task` of `feature` (`/tmp/497-t81-`): the brief prints it, the builder
// confinement opens it and the landing's sweep removes what it names. It names the feature too, so that builders of two features' T01 never
// share a file; a repair's task names its feature already (`464:T169`: `/tmp/464-t169-`).
// PROCESS: WHO_MAY_WRITE_WHERE.builder_confined
#[must_use]
pub fn scratch(feature: &str, task: &str) -> String {
    let named = if task.contains(':') {
        task.replace(':', "-")
    } else {
        format!("{feature}-{task}")
    };
    format!("/tmp/{}-", named.to_lowercase())
}

// How the path of its large scratch opens (1 GB or more in all, as `docs/instructions/builder/measurement.md` says), by the same name on the
// repository's own disk, `common` being the common git directory. `/tmp` is on the smaller disk, which the trees of one replay left at 18
// GB free on 2026-12-26. The folder is one that the hourly disk sweep empties (`scratch_sweep_hooks/sweep/hourly.rs`), entry by entry of each
// group in it, so a copy the builder forgot goes whole after three days.
// PROCESS: WHO_MAY_WRITE_WHERE.builder_confined
#[must_use]
pub fn large_scratch(common: &Path, feature: &str, task: &str) -> String {
    let own = scratch(feature, task);
    let name = own.trim_start_matches("/tmp/");
    format!("{}/{name}", large_scratch_home(common).display())
}

// The folder the large scratch of every builder stands in.
#[must_use]
pub fn large_scratch_home(common: &Path) -> PathBuf {
    common.join("l7r-tmp-kept/builders")
}

// How the path of a build folder of its own opens: a tree is built in `~/.cache/l7r-cargo-target/<the tree's name>`, so a copy made in
// its large scratch builds under that copy's name.
// PROCESS: WHO_MAY_WRITE_WHERE.builder_confined
#[must_use]
pub fn scratch_build(home: &str, feature: &str, task: &str) -> String {
    let own = scratch(feature, task);
    let name = own.trim_start_matches("/tmp/");
    format!("{home}/.cache/l7r-cargo-target/{name}")
}

#[cfg(test)]
mod tests {
    use super::{large_scratch, scratch};
    use std::path::Path;

    // Catches a prefix that two features' tasks share, and a repair's task read as its feature's.
    // Asserts WHO_MAY_WRITE_WHERE.builder_confined.
    #[test]
    fn a_task_s_scratch_names_its_feature_and_a_repair_s_the_feature_it_repairs() {
        assert_eq!(scratch("497", "T81"), "/tmp/497-t81-");
        assert_eq!(scratch("main", "464:T169"), "/tmp/464-t169-");
        assert_eq!(scratch("main", "r12"), "/tmp/main-r12-");
    }

    // Catches a large scratch outside the folder the hourly sweep empties, or under another name than the task's own.
    // Asserts WHO_MAY_WRITE_WHERE.builder_confined.
    #[test]
    fn a_task_s_large_scratch_has_the_same_name_in_the_folder_the_sweep_empties() {
        let at = |f, t| large_scratch(Path::new("/d/.git"), f, t);
        let kept = "/d/.git/l7r-tmp-kept/builders";
        assert_eq!(
            at("standalone", "S1582"),
            format!("{kept}/standalone-s1582-")
        );
        assert_eq!(at("main", "464:T169"), format!("{kept}/464-t169-"));
    }
}
