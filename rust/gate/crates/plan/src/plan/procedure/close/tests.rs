// 485 T04 (plan D6): `make procedure-close` checks each piece of evidence, refuses naming what is missing and writes nothing, and on
// clean evidence writes the task's close-out row, which the tick then reads as its plan review.

use std::fmt::Write as _;

use serde_json::{json, Value};

use super::super::super::tests::{feature_at, git, repo, run, PLAN_TASKS};
use super::super::super::tick_gate;
use super::{ident_of, new_ground_run, recorded, refusals, scope_at_hand_in, Evidence, Runs};

// A verdict naming the bundle at `path` saved beside it, as a run's reply is.
fn judged(path: &std::path::Path) {
    let saved = path.with_file_name("X-verdict.md");
    std::fs::write(saved, format!("BUNDLE: {}\n", path.display())).unwrap();
}

// A process-format reply in the agent's form on the bundle `<root>/.git/l7r-process-format/<run>/<ident>.md`, which it writes,
// judged.
fn verdict(root: &std::path::Path, run: &str, ident: &str, findings: usize, extra: &str) -> String {
    let bundle = root.join(".git/l7r-process-format").join(run);
    std::fs::create_dir_all(&bundle).unwrap();
    let path = bundle.join(format!("{ident}.md"));
    std::fs::write(&path, "bundle\n").unwrap();
    judged(&path);
    format!(
        "BUNDLE: {}\nprocess-format: {ident} - {findings} finding(s)\nterse_card: HOLDS\n{extra}",
        path.display()
    )
}

const CONV: &str = "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n";

// RED FIRST: the command end to end - refused on each missing piece with the record untouched, then written and read by the tick.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn procedure_close_checks_its_evidence_then_writes_the_row_the_tick_reads() {
    let root = repo();
    std::fs::create_dir_all(root.join("docs/process/procedures")).unwrap();
    std::fs::write(root.join("docs/process/procedures/conv.md"), CONV).unwrap();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    std::fs::write(
        dir.join("tasks.md"),
        "- [ ] T05 the bath\n- [x] T06 [procedure: conv] convert `XX_FIXTURE`\n",
    )
    .unwrap();
    let put = |name: &str, text: &str| {
        let path = root.join(name);
        std::fs::write(&path, text).unwrap();
        path.display().to_string()
    };
    let format = put(
        "format.md",
        &verdict(&root, "20261212T000000Z", "XX_FIXTURE", 0, ""),
    );
    let triage = put("triage.md", "TOUCHES rust/x.rs::f#XX_FIXTURE - the rule\n");
    let close = |f: &str, t: &str| run(&root, &["procedure-close", "375", "T06", f, t]);
    // no hand-in yet: the diff cannot be read
    let said = close(&format, &triage);
    assert!(
        said.code == 1 && said.stdout.contains("no commit carries 375-T06"),
        "{}",
        said.stdout
    );
    // the hand-in: the ident's directory alone, kept under its done ref
    std::fs::create_dir_all(root.join("docs/process/XX_FIXTURE")).unwrap();
    std::fs::write(root.join("docs/process/XX_FIXTURE/why.md"), "a\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    std::fs::write(root.join("docs/process/XX_FIXTURE/why.md"), "b\n").unwrap();
    git(&root, &["commit", "-qam", "375 T06"]);
    git(&root, &["update-ref", "refs/l7r/done/375-T06", "HEAD"]);
    assert!(!dir.join("plan-review.json").exists());
    assert!(!tick_gate(&dir, &root, None, "T06").0);
    let said = close(&format, &triage);
    assert_eq!(said.code, 0, "{}", said.stdout);
    let review: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("plan-review.json")).unwrap())
            .unwrap();
    assert_eq!(review["tasks"]["T06"]["as"], "procedure");
    assert!(review["tasks"]["T06"]["evidence"].get("quiz").is_none());
    // the tick's own ask of T06 is its close-out alone; a plan-review.json with no block verdicts holds the rest of the plan
    let (_, why) = tick_gate(&dir, &root, None, "T06");
    assert!(!why.contains("runs procedure"), "{why}");
    // a second close-out reads the record it wrote and keeps it; a record it cannot write is said
    assert_eq!(close(&format, &triage).code, 0);
    let record = dir.join("plan-review.json");
    std::fs::remove_file(&record).unwrap();
    std::fs::create_dir(&record).unwrap();
    let said = close(&format, &triage);
    assert!(
        said.code == 2 && said.stdout.contains("not written"),
        "{}",
        said.stdout
    );
    std::fs::remove_dir(&record).unwrap();
    // an untagged task, and a usage error
    assert_eq!(
        run(&root, &["procedure-close", "375", "T05", &format, &triage]).code,
        2
    );
    assert_eq!(run(&root, &["procedure-close", "375", "T06"]).code, 2);
    assert_eq!(
        run(&root, &["procedure-close", "999", "T06", "a", "b"]).code,
        2
    );
    // a line naming no single ident
    std::fs::write(
        dir.join("tasks.md"),
        "- [x] T06 [procedure: conv] convert `A_B` and `C_D`\n",
    )
    .unwrap();
    let said = close(&format, &triage);
    let (code, out) = (said.code, said.stdout);
    assert!(code == 2 && out.contains("names no one ident"), "{out}");
}

