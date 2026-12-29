use std::path::Path;

use super::enable;
use karo_os::tempdir::TempDir;

// The bytes this thread has read by `read`-family calls (`/proc/thread-self/io`'s `rchar`).
fn rchar() -> u64 {
    std::fs::read_to_string("/proc/thread-self/io")
        .unwrap()
        .lines()
        .find_map(|l| l.strip_prefix("rchar: "))
        .unwrap()
        .parse()
        .unwrap()
}

fn append(file: &Path, text: &str) {
    use std::io::Write as _;
    let mut f = std::fs::OpenOptions::new().append(true).open(file).unwrap();
    f.write_all(text.as_bytes()).unwrap();
}

// A log of `rows` lines of about 100 bytes each.
fn big(file: &Path, rows: usize) {
    let line = |i: usize| {
        format!(
            "{{\"event\":\"owed\",\"n\":{i},\"why\":\"{}\"}}\n",
            "x".repeat(60)
        )
    };
    std::fs::write(file, (0..rows).map(line).collect::<String>()).unwrap();
}

// With the tail reader on, a second reading of a grown log reads only what was appended (and a little to tell an append from a rewrite),
// not the whole log again, and returns every line, the new ones last.
#[test]
fn a_second_reading_reads_only_the_appended_bytes() {
    let t = TempDir::new("tail-append");
    let file = t.path().join("lane.jsonl");
    big(&file, 1_000);
    enable();
    assert_eq!(crate::lane_log::lines_of(&file).len(), 1_000);
    append(&file, "{\"event\":\"run\",\"n\":-1}\n");
    let before = rchar();
    let lines = crate::lane_log::lines_of(&file);
    let read = rchar() - before;
    assert_eq!(
        (lines.len(), lines[1_000]["event"].as_str()),
        (1_001, Some("run"))
    );
    assert!(read < 4_096, "read {read} bytes");
}

// The `event` of each object, in order.
fn events(lines: &[serde_json::Value]) -> Vec<&str> {
    lines
        .iter()
        .map(|l| l["event"].as_str().unwrap_or_default())
        .collect()
}

// A file rewritten - shorter, or its bytes before the kept offset changed - is read afresh from its start, not appended to.
#[test]
fn a_rewritten_file_is_read_afresh() {
    let t = TempDir::new("tail-rewrite");
    let file = t.path().join("lane.jsonl");
    enable();
    std::fs::write(&file, "{\"event\":\"a\"}\n{\"event\":\"b\"}\n").unwrap();
    assert_eq!(events(&crate::lane_log::lines_of(&file)), ["a", "b"]);
    std::fs::write(&file, "{\"event\":\"c\"}\n").unwrap();
    assert_eq!(events(&crate::lane_log::lines_of(&file)), ["c"]);
    std::fs::write(&file, "{\"event\":\"d\"}\n{\"event\":\"e\"}\n").unwrap();
    assert_eq!(events(&crate::lane_log::lines_of(&file)), ["d", "e"]);
}

// A last line with no `\n` yet is read in that reading alone, and read whole once its writer ends it; a line that is no object
// is skipped, as the whole-file parse skips it.
#[test]
fn an_unended_last_line_is_never_kept() {
    let t = TempDir::new("tail-unended");
    let file = t.path().join("lane.jsonl");
    enable();
    std::fs::write(&file, "{\"event\":\"a\"}\n[1]\nnot json\n{\"event\":\"b\"}").unwrap();
    assert_eq!(events(&crate::lane_log::lines_of(&file)), ["a", "b"]);
    assert_eq!(events(&super::rows(&file)), ["a", "b"]);
    append(&file, ",\"more\":1}\n");
    assert_eq!(events(&crate::lane_log::lines_of(&file)), ["a"]);
    std::fs::write(&file, "{\"event\":\"a\"}\n{\"event\":\"b\"").unwrap();
    append(&file, ",\"more\":1}\n");
    let lines = crate::lane_log::lines_of(&file);
    assert_eq!(
        (events(&lines), lines[1]["more"].as_i64()),
        (vec!["a", "b"], Some(1))
    );
}

// While on, `lines_with` and `lines_kept` keep the lines holding a token from the kept rows, the unended one too, and
// `lines_kept` writes no index.
#[test]
fn the_token_readers_keep_the_same_lines() {
    let t = TempDir::new("tail-tokens");
    let file = t.path().join("lane.jsonl");
    let text = "{\"event\":\"run\",\"n\":1}\n{\"event\":\"owed\"}\n{\"event\":\"run\",\"n\":2}";
    std::fs::write(&file, text).unwrap();
    let off = crate::lane_log::lines_with(&file, &["\"run\""]);
    enable();
    let on = crate::lane_log::lines_with(&file, &["\"run\""]);
    assert_eq!((events(&on), &on), (vec!["run", "run"], &off));
    let kept = crate::lane_log::kept::lines_kept(&file, t.path(), &["\"run\""]);
    assert_eq!(kept, off);
    assert!(!t.path().join(karo_base::kept_file::CACHE).exists());
}

