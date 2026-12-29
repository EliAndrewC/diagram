// A later process-format run: `--format-bundle --idents <IDENT> --previous <the last run's verdict file>` carries that verdict and the
// diff of the ident's files since the bundle it names (its `BUNDLE:` line), and the sources of the history.md entries changed since
// alone, so a later run judges the changed text and the previous run's BROKEN items only; and no bundle carries the tests of the
// citing code, which the checked rule `tested_behaviors_stated` reads.

use std::path::{Path, PathBuf};

use super::super::review::bundle_text;
use super::super::DIR;
use super::layouts::new_ident;
use super::run;
use crate::checks::tests::{held as repo, put};

// The previous run of `NEW_RULE` at `root`: its bundle written under the git directory's `karo-process-format/OLD/`, and a verdict
// naming it, whose path is returned.
fn previous(root: &Path, verdict: &str) -> PathBuf {
    let bundle = root.join(".git/karo-process-format/OLD/NEW_RULE.md");
    std::fs::create_dir_all(bundle.parent().unwrap()).unwrap();
    std::fs::write(&bundle, bundle_text(root, "NEW_RULE", &bundle)).unwrap();
    let path = root.join(".git/verdict1.md");
    std::fs::write(&path, format!("BUNDLE: {}\n{verdict}", bundle.display())).unwrap();
    path
}

// The bundle `out` names, read.
fn written(out: &crate::checks::Outcome) -> String {
    let path = out
        .stdout
        .lines()
        .find_map(|l| l.split("Read the bundle ").nth(1))
        .and_then(|l| l.split(" and rule").next())
        .unwrap_or_else(|| panic!("{} {}", out.stdout, out.stderr));
    std::fs::read_to_string(path).unwrap()
}

const VERDICT: &str = "process-format: NEW_RULE - 1 finding(s)\nterse_card: BROKEN\nAT: why.md, Why.\nWORDS: \"Why.\"\nWHY: bare.\nFIX: say why.\n";

// Asserts DECISION_FILES_HELD_TO_FORMAT.later_run_reads_change.
#[test]
fn a_later_run_carries_the_verdict_and_the_diff_and_the_changed_entries_sources_alone() {
    let root = repo("pf-later");
    new_ident(&root, "NEW_RULE");
    put(
        &root,
        &format!("{DIR}/NEW_RULE/history.md"),
        "## A choice (2026-12-08, 483 T06)\n\n- **Taken**: the choice.\n- **Measurements**:\n  - `2026-12-09T08-13-54Z` - its counts.\n\n## Another (2026-12-10, 483 T07)\n\n- **Taken**: another.\n",
    );
    let verdict = previous(&root, VERDICT);
    let first =
        std::fs::read_to_string(root.join(".git/karo-process-format/OLD/NEW_RULE.md")).unwrap();
    // run 1's bundle holds no tests section, and no later-run part
    assert!(
        !first.contains("## The tests of the code citing it"),
        "{first}"
    );
    assert!(!first.contains("LATER RUN"), "{first}");
    // the fix rewrites why.md and the second entry
    put(&root, &format!("{DIR}/NEW_RULE/why.md"), "Why, now said.\n");
    put(
        &root,
        &format!("{DIR}/NEW_RULE/history.md"),
        "## A choice (2026-12-08, 483 T06)\n\n- **Taken**: the choice.\n- **Measurements**:\n  - `2026-12-09T08-13-54Z` - its counts.\n\n## Another (2026-12-10, 483 T07)\n\n- **Taken**: another, reasoned.\n",
    );
    let out = run(
        &root,
        &[
            "--format-bundle",
            "--idents",
            "NEW_RULE",
            "--previous",
            &verdict.display().to_string(),
        ],
    );
    assert_eq!(out.code, 0, "{}", out.stderr);
    let md = written(&out);
    assert!(
        md.contains(
            "LATER RUN of NEW_RULE: judge the diff below and the previous run's BROKEN items only"
        ),
        "{md}"
    );
    assert!(
        md.contains(&format!(
            "## The previous run's verdict ({})\n",
            verdict.display()
        )),
        "{md}"
    );
    assert!(md.contains("terse_card: BROKEN\nAT: why.md, Why."), "{md}");
    assert!(md.contains("## The diff since the previous run\n"), "{md}");
    assert!(
        md.contains(&format!("--- {DIR}/NEW_RULE/why.md (previous)\n+++ {DIR}/NEW_RULE/why.md (now)\n@@ -1 +1 @@\n-Why.\n+Why, now said.\n")),
        "{md}"
    );
    assert!(md.contains("+- **Taken**: another, reasoned."), "{md}");
    // CLAUDE.md is unchanged: no hunk of its own, and, named by no finding, not bundled; why.md and history.md whole
    assert!(
        !md.contains(&format!("--- {DIR}/NEW_RULE/CLAUDE.md")),
        "{md}"
    );
    assert!(
        !md.contains(&format!("### {DIR}/NEW_RULE/CLAUDE.md\n")),
        "{md}"
    );
    // a changed file stands whole in the diff alone, its unchanged lines marked
    assert!(
        !md.contains(&format!("### {DIR}/NEW_RULE/why.md\n")),
        "{md}"
    );
    assert!(
        md.contains("\n ## A choice (2026-12-08, 483 T06)\n"),
        "{md}"
    );
    assert!(md.contains("UNCHANGED SINCE THE PREVIOUS RUN AND NAMED BY NO FINDING OF IT, NOT BUNDLED: CLAUDE.md, ident.json, refs.json\n"), "{md}");
    // the sources of the changed entry alone
    let sources = md
        .split_once("## The sources history.md's entries name")
        .map_or("", |(_, s)| s);
    assert!(
        sources.contains("Another (2026-12-10, 483 T07)"),
        "{sources}"
    );
    assert!(!sources.contains("A choice (2026-12-08"), "{sources}");
    unchanged_named_and_new(&root, &verdict);
}

