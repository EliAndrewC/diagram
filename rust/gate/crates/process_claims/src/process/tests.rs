// The process claims end to end on a scratch repository, each verb through `karo-gate claims ... --kind process`: a new citation owed; a
// changed `decision.md` owing its citers a triage, a TOUCHES owing a full check and the rest cleared; a judging bundle holding the
// ident's files and no question file; a `NEEDS-RESEARCH` reply refused; another index unchanged by a process round.

use std::path::Path;

use karo_gate_core::Reply;

use crate::scratch::{git, git_held, put};

// The marker, written in two parts so this file holds no citation of its own.
const P: &str = concat!("PROC", "ESS:");
const OTHER_INDEX: &str = "{\"x\": {\"verdict\": \"IN-STEP\"}}\n";
const DECISION: &str = "# Slow rule\n\nBuilders wait four minutes.\n\nThe wait is measured.\n";

fn rule_rs() -> String {
    format!("// The rule.\n\n// The wait.\n// {P} SLOW_RULE\npub const WAIT: u32 = 4;\n\n// {P} SLOW_RULE\npub fn waits() -> u32 {{\n    WAIT\n}}\n\npub fn other() {{}}\n")
}

// `part` in `text`, the text shown where it is not.
fn has(text: &str, part: &str) {
    assert!(text.contains(part), "{part}: {text}");
}

// A repository, its commits, refs and index held in memory and its files on disk, with what `more` writes in one commit.
pub fn fixture_with(tag: &str, more: &dyn Fn(&Path)) -> karo_os::tempdir::TempDir {
    let root = karo_gate_core::checks::scratch(tag);
    git_held(&root);
    more(&root);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    root
}

// `karo-gate claims --root <root> args...`.
pub fn claims(root: &Path, args: &[&str]) -> Reply {
    let mut all = vec!["--root".to_owned(), root.to_string_lossy().into_owned()];
    all.extend(args.iter().map(|a| (*a).to_owned()));
    super::cli(&all)
}

fn world(tag: &str) -> karo_os::tempdir::TempDir {
    fixture_with(tag, &|root: &Path| {
        put(root, "rust/gate/src/rule.rs", &rule_rs());
        put(root, "docs/process/SLOW_RULE/decision.md", DECISION);
        put(
            root,
            "docs/process/SLOW_RULE/ident.json",
            "{\"label\": \"MEASURED\"}\n",
        );
        put(root, "docs/other/claims-index.json", OTHER_INDEX);
    })
}

fn run(root: &Path, args: &[&str]) -> (i32, String) {
    let mut all = args.to_vec();
    all.extend(["--kind", "process"]);
    let got = claims(root, &all);
    (got.code, format!("{}{}", got.stdout, got.stderr))
}

const WAIT: &str = "rust/gate/src/rule.rs::WAIT#SLOW_RULE";
const WAITS: &str = "rust/gate/src/rule.rs::waits#SLOW_RULE";

// Every claim that is owed judged through a bundle and `reply`: (code, said).
fn judge(root: &Path, reply: &str) -> (i32, String) {
    let out = root.join("b-judge");
    let (code, said) = run(root, &["bundle", "--owed", "--out", &out.to_string_lossy()]);
    assert_eq!(code, 0, "{said}");
    put(root, "reply.txt", reply);
    run(
        root,
        &[
            "record",
            "--bundle",
            &out.to_string_lossy(),
            "--reply",
            &root.join("reply.txt").to_string_lossy(),
        ],
    )
}

fn in_step(root: &Path) {
    let (code, said) = judge(root, &format!("VERDICT {WAIT} IN-STEP - four minutes, as decided\nVERDICT {WAITS} IN-STEP - reads it\n"));
    assert_eq!(code, 0, "{said}");
}

