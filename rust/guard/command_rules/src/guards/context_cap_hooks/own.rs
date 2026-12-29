// A builder's own task: the feature and task it serves, read from its brief's marker line (`BUILDER-BRIEF <feature>
// T<n> ...`), else from the marker the lane's runner puts on its process (`KARO_LANE_AGENT`, `run-<feature>-T<n>`); a
// standalone task's are `BUILDER-BRIEF standalone S<n>` and `run-standalone-S<n>`. A
// repair's marker (`main r<n>`, `run-<feature>-r<n>`) names no task to be landed. Nothing else stands in: a tree's last
// started task and the event log's lines may be another builder's, and read as this one's they name the wrong handoff
// and refuse a resume for a task it never served.

use std::path::Path;

use karo_lane_facts::builder_brief::parse;

// The feature (as the marker names it: its number, a directory's whole name, or `standalone`) and the task (`T59`,
// `S104`, or a list as `T12,T13`) a builder serves.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Own {
    pub feature: String,
    pub task: String,
}

// The builder's own task: its `brief`'s marker, else the runner's marker `lane`; None for a repair's, or where neither names one.
// PROCESS: BUILDER_CONTEXT_CAP.resume_refused
// PROCESS: BUILDER_CONTEXT_CAP.handoff_exit
pub(super) fn of(brief: &str, lane: Option<&str>) -> Option<Own> {
    if let Some(m) = parse(brief) {
        served(&m.feature, &m.task)
    } else {
        let (feature, task) = lane?.trim().strip_prefix("run-")?.split_once('-')?;
        served(feature, task)
    }
}

// A task where `task` names one: `T` or `S` and a digit first, then only letters, digits, `,` and `-` (a name safe in a file's name).
fn served(feature: &str, task: &str) -> Option<Own> {
    let mut chars = task.chars();
    let named = matches!(chars.next(), Some('T' | 'S'))
        && chars.next().is_some_and(|c| c.is_ascii_digit())
        && task
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == ',' || c == '-');
    (named && !feature.is_empty()).then(|| Own {
        feature: feature.to_owned(),
        task: task.to_owned(),
    })
}

// The name of the one feature directory under `root` that is named `<word>` or `<word>-*`; `word` as it is where none
// or several are found.
pub(super) fn feature_dir(root: &Path, word: &str) -> String {
    // A directory named `word` whole is among the hits, so where it stands beside another the answer is still its name.
    match karo_records::features::spec_dir::matching(root, word).as_slice() {
        [one] => karo_records::features::spec_dir::name(one),
        _ => word.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BRIEF: &str = "BUILDER-BRIEF 491 T06 KIND=fix JOBS=1 TREE=/pool/b2\nSTOP POINT (fix): x";

    fn own(feature: &str, task: &str) -> Own {
        Own {
            feature: feature.to_owned(),
            task: task.to_owned(),
        }
    }

    // The brief's marker comes first, the runner's after it; a repair's brief names no task, and the runner's marker
    // never stands in for it.
    #[test]
    fn a_builders_task_is_its_briefs_then_its_runners() {
        // Asserts BUILDER_CONTEXT_CAP.resume_refused.
        assert_eq!(of(BRIEF, Some("run-496-T08")), Some(own("491", "T06")));
        let repair = "BUILDER-BRIEF main r635 KIND=fix JOBS=1 TREE=/pool/b3\n";
        assert_eq!(of(repair, Some("run-496-T08")), None);
        assert_eq!(
            of("no marker", Some("run-477-T416")),
            Some(own("477", "T416"))
        );
        assert_eq!(
            of("no marker", Some(" run-477-T12,T13 ")),
            Some(own("477", "T12,T13"))
        );
        // a standalone task's, named by its `S` id
        let alone = "BUILDER-BRIEF standalone S104 KIND=fix JOBS=1 TREE=/pool/b3\n";
        assert_eq!(of(alone, None), Some(own("standalone", "S104")));
        assert_eq!(
            of("no marker", Some("run-standalone-S104")),
            Some(own("standalone", "S104"))
        );
        for lane in [
            None,
            Some("run-477-r492"),
            Some("lane-9"),
            Some("run-477"),
            Some("run--T1"),
        ] {
            assert_eq!(of("no marker", lane), None, "{lane:?}");
        }
        // a word no file name may carry, or no task's form, names none
        for task in ["T1/../x", "T", "S", "Tx1", "r1"] {
            assert_eq!(served("451", task), None, "{task}");
        }
    }

    #[test]
    fn a_feature_word_reads_as_its_one_directory() {
        let d = karo_os::tempdir::TempDir::new("context-cap-own-feature");
        for n in ["451-x", "452-a", "452-b", "main"] {
            std::fs::create_dir_all(d.path().join("specs/open/features").join(n)).unwrap();
        }
        std::fs::write(d.path().join("specs/open/features/453-file"), "").unwrap();
        assert_eq!(feature_dir(d.path(), "451"), "451-x");
        assert_eq!(feature_dir(d.path(), "451-x"), "451-x");
        // A feature may also stand under `specs/open/features/`.
        std::fs::create_dir_all(d.path().join("specs/open/features/498-y")).unwrap();
        assert_eq!(feature_dir(d.path(), "498"), "498-y");
        assert_eq!(feature_dir(d.path(), "standalone"), "standalone-tasks");
        assert_eq!(feature_dir(d.path(), "main"), "main");
        assert_eq!(feature_dir(d.path(), "452"), "452");
        assert_eq!(feature_dir(d.path(), "453"), "453");
    }
}