// Each piece's refusal, one a piece, and each pass, in the forms the pieces' writers give them.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "every piece of evidence refused in turn, then passed, in one world"
)]
fn each_piece_of_evidence_is_refused_on_its_own() {
    let root = repo();
    let put = |name: &str, text: &str| {
        std::fs::write(root.join(name), text).unwrap();
        name.to_owned()
    };
    let old = verdict(&root, "20261201T000000Z", "X_Y", 0, "");
    let (good_f, good_t) = (
        put("f", &verdict(&root, "20261212T000000Z", "X_Y", 0, "")),
        put("t", "TOUCHES a.rs::f#X_Y+Z_W - its rule\n"),
    );
    let refused = |f: &str, t: &str| {
        refusals(
            &root,
            "X_Y",
            &Evidence {
                format: f,
                triage: t,
            },
        )
    };
    assert!(refused(&good_f, &good_t).is_empty());
    // a round arbiter's accept on the ident's format trigger passes; a triage that cleared every claim passes
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    let row = json!({"trigger": "ask:X_Y-format", "ruling": "accept", "why": "w"});
    std::fs::write(dir.join("arbiter.jsonl"), format!("{row}\n")).unwrap();
    let accept = put(
        "fa",
        r#"{"ruling": "accept", "why": "w", "what": "x", "reviewer": "upheld"}"#,
    );
    std::fs::create_dir_all(root.join("tb")).unwrap();
    put("tb/triage.json", r#"{"units": {"a.rs::f#X_Y": {}}}"#);
    assert!(refused(&accept, &put("tb/reply.md", "NONE\n")).is_empty());
    // 485 T20: a triage that found the ident's claims owed nothing names them checked beside its reply, NONE or another ident's
    std::fs::create_dir_all(root.join("tk")).unwrap();
    put(
        "tk/triage.json",
        r#"{"units": {}, "checked": ["a.rs::f#X_Y"]}"#,
    );
    assert!(refused(&good_f, &put("tk/reply.md", "NONE\n")).is_empty());
    std::fs::create_dir_all(root.join("tt")).unwrap();
    put(
        "tt/triage.json",
        r#"{"units": {"a.rs::f#X_YZ": {}}, "checked": ["a.rs::f#X_Y"]}"#,
    );
    assert!(refused(
        &good_f,
        &put("tt/reply.md", "TOUCHES a.rs::f#X_YZ - another\n")
    )
    .is_empty());
    // 485 T21: a triage names every claim it read `cited`, its never-judged ones too (owed process-drift, no triage): the ident's
    // there and owed it no triage, its NONE or another ident's reply stands
    std::fs::create_dir_all(root.join("tz")).unwrap();
    put(
        "tz/triage.json",
        r#"{"units": {}, "checked": [], "cited": ["a.rs::f#X_Y"]}"#,
    );
    assert!(refused(&good_f, &put("tz/reply.md", "NONE\n")).is_empty());
    std::fs::create_dir_all(root.join("ty")).unwrap();
    put(
        "ty/triage.json",
        r#"{"units": {"a.rs::f#X_YZ": {}}, "checked": [], "cited": ["a.rs::f#X_Y", "a.rs::f#X_YZ"]}"#,
    );
    assert!(refused(
        &good_f,
        &put("ty/reply.md", "TOUCHES a.rs::f#X_YZ - another\n")
    )
    .is_empty());
    for (f, t, why) in [
        ("none", good_t.as_str(), "FORMAT=none reads no file"),
        ("fb", &good_t, "FORMAT=fb does not pass"),
        ("fc", &good_t, "FORMAT=fc does not pass"),
        (
            "fo",
            &good_t,
            "FORMAT=fo is not the verdict on X_Y's newest",
        ),
        (
            "fn",
            &good_t,
            "FORMAT=fn is not the verdict on X_Y's newest",
        ),
        ("fr", &good_t, "FORMAT=fr does not pass"),
        (&good_f, "none", "TRIAGE=none reads no file"),
        (&good_f, "to", "TRIAGE=to names no claim of X_Y"),
        (
            &good_f,
            "tw/reply.md",
            "TRIAGE=tw/reply.md names no claim of X_Y",
        ),
        (&good_f, "tn", "TRIAGE=tn is NONE, but no triage.json"),
        (
            &good_f,
            "tc/reply.md",
            "TRIAGE=tc/reply.md is NONE, but no triage.json",
        ),
    ] {
        put(
            "fb",
            &verdict(&root, "20261212T000000Z", "X_Y", 1, "no_title: BROKEN\n"),
        );
        put("fc", &verdict(&root, "20261212T000000Z", "X_Y", 2, ""));
        put("fo", &old);
        put("fn", "process-format: X_Y - 0 finding(s)\n");
        put("fr", r#"{"ruling": "change-route"}"#);
        put("to", "TOUCHES a.rs::f#X_YZ - another ident\n");
        put("tn", "NONE\n");
        std::fs::create_dir_all(root.join("tc")).unwrap();
        put("tc/triage.json", r#"{"units": {"a.rs::f#X_YZ": {}}}"#);
        put("tc/reply.md", "NONE\n");
        // the ident owed a triage and the reply names none of its claims: cited does not clear it
        std::fs::create_dir_all(root.join("tw")).unwrap();
        put(
            "tw/triage.json",
            r#"{"units": {"a.rs::f#X_Y": {}}, "cited": ["a.rs::f#X_Y"]}"#,
        );
        put("tw/reply.md", "TOUCHES a.rs::f#X_YZ - another\n");
        let got = refused(f, t);
        assert!(got.len() == 1 && got[0].starts_with(why), "{why}: {got:?}");
    }
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn the_ident_and_the_row() {
    assert_eq!(
        ident_of("- [ ] T1 convert `XX_FIXTURE` now"),
        Some("XX_FIXTURE".to_owned())
    );
    assert_eq!(
        ident_of("- [ ] T1 `make x` and `A2` `lower`"),
        Some("A2".to_owned())
    );
    assert_eq!(ident_of("- [ ] T1 `A` `B_C` `D_E`"), None);
    assert_eq!(ident_of("- [ ] T1 none"), None);
    let e = Evidence {
        format: "f",
        triage: "t",
    };
    let row = recorded(json!([]), "T1", &e, "now");
    assert_eq!(row["tasks"]["T1"]["recorded"], "now");
    let row = recorded(json!({"tasks": 3, "blocks": {}}), "T1", &e, "now");
    assert!(row["blocks"].is_object() && row["tasks"]["T1"]["verdict"] == "CLEAR");
}

// A bundle at `<root>/.git/l7r-process-format/<run>/<ident>.md` holding each `(file, text)` as `bundle_text` writes it, a heading
// and a fenced block, judged; its path.
fn bundle(root: &std::path::Path, run: &str, ident: &str, files: &[(&str, &str)]) -> String {
    let path = unjudged(root, run, ident, files);
    judged(std::path::Path::new(&path));
    path
}

// [`bundle`], no verdict naming it and no agent sent on it.
fn unjudged(root: &std::path::Path, run: &str, ident: &str, files: &[(&str, &str)]) -> String {
    let dir = root.join(".git/l7r-process-format").join(run);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{ident}.md"));
    let mut md = format!("BUNDLE: {}\n\n## The ident's files\n", path.display());
    for (file, text) in files {
        write!(md, "\n### {file}\n\n````text\n{text}````\n").unwrap();
    }
    std::fs::write(&path, md).unwrap();
    path.display().to_string()
}

// Whether `got` is one refusal, saying `what`.
fn sole(got: &[String], what: &str) -> bool {
    got.len() == 1 && got[0].contains(what)
}

// A BROKEN block in `.claude/agents/process-format.md`'s reply form.
fn broken(file: &str, words: &str) -> String {
    format!("no_title: BROKEN\nAT: {file}, line 2\nWORDS: \"{words}\"\nWHY: w\nFIX: f\n")
}

// RED FIRST (485 T13): the stopping rule's third run, its findings all new ground (text a fix wrote, or a file new to the
// bundle), fixed with no further run (`new_ground_fixed`), passes; one on text an earlier run saw is the round arbiter's, and a
// first or second run's findings are fixed and run again.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_third_run_whose_findings_are_all_new_ground_passes() {
    let root = repo();
    let card = "docs/process/X_Y/CLAUDE.md";
    bundle(
        &root,
        "20261201T000000Z",
        "X_Y",
        &[(card, "The rule holds\nacross a line.\n")],
    );
    bundle(
        &root,
        "20261202T000000Z",
        "X_Y",
        &[(card, "The rule holds\nacross a line.\n")],
    );
    let third = bundle(
        &root,
        "20261203T000000Z",
        "X_Y",
        &[
            (card, "The rule holds\nacross a line. A fix wrote this.\n"),
            ("docs/process/X_Y/why.md", "All new.\n"),
        ],
    );
    let reply = |findings: &[String]| {
        format!(
            "BUNDLE: {third}\nprocess-format: X_Y - {} finding(s)\nterse_card: HOLDS\n{}",
            findings.len(),
            findings.concat()
        )
    };
    let refused = |text: &str| {
        std::fs::write(root.join("f3"), text).unwrap();
        refusals(
            &root,
            "X_Y",
            &Evidence {
                format: "f3",
                triage: "t",
            },
        )
        .into_iter()
        .filter(|w| w.starts_with("FORMAT="))
        .collect::<Vec<_>>()
    };
    let fix_wrote = broken(card, "A fix wrote this.");
    let new_file = broken("docs/process/X_Y/why.md", "All new.");
    assert!(refused(&reply(&[fix_wrote.clone(), new_file.clone()])).is_empty());
    // the words an earlier run saw, a wrapped line joined, are the arbiter's
    let seen = broken(card, "holds  across");
    let got = refused(&reply(&[fix_wrote.clone(), seen]));
    assert!(sole(&got, "on text an earlier run saw"), "{got:?}");
    assert!(got[0].contains("\"holds  across\""), "{got:?}");
    // RED FIRST (490 T51, T53): two passages quoted on one WORDS line are classed each alone, in each form of joining them: the pair
    // as one string stands in no bundle, so one an earlier run saw passed as new ground
    for joined in ["\" and \"", "\", \"", "\"; \"", "\", and \""] {
        let pair = broken(card, &format!("A fix wrote this.{joined}The rule holds"));
        let got = refused(&reply(&[pair]));
        assert!(sole(&got, "on text an earlier run saw"), "{got:?}");
        let both = broken(card, &format!("A fix wrote this.{joined}Another line."));
        assert!(refused(&reply(&[both])).is_empty(), "{joined}");
    }
    // a passage's own inner quotation is no second one
    let inner = broken(card, "A fix wrote (\"the rule holds\") this.");
    assert!(refused(&reply(&[inner])).is_empty());
    // an empty quotation cannot be classed
    let got = refused(&reply(&[broken(card, "")]));
    assert!(sole(&got, "on text an earlier run saw"), "{got:?}");
    // a finding with no AT or WORDS cannot be classed
    let got = refused(&reply(&["no_title: BROKEN\nWHY: w\n".to_owned()]));
    assert!(sole(&got, "on text an earlier run saw"), "{got:?}");
    // a fourth bundle makes the third no longer the newest
    bundle(&root, "20261204T000000Z", "X_Y", &[(card, "x\n")]);
    let got = refused(&reply(&[fix_wrote.clone()]));
    assert!(sole(&got, "is not the verdict on X_Y's newest"), "{got:?}");
    // a second run's findings, new ground or not, are fixed and run again
    let other = repo();
    bundle(&other, "20261201T000000Z", "X_Y", &[(card, "a\n")]);
    let second = bundle(&other, "20261202T000000Z", "X_Y", &[(card, "a b\n")]);
    std::fs::write(
        other.join("f2"),
        format!(
            "BUNDLE: {second}\nprocess-format: X_Y - 1 finding(s)\n{}",
            broken(card, "b")
        ),
    )
    .unwrap();
    let got = refusals(
        &other,
        "X_Y",
        &Evidence {
            format: "f2",
            triage: "t",
        },
    );
    let again = got.iter().any(|w| w.starts_with("FORMAT=f2 does not pass"));
    assert!(again, "{got:?}");
}

// RED FIRST (490 T51): the verdict `new_ground_fixed` ends on is read by `make builder-brief`'s opening check too, its run and the
// file of each finding given: None for a second run's, one not on the newest bundle, one with a finding an earlier run saw or
// naming no file, one counting nothing and one of another ident.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_new_ground_run_gives_its_run_and_each_finding_s_file() {
    let root = repo();
    let common = root.join(".git");
    let card = "docs/process/X_Y/CLAUDE.md";
    let why = "docs/process/X_Y/why.md";
    let reply = |bundle: &str, ident: &str, findings: &[String]| {
        format!(
            "BUNDLE: {bundle}\nprocess-format: {ident} - {} finding(s)\n{}",
            findings.len(),
            findings.concat()
        )
    };
    let wrote = broken(card, "A fix wrote this.");
    bundle(&root, "20261201T000000Z", "X_Y", &[(card, "The rule.\n")]);
    let second = bundle(&root, "20261202T000000Z", "X_Y", &[(card, "The rule.\n")]);
    let of = |text: &str| new_ground_run(&common, "X_Y", text);
    assert_eq!(of(&reply(&second, "X_Y", &[wrote.clone()])), None);
    let third = bundle(&root, "20261203T000000Z", "X_Y", &[(card, "x\n")]);
    assert_eq!(of(&reply(&second, "X_Y", &[wrote.clone()])), None);
    let passing = reply(&third, "X_Y", &[wrote.clone(), broken(why, "New.")]);
    assert_eq!(
        of(&passing),
        Some((
            "20261203T000000Z".to_owned(),
            vec![card.to_owned(), why.to_owned()]
        ))
    );
    for none in [
        reply(&third, "X_Y", &[wrote.clone(), broken(card, "The rule.")]),
        reply(&third, "X_Y", &[broken(card, "New.\" and \"The rule.")]),
        reply(&third, "X_Y", &["no_title: BROKEN\nWHY: w\n".to_owned()]),
        reply(&third, "X_Y", &[]),
        reply(&third, "Z_W", &[wrote]),
    ] {
        assert_eq!(of(&none), None, "{none}");
    }
}

// 485 T29 (ask:t24-procedure-close's tooling fix (b)): the stopping rule's `old_text_to_arbiter` makes the round arbiter's ruling
// on the format trigger bind whatever its value, so `continue` (ask:gpf-format-run3's: no fourth run, the fixes made) and
// `process-fault` stand as the format verdict as `accept` does; an hour's `change-route`, or JSON with no ruling, is no ruling on it.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn any_arbiter_ruling_on_the_format_trigger_is_the_format_verdict() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    let rows: String = ["accept", "continue", "process-fault"]
        .iter()
        .enumerate()
        .fold(String::new(), |mut rows, (i, word)| {
            let _ = writeln!(rows, "{}", json!({"trigger": format!("ask:X_Y-format{i}"), "kind": "ask", "ruling": word, "why": "w"}));
            rows
        });
    std::fs::write(dir.join("arbiter.jsonl"), rows).unwrap();
    std::fs::write(root.join("t"), "TOUCHES a.rs::f#X_Y - its rule\n").unwrap();
    let format_of = |ruling: &str| {
        std::fs::write(root.join("f"), ruling).unwrap();
        refusals(
            &root,
            "X_Y",
            &Evidence {
                format: "f",
                triage: "t",
            },
        )
    };
    for word in ["accept", "continue", "process-fault"] {
        let got = format_of(&format!(
            r#"{{"ruling": "{word}", "why": "w", "what": "no fourth run"}}"#
        ));
        assert!(got.is_empty(), "{word}: {got:?}");
    }
    for not_one in [
        r#"{"ruling": "change-route", "why": "w"}"#,
        r#"{"why": "w"}"#,
    ] {
        let got = format_of(not_one);
        let ok = got.len() == 1 && got[0].starts_with("FORMAT=f does not pass");
        assert!(ok, "{not_one}: {got:?}");
    }
}

// The converted task's commit: its ident's own file changed, `rust/d.rs` and `docs/e.md` outside its scope.
fn commit_out_of_scope(root: &std::path::Path) {
    std::fs::create_dir_all(root.join("docs/process/XX_FIXTURE")).unwrap();
    std::fs::create_dir_all(root.join("rust")).unwrap();
    std::fs::write(root.join("docs/process/XX_FIXTURE/why.md"), "a\n").unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "base"]);
    std::fs::write(root.join("docs/process/XX_FIXTURE/why.md"), "b\n").unwrap();
    std::fs::write(root.join("rust/d.rs"), "fn g() {}\n").unwrap();
    std::fs::write(root.join("docs/e.md"), "e\n").unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "375 T06: converted"]);
}

