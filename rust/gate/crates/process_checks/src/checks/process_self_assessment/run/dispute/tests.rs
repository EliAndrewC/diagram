// An author-assessor dispute on a scratch run (479 T10's fixtures: SC-020): the rounds counted, the round arbiter asked past the
// cap through a stand-in `make arbiter-ask`, and its stand-in ruling recorded.

use std::path::Path;

use super::{answer, ask, cli, settle, stands, DISPUTE_CAP};
use crate::checks::tests::{put, repo};

const RUN: &str = "docs/process/SOME_RULE/assessments/2026-12-07";
const ITEM: &str = "No builder waited on a tree past ten minutes.";
const TRIGGER: &str = "ask:sa-SOME_RULE-2026-12-07-1";

// A closed run: two items the copies differ on (the second only the assessor's copy holds), one proposed item, the copies and the
// figures beside them.
fn closed(tag: &str) -> l7r_base::tempdir::TempDir {
    let root = repo(tag);
    put(
        &root,
        &format!("{RUN}/findings.jsonl"),
        &format!(
            "{}\n{}\n{}\n",
            r#"{"kind": "differs", "item": "No builder waited on a tree past ten minutes.", "author": "MET", "assessor": "NOT MET"}"#,
            r#"{"kind": "differs", "item": "No builder waited on a tree past twenty minutes.", "author": null, "assessor": "MET"}"#,
            r#"{"kind": "proposed", "by": "author", "item": "The pool's log is not read by anyone."}"#
        ),
    );
    for file in ["figures.md", "author.md", "assessor.md"] {
        put(&root, &format!("{RUN}/{file}"), "- a line\n");
    }
    root
}

// A stand-in `make arbiter-ask`: it writes what it was handed to `asked.txt`, or fails where `fail`. It takes `WHY` verbatim as the
// real Makefile's `FREE_TEXT` rule does (a stand-in without it hid a doubled `$` the real recipe showed).
fn arbiter(root: &Path, fail: bool) {
    let body = if fail {
        "\t@echo 'arbiter-ask: SUBJECT is one short id' >&2; exit 2\n"
    } else {
        "\t@printf '%s\\n' \"$$SUBJECT\" \"$$ARBITER_WHY\" \"$(FILES)\" > asked.txt; echo \"arbiter-ask: ask:$$SUBJECT recorded\"\n"
    };
    put(
        root,
        "Makefile",
        &format!("override WHY := $(value WHY)\narbiter-ask: export ARBITER_WHY = $(WHY)\narbiter-ask:\n{body}"),
    );
}