#[test]
fn a_new_citation_is_owed_and_a_round_trip_records_it_beside_the_project_s_own() {
    let root = world("process-round");
    let (code, said) = run(&root, &["owed"]);
    assert_eq!(code, 0);
    assert!(said.contains(&format!("new              {WAIT}")), "{said}");
    assert!(said.contains("2 claim(s) owe process-drift"), "{said}");
    let out = root.join("b1");
    let (code, said) = run(
        &root,
        &["bundle", "--owed", "--out", &out.to_string_lossy()],
    );
    assert_eq!(code, 0, "{said}");
    let manifest = std::fs::read_to_string(out.join("MANIFEST.md")).unwrap();
    has(&manifest, "pub const WAIT: u32 = 4;");
    has(&manifest, "SLOW_RULE (idents/SLOW_RULE/)");
    assert_eq!(
        std::fs::read_to_string(out.join("idents/SLOW_RULE/decision.md")).unwrap(),
        DECISION
    );
    assert!(out.join("idents/SLOW_RULE/ident.json").is_file());
    assert!(!out.join("questions").exists());
    put(&root, "reply.txt", &format!("VERDICT {WAIT} IN-STEP - four minutes\nVERDICT {WAITS} DRIFTED - waits forever; fix: code, effect: none\n"));
    let (code, said) = run(
        &root,
        &[
            "record",
            "--bundle",
            &out.to_string_lossy(),
            "--reply",
            &root.join("reply.txt").to_string_lossy(),
        ],
    );
    assert_eq!(code, 0, "{said}");
    let index: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(root.join(super::INDEX)).unwrap()).unwrap();
    assert_eq!(index[WAIT]["verdict"], "IN-STEP");
    assert_eq!(index[WAITS]["verdict"], "DRIFTED");
    assert_eq!(
        std::fs::read_to_string(root.join("docs/other/claims-index.json")).unwrap(),
        OTHER_INDEX
    );
    assert!(std::fs::read_to_string(root.join(super::BLOCKS))
        .unwrap()
        .contains("Builders wait four minutes."));
    assert!(run(&root, &["owed"]).1.contains("no process claim is owed"));
    let (code, said) = run(&root, &["report"]);
    assert_eq!(code, 0);
    has(&said, "DRIFTED 1, IN-STEP 1");
    has(&said, &format!("DRIFTED {WAITS} - waits forever"));
}

#[test]
fn a_changed_decision_owes_a_triage_whose_touches_owe_a_full_check_and_the_rest_are_cleared() {
    let root = world("process-triage");
    in_step(&root);
    put(
        &root,
        "docs/process/SLOW_RULE/decision.md",
        "# Slow rule\n\nBuilders wait five minutes.\n\nThe wait is measured.\n",
    );
    let said = run(&root, &["owed"]).1;
    has(&said, &format!("triage           {WAIT}"));
    has(&said, "2 claim(s) owe only a TRIAGE");
    let (code, said) = run(
        &root,
        &[
            "bundle",
            "--owed",
            "--out",
            &root.join("b0").to_string_lossy(),
        ],
    );
    assert_eq!(code, 0);
    assert!(said.contains("no process claim to bundle"), "{said}");
    let out = root.join("t1");
    let (code, said) = run(&root, &["triage", "--out", &out.to_string_lossy()]);
    assert_eq!(code, 0, "{said}");
    let manifest = std::fs::read_to_string(out.join("MANIFEST.md")).unwrap();
    let removed = manifest
        .find("### Removed blocks\n\n- Builders wait four minutes.")
        .unwrap_or_default();
    let added = manifest
        .find("### New or changed blocks\n\n- Builders wait five minutes.")
        .unwrap_or_default();
    assert!(removed > 0 && added > removed, "{manifest}");
    assert!(!manifest.contains("- The wait is measured."), "{manifest}");
    has(&manifest, &format!("KEY `{WAIT}`"));
    has(
        &manifest,
        "last verdict: IN-STEP - four minutes, as decided",
    );
    let reply = root.join("tr.txt");
    put(&root, "tr.txt", "- TOUCHES nothing\n");
    let (code, said) = run(
        &root,
        &[
            "triaged",
            "--bundle",
            &out.to_string_lossy(),
            "--reply",
            &reply.to_string_lossy(),
        ],
    );
    assert_eq!(code, 1);
    assert!(said.contains("refused, nothing recorded"), "{said}");
    put(
        &root,
        "tr.txt",
        &format!("TOUCHES {WAIT} - the wait's minutes\n"),
    );
    let (code, said) = run(
        &root,
        &[
            "triaged",
            "--bundle",
            &out.to_string_lossy(),
            "--reply",
            &reply.to_string_lossy(),
        ],
    );
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("1 named, 1 cleared"), "{said}");
    let said = run(&root, &["owed"]).1;
    has(&said, &format!("triage touched   {WAIT}"));
    assert!(!said.contains(WAITS), "{said}");
    assert!(run(&root, &["triage"])
        .1
        .contains("no process claim is owed a triage"));
    assert_eq!(
        std::fs::read_to_string(root.join("docs/other/claims-index.json")).unwrap(),
        OTHER_INDEX
    );
}

