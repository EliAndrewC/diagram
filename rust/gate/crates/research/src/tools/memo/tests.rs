// A check run or its kept pass replayed: the arguments and the inputs read, a pass kept and replayed while its key holds and a refusal
// never kept, the command run, and a run recorded in the usage log.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use super::{
    cli, code_key, command, content_ids, imported_files, off, off_of, parse, preset, Call, Memo,
    USAGE,
};
use crate::fixture::{put, tree};
use l7r_gate_core::checks::scratch;

fn args(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

fn git(dir: &Path, a: &[&str]) {
    let who = ["-c", "user.email=t@t", "-c", "user.name=t"];
    let mut ask = Command::new("git");
    let done = l7r_os::spawn::output(ask.arg("-C").arg(dir).args(who).args(a)).unwrap();
    assert!(done.status.success());
}

fn repo() -> l7r_gate_core::checks::TempDir {
    let d = scratch("memo-repo");
    // held in memory, the files on disk
    l7r_os::testkit::git::run(&d.to_string_lossy(), &["init", "-q"]);
    d
}

fn usage_rows(dir: &Path) -> Vec<String> {
    std::fs::read_to_string(dir.join(".git/tool-usage.jsonl"))
        .unwrap_or_default()
        .lines()
        .map(|l| {
            let v: serde_json::Value = serde_json::from_str(l).unwrap();
            format!(
                "{} {}",
                v["tool"].as_str().unwrap(),
                v["outcome"].as_str().unwrap()
            )
        })
        .collect()
}

#[test]
fn the_arguments_are_read_as_memo_check_read_them() {
    assert_eq!(
        parse(&args(&["record"])),
        Some(Call::Preset("record".into()))
    );
    assert_eq!(
        parse(&args(&["glossary"])),
        Some(Call::Preset("glossary".into()))
    );
    let general = parse(&args(&[
        "n", "--inputs", "a", "b", "--code", "c.py", "--inputs", "d", "--", "x", "--", "y",
    ]));
    assert_eq!(
        general,
        Some(Call::General {
            name: "n".into(),
            inputs: args(&["a", "b", "d"]),
            code: args(&["c.py"]),
            command: args(&["x", "--", "y"])
        })
    );
    for bad in [
        &[][..],
        &["bogus"],
        &["record", "x"],
        &["--", "x"],
        &["--inputs", "a", "--", "x"],
        &["n", "a", "--inputs", "b", "--", "x"],
        &["n", "--inputs", "--", "x"],
        &["n", "--inputs", "a", "--"],
        &["n", "--facts", "m:a", "--inputs", "a", "--", "x"],
    ] {
        assert_eq!(parse(&args(bad)), None);
    }
    assert!(
        off_of(Some("1"))
            && off_of(Some("yes"))
            && !off_of(Some("0"))
            && !off_of(Some(""))
            && !off_of(None)
    );
    assert!(!off());
}

#[test]
fn the_inputs_are_read_as_content_ids_read_them() {
    let d = repo();
    put(&d, "in/a.txt", "a");
    put(&d, "in/b.txt", "b");
    put(&d, "in/c.txt", "c");
    put(&d, "out/x.txt", "x");
    put(&d, ".gitignore", "in/ignored.txt\n");
    git(&d, &["add", "-A"]);
    put(&d, "in/b.txt", "changed");
    std::fs::remove_file(d.join("in/c.txt")).unwrap();
    put(&d, "in/new.txt", "new");
    put(&d, "in/ignored.txt", "ignored");
    let ids = content_ids(&d, &["in".to_owned()]);
    let blob = l7r_gate_core::codeid::git_blob_id;
    assert_eq!(
        ids.into_iter().collect::<Vec<_>>(),
        [
            ("in/a.txt".to_owned(), blob(b"a")),
            ("in/b.txt".to_owned(), blob(b"changed")),
            ("in/c.txt".to_owned(), "gone".to_owned()),
            ("in/new.txt".to_owned(), blob(b"new")),
        ]
    );
    assert!(content_ids(&d.join("no-repo"), &[]).is_empty());
}

#[test]
fn the_code_key_follows_the_project_modules_a_file_imports() {
    let d = repo();
    put(&d, "scripts/gates/tool.py", "import os, helper as h\nfrom pkg.mod import (a,\n    b as c)\nfrom . import rel\nfrom x import \\\n  y\n# import commented\n");
    put(&d, "scripts/gates/helper.py", "from pkg import mod\n");
    put(&d, "scripts/record/flat.py", "x = 1\n");
    put(&d, "pkg/__init__.py", "");
    put(&d, "pkg/mod.py", "import flat\n");
    put(&d, "pkg/mod/b.py", "");
    let mut seen = BTreeSet::new();
    imported_files(&d.join("scripts/gates/tool.py"), &d, &mut seen);
    let names: Vec<String> = seen
        .iter()
        .map(|p| {
            p.strip_prefix(crate::resolve(&d))
                .unwrap()
                .display()
                .to_string()
        })
        .collect();
    assert_eq!(
        names,
        [
            "pkg/__init__.py",
            "pkg/mod/b.py",
            "pkg/mod.py",
            "scripts/gates/helper.py",
            "scripts/gates/tool.py"
        ]
    );
    let files = [d.join("scripts/gates/tool.py"), d.join("no-such.py")];
    let before = code_key(&d, "p", &files);
    put(&d, "pkg/mod.py", "import flat  # changed\n");
    assert_ne!(code_key(&d, "p", &files), before);
}

#[test]
fn a_pass_is_kept_and_replayed_and_a_refusal_is_not() {
    let d = repo();
    put(&d, "in/a.txt", "a");
    let count = d.join("count");
    let argv = args(&["sh", "-c", "echo run >> ../count; echo out; echo err >&2"]);
    put(&d, "work/.keep", "");
    let run = |m: &Memo| m.run(|| command(&d.join("work"), &argv)).unwrap();
    let memo = || Memo::new(&d, "n", &["in".to_owned()], "code", &argv, false);
    let first = run(&memo());
    assert_eq!(
        (first.stdout.as_str(), first.stderr.as_str(), first.code),
        ("out\n", "err\n", 0)
    );
    let kept = std::fs::read_to_string(d.join(".git/l7r-cache/memo-n.json")).unwrap();
    assert!(
        kept.starts_with("{\"key\": \"")
            && kept.ends_with("\", \"out\": \"out\\n\", \"err\": \"err\\n\"}")
    );
    assert_eq!(run(&memo()), first);
    assert_eq!(std::fs::read_to_string(&count).unwrap(), "run\n");
    put(&d, "in/a.txt", "moved");
    run(&memo());
    assert_eq!(std::fs::read_to_string(&count).unwrap(), "run\nrun\n");
    run(&Memo::new(&d, "n", &["in".to_owned()], "code", &argv, true));
    assert_eq!(std::fs::read_to_string(&count).unwrap(), "run\nrun\nrun\n");
    let failing = args(&["sh", "-c", "echo no; exit 3"]);
    let refusing = Memo::new(&d, "f", &["in".to_owned()], "code", &failing, false);
    assert_eq!(refusing.run(|| command(&d, &failing)).unwrap().code, 3);
    assert!(!d.join(".git/l7r-cache/memo-f.json").exists());
    put(&d, ".git/l7r-cache/memo-f.json", "not json");
    assert_eq!(refusing.hit(), None);
    std::fs::remove_file(d.join(".git/l7r-cache/memo-f.json")).unwrap();
    std::fs::create_dir_all(d.join(".git/l7r-cache/memo-f.json")).unwrap();
    refusing.keep("o", "e");
    assert!(d.join(".git/l7r-cache/memo-f.json").is_dir());
}

#[test]
fn a_command_runs_as_memo_check_ran_it() {
    let d = scratch("memo-command");
    let r = command(
        &d,
        &args(&["sh", "-c", "printf 'a\\r\\nb\\rc'; printf 'e\\r\\n' >&2"]),
    )
    .unwrap();
    assert_eq!((r.stdout.as_str(), r.stderr.as_str()), ("a\nb\nc", "e\n"));
    assert_eq!(
        command(&d, &args(&["sh", "-c", "kill -9 $$"]))
            .unwrap()
            .code,
        -9
    );
    assert_eq!(
        command(&d, &args(&["sh", "-c", "printf '\\377'"]))
            .unwrap_err()
            .kind,
        "UnicodeDecodeError"
    );
    assert_eq!(
        command(&d, &args(&["/no/such/program"])).unwrap_err().kind,
        "FileNotFoundError"
    );
}

#[test]
fn every_call_is_recorded_and_the_record_pass_is_kept_one_day() {
    let t = tree();
    // prose using both of the fixture's terms: the glossary's check refuses a term no page uses
    crate::fixture::put(
        &t,
        "l7r/diagram/interactive/assets/page-text.json",
        "{\"a\": \"a bund under the ochiba\"}\n",
    );
    // held in memory, the files on disk
    l7r_os::testkit::git::run(&t.to_string_lossy(), &["init", "-q"]);
    git(&t, &["add", "-A"]);
    let r = cli(&[], &t, "p", "2026-11-16").unwrap();
    assert_eq!((r.code, r.stderr.as_str()), (2, USAGE));
    let pass = cli(&args(&["record"]), &t, "p", "2026-11-16").unwrap();
    assert_eq!(pass.stdout, "record: builds cleanly (20 page(s))\n");
    // the kept pass marked, to tell a replay from a run
    let path = t.join(".git/l7r-cache/memo-record.json");
    let kept = std::fs::read_to_string(&path)
        .unwrap()
        .replace("record: builds cleanly", "KEPT");
    std::fs::write(&path, kept).unwrap();
    assert_eq!(
        preset("record", &t, "p", "2026-11-16").unwrap().stdout,
        "KEPT (20 page(s))\n"
    );
    // yesterday's pass is not today's: the check's refusals read the date, since a row is pending for seven days
    assert_eq!(
        preset("record", &t, "p", "2026-11-17").unwrap().stdout,
        pass.stdout
    );
    assert_eq!(
        cli(&args(&["glossary"]), &t, "p", "2026-11-16")
            .unwrap()
            .stdout,
        "glossary: in sync (2 terms)\n"
    );
    assert!(t.join(".git/l7r-cache/memo-glossary.json").is_file());
    let general = args(&[
        "n", "--inputs", "research", "--code", "x.py", "--", "sh", "-c", "exit 5",
    ]);
    assert_eq!(cli(&general, &t, "p", "2026-11-16").unwrap().code, 5);
    std::fs::write(t.join("research/source-tags.json"), [0xff]).unwrap();
    assert_eq!(
        cli(&args(&["record"]), &t, "p", "2026-11-16")
            .unwrap_err()
            .kind,
        "UnicodeDecodeError"
    );
    assert_eq!(
        usage_rows(&t),
        [
            "memo_check refused",
            "memo_check passed",
            "memo_check passed",
            "memo_check refused"
        ]
    );
}

// Catches a check of the glossary answered from its last pass over a changed entry, git seeing one link at the inputs' old path.
#[test]
fn an_input_in_the_map_data_s_folder_is_read_at_its_new_place() {
    let d = repo();
    put(&d, "map-data/assets/a.json", "a");
    std::fs::create_dir_all(d.join("l7r")).unwrap();
    std::os::unix::fs::symlink("../map-data", d.join("l7r/diagram")).unwrap();
    git(&d, &["add", "-A"]);
    put(&d, "map-data/assets/a.json", "changed");
    let ids = content_ids(&d, &["l7r/diagram/assets".to_owned()]);
    let blob = l7r_gate_core::codeid::git_blob_id;
    assert_eq!(ids["map-data/assets/a.json"], blob(b"changed"));
}