// 485 T31: `RULED=<trigger>` -a round arbiter's accept naming the task waives the scope refusals of the files its `what` names
// by path, recorded in the row; any other ruling, or one naming no task, is refused, and the format and
// triage are checked as ever. 485 T24's close-out (ask:t24-procedure-close) stood refused with its waiver ruled.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_round_arbiter_s_accept_waives_the_scope_files_it_names() {
    let root = repo();
    std::fs::create_dir_all(root.join("docs/process/procedures")).unwrap();
    std::fs::write(root.join("docs/process/procedures/conv.md"), CONV).unwrap();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    std::fs::write(
        dir.join("tasks.md"),
        "- [x] T06 [procedure: conv] convert `XX_FIXTURE`\n",
    )
    .unwrap();
    let put = |name: &str, text: &str| {
        let path = root.join(name);
        std::fs::write(&path, text).unwrap();
        path.display().to_string()
    };
    let format = put(
        "format.md",
        &verdict(&root, "20261212T000000Z", "XX_FIXTURE", 0, ""),
    );
    let triage = put("triage.md", "TOUCHES rust/x.rs::f#XX_FIXTURE - the rule\n");
    commit_out_of_scope(&root);
    let ruling = |verdict: &str, asked: &str, what: &str| {
        let row = json!({"trigger": "ask:t06-close", "kind": "ask", "asked": asked, "ruling": verdict, "what": what});
        std::fs::write(dir.join("arbiter.jsonl"), format!("{row}\n")).unwrap();
    };
    let close = |ruled: &str| {
        run(
            &root,
            &["procedure-close", "375", "T06", &format, &triage, ruled],
        )
    };
    let refused = |ruled: &str, why: &str| {
        let said = close(ruled);
        let (ok, out) = (said.code == 1 && said.stdout.contains(why), said.stdout);
        assert!(ok, "{ruled}: {out}");
        assert!(!dir.join("plan-review.json").exists());
    };
    // unruled, both files refused
    let said = run(&root, &["procedure-close", "375", "T06", &format, &triage]);
    let out = said.stdout;
    let ok = out.contains("rust/d.rs is outside") && out.contains("docs/e.md is outside");
    assert!(ok, "{out}");
    refused("ask:t06-close", "RULED=ask:t06-close names no ruling");
    ruling("continue", "375 T06's close-out", "rust/d.rs rides");
    refused("ask:t06-close", "is `continue`, not `accept`");
    ruling("accept", "375 T060's close-out", "rust/d.rs rides");
    refused("ask:t06-close", "names no 375 T06");
    // an accept naming the task: d.rs waived by its path, e.md still refused, the rest of the evidence still checked
    ruling(
        "accept",
        "375 T06's close-out",
        "the waiver covers rust/d.rs alone",
    );
    let said = close("ask:t06-close");
    let out = said.stdout;
    let ok = said.code == 1 && out.contains("docs/e.md is outside") && !out.contains("rust/d.rs");
    assert!(ok, "{out}");
    // e.md named by its file name alone waives nothing: a waiver is the ruling's paths
    ruling(
        "accept",
        "375 T06's close-out",
        "the waiver covers rust/d.rs and e.md",
    );
    let out = close("ask:t06-close").stdout;
    assert!(out.contains("docs/e.md is outside"), "{out}");
    // e.md named by its path: the close-out written, its waiver in the row
    ruling(
        "accept",
        "375 T06's close-out",
        "the waiver covers rust/d.rs and docs/e.md.",
    );
    let said = close("ask:t06-close");
    assert_eq!(said.code, 0, "{}", said.stdout);
    let review: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("plan-review.json")).unwrap())
            .unwrap();
    let row = &review["tasks"]["T06"];
    assert_eq!(row["evidence"]["ruled"], "ask:t06-close");
    assert_eq!(row["evidence"]["waived"], json!(["docs/e.md", "rust/d.rs"]));
}

