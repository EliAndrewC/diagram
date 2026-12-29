// Which command lines are a hand-in or a filing, and whose tree each is.

use std::path::{Path, PathBuf};

use karo_text::builder_pool::Tree;

use super::{asked, of, runs, Run, Work};

// The work of the command whose words are `words`.
fn work(words: &[&str]) -> Option<Work> {
    asked(words.join("\0").as_bytes()).map(|(w, _)| w)
}

#[test]
fn a_run_is_known_by_its_goal_or_verb_and_never_by_a_mention() {
    let hand_in = ["/usr/bin/make", "builder-done", "T=T58", "F=502"];
    assert_eq!(work(&hand_in), Some(Work::HandIn));
    assert_eq!(work(&["make", "task-add", "F=502"]), Some(Work::Filing));
    assert_eq!(
        work(&["/x/karo-gate-1a2b", "land", "--hand-in", "T58", "502"]),
        Some(Work::HandIn)
    );
    assert_eq!(
        work(&["/x/karo-gate", "task-add", "502"]),
        Some(Work::Filing)
    );
    for other in [
        &["bash", "-c", "make builder-done T=T58"][..],
        &["make", "builder-checks", "NOTE=before builder-done"],
        &["/x/karo-gate", "land", "--tick"],
        &["claude", "-p"],
        &[""],
    ] {
        assert_eq!(work(other), None, "{other:?}");
    }
}

fn tree() -> Tree {
    Tree {
        tree: PathBuf::from("/w/light6"),
        feature: "502".to_owned(),
        tasks: vec!["T58".to_owned(), "T59".to_owned()],
        since: String::new(),
    }
}

#[test]
fn a_run_is_the_trees_by_its_directory_or_by_the_tasks_it_hands_in() {
    let run = |work, dir: &str, names: Option<(&str, &str)>| Run {
        work,
        dir: PathBuf::from(dir),
        names: names.map(|(t, f)| (t.to_owned(), f.to_owned())),
    };
    let said = |r: Run| of(&tree(), &[r]);
    assert_eq!(
        said(run(Work::Filing, "/w/light6/rust", None)),
        Some(Work::Filing)
    );
    assert_eq!(said(run(Work::Filing, "/w/light60", None)), None);
    // asked from the coordinator's tree, by the feature's number or its name
    for (tasks, feature, want) in [
        ("T58", "502", Some(Work::HandIn)),
        ("T7,T59", "502-lane-builder-followups-9", Some(Work::HandIn)),
        ("T7 T8", "502", None),
        ("T58", "503", None),
    ] {
        let r = run(Work::HandIn, "/w/coordinator", Some((tasks, feature)));
        assert_eq!(said(r), want, "{tasks} {feature}");
    }
    let both = [
        run(Work::Filing, "/w/light6", None),
        run(Work::HandIn, "/w/light6", None),
    ];
    assert_eq!(of(&tree(), &both), Some(Work::HandIn));
    assert_eq!(of(&tree(), &[]), None);
}

#[test]
fn no_proc_to_read_gives_no_run() {
    assert!(runs(Path::new("/no/such/proc")).is_empty());
}