fn lines(root: &Path) -> Vec<serde_json::Value> {
    std::fs::read_to_string(root.join(RUN).join("findings.jsonl"))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn has(text: &str, needle: &str) {
    assert!(text.contains(needle), "{needle:?} not in {text}");
}

fn say(root: &Path, by: &str, verdict: &str, why: &str) -> Result<String, String> {
    answer(root, "SOME_RULE", None, "ten minutes", by, verdict, why)
}

// Two rounds, each side keeping its verdict: the dispute stands at the cap.
fn at_cap(tag: &str) -> l7r_base::tempdir::TempDir {
    let root = closed(tag);
    for round in 1..=DISPUTE_CAP {
        say(
            &root,
            "author",
            "MET",
            &format!("round {round}: 9 minutes, costs $(nothing)"),
        )
        .unwrap();
        say(
            &root,
            "assessor",
            "NOT MET",
            &format!("round {round}: figures.md says 14"),
        )
        .unwrap();
    }
    root
}

#[test]
fn the_rounds_go_author_then_assessor_and_an_agreeing_answer_settles_the_dispute() {
    let root = closed("psd-settle");
    let early = say(&root, "assessor", "NOT MET", "figures.md says 14").unwrap_err();
    has(&early, "round 1: the author answers next");
    let first = say(&root, "author", "MET", "9 minutes, figures.md").unwrap();
    has(&first, "round 1: the assessor rules again next");
    has(&first, "BY=assessor");
    let waiting = settle(&root, "SOME_RULE", None, "ten minutes").unwrap_err();
    has(&waiting, "the assessor rules again next");
    let twice = say(&root, "author", "MET", "again").unwrap_err();
    has(&twice, "the assessor rules again next");
    let second = say(&root, "assessor", "NOT MET", "14 minutes, figures.md").unwrap();
    has(&second, "round 2: the author answers next");
    let held = settle(&root, "SOME_RULE", None, "ten minutes").unwrap_err();
    has(&held, &format!("1 round(s) of {DISPUTE_CAP}"));
    let conceded = say(&root, "author", "NOT MET", "the figure stands").unwrap();
    has(&conceded, "settled at round 2: both NOT MET");
    let after = say(&root, "assessor", "NOT MET", "agreed").unwrap_err();
    has(&after, "settled: both NOT MET");
    has(
        &settle(&root, "SOME_RULE", None, ITEM).unwrap(),
        "settled: both NOT MET",
    );
    let got = lines(&root);
    assert_eq!(got.len(), 6, "{got:?}");
    assert_eq!(got[3]["kind"], "answer");
    assert_eq!(got[3]["item"], ITEM);
    assert_eq!(got[3]["by"], "author");
    assert_eq!(got[3]["round"], 1);
    assert_eq!(got[3]["verdict"], "MET");
    assert_eq!(got[3]["why"], "9 minutes, figures.md");
    assert_eq!(got[4]["by"], "assessor");
    assert_eq!(got[4]["round"], 1);
    assert_eq!(got[5]["round"], 2);
}

// The plan's fixture (T10, "a fixture dispute at round 3 asks the arbiter and records a stand-in ruling").
#[test]
fn a_dispute_at_round_3_asks_the_round_arbiter_and_records_its_ruling() {
    let root = at_cap("psd-arbiter");
    arbiter(&root, false);
    let third = say(&root, "author", "MET", "a third answer").unwrap_err();
    has(&third, &format!("past {DISPUTE_CAP} rounds"));
    has(&third, "make self-assessment-dispute IDENT=SOME_RULE ITEM=");
    let asked = settle(&root, "SOME_RULE", None, "ten minutes").unwrap();
    has(&asked, &format!("arbiter-ask: {TRIGGER} recorded"));
    has(&asked, "run this again once it has ruled");
    let handed = std::fs::read_to_string(root.join("asked.txt")).unwrap();
    let handed: Vec<&str> = handed.lines().collect();
    assert_eq!(handed[0], "sa-SOME_RULE-2026-12-07-1");
    for needle in [
        ITEM,
        "the assessor rules NOT MET",
        "the author holds MET",
        "round 2: the author MET",
        "costs $(nothing)",
        "the assessor NOT MET (round 2: figures.md says 14)",
        "continue: the assessor's NOT MET stands",
        "accept: the author's MET stands",
        "process-fault",
    ] {
        has(handed[1], needle);
    }
    for file in ["figures.md", "author.md", "assessor.md", "findings.jsonl"] {
        has(handed[2], &format!("{RUN}/{file}"));
    }
    let got = lines(&root);
    let last = got.last().unwrap();
    assert_eq!(last["kind"], "asked");
    assert_eq!(last["item"], ITEM);
    assert_eq!(last["trigger"], TRIGGER);
    assert_eq!(last["round"], 3);
    std::fs::remove_file(root.join("asked.txt")).unwrap();
    let waiting = settle(&root, "SOME_RULE", None, ITEM).unwrap();
    has(&waiting, "not ruled yet");
    has(&waiting, "round-arbiter");
    assert!(!root.join("asked.txt").exists(), "a second ask was made");
    let answered = say(&root, "assessor", "MET", "late").unwrap_err();
    has(
        &answered,
        &format!("asked of the round arbiter ({TRIGGER})"),
    );
    put(
        &root,
        "specs/999-some-feature/arbiter.jsonl",
        &format!(
            "{{\"trigger\": \"ask:other\", \"ruling\": \"accept\"}}\n{{\"trigger\": \"{TRIGGER}\", \"kind\": \"ask\", \"ruling\": \"continue\", \"why\": \"the figure is 14\", \"what\": \"the author's copy is wrong\"}}\n"
        ),
    );
    let ruled = settle(&root, "SOME_RULE", None, ITEM).unwrap();
    has(&ruled, "ruled continue: the assessor's NOT MET stands");
    has(&ruled, "the run goes on from it");
    let last = lines(&root).pop().unwrap();
    assert_eq!(last["kind"], "ruled");
    assert_eq!(last["trigger"], TRIGGER);
    assert_eq!(last["ruling"], "continue");
    assert_eq!(last["stands"], "NOT MET");
    assert_eq!(last["why"], "the figure is 14");
    assert_eq!(last["what"], "the author's copy is wrong");
    let n = lines(&root).len();
    has(
        &settle(&root, "SOME_RULE", None, ITEM).unwrap(),
        "already ruled continue",
    );
    assert_eq!(lines(&root).len(), n, "a ruling was recorded twice");
    let closed_out = say(&root, "author", "NOT MET", "late").unwrap_err();
    has(&closed_out, "ruled by the round arbiter");
}

#[test]
fn an_ask_the_arbiter_refuses_records_nothing() {
    let root = at_cap("psd-refused");
    arbiter(&root, false);
    let n = lines(&root).len();
    arbiter(&root, true);
    let refused = settle(&root, "SOME_RULE", None, ITEM).unwrap_err();
    has(
        &refused,
        "the round arbiter could not be asked, nothing recorded",
    );
    has(&refused, "SUBJECT is one short id");
    assert_eq!(lines(&root).len(), n);
}

#[test]
fn the_ruling_says_which_verdict_stands() {
    let (author, assessor) = (Some("MET"), Some("NOT MET"));
    assert_eq!(
        stands("continue", author, assessor),
        Some(("assessor", "NOT MET"))
    );
    assert_eq!(stands("accept", author, assessor), Some(("author", "MET")));
    assert_eq!(stands("process-fault", author, assessor), None);
    assert_eq!(stands("accept", None, assessor), None);
}

#[test]
fn an_accept_records_the_author_s_verdict_and_a_process_fault_none() {
    for (ruling, said, kept) in [
        (
            "accept",
            "ruled accept: the author's MET stands",
            serde_json::json!("MET"),
        ),
        (
            "process-fault",
            "ruled process-fault: no verdict stands",
            serde_json::Value::Null,
        ),
    ] {
        let root = at_cap(&format!("psd-{ruling}"));
        arbiter(&root, false);
        settle(&root, "SOME_RULE", None, ITEM).unwrap();
        put(
            &root,
            "specs/999-some-feature/arbiter.jsonl",
            &format!("{{\"trigger\": \"{TRIGGER}\", \"ruling\": \"{ruling}\", \"why\": \"w\", \"what\": \"x\"}}\n"),
        );
        has(&settle(&root, "SOME_RULE", None, ITEM).unwrap(), said);
        assert_eq!(lines(&root).pop().unwrap()["stands"], kept);
    }
}

#[test]
fn the_item_is_found_by_its_words_and_bad_answers_are_refused() {
    let root = closed("psd-refuse");
    let none = answer(&root, "SOME_RULE", None, "hour", "author", "MET", "w").unwrap_err();
    has(&none, "no item the two copies differ on reads \"hour\"");
    has(&none, ITEM);
    let two = answer(&root, "SOME_RULE", None, "No builder", "author", "MET", "w").unwrap_err();
    has(&two, "\"No builder\" names 2 items");
    let proposed = settle(&root, "SOME_RULE", None, "The pool's log").unwrap_err();
    has(&proposed, "no item the two copies differ on");
    has(
        &say(&root, "reviewer", "MET", "w").unwrap_err(),
        "BY= is author or assessor",
    );
    has(
        &say(&root, "author", "considered", "w").unwrap_err(),
        "\"considered\" is not a verdict",
    );
    has(
        &say(&root, "author", "MET", "  ").unwrap_err(),
        "WHY= what backs the answer",
    );
    let lacking = answer(
        &root,
        "SOME_RULE",
        None,
        "twenty",
        "author",
        "NOT MET",
        "now held",
    )
    .unwrap();
    has(&lacking, "round 1: the assessor rules again next");
    let bare = repo("psd-bare");
    put(&bare, &format!("{RUN}/author.md"), "x\n");
    has(
        &settle(&bare, "SOME_RULE", None, ITEM).unwrap_err(),
        "no findings.jsonl - make self-assessment-close IDENT=SOME_RULE",
    );
    has(
        &settle(&bare, "OTHER_RULE", None, ITEM).unwrap_err(),
        "no ident's directory",
    );
}

#[test]
fn a_findings_file_that_cannot_be_added_to_is_refused() {
    let root = closed("psd-unwritable");
    let path = root.join(RUN).join("findings.jsonl");
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    has(
        &say(&root, "author", "MET", "w").unwrap_err(),
        "no findings.jsonl",
    );
    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, text).unwrap();
    let mut perms = std::fs::metadata(&path).unwrap().permissions();
    perms.set_readonly(true);
    std::fs::set_permissions(&path, perms).unwrap();
    has(
        &say(&root, "author", "MET", "w").unwrap_err(),
        "cannot be added to",
    );
}

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

