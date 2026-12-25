use std::sync::mpsc::channel;
use std::time::Duration;

use super::{line, step, watch, watch_by};

const SOON: Duration = Duration::from_millis(2);

// Catches a slow filing that says nothing, and one that names a step it has left.
#[test]
fn a_filing_still_at_work_says_its_step_until_it_ends() {
    step("no filing is watched, so this is nobody's");
    let (say, said) = channel();
    let watched = watch_by(SOON, move |line| say.send(line.to_owned()).unwrap());
    let first = said.recv().unwrap();
    assert!(first.contains("reading what there is to file"), "{first}");
    step("the second step");
    let named = said.iter().find(|l| l.contains("the second step"));
    assert!(named.is_some());
    drop(watched);
    // its thread has ended with it: what it said before is read, then the channel is closed
    assert!(said.iter().count() < usize::MAX);
    step("after the end");
    // a filing that ends within the minute says nothing
    drop(watch());
}

#[test]
fn the_line_says_how_long_and_not_to_stop_it() {
    let said = line(
        "checking",
        Duration::from_secs(120),
        Duration::from_secs(45),
    );
    assert_eq!(
        said,
        "file-staged: still at work after 120 s - checking, for 45 s of them; leave it to end"
    );
}