// 495 T60: the hand-in's reading of the same scope, over the base and the tree about to be committed: each file out of it named but one
// an accept of the task names by path; another ident's `refs.json`, the hand-in's to write, stands; a base git cannot read, or a
// line naming no one ident, is a refusal.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn the_scope_at_the_hand_in_is_the_close_out_s() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    let tasks =
        "- [ ] T06 [procedure: conv] convert `XX_FIXTURE`\n- [ ] T07 [procedure: conv] convert\n";
    std::fs::write(dir.join("tasks.md"), tasks).unwrap();
    commit_out_of_scope(&root);
    std::fs::create_dir_all(root.join("docs/process/Z")).unwrap();
    std::fs::write(root.join("docs/process/Z/refs.json"), "{}\n").unwrap();
    git(&root, &["add", "-A"]);
    let work = git(&root, &["write-tree"]);
    let at = |base: &str, task: &str| scope_at_hand_in(&root, &dir, (base, work.trim()), task);
    let both = at("HEAD^", "T06");
    let ok = both.len() == 2
        && both[0].starts_with("docs/e.md is outside")
        && both[1].starts_with("rust/d.rs is outside");
    assert!(ok, "{both:?}");
    let row = json!({"trigger": "ask:t06-close", "kind": "ask", "asked": "375 T06's close-out", "ruling": "accept", "what": "the waiver covers rust/d.rs alone"});
    std::fs::write(dir.join("arbiter.jsonl"), format!("{row}\n")).unwrap();
    let one = at("HEAD^", "T06");
    let ok = one.len() == 1 && one[0].starts_with("docs/e.md is outside");
    assert!(ok, "{one:?}");
    let unread = at("no-such-base", "T06");
    assert_eq!(
        unread,
        ["the work's diff could not be read (git diff no-such-base)"]
    );
    let unnamed = at("HEAD^", "T07");
    assert_eq!(
        unnamed,
        ["T07's line names no one ident in backticks (plan D4)"]
    );
}