#[test]
fn the_command_line_answers_and_asks() {
    let root = at_cap("psd-cli");
    arbiter(&root, false);
    let top = root.to_string_lossy().into_owned();
    let usage = cli(&args(&["--dispute", "SOME_RULE", &top]));
    assert_eq!(usage.code, 2);
    has(&usage.stderr, "--item");
    assert_eq!(
        cli(&args(&[
            "--dispute",
            "SOME_RULE",
            &top,
            "--item",
            ITEM,
            "--bogus"
        ]))
        .code,
        2
    );
    assert_eq!(
        cli(&args(&[
            "--dispute",
            "SOME_RULE",
            &top,
            "--item",
            ITEM,
            "--by",
            "author"
        ]))
        .code,
        2
    );
    let refused = cli(&args(&[
        "--dispute",
        "SOME_RULE",
        &top,
        "--item",
        ITEM,
        "--by",
        "author",
        "--verdict",
        "MET",
        "--why",
        "w",
    ]));
    assert_eq!(refused.code, 1);
    has(&refused.stderr, "check-process-self-assessment: ");
    let asked = cli(&args(&[
        "--dispute",
        "SOME_RULE",
        &top,
        "--item",
        ITEM,
        "--date",
        "2026-12-07",
    ]));
    assert_eq!(asked.code, 0, "{}", asked.stderr);
    has(&asked.stdout, TRIGGER);
    let other = closed("psd-cli-answer");
    let top = other.to_string_lossy().into_owned();
    let said = cli(&args(&[
        "--dispute",
        "SOME_RULE",
        &top,
        "--item",
        ITEM,
        "--by",
        "author",
        "--verdict",
        "NOT MET",
        "--why",
        "conceded",
    ]));
    assert_eq!(said.code, 0, "{}", said.stderr);
    has(&said.stdout, "settled at round 1: both NOT MET");
}

