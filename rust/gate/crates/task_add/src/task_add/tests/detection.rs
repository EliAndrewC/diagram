// `make task-add DETECTION=1` tags the box `[detection]` (written first, never twice). No filing hold holds it, neither the pause's
// nor a run list's: it joins a run list at once, right after the names `make prioritize` put at its head. Its time is recorded for
// `make lane`.

use super::*;
use karo_gate_core::ci::fixtures::task_files;

#[test]
fn detection_1_tags_the_box_and_no_filing_hold_holds_it() {
    use karo_lane::pool_hold;
    use karo_queue::builder_queue::policy::{blocking, detection};
    let (_dir, root) = quick_repo("task-add-detection");
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T01 listed\n",
    );
    landed(&root);
    let common = common_of(&root);
    pool_hold::pause(&common, "the GM away", "t").unwrap();
    let file = |flags: &[&str], title: &str| {
        let mut w = vec!["9001"];
        w.extend_from_slice(flags);
        cli(&words(&w), &root, title)
    };
    let paused = file(&["--detection"], "the lane-wait misses a stall");
    assert_eq!(paused.code, 0, "{}", paused.stderr);
    assert!(
        paused
            .stdout
            .contains(" is held by no filing hold - the scheduling policy ranks it first"),
        "{}",
        paused.stdout
    );
    assert!(
        !paused.stdout.contains("held as it is filed"),
        "{}",
        paused.stdout
    );
    assert!(pool_hold::read(&common).is_empty());
    // under a run list: it joins the list at once, never held at its end
    pool_hold::resume(&common).unwrap();
    let names = pool_hold::run::parse("9001 T01").unwrap();
    pool_hold::run::set(&common, &names, ("a set", "t"), (false, 2, 10)).unwrap();
    let run = file(&["--detection", "--blocking"], "both classes");
    assert!(
        run.stdout.contains("it joins the run list at place 1"),
        "{}",
        run.stdout
    );
    let tagged = file(&["--detection"], "[detection] tagged by its author");
    assert_eq!(tagged.code, 0, "{}", tagged.stderr);
    let filed: Vec<String> = pool_hold::detection::filed(&common).into_keys().collect();
    assert_eq!(filed.len(), 3, "{filed:?}");
    // the run list, the detection tasks first in their filing order, then the list as set
    assert_eq!(
        pool_hold::run::read(&common).unwrap().tasks,
        [filed[1].as_str(), filed[2].as_str(), "9001 T01"]
    );
    let tasks = super::listed(&root);
    let titles: Vec<&str> = tasks
        .lines()
        .filter_map(|l| l.strip_prefix("- [ ] "))
        .filter_map(|l| l.split_once(' ').map(|(_, t)| t))
        .skip(1)
        .collect();
    assert_eq!(
        titles,
        vec![
            "[detection] [rule: unsettled] the lane-wait misses a stall",
            "[detection] [blocking] [rule: unsettled] both classes",
            "[detection] [rule: unsettled] tagged by its author"
        ]
    );
    assert!(titles.iter().all(|t| detection(t)));
    assert!(blocking(titles[1]));
    let usage = cli(&words(&["9001", "--detection"]), &root, "").stderr;
    assert!(usage.contains("[DETECTION=1]"), "{usage}");
}