// 485 T31: a waiver names its task as a whole word - `1375 T06` names no `375 T06`, `ruled 375 T06.` names it.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_waiver_names_its_task_as_a_whole_word() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    let ruled = |asked: &str| {
        let row = json!({"trigger": "ask:t06-close", "kind": "ask", "asked": asked, "ruling": "accept", "what": "rust/d.rs"});
        std::fs::write(dir.join("arbiter.jsonl"), format!("{row}\n")).unwrap();
        super::waiver(&root, &dir, "ask:t06-close", "375", "T06")
    };
    let refused = ruled("1375 T06's close-out").err().unwrap_or_default();
    assert!(refused.contains("names no 375 T06"), "{refused}");
    let granted = ruled("ruled 375 T06.").map(|w| w.what).unwrap_or_default();
    assert_eq!(granted, "rust/d.rs");
}

// 485 T120 (485 T66's close-out refused twice on ask:t66-procedure-close, an accept writing the task `T66's` and `F=485
// T=T66`): a waiver reads its task bare (`T06`), as `375 T06` or as `F=375 T=T06`, a whole word each; a task named under another
// feature's number, or a longer id, is none of them.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_waiver_reads_its_task_bare_or_under_its_feature() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    let ruled = |asked: &str| {
        let row = json!({"trigger": "ask:t06-close", "kind": "ask", "asked": asked, "ruling": "accept", "what": "rust/d.rs"});
        std::fs::write(dir.join("arbiter.jsonl"), format!("{row}\n")).unwrap();
        super::waiver(&root, &dir, "ask:t06-close", "375", "T06").is_ok()
    };
    for asked in [
        "T06's close-out",
        "F=375 T=T06's close-out",
        "make procedure-close F=375 T=T06",
        "375 T06's scope",
        "(T06)",
    ] {
        assert!(ruled(asked), "{asked}");
    }
    for asked in [
        "477 T06's close-out",
        "F=477 T=T06",
        "1375 T06",
        "T060's close-out",
        "XT06",
        "no task",
    ] {
        assert!(!ruled(asked), "{asked}");
    }
}

