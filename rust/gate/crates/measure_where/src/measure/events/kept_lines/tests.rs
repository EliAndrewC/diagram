// A report over kept lines must be the report over the log itself, whatever happened to the log or to the kept file in between.

use super::super::{load_cut, s};
use super::*;

const ALL: Cut = Cut {
    window: ("", ""),
    stream_until: "",
};

// The lines inside `window`, the stream's no shorter.
fn within<'a>(window: (&'a str, &'a str)) -> Cut<'a> {
    Cut { window, ..ALL }
}

// A repository's two directories, the logs' and the kept files', in a scratch directory of the test's own.
fn dirs(name: &str) -> (PathBuf, PathBuf, karo_os::tempdir::TempDir) {
    let d = crate::checks::scratch(name);
    let logs = d.join("karo-events");
    std::fs::create_dir_all(&logs).unwrap();
    (logs, d.join(CACHE), d)
}

// The `i`th line, of the second `i` of a day, `long` letters longer than it need be.
fn line(i: u64, long: usize) -> String {
    let (h, m, sec) = (i / 3600, i / 60 % 60, i % 60);
    format!(
        "{{\"only\":\"{}\",\"t\":\"2026-11-01T{h:02}:{m:02}:{sec:02}Z\",\"sid\":\"s{}\",\"ev\":\"PostToolUse\",\"id\":\"i{i}\"}}\n",
        "x".repeat(long),
        i % 3
    )
}

// The lines `ids`, each a hundredth of a block, so a hundred of them fill one.
fn text(ids: std::ops::Range<u64>) -> String {
    ids.map(|i| line(i, BLOCK as usize / 100)).collect()
}

// The ids of the lines read, and the bytes of the log read for them.
fn ids(log: &Path, cut: Cut) -> (Vec<String>, u64) {
    let mut out = Vec::new();
    let read = read(log, cut, &mut |e| {
        out.push(s(&e, "id"));
        Ok(())
    });
    (out, read.unwrap())
}

fn named(range: std::ops::Range<u64>) -> Vec<String> {
    range.map(|i| format!("i{i}")).collect()
}

fn append(log: &Path, text: &str) {
    use std::io::Write as _;
    let mut f = File::options().append(true).open(log).unwrap();
    f.write_all(text.as_bytes()).unwrap();
}

fn size(p: &Path) -> u64 {
    p.metadata().unwrap().len()
}

// Red if a kept line were lost, given twice or changed, or if a grown log were read from its start.
#[test]
fn a_grown_log_is_read_from_its_last_whole_block() {
    let (logs, _, _dir) = dirs("kept-lines-grown");
    let log = logs.join("a.jsonl");
    std::fs::write(&log, text(0..250)).unwrap();
    assert_eq!(ids(&log, ALL), (named(0..250), size(&log)));
    assert_eq!(ids(&log, ALL), (named(0..250), 0));
    append(&log, &text(250..260));
    let (got, read) = ids(&log, ALL);
    assert_eq!(got, named(0..260));
    assert!(read < BLOCK, "{read}");
    assert_eq!(ids(&log, ALL), (named(0..260), 0));
    // the lines are what the log's own are, but for the fields no report reads
    let mut first = None;
    super::read(&log, within(("", "2026-11-01T00:00:00Z")), &mut |e| {
        first = Some(e);
        Ok(())
    })
    .unwrap();
    let want = serde_json::json!({"t": "2026-11-01T00:00:00Z", "sid": "s0", "ev": "PostToolUse", "id": "i0"});
    assert_eq!(Value::Object(first.unwrap().object()), want);
}

