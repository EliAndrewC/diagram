use std::path::Path;

use super::{Mark, CHUNK};
use l7r_base::tempdir::TempDir;

// What a reading was given: `<` for a start over, each line, and `+` before its unended last line; None for no reading.
fn read(mark: &mut Mark, file: &Path) -> Option<Vec<String>> {
    let mut got = Vec::new();
    let unended = mark.follow(file, &mut |l| got.push(l.unwrap_or("<").to_owned()))?;
    got.push(format!("+{unended}"));
    Some(got)
}

// Catches a line read twice, one lost, an unended line passed, a rewritten file read as an append, and a mark kept over a file that was
// missing or not text.
#[test]
fn a_log_is_followed_by_its_growth_and_afresh_once_rewritten() {
    let t = TempDir::new("follow");
    let file = t.path().join("log");
    let mut mark = Mark::default();
    let mut then = |text: &[u8]| {
        std::fs::write(&file, text).unwrap();
        read(&mut mark, &file)
    };
    let says = |l: &[&str]| Some(l.iter().map(ToString::to_string).collect::<Vec<_>>());
    assert_eq!(then(b"a\nb"), says(&["<", "a", "+b"]));
    assert_eq!(then(b"a\nbc\n"), says(&["bc", "+"]));
    assert_eq!(then(b"a\nbc\n"), says(&["+"]));
    assert_eq!(then(b"z\nbc\nd\n"), says(&["<", "z", "bc", "d", "+"]));
    assert_eq!(then(b"z\n"), says(&["<", "z", "+"]));
    assert_eq!(then(b"z\n\xff\n"), None);
    assert_eq!(then(b"z\n\xff"), None);
    assert_eq!(then(b"z\n"), says(&["<", "z", "+"]));
    std::fs::remove_file(&file).unwrap();
    assert_eq!(read(&mut mark, &file), None);
}

// A line longer than a step, and lines whose ends fall inside one, read whole and in order.
#[test]
fn lines_across_the_steps_read_whole() {
    let t = TempDir::new("follow-steps");
    let file = t.path().join("log");
    let step = usize::try_from(CHUNK).unwrap();
    let lines = ["a".repeat(step - 1), "é".repeat(step), "c".to_owned()];
    std::fs::write(&file, lines.join("\n") + "\nend").unwrap();
    let got = read(&mut Mark::default(), &file).unwrap();
    assert!(got[0] == "<" && got[1..4] == lines && got[4] == "+end");
}
