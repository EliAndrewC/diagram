// The listing and closing of findings on a scratch feature, and every refusal.

use serde_json::{json, Value};

use super::{cli, close_rows};

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn rows() -> Vec<Value> {
    vec![
        json!({"check": "c", "file": "f", "finding": "one"}),
        json!({"finding": "two", "status": "filed"}),
        json!({"check": "d", "finding": "three"}),
    ]
}

const WHY: &str = "no longer holds: measured against the current file";

#[test]
fn a_row_is_filed_or_settled_and_keeps_its_fields() {
    let mut r = rows();
    assert_eq!(close_rows(&mut r, &[1], "T61", "", "W"), Ok(1));
    assert_eq!(
        r[0],
        json!({"check": "c", "file": "f", "finding": "one", "status": "filed", "task": "T61", "closed_utc": "W"})
    );
    assert_eq!(close_rows(&mut r, &[3], "", WHY, "W"), Ok(1));
    assert_eq!(r[2]["status"], "settled");
    assert_eq!(r[2]["why"], WHY);
    let mut r = rows();
    assert_eq!(close_rows(&mut r, &[1, 3], "385 T12", "", "W"), Ok(2));
}

#[test]
fn a_close_that_breaks_a_rule_is_refused_and_changes_nothing() {
    let mut r = rows();
    let mut wrong = |n: &[usize], t: &str, w: &str| close_rows(&mut r, n, t, w, "W").unwrap_err();
    // Catches a refusal naming the gate's own flags, which `make found-close` does not take.
    assert!(wrong(&[1], "", "").starts_with("one of TASK=<id> (filed) or WHY="));
    assert!(wrong(&[1], "T1", WHY).starts_with("one of"));
    assert!(wrong(&[], "T1", "").starts_with("no rows named"));
    assert!(wrong(&[1], "T", "").starts_with("TASK= names a task id"));
    assert!(wrong(&[1], "406 T1", "").contains("names a task id"));
    assert!(wrong(&[1], "", "no longer holds, short").starts_with("WHY="));
    assert!(wrong(&[1], "", "still holds but we will not file it today").starts_with("WHY="));
    assert!(wrong(&[9], "T1", "").starts_with("no row 9"));
    assert!(wrong(&[0], "T1", "").starts_with("no row 0"));
    assert_eq!(wrong(&[2], "T1", ""), "row 2 is already filed");
    assert_eq!(r, rows());
}

// A finding its checker ruled no defect is settled so: a finding whose own words rule it no defect closes as `not a defect`
// naming the file of the rule (`docs/process/feature-work/part-2.md`). One that carries no such ruling is never closed so on the
// closer's word.
#[test]
fn a_finding_ruled_no_defect_is_settled_not_a_defect_naming_its_ruling() {
    let ruled = "a merged pair runs across its 22 ft gap, giving a parcel 160 by 342 ft against 0022 \u{a7}72's \"about 160 by 320 ft\"; that is within \"about\", so this is no defect and needs no fix";
    let mut r = vec![
        json!({"check": "drift-check", "file": "src/x.rs", "block": "plots (merged dike-pond parcel)", "finding": ruled, "status": "open"}),
        json!({"check": "text-check", "finding": "the passage differs from the page"}),
    ];
    let why = "not a defect (docs/process/feature-work/part-2.md): drift-check ruled the 342 ft parcel within the page's \"about\"";
    assert_eq!(close_rows(&mut r, &[1], "", why, "W"), Ok(1));
    let settled = (r[0]["status"].clone(), r[0]["why"].clone());
    assert_eq!(settled, (json!("settled"), json!(why)));
    let mut wrong = |w: &str| close_rows(&mut r, &[2], "", w, "W").unwrap_err();
    let unruled = wrong(
        "not a defect (docs/process/feature-work/part-2.md): we judge the passage close enough",
    );
    let no_ruling = unruled.contains("row 2's finding carries no ruling of no defect");
    assert!(unruled.contains("(TASK=<id>)"), "{unruled}");
    assert!(no_ruling, "{unruled}");
    let no_rule = wrong("not a defect: the checker said it was fine all along");
    let named = no_rule.contains("names docs/process/feature-work/part-2.md");
    assert!(named, "{no_rule}");
    // A reason quoting a reply is the closer's words, never the finding's ruling.
    let quoted = wrong("not a defect (docs/process/feature-work/part-2.md): its checker's reply, \"the wording differs but says the same\"");
    let still = quoted.contains("row 2's finding carries no ruling of no defect");
    assert!(still, "{quoted}");
}