// A judge can write a VERDICT line keyed to no claim of the bundle beside a verdict for every claim. With nothing left owed, that line
// is set aside and said, never an exit 1.
#[test]
fn an_off_bundle_line_beside_a_verdict_for_every_claim_is_set_aside() {
    let root = world("process-off-bundle");
    let (code, said) = judge(
        &root,
        &format!("VERDICT {WAIT} IN-STEP - four minutes\nVERDICT {WAITS} IN-STEP - reads it\nVERDICT rust/gate/src/full.rs@0 CANNOT-TELL - no unit\n"),
    );
    assert_eq!(code, 0, "{said}");
    has(&said, "2 verdict(s) recorded");
    has(&said, "SET ASIDE line - not a claim of this bundle, and every claim of it has its verdict: VERDICT rust/gate/src/full.rs@0");
    assert!(!said.contains("REFUSED"), "{said}");
}

#[test]
fn a_reply_outside_the_four_verdicts_is_refused_line_by_line() {
    let root = world("process-refused");
    let (code, said) = judge(
        &root,
        &format!("VERDICT {WAIT} NEEDS-RESEARCH - no page\nVERDICT {WAITS} DRIFTED - wrong\nVERDICT nowhere::x#A IN-STEP - fine\nVERDICT {WAITS} SO-SO - hm\nUNCLAIMED rust/gate/src/rule.rs::other - a wait\n"),
    );
    assert_eq!(code, 1);
    for why in [
        "NEEDS-RESEARCH is no process verdict",
        "a DRIFTED note names no fix",
        "not a claim of this bundle",
        "no verdict it can read",
        "UNCLAIMED is no process verdict",
    ] {
        assert!(said.contains(why), "{why}: {said}");
    }
    has(&said, &format!("no verdict for {WAIT} - still owed"));
    assert!(run(&root, &["owed"])
        .1
        .contains(&format!("new              {WAIT}")));
    put(&root, "empty.txt", "");
    let (code, said) = run(
        &root,
        &[
            "record",
            "--bundle",
            &root.join("b-judge").to_string_lossy(),
            "--reply",
            &root.join("empty.txt").to_string_lossy(),
        ],
    );
    assert_eq!(code, 1);
    assert!(said.contains("refused - no reply text"), "{said}");
    let (code, _) = run(
        &root,
        &[
            "triaged",
            "--bundle",
            &root.join("b-judge").to_string_lossy(),
            "--reply",
            &root.join("empty.txt").to_string_lossy(),
        ],
    );
    assert_eq!(code, 1);
}

#[test]
fn code_an_ident_json_or_an_unkept_block_moved_owes_a_full_check() {
    let root = world("process-full");
    in_step(&root);
    put(
        &root,
        "rust/gate/src/rule.rs",
        &rule_rs().replace("u32 = 4", "u32 = 5"),
    );
    put(
        &root,
        "docs/process/SLOW_RULE/ident.json",
        "{\"label\": \"GUESS\"}\n",
    );
    let said = run(&root, &["owed"]).1;
    has(&said, &format!("code changed     {WAIT}"));
    has(&said, &format!("decision changed {WAITS}"));
    put(
        &root,
        "docs/process/SLOW_RULE/ident.json",
        "{\"label\": \"MEASURED\"}\n",
    );
    put(&root, super::BLOCKS, "{}\n");
    put(&root, "docs/process/SLOW_RULE/decision.md", "# Slow rule\n");
    assert!(run(&root, &["owed"])
        .1
        .contains(&format!("decision changed {WAITS}")));
    let (code, said) = run(
        &root,
        &["bundle", "--units", &format!("{WAITS}, nowhere#X")],
    );
    assert_eq!(code, 1);
    has(&said, "no such process claim(s): nowhere#X");
    let (code, said) = run(&root, &["bundle", "--units", WAITS]);
    assert_eq!(code, 0, "{said}");
    let said = run(&root, &["report"]).1;
    assert!(said.contains("owed (2):"), "{said}");
}

