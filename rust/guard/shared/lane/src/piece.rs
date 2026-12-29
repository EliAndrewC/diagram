// PROCESS: `POOL_TREES_KEPT_BUSY.ready_entry`
// A PIECE OF WORK as its paths and its waits, held in memory alone: what the ranking (`karo_queue::builder_queue`) checks for an overlap
// with a held tree, and what the run list's count judges a listed task by. It is here, below the queue, so that a crate that names it
// does not name the queue and is not recompiled by its edits (519 T26).

use karo_text::py_text::is_task;

// One piece of work: the tasks of one dispatch.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Entry {
    pub tasks: Vec<String>,
    // The crate directories and the files it is expected to change, no trailing slash.
    pub paths: Vec<String>,
    // The tasks that must be done first, `T<n>` of its own feature.
    pub waits: Vec<String>,
}

// `477:T5` read as a qualified wait: its feature's number and its task.
#[must_use]
pub fn qualified(word: &str) -> Option<(&str, &str)> {
    let (feature, task) = word.split_once(':')?;
    (karo_text::names::is_key(feature) && is_task(task)).then_some((feature, task))
}

#[cfg(test)]
mod tests {
    use super::qualified;

    // a wait on another feature's task needs both a feature and a task
    // Asserts POOL_TREES_KEPT_BUSY.ready_entry.
    #[test]
    fn a_qualified_wait_names_a_feature_and_a_task() {
        assert_eq!(qualified("477:T5"), Some(("477", "T5")));
        assert_eq!(qualified("T5"), None);
        assert_eq!(qualified("lane:lane-9"), None);
        assert_eq!(qualified("477:five"), None);
    }
}