// The env var that makes [`the_gate_s_arbiter_command_line_as_the_make_recipe_runs_it`] the gate binary: the recipe's command line,
// its words one a line.
const SHIM: &str = "L7R_DISPUTE_TEST_SHIM_ARGS";

// The gate binary as the real `make self-assessment-dispute`, `make arbiter-ask` and `make arbiter-ruled` recipes run it (the
// lane's `tiers/tests.rs` precedent, 461 T161): this test binary, asked for this test alone with [`SHIM`] set by the stub
// `scripts/gates/l7r-gate.sh`, runs `l7r-gate check process-self-assessment ...` (this crate's check) or `l7r-gate arbiter ...` (the arbiter crate's)
// in its working directory, its stdout to fd 3 (the stub sends the harness's own lines to stderr), and exits with its code; any
// other command (the Makefile's goal logging) does nothing. Run as a test of the suite, with no [`SHIM`], it does nothing.
#[test]
fn the_gate_s_arbiter_command_line_as_the_make_recipe_runs_it() {
    let Ok(words) = std::env::var(SHIM) else {
        return;
    };
    let args: Vec<String> = words.lines().map(str::to_owned).collect();
    let said = match args.first().map(String::as_str) {
        Some("arbiter") => l7r_gate_arbiter::arbiter::cli(&args[1..]),
        // the recipes ask `check process-self-assessment` alone, this crate's own check (its own crate since 499 T91)
        Some("check") if args.get(1).is_some_and(|a| a == "process-self-assessment") => {
            let o = crate::checks::process_self_assessment::cli(&args[2..]);
            l7r_gate_core::Reply {
                stdout: o.stdout,
                stderr: o.stderr,
                code: o.code,
            }
        }
        _ => std::process::exit(0),
    };
    let mut out = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/fd/3")
        .unwrap();
    std::io::Write::write_all(&mut out, said.stdout.as_bytes()).unwrap();
    eprint!("{}", said.stderr);
    std::process::exit(said.code);
}

// A run at the cap in a repository holding the real Makefile, a stub gate running
// [`the_gate_s_arbiter_command_line_as_the_make_recipe_runs_it`], and feature 999 active.
fn real_arbiter(tag: &str) -> l7r_base::tempdir::TempDir {
    let root = at_cap(tag);
    let makefile = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../Makefile");
    std::fs::copy(&makefile, root.join("Makefile")).unwrap();
    put(
        &root,
        ".tooling/feature.json",
        r#"{"feature_directory": "specs/999-some-feature"}"#,
    );
    put(&root, "specs/999-some-feature/spec.md", "# a feature\n");
    let stub = root.join("scripts/gates/l7r-gate.sh");
    // the feature pointers a session exports are emptied, so the ask is filed in the fixture's active feature alone
    put(
        &root,
        "scripts/gates/l7r-gate.sh",
        &format!(
            "#!/bin/sh\nL7R_FEATURE_DIRECTORY= SPECIFY_FEATURE= {SHIM}=\"$(printf '%s\\n' \"$@\")\" exec '{}' --exact \
             checks::process_self_assessment::run::dispute::tests::the_gate_s_arbiter_command_line_as_the_make_recipe_runs_it \
             --nocapture --test-threads=1 3>&1 >&2\n",
            std::env::current_exe().unwrap().display()
        ),
    );
    std::fs::set_permissions(&stub, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    root
}

// `make <args>` run in `root` as a session runs it: its exit's success, its stdout, and stdout and stderr together.
fn make(root: &Path, args: &[&str]) -> (bool, String, String) {
    let ran = std::process::Command::new("make")
        .arg("-C")
        .arg(root)
        .arg("--no-print-directory")
        .args(args)
        .env_remove("MAKEFLAGS")
        .env_remove("MFLAGS")
        .env_remove("MAKELEVEL")
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&ran.stdout).into_owned();
    let both = out.clone() + &String::from_utf8_lossy(&ran.stderr);
    (ran.status.success(), out, both)
}

