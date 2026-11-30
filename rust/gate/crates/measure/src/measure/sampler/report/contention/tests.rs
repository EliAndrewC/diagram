//! The report's lines on the other containers at their edges: no sample, a window that read the others every time, and the largest
//! process of a sample that gave no pid.

use serde_json::{json, Map, Value};

use super::super::{Bucket, Sample};
use super::{others, steps};

fn sample(row: &Value) -> Sample {
    Sample {
        utc: "2026-11-30T06:00:00Z".to_owned(),
        at: 1.0,
        held: None,
        row: row.as_object().cloned().unwrap_or_else(Map::new),
    }
}

#[test]
fn no_sample_has_no_steps_and_a_window_that_read_the_others_names_no_last_reason() {
    let dir = l7r_shared::tempdir::TempDir::new("contention-edges");
    assert_eq!(steps(&[], &dir), "");
    let read = others(&[sample(&json!({"others": []}))]);
    assert!(read.contains("0 seen; 0 samples unknown\n"));
}

#[test]
fn the_largest_process_of_a_sample_with_no_pid_is_named_by_its_command_alone() {
    let mut b = Bucket::default();
    b.take(
        &sample(&json!({"anon": 1.0, "top": "claude", "top_rss": 5.0})),
        6.0,
        None,
    );
    assert_eq!(b.top, Some(("claude".to_owned(), 5.0)));
}
