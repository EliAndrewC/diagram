use super::{lines_kept, lines_slim};
use crate::lane_log::{batch_states, batches};
use l7r_base::tempdir::TempDir;

// The slim reading holds every line the kept one does, each less the fields it names and no other; a line that is no object is none.
#[test]
fn a_slim_reading_leaves_out_the_words_alone() {
    let t = TempDir::new("kept-slim");
    let log = t.path().join("lane.jsonl");
    let text = "{\"event\":\"owed\",\"batch\":\"b\",\"line\":\"lane: words\",\"report\":\"/r\",\"n\":[1]}\n{\"event\":\"run\"}\n[\"batch\"]\n{\"event\":\"run\",\"batch\":\"b\",\"cmd\":\"make\"}\n";
    std::fs::write(&log, text).unwrap();
    let mut whole = lines_kept(&log, t.path(), &["\"batch\""]);
    for v in &mut whole {
        for k in super::UNREAD {
            v.as_object_mut().unwrap().shift_remove(k);
        }
    }
    let slim = lines_slim(&log, t.path(), &["\"batch\""]);
    assert_eq!(slim, whole);
    assert_eq!(slim.len(), 2);
    assert_eq!(slim[0]["n"][0], 1);
}

// The batches' states alone are those of the batches read whole, with no lines held.
#[test]
fn the_batches_states_are_read_the_same_without_their_lines() {
    let line = |t: &str| serde_json::from_str::<serde_json::Value>(t).unwrap();
    let log = [
        line(r#"{"event":"batch","batch":"b1","changes":["aaaaaaa"]}"#),
        line(r#"{"event":"landed","batch":"b1"}"#),
        line(r#"{"event":"batch","batch":"b2","changes":["bbbbbbb"]}"#),
        line(r#"{"event":"run","batch":"b2","code":1}"#),
        line(r#"{"event":"knob"}"#),
    ];
    let (whole, states) = (batches(&log), batch_states(&log));
    assert_eq!(
        whole.iter().map(|b| b.lines.len()).collect::<Vec<_>>(),
        [2, 2]
    );
    assert_eq!(states.len(), 2);
    for (w, s) in whole.iter().zip(&states) {
        assert_eq!((&w.id, &w.changes, &w.state), (&s.id, &s.changes, &s.state));
        assert!(s.lines.is_empty());
    }
}
