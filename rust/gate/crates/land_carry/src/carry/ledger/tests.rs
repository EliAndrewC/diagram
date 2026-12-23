// The ledger's merge by row (461 T149), on its three sides alone; the carry's and the hand-in's runs of it are `carry/tests/union.rs`.

use super::merged;

pub const BASE: &str = include_str!("../fixtures/t101-ledger/ledger.md.base");
pub const OURS: &str = include_str!("../fixtures/t101-ledger/ledger.md.ours");
pub const THEIRS: &str = include_str!("../fixtures/t101-ledger/ledger.md.theirs");
pub const RESOLVED: &str = include_str!("../fixtures/t101-ledger/ledger.md.resolved");

// A whole measured row: its subject, its `acted on` cell and its wall cell.
fn row(subject: &str, acted: &str, wall: &str) -> String {
    format!("| 2026-11-28 | message-check | {subject} | PASS | - | nothing | - | {acted} | {wall} | 14k in (10k cached) / 0.6k out |\n")
}

#[test]
fn the_real_pair_merges_to_its_reapplication() {
    // 461 T101's done commit 8ebe07a70c onto 2388e7c4ba, each side its heading and its rows from the line before the first the
    // clone added: the re-application 2b28bbcc72's file, the clone's rows and the commit's own two after them
    assert_eq!(merged(BASE, OURS, THEIRS).as_deref(), Ok(RESOLVED));
    assert_eq!(RESOLVED.lines().count(), OURS.lines().count() + 2);
}

#[test]
fn a_row_the_commit_removed_stays_removed_though_the_clone_appended() {
    // the doubled rows' cleanup carried: the commit cuts `d` to one copy and adds `z`; the clone, which appended `w` and by a union
    // merge a third `d`, keeps as many `d` as the commit kept - its first
    let got = merged(
        "| a |\n| d |\n| d |\n",
        "| a |\n| d |\n| d |\n| w |\n| d |\n",
        "| a |\n| d |\n| z |\n",
    );
    assert_eq!(got.as_deref(), Ok("| a |\n| d |\n| w |\n| z |\n"));
    // and a row the commit removed whole is gone from the clone's
    let got = merged("| a |\n| d |\n", "| a |\n| d |\n| w |\n", "| a |\n");
    assert_eq!(got.as_deref(), Ok("| a |\n| w |\n"));
}

#[test]
fn a_pass_the_clone_gained_is_not_added_again_under_other_words() {
    // 451 T105's kind: one pass written on each side with another `acted on` cell is that pass, kept once, the clone's
    let base = row("old", "applied", "9 s");
    let ours = format!("{base}{}", row("one", "the landing's", "5 s"));
    let theirs = format!("{base}{}", row("one", "the push's", "5 s"));
    assert_eq!(merged(&base, &ours, &theirs), Ok(ours.clone()));
    // the same line twice on the commit's side, once on the clone's: one of the clone's for one of the commit's
    let twice = format!("{theirs}{}", row("one", "the push's", "5 s"));
    let both = format!("{ours}{}", row("one", "the push's", "5 s"));
    assert_eq!(merged(&base, &ours, &twice), Ok(both));
}

#[test]
fn two_passes_of_one_key_are_paired_line_first_and_only_with_what_the_clone_gained() {
    // two short units of one wave share their check and cost cells (16 such rows in the ledger, 2026-11-28): the commit adds unit
    // two then unit one, the clone gained unit one - unit one is the clone's, unit two is added, whatever their order
    let base = row("unit zero", "applied", "5 s");
    let ours = format!("{base}{}", row("unit one", "applied", "5 s"));
    let theirs = format!(
        "{base}{}{}",
        row("unit two", "applied", "5 s"),
        row("unit one", "applied", "5 s")
    );
    let want = format!("{ours}{}", row("unit two", "applied", "5 s"));
    assert_eq!(merged(&base, &ours, &theirs), Ok(want));
    // a row whose key only a BASE row holds is the commit's own addition: the clone gained nothing, so it is added
    let clone = format!("{base}| w |\n");
    let adds = format!("{base}{}", row("unit three", "applied", "5 s"));
    let want = format!("{clone}{}", row("unit three", "applied", "5 s"));
    assert_eq!(merged(&base, &clone, &adds), Ok(want));
}

#[test]
fn the_rule_applies_only_to_rows_added_at_a_table_the_clones_text_ends_in() {
    let no_row = Err("the commit changed a line of the ledger that is no row".to_owned());
    assert_eq!(
        merged(
            "words\n| a |\n",
            "words\n| a |\n| w |\n",
            "other words\n| a |\n"
        ),
        no_row
    );
    let no_end = Err("the clone's ledger does not end in a row".to_owned());
    assert_eq!(
        merged("| a |\n", "| a |\n## After\n", "| a |\n| z |\n"),
        no_end
    );
    assert_eq!(merged("| a |\n", "| a |\n| w |", "| a |\n| z |\n"), no_end);
    assert_eq!(merged("", "", "| z |\n"), no_end);
    // the clone's own words are its own: kept as it has them
    let got = merged(
        "words\n| a |\n",
        "its words\n| a |\n| w |\n",
        "words\n| a |\n| z |\n",
    );
    assert_eq!(got.as_deref(), Ok("its words\n| a |\n| w |\n| z |\n"));
}