// A later run of `NEW_RULE` at `root` against the verdict at `verdict`, its bundle read.
fn later(root: &Path, verdict: &Path) -> String {
    let out = run(
        root,
        &[
            "--format-bundle",
            "--idents",
            "NEW_RULE",
            "--previous",
            &verdict.display().to_string(),
        ],
    );
    written(&out)
}

// The later run's cases past the first: no entry changed, a file the verdict names, nothing changed, a file new since.
fn unchanged_named_and_new(root: &Path, verdict: &Path) {
    // no entry changed: said so
    put(
        root,
        &format!("{DIR}/NEW_RULE/history.md"),
        "## A choice (2026-12-08, 483 T06)\n\n- **Taken**: the choice.\n- **Measurements**:\n  - `2026-12-09T08-13-54Z` - its counts.\n\n## Another (2026-12-10, 483 T07)\n\n- **Taken**: another.\n",
    );
    let md = later(root, verdict);
    assert!(
        md.contains("No entry of history.md changed since the previous run"),
        "{md}"
    );
    // a file the verdict names is carried though unchanged, and regenerated references are named, never diffed nor carried
    let named = previous(root, &format!("{VERDICT}AT: ident.json, label\n"));
    put(
        root,
        &format!("{DIR}/NEW_RULE/refs.json"),
        "{\"citations\": []}\n",
    );
    let md = later(root, &named);
    assert!(
        md.contains(&format!("### {DIR}/NEW_RULE/ident.json\n")),
        "{md}"
    );
    assert!(md.contains(&format!("{DIR}/NEW_RULE/refs.json: regenerated since (`refs_generated` checks it) - its diff is not carried")), "{md}");
    assert!(
        !md.contains(&format!("### {DIR}/NEW_RULE/refs.json\n")),
        "{md}"
    );
    assert!(
        !md.contains("No file of the ident changed since the previous run"),
        "{md}"
    );
    // nothing changed since: said so
    let fresh = previous(root, VERDICT);
    assert!(later(root, &fresh).contains("No file of the ident changed since the previous run.\n"));
    // a file new since, and one gone
    put(
        root,
        &format!("{DIR}/NEW_RULE/measurements/CLAUDE.md"),
        "its tools\n",
    );
    let md = later(root, verdict);
    assert!(md.contains(&format!("--- {DIR}/NEW_RULE/measurements/CLAUDE.md (previous)\n+++ {DIR}/NEW_RULE/measurements/CLAUDE.md (now)\n@@ -0,0 +1 @@\n+its tools\n")), "{md}");
}

