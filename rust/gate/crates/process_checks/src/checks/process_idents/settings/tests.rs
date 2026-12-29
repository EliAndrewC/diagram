// The settings rule on scratch trees: each kind of setting refused uncited and passed cited, the baseline's carry, its shrinking and
// its two writes, and the value match. A citation is written through [`mark`], never as a literal.

use std::path::Path;

use super::super::{cli, DIR};
use super::{literals, number, to_semicolon, BASELINE};
use crate::checks::tests::{based, commit, held as repo, put};
use crate::checks::Outcome;

// A citation's words in a file's comment syntax (`//` or `#`).
fn mark(marker: &str, words: &str) -> String {
    format!("{marker} {}: {words}", "PROCESS")
}

fn run(root: &Path, args: &[&str]) -> Outcome {
    let mut all: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    all.push(root.display().to_string());
    cli(&all)
}

fn passes(root: &Path) {
    let out = run(root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
}

fn refused(root: &Path, says: &str) {
    let out = run(root, &[]);
    assert_eq!(out.code, 1, "{}", out.stdout);
    assert!(out.stderr.contains(says), "{}", out.stderr);
}

// Each kind of setting, at `path` with `text`, refused uncited naming `name`, and passed with GUESS or NONE beside it.
fn each_kind_refused_and_passed(path: &str, uncited: &str, cited: &str, name: &str) {
    let root = repo("pi-set");
    put(&root, path, uncited);
    refused(&root, &format!("the setting {name} ("));
    refused(&root, "cites no process decision - write PROCESS: <IDENT>");
    put(&root, path, cited);
    passes(&root);
}

// Catches the project's own tools read by nobody once they stand in a folder of their own: a limit there with no marker, and an exit.
// Asserts SETTING_CITES_ITS_DECISION.new_setting_cites.
#[test]
fn the_projects_own_tools_are_read_as_the_tooling_is() {
    karo_project::testkit::shop();
    let tools = karo_project::here().list(super::TOOLS);
    assert!(!tools.is_empty());
    for dir in tools {
        each_kind_refused_and_passed(
            &format!("{dir}/x/src/a.rs"),
            "const CAP: usize = 4;\n",
            &format!("{}\nconst CAP: usize = 4;\n", mark("//", "GUESS")),
            "CAP",
        );
        assert!(super::read_here(&format!("{dir}/x/src/a.rs")));
        assert!(!super::read_here(&format!("{dir}/x/src/tests.rs")));
    }
}

// Asserts SETTING_CITES_ITS_DECISION.new_setting_cites.
#[test]
fn a_new_uncited_setting_of_each_kind_is_refused_and_a_cited_one_passes() {
    let rs = "rust/gate/crates/x/src/a.rs";
    each_kind_refused_and_passed(
        rs,
        "pub const CAP: usize = 4;\n",
        &format!("{}\npub const CAP: usize = 4;\n", mark("//", "GUESS")),
        "CAP",
    );
    each_kind_refused_and_passed(
        rs,
        "const WAIT: Duration = Duration::from_secs(160);\n",
        &format!(
            "const WAIT: Duration = Duration::from_secs(160); {}\n",
            mark("//", "NONE")
        ),
        "WAIT",
    );
    each_kind_refused_and_passed(
        "Makefile",
        "QUICK_BUDGET = 60\n",
        &format!("QUICK_BUDGET = 60 {}\n", mark("#", "GUESS")),
        "QUICK_BUDGET",
    );
    // a file the Makefile includes writes a setting as the Makefile does (S1813)
    each_kind_refused_and_passed(
        "scripts/make/x.mk",
        "SIDE_BUDGET = 60\n",
        &format!("SIDE_BUDGET = 60 {}\n", mark("#", "GUESS")),
        "SIDE_BUDGET",
    );
    each_kind_refused_and_passed(
        "scripts/a.sh",
        "export SLOTS=2\n",
        &format!("{}\nexport SLOTS=2\n", mark("#", "NONE")),
        "SLOTS",
    );
    each_kind_refused_and_passed(
        "scripts/b.sh",
        "wait \"${VERIFY_WAIT_S:-5400}\" x\n",
        &format!(
            "wait \"${{VERIFY_WAIT_S:-5400}}\" x {}\n",
            mark("#", "GUESS")
        ),
        "VERIFY_WAIT_S",
    );
}

// Asserts SETTING_CITES_ITS_DECISION.new_setting_cites.
#[test]
fn what_is_no_setting_is_not_read() {
    let root = repo("pi-none");
    put(
        &root,
        "rust/gate/a.rs",
        "// a module\nconst NAME: &str = \"v2\"; // 3 of them\nconst C: char = '7';\nconst R: &str = r#\"9\"#;\nconst M: u32 = u32::MAX;\nconst fn f() -> u32 { 3 }\nlazy_static! {\n    static ref RE: u32 = 5;\n}\nextern \"C\" {\n    static ERRNO: i32;\n}\n#[cfg(test)]\nmod tests { const T: u32 = 6; }\n",
    );
    put(&root, "rust/gate/x/tests.rs", "const T: u32 = 6;\n");
    put(&root, "rust/gate/x/tests/a.rs", "const T: u32 = 6;\n");
    put(&root, "rust/gate/x/y_tests.rs", "const T: u32 = 6;\n");
    put(&root, "rust/other/a.rs", "const T: u32 = 6;\n");
    put(
        &root,
        "Makefile",
        "VERSION = 1.87.0\nX := $(Y)\n\tRUN=1 make it\n",
    );
    put(
        &root,
        "scripts/a.sh",
        "RUST_TOOLCHAIN=1.87.0\nx=${lower:-5}\nKARO_GATE_STALE_OK=1 make it\n",
    );
    put(&root, "scripts/b.bin", "\u{0}\u{ff}\u{fe}");
    std::fs::write(root.join("scripts/c.bin"), [0xffu8, 0xfe, 0x00]).unwrap();
    passes(&root);
}

// A `const` or `static` inside a function body is a setting, named after the functions it stands in, at its own line, cited as a
// top-level item is, and its value matched through an `at` naming it.
// Asserts SETTING_CITES_ITS_DECISION.new_setting_cites.
#[test]
fn a_const_inside_a_function_body_is_a_setting() {
    let root = repo("pi-infn");
    let path = "rust/gate/a.rs";
    put(
        &root,
        path,
        "fn g() {\n    let x = 1;\n    const IN: u32 = 5;\n}\nstruct S;\nimpl S {\n    fn m(&self) {\n        if true {\n            static TAIL: usize = 64;\n        }\n        fn inner() { const DEEP: u8 = 2; }\n    }\n    fn decl();\n}\n",
    );
    refused(&root, "rust/gate/a.rs:3: the setting g.IN (5)");
    refused(&root, "rust/gate/a.rs:9: the setting S.m.TAIL (64)");
    refused(&root, "rust/gate/a.rs:11: the setting S.m.inner.DEEP (2)");
    // a file whose one word is `static`, and one with neither beside it, whose functions are not entered
    put(
        &root,
        "rust/gate/b.rs",
        "fn h() {\n    static S: u8 = 4;\n}\n",
    );
    put(&root, "rust/gate/c.rs", "fn h() {\n    let x = 4;\n}\n");
    refused(&root, "rust/gate/b.rs:2: the setting h.S (4)");
    std::fs::remove_file(root.join("rust/gate/b.rs")).unwrap();
    let g = mark("//", "SOME_RULE");
    put(
        &root,
        path,
        &format!(
            "fn g() {{\n    {}\n    const IN: u32 = 5;\n    const TWO: u32 = 7; {g}\n}}\n",
            mark("//", "GUESS")
        ),
    );
    valued(&root, &value("rust/gate/a.rs:g.TWO", "7"));
    passes(&root);
    valued(&root, &value("rust/gate/a.rs:g.TWO", "8"));
    refused(&root, "the value 8 differs from the literal 7");
}

// A line that the base's copy lacks passes where its setting stood uncited in the base's own tree, file, name and initializer alike:
// the reader has changed, not the setting. One that is new since the base is refused.
// Asserts SETTING_CITES_ITS_DECISION.old_settings_baseline_shrinks.
#[test]
fn a_gained_line_for_a_setting_standing_uncited_at_the_base_passes() {
    let root = repo("pi-caught");
    let path = "rust/gate/a.rs";
    put(&root, path, "fn g() {\n    const IN: u32 = 5;\n}\n");
    put(&root, BASELINE, "");
    commit(&root);
    based(&root);
    let line = |name: &str, init: &str| {
        format!(
            "{{\"file\":\"{path}\",\"name\":\"{name}\",\"kind\":\"rust\",\"init\":\"{init}\"}}\n"
        )
    };
    put(&root, BASELINE, &line("g.IN", "5"));
    passes(&root);
    // changed since the base, or new there: a gain the base does not excuse
    put(&root, path, "fn g() {\n    const IN: u32 = 6;\n}\n");
    put(&root, BASELINE, &line("g.IN", "6"));
    refused(&root, &format!("{BASELINE} gained {path} g.IN (6)"));
    put(&root, "rust/gate/b.rs", "const NEW: u32 = 1;\n");
    put(
        &root,
        BASELINE,
        "{\"file\":\"rust/gate/b.rs\",\"name\":\"NEW\",\"kind\":\"rust\",\"init\":\"1\"}\n",
    );
    refused(&root, &format!("{BASELINE} gained rust/gate/b.rs NEW (1)"));
}

// Asserts SETTING_CITES_ITS_DECISION.new_setting_cites.
#[test]
fn a_marker_above_through_attributes_and_comments_cites_and_a_module_doc_does_not() {
    let root = repo("pi-above");
    put(
        &root,
        "rust/guard/a.rs",
        &format!(
            "{}\n// why\n#[allow(dead_code)]\nstatic mut HITS: u64 = 0;\nstruct S;\nimpl S {{\n    {}\n    const STEP: u32 = 2;\n}}\n",
            mark("//", "GUESS"),
            mark("//", "NONE")
        ),
    );
    passes(&root);
    put(
        &root,
        "rust/guard/b.rs",
        &format!("{}\n\nconst FIRST: u32 = 1;\n", mark("//", "GUESS")),
    );
    refused(&root, "rust/guard/b.rs:3: the setting FIRST (1)");
    // a marker on a code line above is that line's, not the next's
    put(
        &root,
        "scripts/c.sh",
        &format!("A=1 {}\nB=2\n", mark("#", "GUESS")),
    );
    refused(&root, "scripts/c.sh:2: the setting B (2)");
}

// Asserts SETTING_CITES_ITS_DECISION.new_setting_cites.
#[test]
fn a_default_read_at_several_places_is_one_setting_cited_at_any() {
    let root = repo("pi-default");
    put(
        &root,
        "scripts/a.sh",
        &format!("a ${{SECS:-45}}\nb ${{SECS:-45}} {}\nc ${{SECS:-45}} ${{OTHER-3}} ${{THIRD:-1.5}} {}\n", mark("#", "GUESS"), mark("#", "NONE")),
    );
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(
        out.stdout.contains("3 setting(s) of which 3 cite"),
        "{}",
        out.stdout
    );
}

// Asserts SETTING_CITES_ITS_DECISION.old_settings_baseline_shrinks.
#[test]
fn the_baseline_carries_its_settings_and_only_shrinks() {
    let root = repo("pi-base");
    put(
        &root,
        "rust/gate/a.rs",
        "const A: u32 = 4; // four\nconst B: [u8; 2] = [1, 2];\n",
    );
    put(&root, "Makefile", "K = 3\n");
    put(
        &root,
        "scripts/a.sh",
        &format!("C=7\nD=8 {}\n", mark("#", "GUESS")),
    );
    refused(&root, "the setting A (4)");
    let seeded = run(&root, &["--seed"]);
    let (got, err) = (seeded.stdout, seeded.stderr);
    let want = format!("check-process-idents: {BASELINE}: 4 line(s)\n");
    assert_eq!(got, want, "{err}");
    let text = std::fs::read_to_string(root.join(BASELINE)).unwrap();
    let a = r#"{"file":"rust/gate/a.rs","name":"A","kind":"rust","init":"4"}"#;
    assert!(text.contains(a), "{text}");
    assert!(text.contains(r#""init":"[1, 2]""#), "{text}");
    passes(&root);
    let again = run(&root, &["--seed"]);
    assert!(
        again.code == 1 && again.stderr.contains("exists and only shrinks"),
        "{}",
        again.stderr
    );
    commit(&root);
    based(&root);
    // a line added the merge base lacks
    std::fs::write(
        root.join(BASELINE),
        text.clone()
            + "{\"file\":\"Makefile\",\"name\":\"NEW\",\"kind\":\"knob\",\"init\":\"9\"}\n",
    )
    .unwrap();
    put(&root, "Makefile", "K = 3\nNEW = 9\n");
    refused(
        &root,
        &format!("{BASELINE} gained Makefile NEW (9), which the merge base's copy does not list"),
    );
    std::fs::write(root.join(BASELINE), &text).unwrap();
    put(&root, "Makefile", "K = 3\n");
    // a changed initializer owes its marker, and its old line is stale
    put(
        &root,
        "rust/gate/a.rs",
        "const A: u32 = 5;\nconst B: [u8; 2] = [1, 2];\n",
    );
    refused(&root, "the setting A (5)");
    refused(
        &root,
        &format!(
            "{BASELINE} lists rust/gate/a.rs A (4), no longer found (changed or gone) - drop it"
        ),
    );
    // cited now: its line is owed its drop, and --prune drops it
    put(
        &root,
        "rust/gate/a.rs",
        &format!(
            "const A: u32 = 5; {}\nconst B: [u8; 2] = [1, 2];\n",
            mark("//", "GUESS")
        ),
    );
    put(
        &root,
        "Makefile",
        &format!("K = 3 {}\n", mark("#", "GUESS")),
    );
    refused(
        &root,
        &format!("{BASELINE} lists Makefile K (3), which now cites"),
    );
    let pruned = run(&root, &["--prune"]);
    let (got, err) = (pruned.stdout, pruned.stderr);
    let want = format!("check-process-idents: {BASELINE}: 2 line(s)\n");
    assert_eq!(got, want, "{err}");
    passes(&root);
}

// Asserts SETTING_CITES_ITS_DECISION.old_settings_baseline_shrinks.
#[test]
fn a_listed_setting_moved_or_renamed_with_its_initializer_is_carried() {
    let root = repo("pi-move");
    put(
        &root,
        "rust/gate/a.rs",
        "const A: u32 = 4;\nconst B: u32 = 6;\n",
    );
    assert_eq!(run(&root, &["--seed"]).code, 0);
    commit(&root);
    based(&root);
    // A moved to another file, B renamed in its own
    put(&root, "rust/gate/a.rs", "const RENAMED: u32 = 6;\n");
    put(&root, "rust/gate/b.rs", "const A: u32 = 4;\n");
    passes(&root);
    let pruned = run(&root, &["--prune"]);
    assert!(pruned.stdout.contains("2 line(s)"), "{}", pruned.stdout);
    // neither name nor file the same: a new setting
    put(&root, "rust/gate/b.rs", "const OTHER: u32 = 4;\n");
    refused(&root, "the setting OTHER (4)");
}

// A commit of all of `root` at `seconds`.
fn commit_at(root: &Path, seconds: u64) {
    for args in [["add", "-A"], ["commit", "-qm"]] {
        let mut git = std::process::Command::new("git");
        git.arg("-C").arg(root).args(args);
        if args[0] == "commit" {
            git.arg("c")
                .env("GIT_COMMITTER_DATE", format!("@{seconds} +0000"));
        }
        assert!(karo_os::spawn::output(&mut git).unwrap().status.success());
    }
}

// Catches a new setting taking, for its place in reading order, the baseline line of one moved long before, which is then refused in
// its place: a Rust item, and a script's knob.
// Asserts SETTING_CITES_ITS_DECISION.old_settings_baseline_shrinks.
#[test]
fn the_new_setting_is_refused_and_not_the_one_moved_before_it() {
    for (ext, text) in [("rs", "const DAY: u32 = 4;\n"), ("sh", "DAY=4\n")] {
        let dir = if ext == "rs" { "rust/gate" } else { "scripts" };
        let at = |name: &str| format!("{dir}/{name}.{ext}");
        let root = repo("pi-new-day");
        put(&root, &at("old"), text);
        assert_eq!(run(&root, &["--seed"]).code, 0);
        commit_at(&root, 1_700_000_000);
        std::fs::remove_file(root.join(at("old"))).unwrap();
        put(&root, &at("z_moved"), &format!("{text}\n"));
        commit_at(&root, 1_700_100_000);
        passes(&root);
        // new and not committed, then committed and standing at the base as the moved one does
        put(&root, &at("a_new"), text);
        let new = format!("{}:1: the setting DAY (4)", at("a_new"));
        for commits in [false, true] {
            if commits {
                commit_at(&root, 1_700_200_000);
                based(&root);
            }
            refused(&root, &new);
            let out = run(&root, &[]);
            assert!(!out.stderr.contains("z_moved"), "{}", out.stderr);
        }
    }
}

#[test]
fn the_checklist_rules_lines_are_passed_over_and_kept_by_a_prune() {
    let root = repo("pi-checklist");
    put(&root, "rust/gate/a.rs", "const A: u32 = 4;\n");
    // an untagged checklist, which the baseline row below lists for the checklist rule
    put(
        &root,
        "docs/process/approach-checklist.md",
        "- [ ] a step\n",
    );
    assert_eq!(run(&root, &["--seed"]).code, 0);
    // spaced as the document writes it: a prune keeps its text
    let row = r#"{"kind": "checklist", "file": "docs/process/approach-checklist.md"}"#;
    let text = std::fs::read_to_string(root.join(BASELINE)).unwrap();
    std::fs::write(root.join(BASELINE), format!("{row}\n{text}")).unwrap();
    commit(&root);
    based(&root);
    // not read as a settings line found no longer, nor as one the base lacks
    passes(&root);
    put(
        &root,
        "rust/gate/a.rs",
        &format!("const A: u32 = 4; {}\n", mark("//", "GUESS")),
    );
    let pruned = run(&root, &["--prune"]);
    assert!(pruned.stdout.contains("1 line(s)"), "{}", pruned.stdout);
    assert_eq!(
        std::fs::read_to_string(root.join(BASELINE)).unwrap(),
        format!("{row}\n")
    );
    passes(&root);
}

#[test]
fn a_prune_with_no_baseline_writes_nothing() {
    let root = repo("pi-noprune");
    let out = run(&root, &["--prune"]);
    assert_eq!(
        out.stdout,
        format!("check-process-idents: no {BASELINE} to prune\n")
    );
    assert!(!root.join(BASELINE).exists());
    std::fs::create_dir_all(root.join(BASELINE)).unwrap();
    let out = run(&root, &["--seed"]);
    assert!(
        out.code == 1 && out.stderr.contains("cannot write"),
        "{}",
        out.stderr
    );
}

// An ident whose values are `values` (a JSON list), its directory whole.
fn valued(root: &Path, values: &str) {
    put(
        root,
        &format!("{DIR}/SOME_RULE/decision.md"),
        "# The decision\n",
    );
    put(root, &format!("{DIR}/SOME_RULE/history.md"), "- written\n");
    put(
        root,
        &format!("{DIR}/SOME_RULE/ident.json"),
        &format!(
            r#"{{"label": "GUESS", "values": {values}, "triggers": [{{"kind": "event", "case": "x"}}], "enforcement": {{"none": "x"}}, "self_assessment": {{"none": "x"}}}}"#
        ),
    );
}

fn value(at: &str, v: &str) -> String {
    values(&[(at, v)])
}

// An ident's `values`, one for each place and its value: many are judged by one run of the check.
fn values(all: &[(&str, &str)]) -> String {
    let rows: Vec<String> = all
        .iter()
        .map(|(at, v)| format!(r#"{{"name": "n", "value": {v}, "date": "2026-12-07", "measurement": null, "at": "{at}"}}"#))
        .collect();
    format!("[{}]", rows.join(", "))
}

// Asserts SETTING_CITES_ITS_DECISION.stated_value_matches_code.
#[test]
fn an_ident_value_is_matched_with_the_setting_it_names() {
    let root = repo("pi-value");
    let g = mark("//", "SOME_RULE");
    put(
        &root,
        "rust/gate/a.rs",
        &format!("const CAP: usize = 5; {g}\nconst SIZE: usize = 256 * 1024; {g}\nconst T: f64 = 1_000.5e0f64; {g}\nstruct S;\nimpl S {{ const X: u8 = 0x1f; {g} }}\n"),
    );
    put(
        &root,
        "Makefile",
        &format!("BUILDERS = 5 {}\n", mark("#", "SOME_RULE")),
    );
    let matched = [
        ("rust/gate/a.rs:CAP", "5"),
        ("rust/gate/a.rs:CAP#1", "\"5\""),
        ("rust/gate/a.rs:SIZE#2", "1024"),
        ("rust/gate/a.rs:T", "1000.5"),
        ("rust/gate/a.rs:S.X", "31"),
        ("Makefile:BUILDERS", "5"),
        (".settings/switches.toml:CAP", "9"),
        ("rust/gate/a.rs:a_function", "9"),
        ("no colon here", "9"),
        ("rust/gate/a.rs:GONE", "1"),
    ];
    valued(&root, &values(&matched));
    passes(&root);
    let differing = [
        (
            "rust/gate/a.rs:CAP",
            "4",
            "value 1 (at rust/gate/a.rs:CAP): the value 4 differs from the literal 5 in the code",
        ),
        (
            "rust/gate/a.rs:CAP",
            "\"five\"",
            "the value \"five\" differs from the literal 5",
        ),
        (
            "rust/gate/a.rs:SIZE",
            "262144",
            "SIZE's initializer holds 2 numeric literals - name the one as rust/gate/a.rs:SIZE#<n>",
        ),
        (
            "rust/gate/a.rs:SIZE#3",
            "1",
            "#3 is not one of SIZE's 2 numeric literal(s) - #1 to #2",
        ),
        ("rust/gate/a.rs:SIZE#x", "1", "#x is not one of SIZE's"),
        (
            "Makefile:BUILDERS",
            "6",
            "the value 6 differs from the literal 5",
        ),
    ];
    valued(&root, &values(&differing.map(|(at, v, _)| (at, v))));
    let out = run(&root, &[]);
    assert_eq!(out.code, 1, "{}", out.stdout);
    for (_, _, says) in differing {
        assert!(out.stderr.contains(says), "{says}: {}", out.stderr);
    }
    // each of them is refused, and once
    assert!(out.stderr.contains("6 problem(s)"), "{}", out.stderr);
    // an ident.json that does not parse is the ident check's to refuse, and a value with no at is none of this check's
    valued(
        &root,
        r#"[{"name": "n", "value": 1, "date": "d", "measurement": null, "at": 3}]"#,
    );
    passes(&root);
    put(&root, &format!("{DIR}/SOME_RULE/ident.json"), "{");
    refused(&root, "ident.json does not parse");
}

// An initializer is read to its item's ending `;` at depth 0, not to its first closing brace, so a change past that brace leaves the
// baseline and owes its marker, and the value match counts every literal.
// Asserts SETTING_CITES_ITS_DECISION.old_settings_baseline_shrinks.
#[test]
fn an_initializer_is_keyed_whole_to_its_ending_semicolon() {
    let root = repo("pi-whole");
    let g = mark("//", "GUESS");
    put(
        &root,
        "rust/gate/a.rs",
        "const KEPT: usize = if cfg!(test) { 8 } else { 20_000 };\nconst PAIR: (&str, u32) = (\"a;}\", { 7 });\nconst LIST: [u32; 2] = [\n    1, // ;}\n    { 2 },\n];\nconst AFTER: u32 = 3;\n",
    );
    put(
        &root,
        "rust/gate/b.rs",
        &format!("const LATE: u32 = if cfg!(test) {{\n    1\n}} else {{\n    2 {g}\n}};\nconst TWO: usize = if cfg!(test) {{ 8 }} else {{ 20_000 }}; {g}\n"),
    );
    assert_eq!(run(&root, &["--seed"]).code, 0);
    let text = std::fs::read_to_string(root.join(BASELINE)).unwrap();
    for init in [
        r#""name":"KEPT","kind":"rust","init":"if cfg!(test) { 8 } else { 20_000 }""#,
        r#""name":"PAIR","kind":"rust","init":"(\"a;}\", { 7 })""#,
        r#""name":"LIST","kind":"rust","init":"[ 1, { 2 }, ]""#,
        r#""name":"AFTER","kind":"rust","init":"3""#,
    ] {
        assert!(text.contains(init), "{init} not in {text}");
    }
    assert!(!text.contains("LATE"), "{text}");
    passes(&root);
    valued(&root, &value("rust/gate/b.rs:TWO#2", "20000"));
    passes(&root);
    valued(&root, &value("rust/gate/b.rs:TWO", "20000"));
    refused(&root, "TWO's initializer holds 2 numeric literals");
    valued(&root, &value("rust/gate/b.rs:TWO#2", "20000"));
    commit(&root);
    based(&root);
    put(
        &root,
        "rust/gate/a.rs",
        "const KEPT: usize = if cfg!(test) { 8 } else { 30_000 };\nconst PAIR: (&str, u32) = (\"a;}\", { 7 });\nconst LIST: [u32; 2] = [\n    1, // ;}\n    { 2 },\n];\nconst AFTER: u32 = 3;\n",
    );
    refused(
        &root,
        "the setting KEPT (if cfg!(test) { 8 } else { 30_000 }) cites no process decision",
    );
}

// A base line keyed again because the reader now reads the key differently is no gained line, since the base's own source reads as
// that new key; a line whose setting changed too is still gained.
// Asserts SETTING_CITES_ITS_DECISION.old_settings_baseline_shrinks.
#[test]
fn a_base_line_keyed_again_by_the_reader_is_not_gained() {
    let root = repo("pi-rekey");
    let kept = "const KEPT: usize = if cfg!(test) { 8 } else { 20_000 };\n";
    put(&root, "rust/gate/a.rs", kept);
    put(&root, "Makefile", "K = 3\n");
    let line = |name: &str, kind: &str, init: &str, file: &str| {
        format!(
            "{{\"file\":\"{file}\",\"name\":\"{name}\",\"kind\":\"{kind}\",\"init\":\"{init}\"}}\n"
        )
    };
    // the base as a reader that stopped at the first closing brace keyed it
    let old = line("KEPT", "rust", "if cfg!(test) { 8 }", "rust/gate/a.rs")
        + &line("K", "knob", "3", "Makefile");
    put(&root, BASELINE, &old);
    commit(&root);
    based(&root);
    refused(
        &root,
        "lists rust/gate/a.rs KEPT (if cfg!(test) { 8 }), no longer found",
    );
    let whole = line(
        "KEPT",
        "rust",
        "if cfg!(test) { 8 } else { 20_000 }",
        "rust/gate/a.rs",
    );
    put(
        &root,
        BASELINE,
        &(whole.clone() + &line("K", "knob", "3", "Makefile")),
    );
    passes(&root);
    // the setting changed as well: its new line is gained
    put(&root, "rust/gate/a.rs", &kept.replace("20_000", "30_000"));
    put(
        &root,
        BASELINE,
        &(line(
            "KEPT",
            "rust",
            "if cfg!(test) { 8 } else { 30_000 }",
            "rust/gate/a.rs",
        ) + &line("K", "knob", "3", "Makefile")),
    );
    refused(
        &root,
        "gained rust/gate/a.rs KEPT (if cfg!(test) { 8 } else { 30_000 })",
    );
    put(&root, "rust/gate/a.rs", kept);
    put(&root, "Makefile", "K = 4\n");
    put(
        &root,
        BASELINE,
        &(whole + &line("K", "knob", "4", "Makefile")),
    );
    refused(&root, "gained Makefile K (4)");
}

#[test]
fn literals_are_read_outside_strings_chars_and_comments() {
    let read = |s: &str| literals(s).1;
    assert_eq!(read("256 * 1024"), ["256", "1024"]);
    assert_eq!(read("Duration::from_secs(160)"), ["160"]);
    assert_eq!(read("[0u8; 32]"), ["0u8", "32"]);
    assert_eq!(read("PAIR.0 + X1"), Vec::<String>::new());
    assert_eq!(read("0..5"), ["0", "5"]);
    assert_eq!(read("r + r#x + 2"), ["2"]);
    assert_eq!(read("1.5e-3 + 0x1e+2"), ["1.5e-3", "0x1e", "2"]);
    assert_eq!(
        read("\"a 1 \\\" 2\" /* 3 */ // 4\n 'x' '\\n' '5' br##\"6\"## r\"7\" &'static [u8] for8"),
        Vec::<String>::new()
    );
    assert_eq!(read("\"open 1"), Vec::<String>::new());
    assert_eq!(read("/* open 1"), Vec::<String>::new());
    assert_eq!(read("r#\"open 1"), Vec::<String>::new());
    assert_eq!(literals("a  /* x */\n  b // y\n").0, "a b");
    assert_eq!(number("1_024usize"), Some(1024.0));
    assert_eq!(number("0b101u8"), Some(5.0));
    assert_eq!(number("0o17"), Some(15.0));
    assert_eq!(number("2.5f32"), Some(2.5));
    assert_eq!(number("0xzz"), None);
    assert_eq!(number("1e"), None);
}

// An item's text is read to its ending `;` at depth 0; one with none (an initializer left open at a file's end) is read whole.
#[test]
fn an_item_with_no_ending_semicolon_is_read_to_its_end() {
    let at = |s: &str| to_semicolon(&s.chars().collect::<Vec<_>>());
    assert_eq!(at("= { 1; } 2; 3"), 10);
    assert_eq!(at("= \"a;\" // ;\n 7"), 14);
    assert_eq!(at("= ( 1; 2"), 8);
}

// A marker written mid-line, after a comment's sentence, is no citation (`cite.rs` counts one only opening its comment line). The
// refusal names its line and says to move it to a line of its own, in the comment's own form; a marker that would cite nothing even
// there (a placeholder) is not named.
// Asserts SETTING_CITES_ITS_DECISION.new_setting_cites.
#[test]
fn a_mid_line_marker_is_named_with_the_line_of_its_own_to_write() {
    let root = repo("pi-midline");
    put(
        &root,
        "rust/gate/crates/x/src/a.rs",
        &format!(
            "// why half an hour.\n// read 2026-12-07. {}\npub const FROZEN_S: f64 = 30.0 * 60.0;\n",
            mark("", "GUESS").trim_start()
        ),
    );
    refused(&root, "rust/gate/crates/x/src/a.rs:3: the setting FROZEN_S (30.0 * 60.0) cites no process decision - its PROCESS: on line 2 stands mid-line, and a marker counts only opening its comment line: move it to a line of its own, `// PROCESS: GUESS`");
    put(
        &root,
        "rust/gate/crates/x/src/a.rs",
        &format!(
            "pub const CAP: usize = 4; // four. {}\n",
            mark("", "NONE").trim_start()
        ),
    );
    refused(&root, "a.rs:1: the setting CAP (4) cites no process decision - its PROCESS: on line 1 stands mid-line, and a marker counts only opening its comment line: move it to a line of its own, `// PROCESS: NONE`");
    put(
        &root,
        "rust/gate/crates/x/src/a.rs",
        "pub const CAP: usize = 4;\n",
    );
    put(
        &root,
        "scripts/a.sh",
        &format!(
            "# slots. {}\nexport SLOTS=2\n",
            mark("", "GUESS").trim_start()
        ),
    );
    refused(&root, "scripts/a.sh:2: the setting SLOTS (2) cites no process decision - its PROCESS: on line 1 stands mid-line, and a marker counts only opening its comment line: move it to a line of its own, `# PROCESS: GUESS`");
    put(
        &root,
        "scripts/a.sh",
        &format!(
            "# slots. {}\nexport SLOTS=2\n",
            mark("", "<IDENT>").trim_start()
        ),
    );
    let out = run(&root, &[]);
    assert!(!out.stderr.contains("mid-line"), "{}", out.stderr);
    refused(
        &root,
        "scripts/a.sh:2: the setting SLOTS (2) cites no process decision - write PROCESS: <IDENT>",
    );
}

// A change of the baseline is judged by each of its names; another settings file moves nothing.
// Asserts SETTING_CITES_ITS_DECISION.old_settings_baseline_shrinks.
#[test]
fn the_baseline_is_judged_from_by_each_of_its_names() {
    let names = karo_text::settings_dir::names(super::BASELINE);
    assert!(names.len() == 3 && names.iter().all(|n| super::judged_from(n)));
    assert!(!super::judged_from(".settings/knobs.json"));
}