// The driver's three sides written under a scratch directory: the paths git would give it, `%O %A %B`.
fn sides(tag: &str, [b, o, t]: [&str; 3]) -> (l7r_base::tempdir::TempDir, [String; 3]) {
    let dir = l7r_base::tempdir::TempDir::new(tag);
    let files = [("base", b), ("ours", o), ("theirs", t)].map(|(name, text)| {
        let f = dir.path().join(name);
        std::fs::write(&f, text).unwrap();
        f.to_string_lossy().into_owned()
    });
    (dir, files)
}

fn drive(files: &[String; 3], path: &str) -> l7r_gate_core::Reply {
    let mut args = files.to_vec();
    args.push(path.to_owned());
    super::driver(&args)
}

// 65ebf1d46b's shape: both sides appended the same pass in one hunk, beside a row of their own.
const BOTH: [&str; 3] = [
    "| r0 |\n",
    "| r0 |\n| a | clone |\n| s | both |\n",
    "| r0 |\n| s | both |\n| b | main |\n",
];

#[test]
fn the_pulls_driver_keeps_a_row_both_sides_appended_once() {
    let (_dir, files) = sides("t187-row", BOTH);
    let got = drive(&files, "docs/records/review-ledger/2026-11.md");
    assert_eq!((got.code, got.stderr.as_str()), (0, ""));
    assert_eq!(
        std::fs::read_to_string(&files[1]).unwrap(),
        "| r0 |\n| a | clone |\n| s | both |\n| b | main |\n"
    );
}

#[test]
fn the_pulls_driver_gives_every_other_union_file_gits_union() {
    // the same three texts under another name: git's union, the shared line twice, as before
    let (_dir, files) = sides("t187-other", BOTH);
    let got = drive(&files, "research/not-kept.jsonl");
    assert_eq!((got.code, got.stderr.as_str()), (0, ""));
    assert_eq!(
        std::fs::read_to_string(&files[1]).unwrap(),
        "| r0 |\n| a | clone |\n| s | both |\n| s | both |\n| b | main |\n"
    );
}

#[test]
fn the_pulls_driver_falls_back_to_union_where_the_rule_does_not_apply() {
    // main changed a line that is no row: the rule refuses, git's union merges
    let (_dir, files) = sides(
        "t187-prose",
        ["# h\n| r0 |\n", "# h\n| r0 |\n| a |\n", "# H\n| r0 |\n"],
    );
    let got = drive(&files, "docs/records/review-ledger/2026-11.md");
    assert_eq!(got.code, 0);
    let text = std::fs::read_to_string(&files[1]).unwrap();
    assert!(text.contains("| a |") && text.contains("# H"), "{text}");
}

#[test]
fn the_pulls_driver_refuses_a_wrong_call_and_a_failed_merge() {
    let got = super::driver(&["one".to_owned()]);
    assert_eq!(
        (got.code, got.stderr.as_str()),
        (2, format!("{}\n", super::DRIVER_USAGE).as_str())
    );
    // no files at all: git's merge-file fails, the path left unmerged
    let gone = [
        "/nonexistent/t187/o".to_owned(),
        "/nonexistent/t187/a".to_owned(),
        "/nonexistent/t187/b".to_owned(),
    ];
    let got = drive(&gone, "docs/records/claims-section-words.jsonl");
    assert_eq!(got.code, 1);
    assert!(
        got.stderr.starts_with(
            "land --merge-union: git merge-file --union of docs/records/claims-section-words.jsonl failed: "
        ),
        "{}",
        got.stderr
    );
}

#[test]
fn the_pulls_driver_reports_a_ledger_it_cannot_write() {
    use std::os::unix::fs::PermissionsExt as _;
    let (_dir, files) = sides("t187-ro", BOTH);
    std::fs::set_permissions(&files[1], std::fs::Permissions::from_mode(0o444)).unwrap();
    let got = drive(&files, "docs/records/review-ledger/2026-11.md");
    assert_eq!(got.code, 1);
    assert!(
        got.stderr
            .starts_with(&format!("land --merge-union: cannot write {}: ", files[1])),
        "{}",
        got.stderr
    );
}

// 500 T97: a part both sides started has no base - a row both hold is kept once there, the opening once, each side's own rows kept;
// sides whose openings differ are left to git's union.
#[test]
fn a_part_both_sides_started_keeps_its_opening_and_each_row_once() {
    let head = "# Part 2\n\n| date | check |\n|---|---|\n";
    let merged = super::merged(
        "",
        &format!("{head}| a |\n| b |\n"),
        &format!("{head}| b |\n| c |\n"),
    );
    assert_eq!(merged, Ok(format!("{head}| a |\n| b |\n| c |\n")));
    assert!(super::merged("", &format!("{head}| a |\n"), "# Other\n| b |\n").is_err());
}
