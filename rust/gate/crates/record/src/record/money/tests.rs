// The record's money, on a scratch record.

use std::path::Path;

use super::{amounts, cli, coin_of, plain, side_by_side};

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn put(root: &Path, name: &str, text: &str) {
    let path = root.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn record(tag: &str) -> l7r_os::tempdir::TempDir {
    let root = crate::checks::scratch(tag);
    put(
        &root,
        "research/assets/money-conversions.json",
        r#"{"eras": {"edo": {"years": "1600-1650", "units": {"ryo": 1, "koku": 1}}, "none": {"years": "unknown", "units": {}}}}"#,
    );
    root
}

const Q: &str = "research/questions/0001-a.html";

#[test]
fn text_is_plain_with_macrons_dropped() {
    assert_eq!(plain("<b>1 ryō</b>   2 shū"), "1 ryo 2 shu");
}

// Each answer below is what Python's `html.unescape` gives for the same text.
#[test]
fn entities_are_read_as_html_unescape_reads_them() {
    for (text, want) in [
        ("&amp; &quot;&#x27;&#39;", "& \"''"),
        ("&bogus; &path &apos a", "&bogus; &path &apos a"),
        ("&frac12 &frac12x &notit", "\u{bd} \u{bd}x \u{ac}it"),
        ("&#128; &#x80;", "\u{20ac} \u{20ac}"),
        (
            "&#xD800; &#1114112; &#99999999999999;",
            "\u{fffd} \u{fffd} \u{fffd}",
        ),
        ("[&#xFDD0;]", "[]"),
        ("x&ThickSpace;y", "x y"),
    ] {
        assert_eq!(plain(text), want);
    }
}

#[test]
fn a_coin_is_its_word_its_chinese_coin_or_the_dollar() {
    assert_eq!(coin_of("$1.50"), "dollar");
    assert_eq!(coin_of("3 taels"), "tael");
    assert_eq!(coin_of("3 cents"), "dollar");
    assert_eq!(coin_of("3 ryo"), "ryo");
}

#[test]
fn an_amount_is_found_with_its_years_and_nearest_era() {
    let root = record("mon-find");
    put(&root, Q, "<!-- 9 ryo --><h1>Head 1620</h1><p>In 1700 it cost 2,000 ryo.</p><p>Then 5 ryo and $3 and 4 foo.</p>");
    let found = amounts(&root).unwrap();
    let shown: Vec<(&str, Option<i64>, &str)> = found
        .iter()
        .map(|a| (a.text.as_str(), a.gap, a.near.as_str()))
        .collect();
    assert_eq!(
        shown,
        [
            ("5 ryo", Some(0), "edo"),
            ("2,000 ryo", Some(50), "edo"),
            ("$3", None, "")
        ]
    );
    assert!(found[1].context.contains("[[2,000 ryo]]."));
    assert_eq!(found[0].years, [1620]);
}

#[test]
fn a_marked_amount_is_not_owed_and_each_mark_covers_one() {
    let root = record("mon-marked");
    put(
        &root,
        Q,
        r#"<p><span class="money" x="1">3 ryo</span> and 3 ryo in 1610.</p>"#,
    );
    assert_eq!(amounts(&root).unwrap().len(), 1);
}

#[test]
fn a_bu_after_an_area_is_land_and_a_note_takes_its_citers_years() {
    let root = record("mon-note");
    put(
        &root,
        Q,
        "<p>2 cho 4 tan 15 bu of land.</p><p>the fee was 2 bu.</p>",
    );
    assert_eq!(
        amounts(&root)
            .unwrap()
            .iter()
            .map(|a| a.text.as_str())
            .collect::<Vec<_>>(),
        ["2 bu"]
    );
    put(
        &root,
        "research/questions/0002-b.html",
        r#"<p data-x="1">in 1630 <a data-note="n1">x</a></p>"#,
    );
    put(
        &root,
        "research/questions/0002-b.notes.html",
        r#"<p data-note="n1">it was 7 ryo</p><p>unkeyed 8 ryo</p>"#,
    );
    put(
        &root,
        "research/questions/0002-b.originals.html",
        "<p>9 ryo</p>",
    );
    put(&root, "research/questions/skip.txt", "<p>9 ryo</p>");
    let all = amounts(&root).unwrap();
    let noted = all.iter().find(|a| a.text == "7 ryo").unwrap();
    assert_eq!((noted.years.as_slice(), noted.gap), (&[1630][..], Some(0)));
    assert!(all.iter().any(|a| a.text == "8 ryo" && a.years.is_empty()));
    assert!(!all.iter().any(|a| a.text == "9 ryo"));
}

#[test]
fn the_list_the_check_and_the_passed_over() {
    let root = record("mon-cli");
    put(&root, Q, "<p>In 1610 it cost 5 ryo.</p>");
    put(&root, "research/questions/0002-b.html", "<p>6 ryo.</p>");
    let ask = |w: &[&str]| cli(&words(w), &root);
    assert!(ask(&[]).stdout.contains("0 yr from edo"));
    assert!(ask(&[])
        .stdout
        .ends_with("money-candidates: 2 amount(s) owed a decision\n"));
    let check = ask(&["--check"]);
    assert_eq!(check.code, 1);
    assert!(check
        .stderr
        .contains("2 amount(s) neither marked nor named"));
    assert!(ask(&["--stem", "0002"])
        .stdout
        .contains("no year or no era"));
    put(
        &root,
        "specs/open/features/413-money-tooltip-on-the-record/backfill.md",
        "- 0001-a | 5 ryo | a reason\n- 0002-b | * | all of them\nnot a row\n",
    );
    assert_eq!(ask(&["--check"]).code, 0);
    let all = ask(&["--all", "--context", "--stem", "0001"]);
    assert!(
        all.stdout
            .contains("| 1610 [passed over]\n    In 1610 it cost [[5 ryo]].\n"),
        "{}",
        all.stdout
    );
}

#[test]
fn a_missing_record_has_nothing_owed() {
    let root = crate::checks::scratch("mon-none");
    assert_eq!(
        cli(&[], &root).stdout,
        "money-candidates: 0 amount(s) owed a decision\n"
    );
}

#[test]
fn the_context_is_at_most_its_two_windows() {
    let root = record("mon-long");
    put(
        &root,
        Q,
        &format!("<p>{} 5 ryo {}</p>", "x".repeat(300), "y".repeat(100)),
    );
    let found = amounts(&root).unwrap();
    assert_eq!(found[0].context.chars().count(), 240 + 9 + 60);
}

// backfill.md keeps its oldest lines in parts under `backfill/`; an amount named in a part is passed over as one named in
// backfill.md is.
#[test]
fn a_line_rolled_over_into_a_backfill_part_still_passes_its_amount_over() {
    let root = record("mon-parts");
    put(&root, Q, "<p>In 1610 it cost 5 ryo.</p>");
    put(&root, "research/questions/0002-b.html", "<p>6 ryo.</p>");
    let dir = "specs/open/features/413-money-tooltip-on-the-record";
    put(
        &root,
        &format!("{dir}/backfill.md"),
        &format!(
            "# Head\n\n## Each on its own line\n\n{}\n- `backfill/01-0001.md`\n{}\n\n- 0002-b | * | all of them\n",
            l7r_records::features::archive::backfill_parts::MARK,
            l7r_records::features::archive::backfill_parts::END
        ),
    );
    put(
        &root,
        &format!("{dir}/backfill/01-0001.md"),
        "<!-- Part 1 of the backfill -->\n\n- 0001-a | 5 ryo | a reason\n",
    );
    let owed = cli(&words(&["--check"]), &root);
    assert_eq!(owed.code, 0, "{}{}", owed.stdout, owed.stderr);
}

// A page that cannot be read may hold an amount, so the command fails and names it, never passing on the pages it could read.
#[test]
fn a_page_that_cannot_be_read_fails_the_check() {
    let root = record("money-unread");
    std::fs::create_dir_all(root.join("research/questions")).unwrap();
    std::fs::write(root.join(Q), b"<h2>1610</h2><p>5 ryo \xff</p>").unwrap();
    let said = cli(&words(&["--check"]), &root);
    assert_eq!(said.code, 1, "{}{}", said.stdout, said.stderr);
    assert!(said.stderr.contains("0001-a.html"), "{}", said.stderr);
}

// A table that is missing or broken names no coin, so every amount would be passed over.
#[test]
fn a_conversion_table_that_cannot_be_read_fails_the_check() {
    let root = crate::checks::scratch("money-no-table");
    put(&root, Q, "<h2>1610</h2><p>5 ryo</p>");
    for table in [None, Some("{nope")] {
        if let Some(text) = table {
            put(&root, "research/assets/money-conversions.json", text);
        }
        let said = cli(&words(&["--check"]), &root);
        assert_eq!(said.code, 1, "{}{}", said.stdout, said.stderr);
        assert!(
            said.stderr.contains("money-conversions.json: "),
            "{}",
            said.stderr
        );
    }
}

#[test]
fn a_thread_that_panics_fails_the_scan_and_the_rest_keep_their_order() {
    assert_eq!(
        side_by_side(50, |i| i * 2),
        Ok((0..50).map(|i| i * 2).collect())
    );
    assert_eq!(side_by_side(0, |i| i), Ok(Vec::new()));
    let failed = side_by_side(50, |i| {
        assert_ne!(i, 7);
        i
    });
    assert!(failed.unwrap_err().contains("a scanning thread panicked"));
}

// A questions folder that is there and cannot be listed is not a record with no pages.
#[test]
fn a_questions_folder_that_cannot_be_listed_fails_the_check() {
    let root = record("money-unlisted");
    put(&root, "research/questions", "a file where the folder goes");
    let said = cli(&words(&["--check"]), &root);
    assert_eq!(said.code, 1, "{}{}", said.stdout, said.stderr);
    assert!(
        said.stderr
            .contains("money-candidates: research/questions: "),
        "{}",
        said.stderr
    );
}
