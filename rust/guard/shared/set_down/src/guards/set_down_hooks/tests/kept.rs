// The reading of a transcript that is kept by its growth, and what the stall reading keeps for one call.

use std::path::Path;

use super::super::{running, still_running};
use super::{append, notice, world, FINISHED, WAITING};
use l7r_base::transcript::grown::forget;

// The kept reading is read back by a new process as it was folded - each id's word, launched, interim or ended, with its time or
// none - by both of its askers. A kept file with a word that is never written there is folded afresh. A transcript with no
// session directory keeps its reading in the process alone.
#[test]
fn a_kept_reading_is_read_back_as_it_was_folded() {
    let (dir, _c, tr) = world("kept", "no");
    std::fs::create_dir_all(tr.with_extension("")).unwrap();
    let lines = [
        r#"{"timestamp":"2026-12-10T10:00:00Z","toolUseResult":{"agentId":"a1"}}"#.to_owned(),
        r#"{"toolUseResult":{"agentId":"a2"}}"#.to_owned(),
        notice("a2", WAITING),
        r#"{"timestamp":"2026-12-10T10:00:01Z","toolUseResult":{"agentId":"a3"}}"#.to_owned(),
        notice("a3", FINISHED),
    ];
    for line in &lines {
        append(&tr, line);
    }
    let asked = |tr: &Path| {
        let each = ["a1", "a2", "a3"].map(|id| still_running(tr, id).unwrap());
        (each, running(tr).unwrap())
    };
    let first = asked(&tr);
    let live = std::collections::HashSet::from(["a1".to_owned()]);
    assert_eq!(first, ([true, false, false], live));
    let kept = tr.with_extension("").join("l7r-kept-last-words");
    let text = std::fs::read_to_string(&kept).unwrap();
    for word in [
        "\na1 L 2026-12-10T10:00:00Z\n",
        "\na2 I -\n",
        "\na3 - 2026-12-10T10:00:01Z\n",
    ] {
        assert!(text.contains(word), "{word:?} in {text}");
    }
    forget();
    assert_eq!(asked(&tr), first);
    // the other asker reads the kept file itself
    forget();
    assert_eq!(running(&tr).unwrap(), first.1);
    std::fs::write(&kept, text.replace("a2 I -", "a2 X -")).unwrap();
    forget();
    assert_eq!(asked(&tr), first);
    assert_eq!(std::fs::read_to_string(&kept).unwrap(), text);
    // no session directory: the process's memory alone, asked twice
    let bare = dir.join("bare.jsonl");
    std::fs::write(&bare, lines.join("\n") + "\n").unwrap();
    assert_eq!(asked(&bare), first);
    assert_eq!(asked(&bare), first);
    assert!(!bare.with_extension("").exists());
}

// The stall reading asks the session's transcript through the kept fold, as `running` does, and never reads it whole at every
// call.
#[test]
fn the_stall_reading_keeps_the_session_s_reading() {
    let (_dir, c, tr) = world("kept-stalls", "no");
    std::fs::create_dir_all(tr.with_extension("")).unwrap();
    append(&tr, r#"{"toolUseResult":{"agentId":"a1"}}"#);
    let none = std::collections::HashSet::new();
    let bound = std::time::Duration::from_secs(600);
    let found = super::super::stalls::stalled(&tr, &c, &none, bound);
    assert!(found.stalls.is_empty() && found.working.is_empty());
    let kept = tr.with_extension("").join("l7r-kept-last-words");
    assert!(std::fs::read_to_string(&kept)
        .unwrap()
        .contains("\na1 L -\n"));
    forget();
}

// The open-task test reads its logs and the features of its number once for each stall reading, however many builders it asks
// about, and reads no other number's features.
#[test]
fn the_open_task_test_reads_once_a_call_and_its_number_alone() {
    use super::super::stalls::{in_progress, Reads};
    let (_dir, c, _tr) = world("kept-progress", "no");
    std::fs::create_dir_all(c.join("specs/open/features/999-y")).unwrap();
    std::fs::write(
        c.join("specs/open/features/999-y/tasks.md"),
        "- [ ] T01 other\n",
    )
    .unwrap();
    let ids = ["T02".to_owned()];
    let mut reads = Reads::default();
    assert!(in_progress(&c, "385", &ids, &mut reads));
    let read: Vec<&String> = reads.features.keys().collect();
    assert_eq!(read, ["385"]);
    std::fs::remove_file(super::common(&c).join("task-starts.jsonl")).unwrap();
    std::fs::remove_file(c.join("specs/open/features/385-x/tasks.md")).unwrap();
    assert!(in_progress(&c, "385", &ids, &mut reads), "read once");
    assert!(
        !in_progress(&c, "385", &ids, &mut Reads::default()),
        "a fresh call reads again"
    );
}

// A builder whose brief names a task by its old reference (`300 T9`, which the map moves to `385 T02`) is read where its task
// stands now, so that its stall is seen. An old reference that the map does not move is no task in progress.
#[test]
fn a_builder_named_by_a_moved_task_is_read_where_the_task_stands_now() {
    use super::super::stalls::{in_progress, Reads};
    let (_dir, c, _tr) = world("kept-moved", "no");
    std::fs::write(
        c.join(l7r_records::features::moved::MAP),
        "300 T9\t385 T02\t2026-12-17\n",
    )
    .unwrap();
    assert!(in_progress(
        &c,
        "300",
        &["T9".to_owned()],
        &mut Reads::default()
    ));
    assert!(!in_progress(
        &c,
        "300",
        &["T8".to_owned()],
        &mut Reads::default()
    ));
}

// Catches a standalone builder's stall never seen: the standalone tasks' home is on no list of the features, whether the brief names the
// task by its id or by the one it had in a feature.
#[test]
fn a_builder_of_a_standalone_task_is_read_in_the_standalone_tasks_home() {
    use super::super::stalls::{in_progress, Reads};
    let (_dir, c, _tr) = world("kept-standalone", "no");
    let alone = c.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&alone).unwrap();
    let text = "---\nid: S7\ntitle: x\n---\n\ntext\n";
    std::fs::write(alone.join("S7.md"), text).unwrap();
    std::fs::write(
        c.join(l7r_records::features::moved::MAP),
        "300 T9\tS7\t2026-12-25\n",
    )
    .unwrap();
    let starts = super::common(&c).join("task-starts.jsonl");
    let start =
        "{\"feature\": \"standalone-tasks\", \"task\": \"S7\", \"utc\": \"2026-12-25T10:00:00Z\"}\n";
    std::fs::write(starts, start).unwrap();
    let is = |f: &str, t: &str| in_progress(&c, f, &[t.to_owned()], &mut Reads::default());
    assert!(is("standalone", "S7"));
    assert!(is("300", "T9"));
    assert!(!is("standalone", "S8"));
}
