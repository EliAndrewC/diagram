use std::io::Write as _;
use std::path::{Path, PathBuf};

use super::{folded, folded_once, forget, kept_at, stamp, Kept};

// A test's facts: every line, in order.
#[derive(Clone, Default, Debug, PartialEq)]
struct Lines(Vec<String>);

impl Kept for Lines {
    fn save(&self, out: &mut String) {
        for l in &self.0 {
            out.push_str(l);
            out.push('\n');
        }
    }

    fn load(lines: &[&str]) -> Option<Self> {
        lines
            .iter()
            .all(|l| l.starts_with("line"))
            .then(|| Self(lines.iter().map(|l| (*l).to_owned()).collect()))
    }
}

fn world(tag: &str) -> (karo_os::tempdir::TempDir, PathBuf) {
    let dir = karo_os::tempdir::TempDir::new(&format!("grown-{tag}"));
    let t = dir.join("s.jsonl");
    std::fs::create_dir_all(dir.join("s")).unwrap();
    std::fs::write(&t, "").unwrap();
    (dir, t)
}

fn grow(t: &Path, text: &str) {
    let mut f = std::fs::OpenOptions::new().append(true).open(t).unwrap();
    f.write_all(text.as_bytes()).unwrap();
}

// The facts and the bytes folded, the kept file at its place under the stamp `v1`, or the error of a transcript that cannot be read.
fn fold(t: &Path) -> std::io::Result<(Vec<String>, u64)> {
    let kept = kept_at(t, "test");
    folded(
        t,
        kept.as_deref(),
        &stamp(&["v1"]),
        &mut |f: &mut Lines, raw| f.0.push(String::from_utf8_lossy(raw).into_owned()),
        |f| f.0.clone(),
    )
}

fn read(t: &Path) -> (Vec<String>, u64) {
    fold(t).unwrap()
}

fn lines(n: std::ops::Range<usize>) -> String {
    n.fold(String::new(), |mut s, i| {
        s.push_str("line ");
        s.push_str(&i.to_string());
        s.push('\n');
        s
    })
}

// Each reading folds only the bytes appended since the last, in a process and across processes (its memory forgotten); the facts
// are the whole reading's, an empty line passed.
#[test]
fn each_reading_folds_only_the_bytes_appended() {
    let (_d, t) = world("append");
    grow(&t, &lines(0..3));
    let (got, n) = read(&t);
    assert_eq!((got.len(), n), (3, 21));
    grow(&t, "line 3\n\n");
    assert_eq!(
        read(&t),
        (
            vec!["line 0", "line 1", "line 2", "line 3"]
                .into_iter()
                .map(String::from)
                .collect(),
            8
        )
    );
    forget();
    grow(&t, &lines(4..5));
    let (got, n) = read(&t);
    assert_eq!((got.len(), n), (5, 7));
    assert!(kept_at(&t, "test").unwrap().is_file());
    // a reading of a file one step long and more, its lines whole across the steps
    let long = format!("line {}\n", "y".repeat(super::CHUNK + 3));
    grow(&t, &long);
    let (got, n) = read(&t);
    assert_eq!(
        (got.len(), got[5].len() + 1, n),
        (6, long.len(), long.len() as u64)
    );
}

// A last line with no `\n` yet is folded into the answer and never kept: read again until it ends, then kept once.
#[test]
fn an_unended_line_is_answered_and_folded_again_once_it_ends() {
    let (_d, t) = world("unended");
    grow(&t, "line 0\nline 1");
    assert_eq!(read(&t).0.len(), 2);
    assert_eq!(
        read(&t),
        (vec!["line 0".to_owned(), "line 1".to_owned()], 6)
    );
    grow(&t, "1\n");
    forget();
    assert_eq!(
        read(&t),
        (vec!["line 0".to_owned(), "line 11".to_owned()], 8)
    );
}

// A rewrite (shorter, its last kept bytes changed, another inode) is folded afresh, as are a torn or foreign kept file; a
// transcript with no session directory is kept in memory alone; no transcript is an error.
#[test]
fn a_rewrite_or_a_torn_kept_file_is_folded_afresh() {
    let (d, t) = world("rewrite");
    grow(&t, &lines(0..4));
    read(&t);
    std::fs::write(&t, lines(0..2)).unwrap();
    assert_eq!(
        read(&t),
        (lines(0..2).lines().map(String::from).collect(), 14)
    );
    std::fs::write(&t, "line X\nline 1\nline 9\n").unwrap();
    assert_eq!(read(&t).1, 21);
    let other = d.join("o.jsonl");
    std::fs::write(&other, lines(0..3)).unwrap();
    std::fs::rename(&other, &t).unwrap();
    assert_eq!(read(&t).1, 21);
    let kept = kept_at(&t, "test").unwrap();
    for torn in ["", "nope 1 2 3 4\nend\n", "x\n", "s 1 2 3 4\nbad\nend\n"] {
        forget();
        let text = std::fs::read_to_string(&kept).unwrap();
        let good = text.split_once(' ').unwrap().0.to_owned();
        std::fs::write(&kept, torn.replace("s 1 2 3 4", &format!("{good} 1 2 3 4"))).unwrap();
        assert_eq!(read(&t).1, 21, "{torn:?}");
    }
    forget();
    let text = std::fs::read_to_string(&kept).unwrap();
    std::fs::write(&kept, text.replace("line 2\n", "other\n")).unwrap();
    assert_eq!(read(&t).1, 21);
    // no session directory: no kept file, the process's memory alone
    let bare = d.join("bare.jsonl");
    std::fs::write(&bare, lines(0..2)).unwrap();
    assert_eq!(kept_at(&bare, "test"), None);
    assert_eq!(read(&bare).1, 14);
    assert_eq!(read(&bare).1, 0);
    let line = super::finder(b"line");
    assert!(line.find(b"a \xff line").is_some() && line.find(b"a lane").is_none());
    assert!(fold(&d.join("gone.jsonl")).is_err());
}

// A reader of many transcripts gets the same facts as `folded`, reads only what was appended, and leaves nothing in the process's memory:
// red if its kept file were not the one read back, a block were cut inside a line, or a line not ended yet were kept.
#[test]
fn a_fold_of_many_transcripts_holds_none_of_them() {
    let (_d, t) = world("once");
    let once = |t: &Path| {
        let step = &mut |f: &mut Lines, block: &[u8]| {
            let text = String::from_utf8_lossy(block).into_owned();
            f.0.extend(text.lines().map(String::from));
        };
        let (facts, n) = folded_once(t, kept_at(t, "once").as_deref(), &stamp(&["v1"]), step)?;
        std::io::Result::Ok((facts.0.len(), n))
    };
    grow(&t, &format!("{}line 3", lines(0..3)));
    assert_eq!(once(&t).unwrap(), (4, 27));
    assert_eq!(once(&t).unwrap(), (4, 6));
    grow(&t, "\n");
    assert_eq!(once(&t).unwrap(), (4, 7));
    assert_eq!(once(&t).unwrap(), (4, 0));
    // the kept file alone remembers it
    std::fs::remove_file(kept_at(&t, "once").unwrap()).unwrap();
    assert_eq!(once(&t).unwrap(), (4, 28));
    assert!(once(&t.with_file_name("gone.jsonl")).is_err());
}
