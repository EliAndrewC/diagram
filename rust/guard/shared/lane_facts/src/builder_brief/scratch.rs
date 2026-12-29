// Where a builder's scratch files go, in the one form that the brief prints and the guard opens.

use std::path::{Path, PathBuf};

use crate::builds_outside;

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

// How the path of its large scratch opens (a build, a copy of the repository, 1 GB or more), by the same name in
// [`large_scratch_home`], `common` being the common git directory. `/tmp` is on the smaller disk, which the trees of one replay left at 18
// GB free on 2026-12-26, and five builders' copies filled by 11 GB in 26 minutes on 2026-12-29. The landing of its task clears it, and the
// hourly disk sweep (`scratch_sweep_hooks/sweep/hourly.rs`) takes whole after three days what a builder that landed nothing forgot.
// PROCESS: WHO_MAY_WRITE_WHERE.builder_confined
#[must_use]
pub fn large_scratch(common: &Path, feature: &str, task: &str) -> String {
    let own = scratch(feature, task);
    let name = own.trim_start_matches("/tmp/");
    format!("{}/{name}", large_scratch_home(common).display())
}

// The folder the large scratch of every builder stands in: the external drive's while it is there, else one on the repository's own disk.
// `scripts/gates/karo-gate.sh` names the same one as it refuses a copy or a target folder in `/tmp`.
// PROCESS: WHO_MAY_WRITE_WHERE.builder_confined
#[must_use]
pub fn large_scratch_home(common: &Path) -> PathBuf {
    builds_outside::scratch(common).unwrap_or_else(|| kept(common))
}

// Every folder it may stand in now, the one named for new scratch first: a drive that came back after a brief was printed leaves some in
// the other.
#[must_use]
pub fn large_scratch_homes(common: &Path) -> Vec<PathBuf> {
    let drive = builds_outside::scratch(common);
    drive.into_iter().chain([kept(common)]).collect()
}

fn kept(common: &Path) -> PathBuf {
    common.join("karo-tmp-kept/builders")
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
    use super::{large_scratch, large_scratch_homes, scratch};
    use crate::builds_outside::{scratch_over, AT, MARKER};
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
        let kept = "/d/.git/karo-tmp-kept/builders";
        assert_eq!(
            at("standalone", "S1582"),
            format!("{kept}/standalone-s1582-")
        );
        assert_eq!(at("main", "464:T169"), format!("{kept}/464-t169-"));
    }

    // Catches scratch sent to a drive that is not there, or kept off one that is; the folder left out while the other is named; and a folder
    // named `scratch` with no marker beside it taken for the drive's.
    // Asserts WHO_MAY_WRITE_WHERE.builder_confined.
    #[test]
    fn a_task_s_large_scratch_is_on_the_external_drive_while_its_marker_is_there() {
        let d = karo_os::tempdir::TempDir::new("scratch-drive");
        let (common, drive) = (d.path().join("c/.git"), d.path().join("ext"));
        for made in [&common, &drive, &d.path().join("c/.settings")] {
            std::fs::create_dir_all(made).unwrap();
        }
        let row = |takes: &str, value: &str| serde_json::json!({"takes": takes, "default": value});
        let list = serde_json::json!({
            AT: row("folder", &drive.to_string_lossy()), "builds-outside": row("trees", "")
        });
        std::fs::write(d.path().join("c/.settings/knobs.json"), list.to_string()).unwrap();
        let kept = common.join("karo-tmp-kept/builders");
        let own = |home: &Path| format!("{}/532-t92-", home.display());
        assert_eq!(large_scratch(&common, "532", "T92"), own(&kept));
        assert_eq!(large_scratch_homes(&common), [kept.clone()]);
        let out = drive.join("scratch");
        assert_eq!(scratch_over(&out.join("532-t92-copy/x")), None);
        std::fs::write(drive.join(MARKER), "").unwrap();
        assert_eq!(large_scratch(&common, "532", "T92"), own(&out));
        assert_eq!(large_scratch_homes(&common), [out.clone(), kept]);
        assert_eq!(scratch_over(&out.join("532-t92-copy/x")), Some(&*out));
        assert_eq!(scratch_over(&drive.join("b1/x")), None);
    }
}
