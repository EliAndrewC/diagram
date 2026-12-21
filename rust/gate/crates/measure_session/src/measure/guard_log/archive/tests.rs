// The tidy's archives read beside today's entries (483 T62): a day packed away is still listed, by its `--since`, in full, once
// unpacked, and gone with its archive.

use std::path::Path;
use std::process::Command;

use serde_json::{json, Value};

use super::super::cli;

// A guard log with today's entries `live` and one archive a day, each packed as the tidy packs it: flat `<name>.json` files.
fn log(live: &[(&str, Value)], days: &[(&str, &[(&str, Value)])]) -> l7r_base::tempdir::TempDir {
    let dir = crate::checks::scratch("guard-log-archive");
    for (n, r) in live {
        std::fs::write(dir.join(n), r.to_string()).unwrap();
    }
    std::fs::create_dir(dir.join("archive")).unwrap();
    for (day, rows) in days {
        pack(dir.path(), day, rows);
    }
    dir
}

fn pack(dir: &Path, day: &str, rows: &[(&str, Value)]) {
    let src = crate::checks::scratch("guard-log-day");
    for (n, r) in rows {
        std::fs::write(src.join(n), r.to_string()).unwrap();
    }
    let out = dir.join("archive").join(format!("{day}.tar.gz"));
    let names: Vec<&str> = rows.iter().map(|(n, _)| *n).collect();
    let done = Command::new("tar")
        .arg("-czf")
        .arg(&out)
        .arg("-C")
        .arg(src.path())
        .args(&names)
        .status()
        .unwrap();
    assert!(done.success());
}

fn firing(utc: &str, guard: &str, command: &str) -> Value {
    json!({"utc": utc, "guard": guard, "event": "blocked", "command": command, "cwd": "/w"})
}

fn ask(dir: &Path, words: &[&str]) -> String {
    let mut owned: Vec<String> = vec!["--dir".to_owned(), dir.display().to_string()];
    owned.extend(words.iter().map(|s| (*s).to_owned()));
    cli(&owned, Path::new("/nonexistent")).stdout
}

fn days() -> l7r_base::tempdir::TempDir {
    log(
        &[(
            "t1.json",
            firing("2026-12-21T01:00:00", "coordinator", "today"),
        )],
        &[
            (
                "2026-12-19",
                &[(
                    "a1.json",
                    firing("2026-12-19T10:00:00", "coordinator", "nineteenth"),
                )],
            ),
            (
                "2026-12-20",
                &[
                    (
                        "b1.json",
                        firing(
                            "2026-12-20T10:00:00",
                            "coordinator",
                            "twentieth\nsecond line",
                        ),
                    ),
                    (
                        "b2.json",
                        firing("2026-12-20T11:00:00", "other", "other guard"),
                    ),
                ],
            ),
        ],
    )
}

#[test]
fn the_archived_days_are_listed_beside_today_by_time() {
    let d = days();
    let out = ask(&d, &["--guard", "coordinator"]);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 4, "{out}");
    assert!(
        lines[0].contains("nineteenth")
            && lines[1].contains("twentieth")
            && lines[2].contains("today")
    );
    assert_eq!(lines[3], "3 firing(s)");
}

#[test]
fn since_skips_the_archives_of_earlier_days() {
    let d = days();
    let out = ask(&d, &["--since", "2026-12-20T00:00:00"]);
    assert!(!out.contains("nineteenth") && out.ends_with("3 firing(s)\n"));
    // the earlier day, not unpacked then, is unpacked when a listing reaches it
    assert!(ask(&d, &["--since", "2026-12-19"]).ends_with("4 firing(s)\n"));
}

#[test]
fn the_full_form_reads_an_archived_entry_whole() {
    let out = ask(&days(), &["--guard", "coordinator", "--full"]);
    assert!(out.contains("second line") && out.contains("cwd: /w"));
}

#[test]
fn a_second_listing_reads_the_archive_index_and_a_removed_archive_leaves_it() {
    let d = days();
    let first = ask(&d, &[]);
    // the archive spoiled at its own size: its key stands, so its rows come from the index
    let path = d.join("archive").join("2026-12-20.tar.gz");
    let size = std::fs::metadata(&path).unwrap().len();
    std::fs::write(&path, vec![b'x'; usize::try_from(size).unwrap()]).unwrap();
    assert_eq!(ask(&d, &[]), first);
    // the full form, unable to unpack it, keeps the short line
    assert!(ask(&d, &["--full", "--guard", "other"]).contains("other guard"));
    std::fs::remove_file(&path).unwrap();
    assert!(ask(&d, &[]).ends_with("2 firing(s)\n"));
    let index = std::fs::read_to_string(d.join(super::INDEX)).unwrap();
    assert!(!index.contains("twentieth") && index.contains("nineteenth"));
}

#[test]
fn an_archive_packed_again_is_read_again_and_a_live_entry_wins() {
    let d = days();
    let _ = ask(&d, &[]);
    pack(
        &d,
        "2026-12-19",
        &[
            (
                "a1.json",
                firing("2026-12-19T10:00:00", "coordinator", "nineteenth"),
            ),
            (
                "a2.json",
                firing("2026-12-19T12:00:00", "late", "packed later"),
            ),
            (
                "t1.json",
                firing("2026-12-21T01:00:00", "coordinator", "today"),
            ),
        ],
    );
    let out = ask(&d, &[]);
    assert!(out.contains("packed later") && out.ends_with("5 firing(s)\n"));
}

#[test]
fn an_unreadable_archive_lists_nothing_of_its_own() {
    let d = log(&[], &[]);
    std::fs::write(d.join("archive").join("2026-12-18.tar.gz"), "not gzip").unwrap();
    std::fs::write(d.join("archive").join("notes.txt"), "not an archive").unwrap();
    assert_eq!(ask(&d, &[]), "(no matching firings)\n");
}