// 485 T126 (485 T68's ask:485-T68-scope waived nothing, its paths written under `/diagram/.worktrees/coordinator/`): a waiver
// names a path tree-relative or absolute under any tree of the repository - its main checkout, or a tree in its trees directory -
// and never under another directory, a second tree level or a path that only ends with it.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_waiver_names_a_path_under_any_tree_of_the_repository() {
    let root = repo();
    let coordinator = l7r_base::builder_pool::Tree {
        tree: root.join(".worktrees/coordinator"),
        feature: String::new(),
        tasks: vec![l7r_base::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_base::builder_pool::write(&root.join(".git"), &[coordinator]).unwrap();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    let top = root.display().to_string();
    let names = |what: &str| {
        let row = json!({"trigger": "ask:t06-close", "kind": "ask", "asked": "375 T06", "ruling": "accept", "what": what});
        std::fs::write(dir.join("arbiter.jsonl"), format!("{row}\n")).unwrap();
        let waiver = super::waiver(&root, &dir, "ask:t06-close", "375", "T06").unwrap();
        waiver.names("docs/e.md")
    };
    for what in [
        "docs/e.md".to_owned(),
        format!("the waiver covers {top}/docs/e.md."),
        format!("{top}/.worktrees/coordinator/docs/e.md and more"),
        format!("{top}/.worktrees/b2/docs/e.md"),
    ] {
        assert!(names(&what), "{what}");
    }
    for what in [
        "e.md".to_owned(),
        "/elsewhere/docs/e.md".to_owned(),
        format!("{top}/x/docs/e.md"),
        format!("{top}/.worktrees/docs/e.md"),
        format!("{top}/.worktrees/a/b/docs/e.md"),
        format!("{top}/.worktrees/coordinator/rust/docs/e.md"),
    ] {
        assert!(!names(&what), "{what}");
    }
    // a root no repository holds is its own main checkout, its trees under its own `.worktrees`
    let bare = l7r_base::tempdir::TempDir::new("485-t126-bare");
    let dir = feature_at(bare.path(), Some(PLAN_TASKS), None, "375-x");
    let top = bare.path().display().to_string();
    let what = format!("{top}/docs/e.md and {top}/.worktrees/b1/rust/d.rs");
    let row = json!({"trigger": "ask:t06-close", "kind": "ask", "asked": "375 T06", "ruling": "accept", "what": what});
    std::fs::write(dir.join("arbiter.jsonl"), format!("{row}\n")).unwrap();
    let waiver = super::waiver(bare.path(), &dir, "ask:t06-close", "375", "T06").unwrap();
    let both = waiver.names("docs/e.md") && waiver.names("rust/d.rs");
    assert!(both, "{what}");
}

// 485 T79 (485 T57's close-out, process-drift DRIFTED): a ruling given as FORMAT stands only as the ruling recorded on the
// ident's format trigger - an ask whose id says `format` and which names the ident, in its id or its `asked` - never a reply
// recorded on another ask or ident, or recorded nowhere.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_ruling_stands_as_the_format_verdict_only_on_the_idents_format_trigger() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    std::fs::write(root.join("t"), "TOUCHES a.rs::f#X_Y - its rule\n").unwrap();
    let reply = r#"{"ruling": "accept", "why": "the fixes stand", "what": "no fourth run"}"#;
    std::fs::write(root.join("f"), reply).unwrap();
    let evidence = Evidence {
        format: "f",
        triage: "t",
    };
    let format_on = |trigger: &str, asked: &str| {
        let row = json!({"trigger": trigger, "kind": "ask", "unit": "", "asked": asked, "ruling": "accept", "why": "the fixes stand", "what": "no fourth run"});
        std::fs::write(dir.join("arbiter.jsonl"), format!("{row}\n")).unwrap();
        refusals(&root, "X_Y", &evidence)
    };
    let refused = |got: &[String]| got.len() == 1 && got[0].starts_with("FORMAT=f is a ruling");
    for (trigger, asked) in [
        ("ask:t06-close", "375 T06's close-out, X_Y's scope"),
        ("ask:Z_W-format", "the third run's findings"),
        ("ask:gpf-format-run3", "Z_W's process-format, run 3"),
        ("round:spec-fidelity|375-x#1@3", "X_Y's format"),
    ] {
        let got = format_on(trigger, asked);
        assert!(refused(&got), "{trigger}: {got:?}");
    }
    for (trigger, asked) in [
        ("ask:X_Y-format", "the third run's findings"),
        (
            "ask:xy-format-run3",
            "X_Y's process-format under its stopping rule",
        ),
    ] {
        let got = format_on(trigger, asked);
        assert!(got.is_empty(), "{trigger}: {got:?}");
    }
    std::fs::remove_file(dir.join("arbiter.jsonl")).unwrap();
    let got = refusals(&root, "X_Y", &evidence);
    assert!(refused(&got), "recorded nowhere: {got:?}");
}