// 479 T10's closing half: a dispute past the cap asked through the REAL recipes end to end - `make self-assessment-dispute`, whose
// ask runs the real `make arbiter-ask` (its `--check-ask`, the ask filed in the active feature, the bundle built), not a stand-in;
// the question reaches the bundle as written, a `$` in an answer's why whole; and the ruling recorded through the real `make
// arbiter-ruled` is the one the dispute reads back.
#[test]
fn a_dispute_past_the_cap_is_asked_through_the_real_make_arbiter_ask_and_its_real_ruling_read_back()
{
    let root = real_arbiter("psd-real-ask");
    let dispute = [
        "self-assessment-dispute",
        "IDENT=SOME_RULE",
        "ITEM=ten minutes",
    ];
    let (ok, asked, said) = make(&root, &dispute);
    assert!(ok, "{said}");
    has(&asked, &format!("arbiter-ask: {TRIGGER} recorded"));
    has(
        &asked,
        "arbiter-bundle: dispatch `round-arbiter` on that MANIFEST",
    );
    has(&asked, "run this again once it has ruled");
    let manifest = asked.lines().find(|l| l.ends_with("MANIFEST.md"));
    assert!(manifest.is_some(), "{asked}");
    let manifest = manifest.unwrap();
    let bundle = std::fs::read_to_string(manifest).unwrap();
    for needle in [
        TRIGGER,
        ITEM,
        "continue: the assessor's NOT MET stands",
        "round 2: 9 minutes, costs $(nothing))",
        &format!("{RUN}/figures.md"),
    ] {
        has(&bundle, needle);
    }
    let doubled = bundle.contains("$$");
    assert!(!doubled, "{bundle}");
    let owed = l7r_check_rounds::checks::arbiter::owed(&root);
    assert!(owed.contains_key(TRIGGER), "{owed:?}");
    assert_eq!(lines(&root).pop().unwrap()["kind"], "asked");
    put(
        &root,
        "ruling.json",
        r#"{"ruling": "continue", "why": "figures.md measures 14 minutes", "what": "the assessor's verdict stands"}"#,
    );
    let trigger = format!("TRIGGER={TRIGGER}");
    let (ok, _, said) = make(
        &root,
        &[
            "arbiter-ruled",
            &trigger,
            "FILE=ruling.json",
            "AS=round-arbiter",
        ],
    );
    assert!(ok, "{said}");
    has(&said, &format!("arbiter-ruled: {TRIGGER} - continue"));
    let (ok, read, said) = make(&root, &dispute);
    assert!(ok, "{said}");
    has(&read, "ruled continue: the assessor's NOT MET stands");
    let last = lines(&root).pop().unwrap();
    assert_eq!(last["kind"], "ruled");
    assert_eq!(last["stands"], "NOT MET");
    assert_eq!(last["why"], "figures.md measures 14 minutes");
}

// A findings line of another kind on the disputed item (a proposal, say) is no round; and a `make` that cannot be run is said.
#[test]
fn another_kind_of_line_is_no_round_and_an_unrunnable_make_is_said() {
    let root = closed("psd-other-kind");
    let path = root.join(RUN).join("findings.jsonl");
    let text = std::fs::read_to_string(&path).unwrap();
    let other = format!("{{\"kind\": \"proposed\", \"by\": \"assessor\", \"item\": \"{ITEM}\"}}\n");
    std::fs::write(&path, text + &other).unwrap();
    has(
        &say(&root, "author", "MET", "9 minutes").unwrap(),
        "round 1: the assessor rules again next",
    );
    let refused = ask("/no/such/make", &root, "sa-x", "a question here", "").unwrap_err();
    has(&refused, "the arbiter's ask could not be run: ");
}
