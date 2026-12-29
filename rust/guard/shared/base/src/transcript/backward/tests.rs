use std::io::Cursor;

use super::{lines, lines_of, said_before};

// `body`'s lines as `lines_of` hands them over, first line first, and the bytes it read.
fn read(body: &[u8], chunk: u64, most: u64) -> (Vec<String>, u64) {
    let mut got = Vec::new();
    let read = lines_of(Cursor::new(body), chunk, most, &mut |raw| {
        got.push(String::from_utf8(raw.to_vec()).unwrap());
        false
    })
    .unwrap();
    got.reverse();
    (got, read)
}

// Every line, last first, whole across the steps' seams at every size of a step - a line longer than several steps among them, a newline
// on each side of a seam, a last line with no newline - and an empty one skipped.
#[test]
fn every_line_is_read_last_first_whole_across_the_steps() {
    for body in [
        "ab\n\ncdefghijklmnop\nq\n\n",
        "\nab\ncdefghijklm\n\nn",
        "\n",
        "",
    ] {
        let want: Vec<String> = body
            .split('\n')
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .collect();
        let size = body.len() as u64;
        for chunk in 1..=size + 1 {
            let got = read(body.as_bytes(), chunk, u64::MAX);
            assert_eq!(got, (want.clone(), size), "{body:?} {chunk}");
        }
    }
}

// Once `most` bytes are read no step is begun: a line whose start they do not reach is not handed over, and one read whole is.
#[test]
fn a_line_that_starts_past_the_most_read_is_not_handed_over() {
    let body = b"first\nsecond line\nlast\n";
    assert_eq!(read(body, 4, 8), (vec!["last".to_owned()], 8));
    assert_eq!(read(body, 4, 5), (vec!["last".to_owned()], 8));
    assert_eq!(read(body, 4, 4), (vec![], 4));
    assert_eq!(read(body, 4, 23).0, ["first", "second line", "last"]);
}

// A file read by its path; a visit that answers stops the read, a step's bytes and not the file's; an absent file is an error.
#[test]
fn a_visit_that_answers_stops_the_read() {
    let dir = karo_os::tempdir::TempDir::new("backward-stop");
    let path = dir.join("t.jsonl");
    std::fs::write(&path, "one\ntwo\n").unwrap();
    let mut seen = Vec::new();
    let all = lines(&path, &mut |raw| {
        seen.push(raw.to_vec());
        false
    });
    assert_eq!(all.unwrap(), 8);
    assert_eq!(seen, [b"two", b"one"]);
    let mut stop = |_: &[u8]| true;
    let part = lines_of(Cursor::new(b"one\ntwo\n"), 5, u64::MAX, &mut stop);
    assert_eq!(part.unwrap(), 5);
    assert!(lines(&path.with_extension("none"), &mut stop).is_err());
}

// An assistant's record alone stops a backward reader, by its stamp to the second.
#[test]
fn an_assistant_s_record_stamped_before_is_said_before_and_no_other_line_is() {
    let line = |kind: &str, at: &str| format!(r#"{{"type":"{kind}","timestamp":"{at}","x":1}}"#);
    let since = "2026-12-09T10:00:00Z";
    assert!(said_before(
        &line("assistant", "2026-12-09T09:59:59.900Z"),
        since
    ));
    assert!(!said_before(
        &line("assistant", "2026-12-09T10:00:00.100Z"),
        since
    ));
    assert!(!said_before(
        &line("user", "2026-12-09T09:00:00.000Z"),
        since
    ));
    assert!(!said_before(r#"{"type":"assistant"}"#, since));
    assert!(!said_before(&line("assistant", "2026"), "2026-12-09"));
}
