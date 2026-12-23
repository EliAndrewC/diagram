// A BUILDER'S OWN TASK (494 T59): the feature and task a builder serves, read from its own brief's marker line
// (`BUILDER-BRIEF <feature> T<n> ...`, `l7r_lane::builder_brief::parse`), else from the lane runner's marker on its process
// (`L7R_LANE_AGENT`, `run-<feature>-T<n>`, the form `l7r_lane_dispatch::dispatch::run::marker` writes). A repair's (`main r<n>`,
// `run-<feature>-r<n>`) names no task to be landed, and nothing else stands in: no other tree's started task, no line of the event
// log. WHY: on 2026-12-19 two 491 T06 runner builders were told to write `l7r-handoffs/T08-<id>.md`, and a resume of the builder of
// repair r635 was refused as "its task T08 has landed or is ticked" - the task read where no brief was asked was the coordinator
// tree's last start, 496 T08, or a task its own commands' log lines carried.

use std::path::Path;

use l7r_lane::builder_brief::parse;

// The feature (as the marker names it, `494` or a directory's whole name) and the task (`T59`, or a list as `T12,T13`) a builder
// serves.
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

// A task where `task` names one: `T` and a digit first, then only letters, digits, `,` and `-` (a name safe in a file's name).
fn served(feature: &str, task: &str) -> Option<Own> {
    let mut chars = task.chars();
    let named = chars.next() == Some('T')
        && chars.next().is_some_and(|c| c.is_ascii_digit())
        && task
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == ',' || c == '-');
    (named && !feature.is_empty()).then(|| Own {
        feature: feature.to_owned(),
        task: task.to_owned(),
    })
}

// The feature directory `word` names under `root`, in either layout: the one named `<word>`, else the one named `<word>-*`; the word as it
// is where none or several are found.
pub(super) fn feature_dir(root: &Path, word: &str) -> String {
    // the directory named `word` whole is among the hits, so beside another it is the word itself that is given
    match l7r_records::features::spec_dir::matching(root, word).as_slice() {
        [one] => l7r_records::features::spec_dir::name(one),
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

    // 494 T59: the brief's marker first, the runner's marker after it; a repair names none, and the runner's marker never stands
    // in for a brief's repair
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
        for task in ["T1/../x", "T", "Tx1", "r1"] {
            assert_eq!(served("451", task), None, "{task}");
        }
    }

    #[test]
    fn a_feature_word_reads_as_its_one_directory() {
        let d = l7r_base::tempdir::TempDir::new("context-cap-own-feature");
        for n in ["451-x", "452-a", "452-b", "main"] {
            std::fs::create_dir_all(d.path().join("specs").join(n)).unwrap();
        }
        std::fs::write(d.path().join("specs/453-file"), "").unwrap();
        assert_eq!(feature_dir(d.path(), "451"), "451-x");
        assert_eq!(feature_dir(d.path(), "451-x"), "451-x");
        // the new layout (498 T05)
        std::fs::create_dir_all(d.path().join("specs/open/features/498-y")).unwrap();
        assert_eq!(feature_dir(d.path(), "498"), "498-y");
        assert_eq!(feature_dir(d.path(), "main"), "main");
        assert_eq!(feature_dir(d.path(), "452"), "452");
        assert_eq!(feature_dir(d.path(), "453"), "453");
    }
}
