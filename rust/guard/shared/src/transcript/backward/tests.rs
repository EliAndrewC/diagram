use super::{lines, CHUNK};

fn file(tag: &str, body: &[u8]) -> (crate::tempdir::TempDir, std::path::PathBuf) {
    let dir = crate::tempdir::TempDir::new(&format!("backward-{tag}"));
    let path = dir.join("t.jsonl");
    std::fs::write(&path, body).unwrap();
    (dir, path)
}

/// Every line, last first, whole across the steps' seams - one longer than a step among them - and an empty one skipped.
#[test]
fn every_line_is_read_last_first_whole_across_the_steps() {
    let long = "y".repeat(usize::try_from(CHUNK).unwrap() + 7);
    let mut want: Vec<String> = (0..3000)
        .map(|i| format!("line {i} {}", "x".repeat(i % 900)))
        .collect();
    want.insert(1500, long);
    let (_d, path) = file("all", format!("{}\n\n", want.join("\n")).as_bytes());
    let mut got = Vec::new();
    let read = lines(&path, &mut |raw| {
        got.push(String::from_utf8(raw.to_vec()).unwrap());
        false
    })
    .unwrap();
    got.reverse();
    assert_eq!(got, want);
    assert_eq!(read, std::fs::metadata(&path).unwrap().len());
}

/// A visit that answers stops the read: a step's bytes, not the file's; an absent file is an error.
#[test]
fn a_visit_that_answers_stops_the_read() {
    let body = "z\n".repeat(usize::try_from(3 * CHUNK).unwrap());
    let (_d, path) = file("stop", body.as_bytes());
    let mut seen = 0;
    let read = lines(&path, &mut |_| {
        seen += 1;
        true
    })
    .unwrap();
    assert_eq!((seen, read), (1, CHUNK));
    let mut stop = |_: &[u8]| true;
    assert_eq!(lines(&path, &mut stop).unwrap(), CHUNK);
    assert!(lines(&path.with_extension("none"), &mut stop).is_err());
}