#[test]
fn each_kind_of_file_cites_from_its_own_unit() {
    let root = world("process-units");
    let md = format!("# Doc\n\nAbove.\n\n## Waits\n\n<!-- {P} SLOW_RULE, GUESS -->\nWait.\n\n### Deeper\n\nStill waits.\n\n## Next\n\nOther.\n");
    let sh = format!("#!/bin/sh\n\n# {P} NONE\nN=3\necho $N\n\necho done\n");
    let rs = format!(
        "// {P} GUESS\n\n// {P} NONE\n// {P} NONE\npub fn f() {{}}\n\n// {P}\npub fn g() {{}}\n"
    );
    let md_head = format!("<!-- {P} NONE -->\n# Top\n");
    let claims = |path: &str, text: &str| super::found::of_file(&root, path, text);
    let doc = claims("docs/w.md", &md);
    assert_eq!(doc[0].key, "docs/w.md::Waits#SLOW_RULE+GUESS");
    assert!(doc[0].text.contains("Still waits.") && !doc[0].text.contains("Other."));
    assert_eq!(doc[0].idents().count(), 1);
    assert_eq!(doc[0].pages.len(), 1);
    let script = claims("scripts/w.sh", &sh);
    assert_eq!(
        (
            script[0].unit.as_str(),
            script[0].first,
            script[0].text.as_str()
        ),
        ("N=3", 3, &*format!("# {P} NONE\nN=3\necho $N"))
    );
    let rust = claims("rust/gate/src/w.rs", &rs);
    let keys: Vec<&str> = rust.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(
        keys,
        [
            "rust/gate/src/w.rs::(file)#GUESS",
            "rust/gate/src/w.rs::f#NONE",
            "rust/gate/src/w.rs::f#NONE@2"
        ]
    );
    assert_eq!(claims("docs/top.md", &md_head)[0].unit, "(file)");
    let lone = format!("# {P} NONE\n");
    assert_eq!(
        claims("scripts/lone.sh", &lone)[0].unit,
        &*format!("# {P} NONE")
    );
    assert!(super::found::of_file(&root, "x.json", "").is_empty());
}

#[test]
fn a_claim_citing_two_decisions_is_triaged_under_the_one_that_moved_alone() {
    let root = world("process-two");
    put(
        &root,
        "docs/process/FAST_RULE/decision.md",
        "# Fast rule\n\nReaders go at once.\n",
    );
    put(&root, "docs/process/FAST_RULE/ident.json", "{}\n");
    put(
        &root,
        "scripts/two.sh",
        &format!("# {P} SLOW_RULE, FAST_RULE\nN=2\n"),
    );
    let two = "scripts/two.sh::N=2#SLOW_RULE+FAST_RULE";
    let (code, said) = judge(&root, &format!("VERDICT {WAIT} IN-STEP - four\nVERDICT {WAITS} IN-STEP - reads it\nVERDICT {two} IN-STEP - both\n"));
    assert_eq!(code, 0, "{said}");
    put(
        &root,
        "docs/process/SLOW_RULE/decision.md",
        "# Slow rule\n\nBuilders wait five minutes.\n\nThe wait is measured.\n",
    );
    has(&run(&root, &["owed"]).1, &format!("triage           {two}"));
    let out = root.join("t2");
    let (code, said) = run(&root, &["triage", "--out", &out.to_string_lossy()]);
    assert_eq!(code, 0, "{said}");
    let manifest = std::fs::read_to_string(out.join("MANIFEST.md")).unwrap();
    has(&manifest, &format!("KEY `{two}`"));
    has(&manifest, "## SLOW_RULE");
    assert!(!manifest.contains("## FAST_RULE"), "{manifest}");
}

// Clippy's `doc_markdown` machine fix (`make lint-fix`) wraps a doc line's ident in backticks; the citation still names its idents.
#[test]
fn a_backticked_ident_is_still_cited() {
    let names = |text: &str| {
        super::cite::of("rust/gate/src/c.rs", text)
            .into_iter()
            .map(|c| c.names)
            .collect::<Vec<_>>()
    };
    assert_eq!(names(&format!("// {P} `SLOW_RULE`\n")), [["SLOW_RULE"]]);
    assert_eq!(
        names(&format!("// {P} `SLOW_RULE`, `FAST_RULE`, GUESS\n")),
        [["SLOW_RULE", "FAST_RULE", "GUESS"]]
    );
    // a lone or a doubled backtick is no ident's quoting: the citation reads as citing nothing
    assert!(names(&format!("// {P} `SLOW_RULE\n"))[0].is_empty());
    assert!(names(&format!("// {P} ``SLOW_RULE``\n"))[0].is_empty());
}