// RED FIRST (485 T130, the GM 2026-12-16: "presumably we don't need the quiz going forward"): the close-out records on its format
// verdict and triage alone - no quiz asked, and none in the row.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn procedure_close_records_with_no_quiz() {
    let root = repo();
    std::fs::create_dir_all(root.join("docs/process/procedures")).unwrap();
    std::fs::write(root.join("docs/process/procedures/conv.md"), CONV).unwrap();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    std::fs::write(
        dir.join("tasks.md"),
        "- [x] T06 [procedure: conv] convert `XX_FIXTURE`\n",
    )
    .unwrap();
    let format = root.join("format.md");
    std::fs::write(
        &format,
        verdict(&root, "20261212T000000Z", "XX_FIXTURE", 0, ""),
    )
    .unwrap();
    let triage = root.join("triage.md");
    std::fs::write(&triage, "TOUCHES rust/x.rs::f#XX_FIXTURE - the rule\n").unwrap();
    std::fs::create_dir_all(root.join("docs/process/XX_FIXTURE")).unwrap();
    std::fs::write(root.join("docs/process/XX_FIXTURE/why.md"), "a\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    std::fs::write(root.join("docs/process/XX_FIXTURE/why.md"), "b\n").unwrap();
    git(&root, &["commit", "-qam", "375 T06"]);
    git(&root, &["update-ref", "refs/l7r/done/375-T06", "HEAD"]);
    let (format, triage) = (format.display().to_string(), triage.display().to_string());
    let said = run(&root, &["procedure-close", "375", "T06", &format, &triage]);
    assert_eq!(said.code, 0, "{}", said.stdout);
    let review: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("plan-review.json")).unwrap())
            .unwrap();
    let evidence = &review["tasks"]["T06"]["evidence"];
    let ok = evidence.get("quiz").is_none() && evidence["triage"] == json!(triage);
    assert!(ok, "{evidence}");
}

// RED FIRST (485 T174): a task whose line the tick archived is closed out from its archived line - 485 T136's row, lost from
// plan-review.json, could not be written again ("T136's line names no one ident in backticks") - and the row is written in the
// record's own form (one-space indent, `pretty`), so a close-out reformats no other line of the file: 3ea992d338's two-space
// rewrite of all 7,433 lines met a later merge and the row was lost.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn an_archived_task_is_closed_out_in_the_record_s_own_form() {
    let root = repo();
    std::fs::create_dir_all(root.join("docs/process/procedures")).unwrap();
    std::fs::write(root.join("docs/process/procedures/conv.md"), CONV).unwrap();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    std::fs::write(dir.join("tasks.md"), "- [ ] T05 the bath\n").unwrap();
    std::fs::write(
        dir.join("tasks-done.md"),
        "- [x] T06 [procedure: conv] convert `XX_FIXTURE`\n",
    )
    .unwrap();
    let format = root.join("format.md");
    std::fs::write(
        &format,
        verdict(&root, "20261212T000000Z", "XX_FIXTURE", 0, ""),
    )
    .unwrap();
    let triage = root.join("triage.md");
    std::fs::write(&triage, "TOUCHES rust/x.rs::f#XX_FIXTURE - the rule\n").unwrap();
    std::fs::create_dir_all(root.join("docs/process/XX_FIXTURE")).unwrap();
    std::fs::write(root.join("docs/process/XX_FIXTURE/why.md"), "a\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    std::fs::write(root.join("docs/process/XX_FIXTURE/why.md"), "b\n").unwrap();
    git(&root, &["commit", "-qam", "375 T06"]);
    git(&root, &["update-ref", "refs/l7r/done/375-T06", "HEAD"]);
    let (format, triage) = (format.display().to_string(), triage.display().to_string());
    let said = run(&root, &["procedure-close", "375", "T06", &format, &triage]);
    assert_eq!(said.code, 0, "{}", said.stdout);
    let text = std::fs::read_to_string(dir.join("plan-review.json")).unwrap();
    let review: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(review["tasks"]["T06"]["as"], "procedure");
    assert!(text.starts_with("{\n \"tasks\""), "{text}");
}

// RED FIRST (490 T68): a later run's bundle holds a changed file in its diff alone, its whole text kept beside it as
// `<IDENT>.files.json`, so text round 1's fix wrote and run 2 judged is text an earlier run saw, not new ground
// (`third_run_classed`); read from the bundle's `### <file>` section alone it was in none.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn text_a_later_run_saw_in_its_diff_alone_is_no_new_ground() {
    let root = repo();
    let common = root.join(".git");
    let card = "docs/process/X_Y/CLAUDE.md";
    bundle(&root, "20261201T000000Z", "X_Y", &[(card, "The rule.\n")]);
    let second = bundle(&root, "20261202T000000Z", "X_Y", &[]);
    let kept = std::path::Path::new(&second).with_extension("files.json");
    std::fs::write(kept, json!({card: "Round 1\nwrote this.\n"}).to_string()).unwrap();
    let third = bundle(&root, "20261203T000000Z", "X_Y", &[]);
    let of = |words: &str| {
        let found = broken(card, words);
        let text = format!("BUNDLE: {third}\nprocess-format: X_Y - 1 finding(s)\n{found}");
        new_ground_run(&common, "X_Y", &text).is_some()
    };
    assert!(!of("Round 1 wrote this."));
    assert!(!of("The rule."));
    assert!(of("Round 2 wrote this."));
}