#[test]
fn a_previous_verdict_with_two_idents_or_no_bundle_behind_it_is_refused() {
    let root = repo("pf-later-bad");
    new_ident(&root, "NEW_RULE");
    new_ident(&root, "ALSO_RULE");
    let verdict = previous(&root, VERDICT).display().to_string();
    let args = |idents: &str, v: &str| -> Vec<String> {
        ["--format-bundle", "--idents", idents, "--previous", v]
            .iter()
            .map(|s| (*s).to_owned())
            .collect()
    };
    let two = run(
        &root,
        &args("NEW_RULE,ALSO_RULE", &verdict)
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
    );
    assert_eq!(two.code, 2, "{}", two.stdout);
    assert!(
        two.stderr
            .contains("--previous carries one ident's verdict - name that ident alone"),
        "{}",
        two.stderr
    );
    let bare = super::super::cli(&[
        "--format-bundle".to_owned(),
        "--idents".to_owned(),
        "NEW_RULE".to_owned(),
        "--previous".to_owned(),
    ]);
    assert_eq!(bare.code, 2, "{}", bare.stdout);
    let missing = run(
        &root,
        &[
            "--format-bundle",
            "--idents",
            "NEW_RULE",
            "--previous",
            "/nonexistent/v.md",
        ],
    );
    assert_eq!(missing.code, 1, "{}", missing.stdout);
    assert!(
        missing
            .stderr
            .contains("the previous verdict /nonexistent/v.md cannot be read"),
        "{}",
        missing.stderr
    );
    let unnamed = root.join(".git/verdict2.md");
    std::fs::write(&unnamed, VERDICT).unwrap();
    let out = run(
        &root,
        &[
            "--format-bundle",
            "--idents",
            "NEW_RULE",
            "--previous",
            &unnamed.display().to_string(),
        ],
    );
    assert_eq!(out.code, 1, "{}", out.stdout);
    assert!(
        out.stderr
            .contains("names no bundle on its first line (BUNDLE: <path>)"),
        "{}",
        out.stderr
    );
    std::fs::write(&unnamed, "BUNDLE: /nonexistent/b.md\n").unwrap();
    let out = run(
        &root,
        &[
            "--format-bundle",
            "--idents",
            "NEW_RULE",
            "--previous",
            &unnamed.display().to_string(),
        ],
    );
    assert_eq!(out.code, 1, "{}", out.stdout);
    assert!(
        out.stderr
            .contains("the bundle it names, /nonexistent/b.md, cannot be read"),
        "{}",
        out.stderr
    );
}

#[test]
fn a_bundle_ending_on_a_file_s_heading_carries_that_file_no_text() {
    let got = super::super::later::files(
        "### docs/process/X/why.md\n```\nWhy.\n```\n### docs/process/X/ident.json\n\n",
        "docs/process/X/",
    );
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got["docs/process/X/why.md"], "Why.");
}