fn feature(tag: &str) -> (karo_os::tempdir::TempDir, String) {
    let dir = karo_gate_core::checks::scratch(tag);
    let body: Vec<String> = rows().iter().map(ToString::to_string).collect();
    std::fs::write(dir.join("found.jsonl"), body.join("\n") + "\n\n").unwrap();
    let name = dir.display().to_string();
    (dir, name)
}

#[test]
fn the_list_numbers_open_rows_in_file_order() {
    let (dir, name) = feature("rec-list");
    let got = cli(&words(&["list", "--feature", &name]));
    let path = dir.join("found.jsonl");
    assert_eq!(
        got.stdout,
        format!(
            "  1  c  f  one\n  3  d  ?  three\nfound: 2 open of 3 row(s) in {}\n",
            path.display()
        )
    );
    // the notes a check listed and did not file are counted after the rows, never among them
    std::fs::write(
        dir.join("noted.jsonl"),
        "{\"note\": \"a\"}\n{\"note\": \"b\"}\n\n",
    )
    .unwrap();
    let got = cli(&words(&["list", "--feature", &name]));
    assert!(
        got.stdout.ends_with(&format!(
            "found: 2 open of 3 row(s) in {}\nnoted: 2 note(s) listed, not filed, in {}\n",
            path.display(),
            dir.join("noted.jsonl").display()
        )),
        "{}",
        got.stdout
    );
}

#[test]
fn close_writes_the_rows_back_as_json_dumps_writes_them() {
    let (dir, name) = feature("rec-close");
    let got = cli(&words(&[
        "close",
        "--feature",
        &name,
        "--rows",
        "1, 3",
        "--task",
        "T7",
    ]));
    assert!(
        got.code == 0 && got.stdout.starts_with("found: 2 row(s) filed as T7 in "),
        "{}",
        got.stderr
    );
    let text = std::fs::read_to_string(dir.join("found.jsonl")).unwrap();
    assert!(text.starts_with("{\"check\": \"c\", \"file\": \"f\""));
    assert_eq!(text.lines().count(), 3);
    let (_dir, name) = feature("rec-settle");
    let got = cli(&words(&[
        "close",
        "--feature",
        &name,
        "--rows",
        "1",
        "--why",
        WHY,
    ]));
    assert!(got.stdout.starts_with("found: 1 row(s) settled in "));
}

#[test]
fn found_refuses_what_it_cannot_do() {
    let (dir, name) = feature("rec-bad");
    assert_eq!(cli(&[]).code, 2);
    assert_eq!(cli(&words(&["list"])).code, 2);
    let got = cli(&words(&[
        "close",
        "--feature",
        &name,
        "--rows",
        "x",
        "--task",
        "T1",
    ]));
    assert!(got.code == 2 && got.stderr.contains("ROWS= is a list of numbers, not x"));
    let got = cli(&words(&["close", "--feature", &name, "--rows", "1"]));
    assert!(got.code == 2 && got.stderr.starts_with("found: refused - one of"));
    std::fs::write(dir.join("found.jsonl"), "{\n").unwrap();
    assert_eq!(cli(&words(&["list", "--feature", &name])).code, 1);
    let none_dir = karo_gate_core::checks::scratch("rec-none");
    let none = none_dir.join("x").display().to_string();
    assert!(cli(&words(&["list", "--feature", &none]))
        .stdout
        .starts_with("found: 0 open of 0"));
    assert_eq!(
        cli(&words(&[
            "close",
            "--feature",
            &none,
            "--rows",
            "1",
            "--task",
            "T1"
        ]))
        .code,
        2
    );
    let locked = karo_gate_core::checks::scratch("rec-locked");
    std::fs::create_dir(locked.join("found.jsonl")).unwrap();
    assert!(cli(&words(&[
        "list",
        "--feature",
        &locked.display().to_string()
    ]))
    .stdout
    .contains("0 open"));
}

#[test]
fn a_write_that_fails_says_so() {
    let (dir, name) = feature("rec-nowrite");
    let path = dir.join("found.jsonl");
    let mut perms = std::fs::metadata(&path).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o444);
    std::fs::set_permissions(&path, perms).unwrap();
    assert_eq!(
        cli(&words(&[
            "close",
            "--feature",
            &name,
            "--rows",
            "1",
            "--task",
            "T1"
        ]))
        .code,
        1
    );
}