#[test]
fn a_method_cites_from_itself_not_its_impl_and_a_placeholder_cites_nothing() {
    let root = world("process-impl");
    let rs = format!("pub struct S;\n\nimpl S {{\n    // {P} NONE\n    pub fn h() {{}}\n\n    pub fn k() {{}}\n}}\n");
    let got = super::found::of_file(&root, "rust/gate/src/s.rs", &rs);
    assert!(!got[0].text.contains("impl S"), "{}", got[0].text);
    assert!(got[0].text.contains("pub fn h()") && !got[0].text.contains("pub fn k()"));
    assert!(super::cite::of("docs/p.md", &format!("<!-- {P} <IDENT> -->\n")).is_empty());
    let read = super::cite::read(&root);
    assert_eq!(
        read.iter().map(|c| c.path.as_str()).collect::<Vec<_>>(),
        ["rust/gate/src/rule.rs", "rust/gate/src/rule.rs"]
    );
}

// Catches the citations of a project's own tools read by nobody once those stand in a folder of their own.
#[test]
fn the_project_s_own_tools_cite_as_the_tooling_does() {
    karo_project::testkit::shop();
    let root = world("process-tools");
    let tools = karo_project::here().list("tools");
    let rel = format!("{}/stock/src/a.rs", tools[0]);
    put(&root, &rel, &format!("// {P} SLOW_RULE\nfn a() {{}}\n"));
    let read = super::cite::read(&root);
    assert!(read.iter().any(|c| c.path == rel));
    assert!(super::cite::under(&rel) && super::cite::under("Makefile"));
    assert!(!super::cite::under("rust/gateway/a.rs"));
}

#[test]
fn a_judging_bundle_names_a_guess_beside_an_ident() {
    let root = world("process-guess");
    put(
        &root,
        "scripts/g.sh",
        &format!("# {P} SLOW_RULE, GUESS\nN=2\n"),
    );
    let out = root.join("g2");
    let (code, said) = run(
        &root,
        &[
            "bundle",
            "--units",
            "scripts/g.sh::N=2#SLOW_RULE+GUESS",
            "--out",
            &out.to_string_lossy(),
        ],
    );
    assert_eq!(code, 0, "{said}");
    has(
        &std::fs::read_to_string(out.join("MANIFEST.md")).unwrap(),
        "cites SLOW_RULE (idents/SLOW_RULE/), GUESS;",
    );
}

#[test]
fn a_call_names_its_kind_and_a_word_that_is_no_command_is_refused() {
    let words = |w: &[&str]| w.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
    assert!(super::asked(&words(&["owed", "--kind", "process"])));
    assert!(super::asked(&words(&["owed", "--kind=process"])));
    assert!(!super::asked(&words(&["owed", "--kind", "other"])));
    assert!(!super::asked(&words(&["process", "--kind"])));
    let root = world("process-kind");
    let (code, said) = run(&root, &["gate"]);
    assert_eq!(code, 2);
    has(&said, "invalid choice: 'gate'");
}

#[test]
fn a_bundle_says_where_a_cited_ident_has_no_files_and_a_fresh_report_judges_none() {
    let root = world("process-ghost");
    put(&root, "scripts/ghost.sh", &format!("# {P} GHOST\nN=2\n"));
    let said = run(&root, &["report"]).1;
    has(
        &said,
        "3 process claim(s) in docs/process/claims-index.json; none judged",
    );
    has(&said, "owed (3):");
    let out = root.join("g1");
    let key = "scripts/ghost.sh::N=2#GHOST";
    let (code, said) = run(
        &root,
        &["bundle", "--units", key, "--out", &out.to_string_lossy()],
    );
    assert_eq!(code, 0, "{said}");
    let manifest = std::fs::read_to_string(out.join("MANIFEST.md")).unwrap();
    has(&manifest, "No `decision.md` stands for GHOST.");
    has(&manifest, "No `ident.json` stands for GHOST.");
}

mod converted;
mod ident;
mod layouts;
mod summary;

#[test]
fn a_triage_owing_nothing_writes_a_none_reply_and_the_claims_it_found_current() {
    // `make procedure-close`'s TRIAGE= needs a recorded reply even when no claim is owed a triage
    let root = world("process-triage-none");
    in_step(&root);
    let out = root.join("tr-none");
    let (code, said) = run(&root, &["triage", "--out", &out.to_string_lossy()]);
    assert_eq!(code, 0, "{said}");
    has(&said, "no process claim is owed a triage");
    has(&said, &format!("TRIAGE={}", out.join("reply.md").display()));
    assert_eq!(
        std::fs::read_to_string(out.join("reply.md")).unwrap(),
        "NONE\n"
    );
    let data: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(out.join("triage.json")).unwrap()).unwrap();
    assert_eq!(data["units"], serde_json::json!({}));
    assert_eq!(data["checked"], serde_json::json!([WAIT, WAITS]));
}