// Red if a block with a line inside the window were passed over, or one with none read: its bytes are damaged here, so that reading it
// would send the reader back to the log.
#[test]
fn a_block_outside_the_window_is_passed_over() {
    let (logs, cache, _dir) = dirs("kept-lines-window");
    let log = logs.join("a.jsonl");
    // the second block holds one early line
    let early = line(5, 0).replace("i5", "early");
    std::fs::write(&log, [text(0..150), early, text(150..350)].concat()).unwrap();
    ids(&log, ALL);
    let kept = cache.join(format!("lines-a-{}.kept", *STAMP));
    let blocks = Old::open(&kept, &File::open(&log).unwrap()).unwrap().blocks;
    assert_eq!(blocks.len(), 4);
    let late = within(("2026-11-01T00:03:30Z", ""));
    assert_eq!(ids(&log, late).0, named(210..350));
    let before = within(("", "2026-11-01T00:00:05Z"));
    let mut want = named(0..6);
    want.push("early".to_owned());
    assert_eq!(ids(&log, before), (want.clone(), 0));
    // the first block damaged: a window without it reads nothing of the log, and one with it reads the log again and mends the file
    let mut bytes = std::fs::read(&kept).unwrap();
    bytes[blocks[0].1 as usize + 9] ^= 1;
    std::fs::write(&kept, bytes).unwrap();
    assert_eq!(ids(&log, late), (named(210..350), 0));
    assert_eq!(ids(&log, before), (want.clone(), size(&log)));
    assert_eq!(ids(&log, before), (want, 0));
}

// Red if the lines of a log that is no longer there were given for the one that took its place.
#[test]
fn a_rewritten_log_and_a_foreign_file_are_read_afresh() {
    let (logs, cache, _dir) = dirs("kept-lines-rewritten");
    let log = logs.join("a.jsonl");
    std::fs::write(&log, text(0..3)).unwrap();
    ids(&log, ALL);
    // the same inode: shorter, then as long with other last bytes
    std::fs::write(&log, text(4..6)).unwrap();
    assert_eq!(ids(&log, ALL), (named(4..6), size(&log)));
    std::fs::write(&log, text(6..8)).unwrap();
    assert_eq!(ids(&log, ALL).0, named(6..8));
    // another inode
    let new = logs.join("new");
    std::fs::write(&new, text(6..9)).unwrap();
    std::fs::rename(&new, &log).unwrap();
    assert_eq!(ids(&log, ALL), (named(6..9), size(&log)));
    // a kept file cut short, of no block, and empty
    let kept = cache.join(format!("lines-a-{}.kept", *STAMP));
    let whole = std::fs::read(&kept).unwrap();
    for n in [whole.len() - 1, FIRST, 0] {
        std::fs::write(&kept, &whole[..n]).unwrap();
        assert_eq!(ids(&log, ALL), (named(6..9), size(&log)), "{n}");
        assert_eq!(std::fs::read(&kept).unwrap(), whole);
    }
}

// Red if a line still being written were kept as it stood, or not read.
#[test]
fn a_last_line_with_no_end_is_read_and_not_kept() {
    let (logs, _, _dir) = dirs("kept-lines-unended");
    let log = logs.join("a.jsonl");
    let two = text(0..2);
    std::fs::write(&log, two.trim_end()).unwrap();
    assert_eq!(ids(&log, ALL).0, named(0..2));
    append(&log, "\n{\"t\":\"2026-11");
    assert_eq!(ids(&log, ALL).0, named(0..2));
    append(&log, "-01T01Z\",\"ev\":\"Stop\",\"id\":\"i2\"}");
    assert_eq!(ids(&log, ALL).0, named(0..3));
}

// Reads its parts one after another, each ended as a file ends whose writer has not gone on yet.
struct Parts(Vec<Vec<u8>>);

impl std::io::Read for Parts {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        let Some(part) = self.0.first_mut() else {
            return Ok(0);
        };
        if part.is_empty() {
            self.0.remove(0);
            return Ok(0);
        }
        let n = part.len().min(out.len());
        out[..n].copy_from_slice(&part[..n]);
        part.drain(..n);
        Ok(n)
    }
}