// A third run is diffed from the ident's files as the second read them, kept beside the second's bundle. That bundle carries a changed
// file in its diff alone and an unchanged one by name alone, so a third run reading the bundle itself would mark every line of every
// file added.
// Asserts DECISION_FILES_HELD_TO_FORMAT.later_run_reads_change.
#[test]
fn a_run_after_a_later_run_carries_only_what_changed_since_it() {
    let root = repo("pf-later-third");
    new_ident(&root, "NEW_RULE");
    let why = format!("{DIR}/NEW_RULE/why.md");
    let args = ["--format-bundle", "--idents", "NEW_RULE"];
    // a run's bundle moved to `name`'s directory (the stamp is to the second, so two runs may share one), and its verdict there
    let kept = |name: &str, out: &crate::checks::Outcome| -> PathBuf {
        let said = out.stdout.split("Read the bundle ").nth(1).unwrap();
        let bundle = Path::new(said.split(" and rule").next().unwrap());
        let aside = root.join(".git/karo-process-format").join(name);
        std::fs::rename(bundle.parent().unwrap(), &aside).unwrap();
        let verdict = root.join(".git").join(format!("{name}.md"));
        let named = aside.join("NEW_RULE.md");
        std::fs::write(&verdict, format!("BUNDLE: {}\n{VERDICT}", named.display())).unwrap();
        verdict
    };
    let again = |verdict: &Path| {
        let at = verdict.display().to_string();
        run(&root, &[&args[..], &["--previous", &at]].concat())
    };
    put(&root, &why, "One.\nTwo.\n");
    let first = kept("RUN1", &run(&root, &args));
    put(&root, &why, "One.\nTwo, fixed.\n");
    let run_2 = again(&first);
    assert!(written(&run_2).contains("\n-Two.\n+Two, fixed.\n"));
    let second = kept("RUN2", &run_2);
    put(&root, &why, "One, too.\nTwo, fixed.\n");
    let md = written(&again(&second));
    let hunk = format!(
        "--- {why} (previous)\n+++ {why} (now)\n@@ -1,2 +1,2 @@\n-One.\n+One, too.\n Two, fixed.\n"
    );
    assert!(md.contains(&hunk), "{md}");
    assert!(!md.contains("@@ -0,0 "), "{md}");
    let rest = "NOT BUNDLED: CLAUDE.md, history.md, ident.json, refs.json\n";
    assert!(md.contains(rest), "{md}");
    let none = "No entry of history.md changed since the previous run";
    assert!(md.contains(none), "{md}");
}

// `--changed` writes a later run's bundle only where a file of the ident but refs.json differs from what the
// previous run read - a file rewritten, added or gone - so a close-out judges the text it wrote after its last run, and only then.
#[test]
fn a_changed_run_is_bundled_only_where_the_text_moved_since() {
    let root = repo("pf-later-changed");
    new_ident(&root, "NEW_RULE");
    let verdict = previous(&root, VERDICT).display().to_string();
    let args = [
        "--format-bundle",
        "--idents",
        "NEW_RULE",
        "--previous",
        &verdict,
        "--changed",
    ];
    let ran = || run(&root, &args);
    let file = |name: &str| format!("{DIR}/NEW_RULE/{name}");
    let none = "process-format-bundle: none owed - no file of NEW_RULE but refs.json changed since the bundle its last run read";
    let out = ran();
    let ok = out.code == 0 && out.stdout.starts_with(none);
    assert!(ok, "{} {}", out.stdout, out.stderr);
    put(&root, &file("refs.json"), "{\"citations\": [1]}\n");
    assert!(ran().stdout.starts_with(none));
    for (name, text) in [("why.md", "Why, again.\n"), ("more.md", "Added.\n")] {
        let before = std::fs::read_to_string(root.join(file(name))).ok();
        put(&root, &file(name), text);
        let md = written(&ran());
        assert!(md.contains("LATER RUN of NEW_RULE"), "{name}");
        match before {
            Some(was) => put(&root, &file(name), &was),
            None => std::fs::remove_file(root.join(file(name))).unwrap(),
        }
        assert!(ran().stdout.starts_with(none), "{name}");
    }
    std::fs::remove_file(root.join(file("ident.json"))).unwrap();
    assert!(written(&ran()).contains("LATER RUN of NEW_RULE"));
    // it compares with a previous run, so it is asked with one
    let bare = run(
        &root,
        &["--format-bundle", "--idents", "NEW_RULE", "--changed"],
    );
    let ok = bare.code == 2 && bare.stderr.contains("[--changed]");
    assert!(ok, "{}", bare.stderr);
}
