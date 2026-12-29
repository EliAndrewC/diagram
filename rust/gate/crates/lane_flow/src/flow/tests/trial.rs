// A TIMED TRIAL THROUGH THE FLOW: a task filed with the field `trial` is handed in as any other is and closed on `staging` and `develop`,
// while its code stands on neither, kept at a ref of its own.

use karo_gate_core::ci::fixtures::{git, put};

use karo_text::builder_pool;

use super::standalone::{filed_beside, files, hand_in_as, CLOSED, KEY, OPEN, OWN};
use super::{handed, World, DEVELOP, STAGING, WORK};

const MSG: &str = "S2: the flow's work\n\nDecisions: none";

// S2, filed as `text`, its work handed in: what the hand-in said, and the world.
fn handed_as(tag: &str, text: &str) -> (World, String) {
    let w = World::new(tag);
    filed_beside(&w, &[]);
    put(&w.root.parent().unwrap().join("filing"), OPEN, text);
    let filing = w.root.parent().unwrap().join("filing");
    git(&filing, &["commit", "-qam", "S2: filed as it is"]);
    let at = git(&filing, &["rev-parse", "HEAD"]).trim().to_owned();
    git(&w.root, &["update-ref", STAGING, &at]);
    git(&w.tree, &["checkout", "-q", "--detach", &at]);
    put(&w.tree, WORK, "the trial's work\n");
    let said = hand_in_as(&w, MSG);
    handed(&said);
    (w, said.stdout)
}

// Would catch: a trial's code on `staging`, from where it is promoted within seconds, or its task left open for a runner to take again.
// Asserts LANDING_TAKES_FINISHED_WORK.trial_code_kept_off.
#[test]
fn a_trial_is_closed_on_staging_and_its_code_kept_off_it() {
    let text = OWN.replace("\nresearch:", "\ntrial: standard-change\nresearch:");
    let (w, said) = handed_as("flow-trial", &text);
    let found = said.contains("its code is kept at refs/karo/trial/S2");
    assert!(found, "{said}");
    let tip = w.tip(STAGING);
    assert_eq!(w.changed(&tip), [CLOSED]);
    let kept = w.tip("refs/karo/trial/S2");
    assert!(w.changed(&kept).contains(&WORK.to_owned()));
    assert!(w.promote());
    assert_eq!(files(&w, &w.tip(DEVELOP)), [CLOSED]);
    let on_develop = git(&w.root, &["diff", "--name-only", &kept, DEVELOP]);
    assert!(on_develop.contains(WORK), "{on_develop}");
}

// Would catch: a task that is no trial handed in with its work set aside.
// Asserts LANDING_TAKES_FINISHED_WORK.trial_code_kept_off.
#[test]
fn a_task_without_the_field_keeps_its_code() {
    let (w, said) = handed_as("flow-no-trial", &OWN.replace("Why.", "Why, again."));
    let found = said.contains("a timed trial");
    assert!(!found, "{said}");
    assert!(w.changed(&w.tip(STAGING)).contains(&WORK.to_owned()));
}

// Would catch: a trial's code brought onto `staging` by a task beside it in the same hand-in.
// Asserts LANDING_TAKES_FINISHED_WORK.trial_code_kept_off.
#[test]
fn a_trial_is_not_handed_in_with_another_task() {
    let w = World::new("flow-trial-mixed");
    let beside = OWN
        .replace("id: S2", "id: S3")
        .replace("\nresearch:", "\ntrial: standard-change\nresearch:");
    let was = filed_beside(&w, &[("specs/open/standalone-tasks/S3.md", &beside)]);
    let mut trees = builder_pool::read_all(&w.common);
    for t in trees.iter_mut().filter(|t| t.tree == w.tree) {
        t.tasks = vec!["S2".to_owned(), "S3".to_owned()];
    }
    builder_pool::write(&w.common, &trees).unwrap();
    put(&w.tree, WORK, "the trial's work\n");
    let var = |name: &str| match name {
        "MSG" => MSG.replace("S2:", "S2, S3:"),
        _ => String::new(),
    };
    let args = ["S2,S3".to_owned(), KEY.to_owned()];
    let said = karo_gate_land::hand_in_with(&args, &w.tree, &var).stderr;
    let found = said.contains("this hand-in holds a trial and another task");
    assert!(found, "{said}");
    assert_eq!(w.tip(STAGING), was);
}
