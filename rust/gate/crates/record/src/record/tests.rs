// Each tool on a scratch tree, and every refusal.

mod turns;

use std::path::{Path, PathBuf};

use super::{archiving, canon, canon_files, cli, looks_up, money, py_lines, site_tools};

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn a_leaf_verb_is_reached_through_the_record_command() {
    assert_eq!(cli(&words(&["moved-only"])).code, 2);
}

#[test]
fn lines_split_as_python_splits_them() {
    assert_eq!(
        py_lines("a\nb\r\nc\rd\u{c}e\u{2028}f\n"),
        ["a", "b", "c", "d", "e", "f"]
    );
    assert_eq!(py_lines("no end"), ["no end"]);
    assert!(py_lines("").is_empty());
}

fn canon_tree(tag: &str) -> karo_os::tempdir::Held<Vec<PathBuf>> {
    let a = crate::checks::scratch(tag);
    std::fs::create_dir_all(a.join("deep")).unwrap();
    std::fs::write(
        a.join("z.md"),
        "# Roads\nthe imperial ROAD runs north\nnothing here\n",
    )
    .unwrap();
    std::fs::write(a.join("deep/a.txt"), format!("road {}\n", "x".repeat(500))).unwrap();
    std::fs::write(a.join("CLAUDE.md"), "road\n").unwrap();
    std::fs::write(a.join("b.json"), "road\n").unwrap();
    let held = vec![a.to_path_buf(), PathBuf::from("/nonexistent/x")];
    a.hold(held)
}

#[test]
fn every_term_is_answered_with_its_heading_and_a_miss_says_so() {
    let roots = canon_tree("rec-canon");
    let got = canon(&words(&["road | merchant share|"]), &roots);
    assert_eq!(got.code, 0);
    let root = roots[0].display();
    assert!(
        got.stdout.starts_with(&format!(
            "== road: 3 hit(s)\n  {root}/deep/a.txt:1 [] road "
        )),
        "{}",
        got.stdout
    );
    assert!(got.stdout.contains("...\n"));
    assert!(got.stdout.contains(&format!(
        "  {root}/z.md:2 [Roads] the imperial ROAD runs north\n"
    )));
    assert!(got.stdout.ends_with("== merchant share: 0 hit(s)\n"));
}

#[test]
fn a_term_past_the_cap_shows_the_first_fifteen() {
    let a = crate::checks::scratch("rec-cap");
    std::fs::write(a.join("n.md"), "road\n".repeat(20)).unwrap();
    let got = canon(&words(&["road"]), &[a.to_path_buf()]);
    assert!(got
        .stdout
        .starts_with("== road: 20 hit(s), the first 15 shown\n"));
    assert_eq!(got.stdout.lines().count(), 16);
}

#[test]
fn the_canon_is_each_roots_files_in_path_order() {
    let roots = canon_tree("rec-files");
    let names: Vec<String> = canon_files(&roots)
        .iter()
        .map(|p| p.strip_prefix(&roots[0]).unwrap().display().to_string())
        .collect();
    assert_eq!(names, ["deep/a.txt", "z.md"]);
}

#[test]
fn no_term_is_refused() {
    assert_eq!(canon(&[], &[]).code, 2);
    assert_eq!(canon(&words(&[" | "]), &[]).code, 2);
}

fn money_tree(tag: &str, held: Option<&str>) -> (karo_os::tempdir::TempDir, PathBuf) {
    let root = crate::checks::scratch(tag);
    std::fs::create_dir_all(root.join("research/assets")).unwrap();
    if let Some(text) = held {
        std::fs::write(root.join("research/assets/money-conversions.json"), text).unwrap();
    }
    let source = root.join("source.json");
    std::fs::write(&source, "fresh").unwrap();
    (root, source)
}

#[test]
fn the_copy_is_refreshed_checked_and_reported() {
    let (root, source) = money_tree("rec-money", Some("old"));
    let check = words(&["--check"]);
    let got = money(&check, &source, &root);
    assert!(got.code == 1 && got.stderr.contains("run `make money-conversions`"));
    let got = money(&[], &source, &root);
    assert!(got.code == 0 && got.stdout.contains("refreshed from"));
    assert_eq!(
        std::fs::read_to_string(root.join("research/assets/money-conversions.json")).unwrap(),
        "fresh"
    );
    assert!(money(&check, &source, &root)
        .stdout
        .ends_with("is current\n"));
    let (blank, source) = money_tree("rec-money-new", None);
    assert_eq!(money(&[], &source, &blank).code, 0);
    let got = money(&[], Path::new("/nonexistent/s"), &blank);
    assert!(got.code == 0 && got.stdout.contains("nothing to compare"));
    assert_eq!(money(&[], &source, Path::new("/nonexistent/r")).code, 1);
}

#[test]
fn the_command_line_routes_each_verb() {
    assert_eq!(cli(&[]).code, 2);
    assert_eq!(cli(&words(&["frob"])).code, 2);
    assert_eq!(cli(&words(&["canon"])).code, 2);
    assert_eq!(cli(&words(&["access-tags"])).code, 2);
    assert_eq!(cli(&words(&["downloads"])).code, 2);
    // the uncited filter's commands are reached, seen by a refusal that comes before any work
    assert_eq!(cli(&words(&["uncited", "nope"])).code, 2);
    assert!([0, 1].contains(&cli(&words(&["money-conversions", "--check"])).code));
}

// The record's site and its small tools reach the research crate's commands, each verb its own, and an unexpected failure is
// printed with its kind.
#[test]
fn the_site_verbs_reach_the_research_crate() {
    let d = karo_gate_core::checks::scratch("site-verbs");
    let run = |verb: &str, rest: &[&str]| site_tools(verb, &words(rest), &d, &d);
    assert_eq!(run("site", &["--bogus"]).code, 2);
    assert_eq!(run("site-stale", &[]).code, 2);
    assert_eq!(run("check", &[]).code, 2);
    assert_eq!(run("footnote-census", &["--bogus"]).code, 2);
    assert_eq!(run("source-tags-contract", &["--bogus"]).code, 2);
    let glossary = run("glossary", &[]);
    assert_eq!(
        (glossary.code, glossary.stderr.starts_with("OSError: ")),
        (1, true)
    );
    assert_eq!(cli(&words(&["footnote-census", "--bogus"])).code, 2);
}

// A lookup taken for an archiving call lists the whole archive twice before it answers; an archiving call taken for a lookup leaves its
// capture out of the search by meaning.
#[test]
fn only_the_calls_that_archive_nothing_are_lookups() {
    for lookup in [
        &["archive", "find", "--key", "k"][..],
        &["sources", "lookup"],
    ] {
        assert!(looks_up(&words(lookup)), "{lookup:?}");
        assert_eq!(
            archiving(&words(lookup), &|| canon(&[], &[])),
            canon(&[], &[])
        );
    }
    for archives in [
        &["archive", "url", "u"][..],
        &["archive", "backfill"],
        &["archive", "inbox"],
        &["sources", "outcome", "u", "opened"],
        &["reserve"],
        &["downloads", "ingest"],
    ] {
        assert!(!looks_up(&words(archives)), "{archives:?}");
    }
}
