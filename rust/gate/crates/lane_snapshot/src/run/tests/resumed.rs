// A resume's early return on its runner's compare (491 T15), moved here from the run's `bring` tests with `resume` (499 T99).

use serde_json::json;

use crate::run::bare::{bare, sha, ID};
use crate::run::Lane;

// A RESUME WHOSE RUNNER'S TOOL MOVED (461 T153; 491 T15, from `run::tests::outrun`'s real-git resume): it resumes nothing - no
// attempt, no line - and the batch stays open for the tree's build.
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
    super::super::resumed(&b.lane(), &batch, &[one], &outran).unwrap();
    assert_eq!(asked.get(), 1);
    assert_eq!(b.events(), ["batch"]);
    assert!(crate::log::batches(&b.lines())[0].open());
}