// Red if the rest of a line, written while the log is read, were kept as a line of its own: the event would be lost to every later report.
#[test]
fn a_line_ended_while_the_log_is_read_is_left_for_the_next_reading() {
    let (logs, _, _dir) = dirs("kept-lines-ended");
    let log = logs.join("a.jsonl");
    let (first, second) = (line(0, 0), line(1, 0));
    std::fs::write(&log, [first.as_str(), &second].concat()).unwrap();
    let begun = [first.as_bytes(), &second.as_bytes()[..9]].concat();
    let rest = second.as_bytes()[9..].to_vec();
    // the end is met twice, once by the line and once by the block
    let mut lines = BufReader::new(Parts(vec![begun, Vec::new(), rest]));
    let (of, mut ends) = (File::open(&log).unwrap(), Vec::new());
    let mut keep = |h: &Head, _: &[u8]| ends.push(h.to);
    let to = added(&mut lines, (&of, 0), &mut keep, &mut |_| Ok(())).unwrap();
    let first = first.len() as u64;
    assert_eq!((to, ends), (first + 9, vec![first]));
}

// Red if a file that lacks the blocks before the new ones were put in place, or a part of one left beside it.
#[test]
fn a_kept_file_that_cannot_be_written_whole_is_not_put_in_place() {
    let (logs, cache, _dir) = dirs("kept-lines-unwritten");
    let (at, short) = (cache.join("lines-a.kept"), logs.join("short"));
    std::fs::write(&short, "x").unwrap();
    let old = File::open(&short).unwrap();
    let head = Block::default().head(b"", &old, 0);
    let mut k = Keeping::new(&at, Some((&old, 2)), [1, 2]);
    k.put(&head, b"");
    k.put(&head, b"");
    k.done();
    drop(k);
    assert_eq!(std::fs::read_dir(&cache).unwrap().count(), 0);
    // where there can be no such directory, the log is read all the same
    let log = logs.join("a.jsonl");
    std::fs::write(&log, text(0..2)).unwrap();
    std::fs::remove_dir(&cache).unwrap();
    std::fs::write(&cache, "a file").unwrap();
    assert_eq!(ids(&log, ALL), (named(0..2), size(&log)));
    assert_eq!(ids(&log, ALL), (named(0..2), size(&log)));
}