// A missing file reads as empty, and what was kept of it goes: the file made again is read from its start.
#[test]
fn a_missing_file_reads_empty() {
    let t = TempDir::new("tail-missing");
    let file = t.path().join("lane.jsonl");
    enable();
    std::fs::write(&file, "{\"event\":\"a\"}\n").unwrap();
    assert_eq!(events(&crate::lane_log::lines_of(&file)), ["a"]);
    std::fs::remove_file(&file).unwrap();
    assert!(crate::lane_log::lines_of(&file).is_empty());
    assert!(super::rows(&file).is_empty());
    std::fs::write(&file, "{\"event\":\"b\"}\n").unwrap();
    assert_eq!(events(&crate::lane_log::lines_of(&file)), ["b"]);
}

// Off (a short-lived process), every reading parses the whole file and nothing is kept; `rows` too.
#[test]
fn off_every_reading_is_the_whole_file() {
    let t = TempDir::new("tail-off");
    let file = t.path().join("lane.jsonl");
    big(&file, 1_000);
    assert!(!super::on());
    assert_eq!(super::rows(&file).len(), 1_000);
    let before = rchar();
    assert_eq!(crate::lane_log::lines_of(&file).len(), 1_000);
    assert!(rchar() - before > 90_000);
}

// Would catch: the rows kept as holding a token served without those appended since, served over a rewritten file, or searched over
// rows another reading has replaced.
#[test]
fn the_rows_holding_a_token_follow_the_log() {
    let t = TempDir::new("tail-holding");
    let file = t.path().join("lane.jsonl");
    std::fs::write(&file, "{\"event\":\"run\"}\n{\"event\":\"owed\"}\n").unwrap();
    enable();
    let run = || crate::lane_log::lines_with(&file, &["\"run\""]).len();
    assert_eq!((run(), run()), (1, 1));
    append(&file, "{\"event\":\"run\"}\n{\"event\":\"owed\"}\n");
    assert_eq!(run(), 2);
    let (old, _) = super::read(&file);
    append(&file, "{\"event\":\"run\"}\n");
    assert_eq!(run(), 3);
    assert_eq!(super::held_rows(&file, &old, &["\"run\""]), [0, 2]);
    std::fs::write(&file, "{\"event\":\"owed\"}\n{\"event\":\"run\"}\n").unwrap();
    assert_eq!(run(), 1);
}

// The kept rows are shared, not copied: two readings with nothing appended hand out the same rows, and a reader still holding
// them when the file grows keeps what it read while the next reading sees the new line.
#[test]
fn the_rows_are_shared_and_a_holder_keeps_its_reading() {
    let t = TempDir::new("tail-shared");
    let file = t.path().join("lane.jsonl");
    enable();
    std::fs::write(&file, "{\"event\":\"a\"}\n").unwrap();
    let held = super::rows(&file);
    assert!(std::sync::Arc::ptr_eq(&held, &super::rows(&file)));
    append(&file, "{\"event\":\"b\"}\n");
    assert_eq!(
        (events(&held), events(&super::rows(&file))),
        (vec!["a"], vec!["a", "b"])
    );
}

// A rewrite that grows the file and keeps the bytes just before the kept offset, its start changed, is read afresh too.
#[test]
fn a_changed_start_is_a_rewrite() {
    let t = TempDir::new("tail-head");
    let file = t.path().join("lane.jsonl");
    let tail = format!("{{\"event\":\"b\",\"pad\":\"{}\"}}\n", "y".repeat(80));
    enable();
    std::fs::write(&file, format!("{{\"event\":\"a\"}}\n{tail}")).unwrap();
    assert_eq!(events(&crate::lane_log::lines_of(&file)), ["a", "b"]);
    std::fs::write(
        &file,
        format!("{{\"event\":\"z\"}}\n{tail}{{\"event\":\"c\"}}\n"),
    )
    .unwrap();
    assert_eq!(events(&crate::lane_log::lines_of(&file)), ["z", "b", "c"]);
}

// Bytes that are not UTF-8 read as the whole-file read reads them (`read_to_string` fails): no line, and nothing kept, so the log once
// mended is read whole again.
#[test]
fn a_byte_no_utf8_holds_reads_as_no_line() {
    let t = TempDir::new("tail-utf8");
    let file = t.path().join("lane.jsonl");
    enable();
    std::fs::write(&file, "{\"event\":\"a\"}\n").unwrap();
    assert_eq!(events(&crate::lane_log::lines_of(&file)), ["a"]);
    std::fs::write(&file, b"{\"event\":\"a\"}\n\xff\n").unwrap();
    assert!(crate::lane_log::lines_of(&file).is_empty());
    std::fs::write(&file, "{\"event\":\"a\"}\n{\"event\":\"b\"}\n").unwrap();
    assert_eq!(events(&crate::lane_log::lines_of(&file)), ["a", "b"]);
}