#[test]
fn a_triage_bundle_names_the_claims_owed_nothing_as_checked() {
    // another ident's triage stands for an ident whose claims are owed nothing: they are named checked beside it
    let root = world("process-triage-checked");
    put(
        &root,
        "rust/gate/src/other.rs",
        &format!("// {P} OTHER_RULE\npub fn more() {{}}\n"),
    );
    put(
        &root,
        "docs/process/OTHER_RULE/decision.md",
        "# Other\n\nOne block.\n",
    );
    put(
        &root,
        "docs/process/OTHER_RULE/ident.json",
        "{\"label\": \"MEASURED\"}\n",
    );
    let more = "rust/gate/src/other.rs::more#OTHER_RULE";
    let (code, said) = judge(&root, &format!("VERDICT {WAIT} IN-STEP - four\nVERDICT {WAITS} IN-STEP - reads it\nVERDICT {more} IN-STEP - one\n"));
    assert_eq!(code, 0, "{said}");
    put(
        &root,
        "docs/process/OTHER_RULE/decision.md",
        "# Other\n\nTwo blocks.\n",
    );
    let out = root.join("tr-checked");
    let (code, said) = run(&root, &["triage", "--out", &out.to_string_lossy()]);
    assert_eq!(code, 0, "{said}");
    has(&said, "1 claim(s); dispatch the `claims-triage` agent");
    let data: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(out.join("triage.json")).unwrap()).unwrap();
    assert!(data["units"].get(more).is_some(), "{data}");
    assert_eq!(data["checked"], serde_json::json!([WAIT, WAITS]));
    assert_eq!(data["cited"], serde_json::json!([more, WAIT, WAITS]));
}

#[test]
fn a_triage_owing_nothing_records_every_citation_it_read_even_those_never_judged() {
    // where every claim is new (owed process-drift, no triage), the NONE's triage.json still names the claims it read, so that
    // `make procedure-close` finds the ident's citations there
    let root = world("process-triage-cited");
    let out = root.join("tr-cited");
    let (code, said) = run(&root, &["triage", "--out", &out.to_string_lossy()]);
    assert_eq!(code, 0, "{said}");
    has(&said, "no process claim is owed a triage");
    let data: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(out.join("triage.json")).unwrap()).unwrap();
    assert_eq!(data["checked"], serde_json::json!([]));
    assert_eq!(data["cited"], serde_json::json!([WAIT, WAITS]));
}

// With no OUT= each tree's bundles stand in a directory of its own, so one tree's triage or bundle leaves another's recorded NONE reply
// standing.
#[test]
fn two_trees_default_bundles_never_share_a_directory() {
    let (one, two) = (world("process-default-one"), world("process-default-two"));
    in_step(&one);
    let triaged = |root: &Path| {
        let (code, said) = run(root, &["triage"]);
        assert_eq!(code, 0, "{said}");
        let reply = said.trim_end().rsplit_once("TRIAGE=").unwrap().1;
        std::path::PathBuf::from(reply)
    };
    let (first, second) = (triaged(&one), triaged(&two));
    assert_ne!(first, second);
    let (code, said) = run(&two, &["bundle", "--owed"]);
    assert_eq!(code, 0, "{said}");
    assert_eq!(std::fs::read_to_string(&first).unwrap(), "NONE\n");
    for name in [
        "process-triage",
        "process-claims",
        "claims-triage",
        "claims-owed",
    ] {
        let of = |root: &Path| crate::verbs::default_out(root, name);
        assert_ne!(of(&one), of(&two));
        assert!(of(&one)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with(name));
    }
}

// A page in the settings' folder is read for its citations once the folder has moved out of `docs/`.
#[test]
fn a_citation_is_read_in_the_moved_settings_folder() {
    let root = world("process-settings-moved");
    put(
        &root,
        ".settings/sheets/a.md",
        &format!("<!-- {P} SLOW_RULE -->\n"),
    );
    let read = super::cite::read(&root);
    assert!(read.iter().any(|c| c.path == ".settings/sheets/a.md"));
}