// RED FIRST (495 T21): `make process-format-bundle` run with no IDENTS wrote 30 bundles, and the one no agent was sent on hid 490
// T92's third verdict as the newest. A bundle no verdict names and no agent was sent on is no run: it is neither the newest nor an
// earlier one that makes a second run a third.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_bundle_no_agent_was_sent_on_is_no_run() {
    let root = repo();
    std::fs::write(root.join("t"), "TOUCHES a.rs::f#X_Y - its rule\n").unwrap();
    let refused = |text: &str| {
        std::fs::write(root.join("f"), text).unwrap();
        let evidence = Evidence {
            format: "f",
            triage: "t",
        };
        refusals(&root, "X_Y", &evidence)
    };
    let last = verdict(&root, "20261202T000000Z", "X_Y", 0, "");
    unjudged(&root, "20261203T000000Z", "X_Y", &[]);
    assert_eq!(refused(&last), Vec::<String>::new());
    // a second run's findings, an undispatched bundle before it, are fixed and run again
    unjudged(&root, "20261130T000000Z", "X_Y", &[]);
    bundle(&root, "20261201T000000Z", "X_Y", &[]);
    let found = broken("docs/process/X_Y/why.md", "New.");
    let got = refused(&verdict(&root, "20261202T000000Z", "X_Y", 1, &found));
    assert!(sole(&got, "does not pass"), "{got:?}");
    // a close-out's saved reply naming the newer bundle makes it the newest, whatever words stand before its BUNDLE line
    let newer = root.join(".git/l7r-process-format/20261203T000000Z/X_Y.md");
    let saved = root.join(".git/l7r-close-out");
    std::fs::create_dir_all(&saved).unwrap();
    let reply = format!("Judged.\nBUNDLE: {}\n", newer.display());
    std::fs::write(saved.join("490-T92-format3.md"), reply).unwrap();
    let got = refused(&last);
    assert!(sole(&got, "is not the verdict on X_Y's newest"), "{got:?}");
}

// The other evidence of a run (495 T21): a process-format agent sent on the bundle, its verdict not yet saved - in a session's own
// `subagents` or a workflow's; an agent of another type whose prompt names the bundle (a runner, a measurer) is none.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_bundle_a_process_format_agent_was_sent_on_is_a_run() {
    let root = repo();
    let common = root.join(".git");
    let projects = root.join("projects");
    let session = projects.join("-p/s1/subagents");
    let sent = |dir: &std::path::Path, agent: &str, kind: &str, bundle: &str| {
        std::fs::create_dir_all(dir).unwrap();
        let meta = json!({"agentType": kind}).to_string();
        std::fs::write(dir.join(format!("agent-{agent}.meta.json")), meta).unwrap();
        let first = json!({"message": {"content": format!("Read the bundle {bundle} and rule the ident in it.")}});
        std::fs::write(
            dir.join(format!("agent-{agent}.jsonl")),
            format!("{first}\n"),
        )
        .unwrap();
    };
    let [own, flow, other, _] =
        ["1", "2", "3", "4"].map(|d| unjudged(&root, &format!("2026120{d}T000000Z"), "X_Y", &[]));
    let all = |text: &str| Runs::read(&common, &projects, "X_Y", text).all;
    assert!(all("").is_empty());
    sent(&session, "a", "process-format", &own);
    sent(
        &session.join("workflows/wf_1"),
        "b",
        "process-format",
        &flow,
    );
    sent(&session, "c", "measure-reader", &other);
    assert_eq!(all(""), ["20261201T000000Z", "20261202T000000Z"]);
    // the verdict in hand names its own bundle
    let runs = all(&format!("BUNDLE: {other}\n"));
    assert_eq!(runs.last().unwrap(), "20261203T000000Z");
}

// RED FIRST (495 T22): a close-out's closing run follows a run that passed, so its findings on text written since are fixed with no
// further run though it is the ident's second; one on text the passed run saw is the arbiter's, and a second run after findings
// is run again.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_run_after_a_passed_one_ends_on_new_ground() {
    let root = repo();
    let card = "docs/process/X_Y/CLAUDE.md";
    bundle(&root, "20261201T000000Z", "X_Y", &[(card, "The rule.\n")]);
    let refused = |previous: &str, words: &str| {
        let at = bundle(&root, "20261202T000000Z", "X_Y", &[]);
        let held = format!("# process-format, X_Y\n\n## The previous run's verdict (/v.md)\n\n````text\n{previous}\n````\n\n## The diff since the previous run\n\nprocess-format: X_Y - 0 finding(s)\n");
        std::fs::write(&at, held).unwrap();
        let found = broken(card, words);
        let text = format!("BUNDLE: {at}\nprocess-format: X_Y - 1 finding(s)\n{found}");
        std::fs::write(root.join("f"), &text).unwrap();
        let evidence = Evidence {
            format: "f",
            triage: "t",
        };
        let got = refusals(&root, "X_Y", &evidence);
        let why = got.into_iter().find(|w| w.starts_with("FORMAT="));
        // `make builder-brief`'s opening check reads the same ending
        let run = new_ground_run(&root.join(".git"), "X_Y", &text);
        assert_eq!(run.is_some(), why.is_none(), "{why:?}");
        why.unwrap_or_default()
    };
    let passed = "BUNDLE: /b.md\nprocess-format: X_Y - 0 finding(s)\nterse_card: HOLDS";
    assert_eq!(refused(passed, "Written since."), "");
    let seen = refused(passed, "The rule.");
    assert!(seen.contains("on text an earlier run saw"), "{seen}");
    let again = refused(&passed.replace("- 0 ", "- 1 "), "Written since.");
    assert!(again.contains("does not pass"), "{again}");
}