// Only the lane's and the pool's logs are kept: any other file, rewritten in place at its length, is read whole and so never
// stale, the switch on or not.
#[test]
fn another_file_is_read_whole() {
    let t = TempDir::new("tail-other");
    let file = t.path().join("repairs.jsonl");
    enable();
    std::fs::write(&file, "{\"event\":\"a\"}\n").unwrap();
    assert_eq!(events(&crate::lane_log::lines_of(&file)), ["a"]);
    std::fs::write(&file, "{\"event\":\"b\"}\n").unwrap();
    assert_eq!(events(&crate::lane_log::lines_of(&file)), ["b"]);
    assert_eq!(events(&super::rows(&file)), ["b"]);
    let pool = t.path().join(karo_text::names::POOL_LOG);
    std::fs::write(&pool, "{\"event\":\"done\"}\n").unwrap();
    assert_eq!(
        events(&crate::lane_log::lines_with(&pool, &["\"done\""])),
        ["done"]
    );
}

// Released before a long wait, the kept rows are dropped, and the next reading reads the whole file again; a log that a reader still holds,
// and one under another directory, stay kept.
#[test]
fn released_rows_are_dropped_unless_held_or_another_directory_s() {
    let (t, other) = (TempDir::new("tail-release"), TempDir::new("tail-beside"));
    let log = |d: &TempDir| d.path().join("lane.jsonl");
    enable();
    big(&log(&t), 1000);
    big(&log(&other), 1000);
    let reread = |file: &Path| {
        let before = rchar();
        assert_eq!(super::rows(file).len(), 1000);
        rchar() - before > 90_000
    };
    assert!(reread(&log(&other)));
    let held = super::rows(&log(&t));
    super::release(t.path());
    assert!(!reread(&log(&t)));
    drop(held);
    super::release(t.path());
    assert!(reread(&log(&t)));
    assert!(!reread(&log(&other)));
}

// With the tail reader off, a short log's rows are parsed once for each text. Catches a second parse of the same text, rows added to where
// the log was rewritten or its last line was unended, a reader's rows changed under it, one log's rows given for another's, and a long log
// or another file kept.
#[test]
fn a_short_log_s_rows_are_kept_for_the_text_they_came_from() {
    let t = TempDir::new("tail-whole");
    let [lane, pool] = [0, 1].map(|i| t.path().join(super::KEPT_LOGS[i]));
    let of = |file: &Path| -> Vec<u64> {
        super::rows(file)
            .iter()
            .map(|v| v["n"].as_u64().unwrap())
            .collect()
    };
    let same = |file: &Path| std::sync::Arc::ptr_eq(&super::rows(file), &super::rows(file));
    std::fs::write(&lane, "{\"n\":1}\n").unwrap();
    std::fs::write(&pool, "{\"n\":9}\n").unwrap();
    assert_eq!((of(&lane), of(&pool)), (vec![1], vec![9]));
    assert!(same(&lane) && same(&pool));
    let held = super::rows(&lane);
    append(&lane, "{\"n\":2}\n{\"n\":");
    assert_eq!((of(&lane), held.len()), (vec![1, 2], 1));
    append(&lane, "3}\n");
    assert_eq!(of(&lane), [1, 2, 3]);
    // rewritten in place, to another text of the same length and to a shorter one
    std::fs::write(&lane, "{\"n\":1}\n{\"n\":5}\n{\"n\":3}\n").unwrap();
    assert_eq!(of(&lane), [1, 5, 3]);
    std::fs::write(&lane, "{\"n\":1}\n").unwrap();
    assert_eq!(of(&lane), [1]);
    std::fs::remove_file(&lane).unwrap();
    assert!(of(&lane).is_empty());
    // a long log and a file that is neither log are parsed at each reading
    big(&lane, 10_000);
    assert_eq!(of(&lane).len(), 10_000);
    assert!(!same(&lane));
    append(&lane, "{\"event\":\"done\",\"n\":4,\"built_on\":[\"a1\"]}");
    let rows = super::rows(&lane);
    assert_eq!((rows.len(), rows.built_on(10_000)), (10_001, vec!["a1"]));
    assert!(rows[10_000].get("built_on").is_none());
    assert_eq!(format!("{:?}", super::Rows::default()), "[]");
    let other = t.path().join("other.jsonl");
    std::fs::write(&other, "{\"n\":7}\n").unwrap();
    assert!(of(&other) == [7] && !same(&other));
}

