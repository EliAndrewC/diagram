// A resume that stops because the runner's build is behind the tree's tool.

use serde_json::json;

use crate::run::bare::{bare, sha, ID};
use crate::run::Lane;

// It writes no line and runs no attempt, so the batch stays open for the runner of the tree's build.
#[test]
fn a_resume_whose_runner_s_tool_moved_runs_nothing_and_leaves_the_batch_open() {
    let b = bare("lane-bring-resume");
    let one = sha("a");
    b.append("batch", &json!({"batch": ID, "changes": [one]}));
    let batch = crate::log::batches(&b.lines()).pop().unwrap();
    let asked = std::cell::Cell::new(0);
    let outran = |_: &Lane, id: &str| {
        assert_eq!(id, ID);
        asked.set(asked.get() + 1);
        Ok(true)
    };
    super::resumed(&b.lane(), &batch, &[one], &outran).unwrap();
    assert_eq!(asked.get(), 1);
    assert_eq!(b.events(), ["batch"]);
    assert!(crate::log::batches(&b.lines())[0].open());
}