#[test]
fn the_lines_are_those_that_name_a_time_and_an_event() {
    let (logs, _, _dir) = dirs("kept-lines-taken");
    let log = logs.join("a.jsonl");
    // a `\r` ends a line as a `\n` does, invalid UTF-8 is replaced, and a line that is no JSON is passed over
    let of = |more: &str| format!("{{\"ev\":\"Stop\",{more}}}");
    let text = [
        of("\"t\":\"1\",\"id\":\"a\"") + "\r\n",
        of("\"t\":\"2\",\"id\":\"b\"") + "\r" + &of("\"t\":\"3\",\"id\":\"c"),
    ]
    .concat();
    let mut bytes = text.trim_end_matches('}').as_bytes().to_vec();
    bytes.extend(b"\xff\"}\n\n{cut\nno json\n{\"t\":\"4\",\"id\":\"no event\"}\n{\"ev\":\"Stop\",\"id\":\"no time\"}\n");
    // a time that is no text is left to the loader, which refuses it
    bytes.extend(
        of("\"t\":5,\"id\":\"d\",\"wide\":[\"c\"],\"writes\":[\"f\"],\"crates\":[\"x\"]").bytes(),
    );
    std::fs::write(&log, bytes).unwrap();
    let want = ["a", "b", "c\u{fffd}", "d"];
    assert_eq!(ids(&log, ALL).0, want);
    let e = load_cut(std::slice::from_ref(&log), &[], ("", ""), "").unwrap_err();
    assert_eq!(e, "TypeError: an event's time is no text");
    let mut last = Event::default();
    read(&log, ALL, &mut |e| {
        last = e;
        Ok(())
    })
    .unwrap();
    let last = Value::Object(last.object()).to_string();
    assert_eq!(last, r#"{"ev":"Stop","t":5,"id":"d","crates":["x"]}"#);
}

#[test]
fn an_error_is_raised_and_nothing_kept() {
    let (logs, cache, _dir) = dirs("kept-lines-errors");
    let log = logs.join("a.jsonl");
    std::fs::write(&log, line(0, 0) + "[4]\n").unwrap();
    let mut none = |_| Ok(());
    let e = read(&log, ALL, &mut none).unwrap_err();
    assert_eq!(e, "AttributeError: an event log line is no object");
    std::fs::write(&log, line(0, 0)).unwrap();
    let mut no = |_| Err("no".to_owned());
    assert_eq!(read(&log, ALL, &mut no), Err("no".to_owned()));
    assert!(!cache.exists());
    let e = read(&logs.join("none.jsonl"), ALL, &mut none).unwrap_err();
    assert!(e.starts_with("OSError: "), "{e}");
    // kept lines raise the caller's error too, and a log elsewhere is read and keeps nothing
    ids(&log, ALL);
    assert_eq!(read(&log, ALL, &mut no), Err("no".to_owned()));
    let apart = logs.with_file_name("a.jsonl");
    std::fs::write(&apart, line(1, 0)).unwrap();
    assert_eq!(ids(&apart, ALL), (named(1..2), size(&apart)));
    assert_eq!(ids(&apart, ALL).1, size(&apart));
}

// Red if two builds took each other's lines away, or if every build that ever ran left its own.
#[test]
fn the_lines_of_one_other_stamp_stay() {
    let (logs, cache, _dir) = dirs("kept-lines-stamps");
    let log = logs.join("a.jsonl");
    std::fs::write(&log, text(0..2)).unwrap();
    std::fs::create_dir_all(&cache).unwrap();
    let old = |log: &str, c: &str| cache.join(format!("lines-{log}-{}.kept", c.repeat(16)));
    for (i, p) in [old("a", "1"), old("a", "2"), old("a-b", "1")]
        .iter()
        .enumerate()
    {
        std::fs::write(p, "x").unwrap();
        let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs(9 - i as u64);
        File::options()
            .write(true)
            .open(p)
            .unwrap()
            .set_modified(at)
            .unwrap();
    }
    ids(&log, ALL);
    let there = [old("a", "1"), old("a", "2"), old("a-b", "1")].map(|p| p.exists());
    assert_eq!(there, [true, false, true]);
    // a log that grew takes none away
    std::fs::write(old("a", "2"), "x").unwrap();
    append(&log, &text(2..3));
    ids(&log, ALL);
    assert!(old("a", "1").exists() && old("a", "2").exists());
}

// Red if a time longer than a head holds could put a block outside a window it is in.
#[test]
fn a_long_time_leaves_its_block_inside() {
    let (logs, _, _dir) = dirs("kept-lines-long");
    let log = logs.join("a.jsonl");
    let long = "2".repeat(TIME + 4);
    std::fs::write(
        &log,
        format!("{{\"t\":\"{long}\",\"ev\":\"Stop\",\"id\":\"i0\"}}\n"),
    )
    .unwrap();
    for window in [("", ""), (long.as_str(), ""), ("", long.as_str())] {
        assert_eq!(ids(&log, within(window)).0, named(0..1));
        assert_eq!(ids(&log, within(window)).0, named(0..1));
    }
}

#[test]
fn what_is_no_object_is_named_so() {
    let e = serde_json::from_str::<Read>("5").err().unwrap();
    assert!(e.to_string().contains("expected an object"), "{e}");
}

// Red if a line past the stream's end were given, which holds its texts in memory for nothing, or a set-aside one there were left out.
#[test]
fn past_the_streams_end_only_the_set_aside_lines_are_given() {
    let (logs, _, _dir) = dirs("kept-lines-stream");
    let log = logs.join("a.jsonl");
    let of = |t: u64, ev: &str| {
        format!("{{\"t\":\"2026-11-01T0{t}:00:00Z\",\"ev\":\"{ev}\",\"id\":\"{ev}{t}\"}}\n")
    };
    let lines = [of(1, "Stop"), of(3, "Stop"), of(3, "Phase"), of(3, "BgEnd")];
    std::fs::write(&log, lines.concat()).unwrap();
    let cut = Cut {
        stream_until: "2026-11-01T02",
        ..ALL
    };
    assert_eq!(ids(&log, cut).0, ["Stop1", "Phase3", "BgEnd3"]);
}