// While on, a hand-in's `built_on` is kept beside its row, each commit once, and every reader is given what the whole-file parse gives:
// `lines_of` the line whole, `built_on` its commits; the token readers' line lacks it, its other keys kept. Catches a list lost, given
// for another row or not followed through an append, and one of anything but commits, or of another event's line, taken.
#[test]
fn a_hand_in_s_built_on_is_kept_beside_its_row() {
    let t = TempDir::new("tail-built");
    let file = t.path().join(karo_text::names::POOL_LOG);
    let done = |c: &str, on: &str| {
        format!(
            "{{\"event\":\"done\",\"commit\":\"{c}\",\"built_on\": [{on}],\"base\":\"staged\"}}\n"
        )
    };
    let text = done("c1", "\"a1\", \"b2\"")
        + "{\"event\":\"brief\"}\n"
        + &done("c2", "\"b2\",\"c1\"")
        + &done("c3", "\"no commit\"")
        + &done("c4", "7")
        + "{\"event\":\"held-out\",\"built_on\":[\"a1\"]}\n";
    std::fs::write(&file, &text).unwrap();
    let lists = |rows: &super::Rows| -> Vec<String> {
        (0..rows.len())
            .map(|i| rows.built_on(i).join(" "))
            .collect()
    };
    let (off, off_lists) = (crate::lane_log::lines_of(&file), lists(&super::rows(&file)));
    assert_eq!(off_lists, ["a1 b2", "", "b2 c1", "no commit", "", "a1"]);
    enable();
    assert_eq!(crate::lane_log::lines_of(&file), off);
    let held = super::rows(&file);
    assert_eq!(lists(&held), off_lists);
    let within: Vec<bool> = held.iter().map(|v| v.get("built_on").is_some()).collect();
    assert_eq!(within, [false, false, false, true, true, true]);
    assert_eq!(held.built.names.len(), 3);
    // a list of the line's own that is not its first, and a deeper one, stay in their rows
    let deep = "{\"event\":\"done\",\"of\":{\"built_on\":[\"a1\"]}}";
    assert!(super::object(deep).unwrap().1.is_none());
    let lean = crate::lane_log::lines_with(&file, &["\"base\""]);
    assert_eq!(
        (lean.len(), &lean[0]),
        (
            4,
            &serde_json::json!({"event": "done", "commit": "c1", "base": "staged"})
        )
    );
    // a line with no `\n` yet, beside the kept rows, and then ended
    append(&file, done("c5", "\"c2\"").trim_end());
    for _ in 0..2 {
        let rows = super::rows(&file);
        assert_eq!((rows.len(), rows.built_on(6)), (7, vec!["c2"]));
        assert_eq!(crate::lane_log::lines_of(&file)[6]["built_on"][0], "c2");
        append(&file, "\n");
    }
    assert_eq!(lists(&held), off_lists);
}

// A poll on a long log: with another thread's reading held, a log grown by one line has only that line parsed and added, whichever reader
// asks. Catches a poll that parses the whole log again, copies the rows a reader holds, or keeps the whole log's text.
#[test]
fn a_poll_on_a_long_log_parses_and_keeps_only_what_was_added() {
    let t = TempDir::new("tail-poll");
    let file = t.path().join("lane.jsonl");
    big(&file, 20_000);
    enable();
    // the first append makes the room the later ones are written in
    drop(super::rows(&file));
    append(&file, "{\"event\":\"run\"}\n");
    let first = super::rows(&file);
    for n in 1..50 {
        let held = super::rows(&file);
        append(&file, "{\"event\":\"run\"}\n");
        let before = rchar();
        let now = super::rows(&file);
        assert_eq!(
            crate::lane_log::lines_with(&file, &["\"run\""]).len(),
            n + 1
        );
        assert!(rchar() - before < 4_096);
        assert_eq!((held.len(), now.len()), (20_000 + n, 20_001 + n));
        assert!(now.values.beside(&first.values));
    }
}

// Catches the token sets of a runner that lives for days piling up: past the cap they start over, and still find their lines.
#[test]
fn the_token_sets_kept_are_capped() {
    let t = TempDir::new("tail-sets");
    let file = t.path().join("lane.jsonl");
    std::fs::write(&file, "{\"event\":\"run\"}\n").unwrap();
    enable();
    for n in 0..=super::SETS {
        let other = format!("\"r{n}\"");
        let tokens = [other.as_str(), "\"run\""];
        assert_eq!(crate::lane_log::lines_with(&file, &tokens).len(), 1);
    }
    let kept = super::KEPT.lock().unwrap();
    assert_eq!(kept[&file].holding.len(), 1);
}
