// `make procedure-close` checks each piece of evidence, refuses naming what is missing and writes nothing; on clean evidence it
// writes the task's close-out row, which the tick then reads as its plan review.

use karo_gate_core::ci::fixtures::task_files;
use std::fmt::Write as _;

use serde_json::{json, Value};

use super::super::tests::{feature_at, git, repo, run, PLAN_TASKS};
use super::{ident_of, new_ground_run, recorded, scope_at_hand_in, Evidence, Runs};
use karo_gate_plan::plan::tick_gate;

mod held;
mod runs;
mod sort;
mod waivers;

// [`super::refusals`], the sessions' transcripts those the test wrote, never the machine's own.
fn refusals(root: &std::path::Path, ident: &str, evidence: &Evidence) -> Vec<String> {
    super::refusals(root, &root.join("projects"), ident, evidence)
}

// A verdict naming the bundle at `path` saved beside it, as a run's reply is.
fn judged(path: &std::path::Path) {
    let saved = path.with_file_name("X-verdict.md");
    std::fs::write(saved, format!("BUNDLE: {}\n", path.display())).unwrap();
}

// A process-format reply in the agent's form on the bundle `<root>/.git/karo-process-format/<run>/<ident>.md`, which it writes,
// judged.
fn verdict(root: &std::path::Path, run: &str, ident: &str, findings: usize, extra: &str) -> String {
    let bundle = root.join(".git/karo-process-format").join(run);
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

// The command end to end: refused on each missing piece with the record untouched, then written and read by the tick.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn procedure_close_checks_its_evidence_then_writes_the_row_the_tick_reads() {
    let root = repo();
    std::fs::create_dir_all(root.join("docs/process/procedures")).unwrap();
    std::fs::write(root.join("docs/process/procedures/conv.md"), CONV).unwrap();
    let dir = feature_at(&root, Some(PLAN_TASKS), "375-x");
    task_files(
        &dir,
        "- [ ] T05 the bath\n- [x] T06 [procedure: conv] convert `XX_FIXTURE`\n",
    );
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
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "375 T06"]);
    git(&root, &["update-ref", "refs/karo/done/375-T06", "HEAD"]);
    assert!(!karo_records::features::review_record::path(&dir).exists());
    assert!(!tick_gate(&dir, &root, None, "T06").0);
    let said = close(&format, &triage);
    assert_eq!(said.code, 0, "{}", said.stdout);
    let review: Value = serde_json::from_str(
        &std::fs::read_to_string(karo_records::features::review_record::path(&dir)).unwrap(),
    )
    .unwrap();
    assert_eq!(review["tasks"]["T06"]["as"], "procedure");
    assert!(review["tasks"]["T06"]["evidence"].get("quiz").is_none());
    // the tick's own ask of T06 is its close-out alone; a record with no block verdicts holds the rest of the plan
    let (_, why) = tick_gate(&dir, &root, None, "T06");
    assert!(!why.contains("runs procedure"), "{why}");
    // a second close-out reads the record it wrote and keeps it; a record it cannot write is said
    assert_eq!(close(&format, &triage).code, 0);
    let beside = karo_records::features::review_record::path(&dir).with_extension("tmp");
    std::fs::create_dir(&beside).unwrap();
    let said = close(&format, &triage);
    assert!(
        said.code == 2 && said.stdout.contains("not written"),
        "{}",
        said.stdout
    );
    std::fs::remove_dir(&beside).unwrap();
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
    task_files(
        &dir,
        "- [x] T06 [procedure: conv] convert `A_B` and `C_D`\n",
    );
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
    let dir = feature_at(&root, Some(PLAN_TASKS), "375-x");
    let row = json!({"trigger": "ask:X_Y-format", "ruling": "accept", "why": "w"});
    std::fs::write(dir.join("arbiter.jsonl"), format!("{row}\n")).unwrap();
    let accept = put(
        "fa",
        r#"{"ruling": "accept", "why": "w", "what": "x", "reviewer": "upheld"}"#,
    );
    std::fs::create_dir_all(root.join("tb")).unwrap();
    put("tb/triage.json", r#"{"units": {"a.rs::f#X_Y": {}}}"#);
    assert!(refused(&accept, &put("tb/reply.md", "NONE\n")).is_empty());
    // a triage that found the ident's claims owed nothing names them `checked` beside its reply, NONE or another ident's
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
    // a triage names every claim it read `cited`, those never judged too (owed the process-drift agent and no triage): where the
    // ident's are there and owed it no triage, its NONE or another ident's reply stands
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
    // the ident's claims were shown and the reply names another's alone, a claim of the same bundle: the ident's are cleared
    std::fs::create_dir_all(root.join("tq")).unwrap();
    put(
        "tq/triage.json",
        r#"{"units": {"a.rs::f#X_Y": {}, "a.rs::f#X_YZ": {}}}"#,
    );
    let others = "TOUCHES a.rs::f#X_YZ - another\n";
    assert!(refused(&good_f, &put("tq/reply.md", others)).is_empty());
    // the same reply saved with no triage.json beside it is refused, and the refusal says where to save it
    let alone = refused(&good_f, &put("tq-reply.md", others));
    let said = "no triage.json beside it";
    assert!(alone.len() == 1 && alone[0].contains(said), "{alone:?}");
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

// A decision nothing cites, as a retired one, has no claim a triage could show: any reply whose `cited` lists others' claims alone
// stands for it, and none does for an ident with no directory or where the triage recorded no claim it read.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_decision_nothing_cites_owes_no_triage() {
    let root = repo();
    let put = |name: &str, text: &str| {
        let path = root.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    put("f", &verdict(&root, "20261212T000000Z", "X_Y", 0, ""));
    let others = r#"{"units": {"a.rs::f#X_YZ": {}}, "cited": ["a.rs::f#X_YZ"]}"#;
    put("touched/triage.json", others);
    put("touched/reply.md", "TOUCHES a.rs::f#X_YZ - another\n");
    put("none/triage.json", others);
    put("none/reply.md", "NONE\n");
    put("empty/triage.json", r#"{"units": {}, "cited": []}"#);
    put("empty/reply.md", "NONE\n");
    let refused = |triage: &str| {
        let evidence = Evidence {
            format: "f",
            triage,
        };
        refusals(&root, "X_Y", &evidence).len()
    };
    let all = ["touched/reply.md", "none/reply.md", "empty/reply.md"];
    assert_eq!(all.map(refused), [1, 1, 1]);
    put("docs/process/X_Y/ident.json", "{}\n");
    assert_eq!(all.map(refused), [0, 0, 1]);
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

// A bundle at `<root>/.git/karo-process-format/<run>/<ident>.md` holding each `(file, text)` as `bundle_text` writes it, a heading
// and a fenced block, judged; its path.
fn bundle(root: &std::path::Path, run: &str, ident: &str, files: &[(&str, &str)]) -> String {
    let path = unjudged(root, run, ident, files);
    judged(std::path::Path::new(&path));
    path
}

// [`bundle`], no verdict naming it and no agent sent on it.
fn unjudged(root: &std::path::Path, run: &str, ident: &str, files: &[(&str, &str)]) -> String {
    let dir = root.join(".git/karo-process-format").join(run);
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

// The stopping rule's third run passes where its findings are all on new ground (text a fix wrote, or a file new to the bundle),
// which are fixed with no further run (`new_ground_fixed`). One on text an earlier run saw is the round arbiter's, and a first or
// second run's findings are fixed and run again.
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
    // two passages quoted on one WORDS line are classed each alone, in each form of joining them: as one string the pair stands in
    // no bundle, so a passage an earlier run saw would pass as new ground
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

// A WORDS line that stands whole in the run it was judged on is one passage, however many quotations it holds: 524 T46's closing
// run quoted one line a fix wrote, whose own quotation `every such pointer resolves` an earlier run had seen, and the record was
// refused for that phrase (S1420). The same words standing apart in the judged text are two passages, each classed alone.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn words_that_stand_whole_in_the_judged_run_are_one_passage() {
    let card = "docs/process/X_Y/CLAUDE.md";
    let words = "The text stands (\"a comment\" and \"every pointer resolves\"; \"at the gate\")";
    let ends = |first: &str, last: &str| {
        let root = repo();
        bundle(&root, "20261201T000000Z", "X_Y", &[(card, first)]);
        bundle(&root, "20261202T000000Z", "X_Y", &[(card, "x\n")]);
        let third = bundle(&root, "20261203T000000Z", "X_Y", &[(card, last)]);
        let text = format!(
            "BUNDLE: {third}\nprocess-format: X_Y - 1 finding(s)\n{}",
            broken(card, words)
        );
        std::fs::write(root.join("f"), &text).unwrap();
        let evidence = Evidence {
            format: "f",
            triage: "t",
        };
        let refused = refusals(&root, "X_Y", &evidence)
            .iter()
            .any(|w| w.starts_with("FORMAT="));
        let run = new_ground_run(&root.join(".git"), &root.join("projects"), "X_Y", &text);
        assert_eq!(run.is_none(), refused, "the two readers agree");
        !refused
    };
    let old = "So every pointer resolves.\n";
    let wrapped = words.replace(" and ", "\nand ");
    assert!(ends(old, &wrapped));
    assert!(!ends(&wrapped, &wrapped));
    assert!(!ends(old, "A comment.\nSo every pointer resolves.\n"));
}

// `make builder-brief`'s opening check reads the verdict that ends the rule by `new_ground_fixed` too, given its run and the file
// of each finding. None for a second run's verdict, one not on the newest bundle, one with a finding an earlier run saw or naming
// no file, one counting nothing and one of another ident.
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
    let of = |text: &str| new_ground_run(&common, &root.join("projects"), "X_Y", text);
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

// The stopping rule's `old_text_to_arbiter` makes the round arbiter's ruling on the format trigger bind whatever its value, so
// `continue` (no further run, the fixes made) and `process-fault` stand as the format verdict as `accept` does; `change-route`, or
// JSON with no ruling, is no ruling on it.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn any_arbiter_ruling_on_the_format_trigger_is_the_format_verdict() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), "375-x");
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

// `RULED=<trigger>`, a round arbiter's accept naming the task, waives the scope refusals of the files its `what` names by path,
// recorded in the row; any other ruling, or one naming no task, is refused, and the format and triage are checked as ever.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_round_arbiter_s_accept_waives_the_scope_files_it_names() {
    let root = repo();
    std::fs::create_dir_all(root.join("docs/process/procedures")).unwrap();
    std::fs::write(root.join("docs/process/procedures/conv.md"), CONV).unwrap();
    let dir = feature_at(&root, Some(PLAN_TASKS), "375-x");
    task_files(&dir, "- [x] T06 [procedure: conv] convert `XX_FIXTURE`\n");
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
        assert!(!karo_records::features::review_record::path(&dir).exists());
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
    let review: Value = serde_json::from_str(
        &std::fs::read_to_string(karo_records::features::review_record::path(&dir)).unwrap(),
    )
    .unwrap();
    let row = &review["tasks"]["T06"];
    assert_eq!(row["evidence"]["ruled"], "ask:t06-close");
    assert_eq!(row["evidence"]["waived"], json!(["docs/e.md", "rust/d.rs"]));
}

// The hand-in's reading of the same scope, over the base and the tree about to be committed: each file out of it is named, but one
// an accept of the task names by path. Another ident's `refs.json`, the hand-in's to write, stands; a base git cannot read, or a
// line naming no one ident, is a refusal.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn the_scope_at_the_hand_in_is_the_close_out_s() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), "375-x");
    let tasks =
        "- [ ] T06 [procedure: conv] convert `XX_FIXTURE`\n- [ ] T07 [procedure: conv] convert\n";
    task_files(&dir, tasks);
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
    // its close-out may write the records its own steps do, no more
    let own = karo_records::procedure::close_out::title("375", "T06", "XX_FIXTURE");
    task_files(&dir, format!("{tasks}- [ ] T08 {own}\n"));
    std::fs::create_dir_all(root.join("docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements"))
        .unwrap();
    std::fs::write(
        root.join("docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/f.md"),
        "a figure\n",
    )
    .unwrap();
    git(&root, &["add", "-A"]);
    let wider = git(&root, &["write-tree"]);
    let ask = |t: &str| scope_at_hand_in(&root, &dir, ("HEAD^", wider.trim()), t);
    assert_eq!(ask("T08"), both);
    assert!(ask("T06")
        .iter()
        .any(|w| w.starts_with("docs/process/CLOSE_OUT")));
    let unnamed = at("HEAD^", "T07");
    assert_eq!(
        unnamed,
        ["T07's line names no one ident in backticks (plan D4)"]
    );
}

// The close-out records on its format verdict and triage alone: no quiz is asked, and none is in the row.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn procedure_close_records_with_no_quiz() {
    let root = repo();
    std::fs::create_dir_all(root.join("docs/process/procedures")).unwrap();
    std::fs::write(root.join("docs/process/procedures/conv.md"), CONV).unwrap();
    let dir = feature_at(&root, Some(PLAN_TASKS), "375-x");
    task_files(&dir, "- [x] T06 [procedure: conv] convert `XX_FIXTURE`\n");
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
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "375 T06"]);
    git(&root, &["update-ref", "refs/karo/done/375-T06", "HEAD"]);
    let (format, triage) = (format.display().to_string(), triage.display().to_string());
    let said = run(&root, &["procedure-close", "375", "T06", &format, &triage]);
    assert_eq!(said.code, 0, "{}", said.stdout);
    let review: Value = serde_json::from_str(
        &std::fs::read_to_string(karo_records::features::review_record::path(&dir)).unwrap(),
    )
    .unwrap();
    let evidence = &review["tasks"]["T06"]["evidence"];
    let ok = evidence.get("quiz").is_none() && evidence["triage"] == json!(triage);
    assert!(ok, "{evidence}");
}

// A task whose line the tick archived is closed out from its archived line, since a row lost from the plan review record must be able to
// be written again. The row is written in the record's own form (one-space indent, `pretty`), so a close-out reformats no other
// line of the file: a rewrite of every line conflicts with other work on the record, and a row can be lost in that merge.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn an_archived_task_is_closed_out_with_its_close_out_task() {
    let root = repo();
    std::fs::create_dir_all(root.join("docs/process/procedures")).unwrap();
    std::fs::write(root.join("docs/process/procedures/conv.md"), CONV).unwrap();
    let dir = feature_at(&root, Some(PLAN_TASKS), "375-x");
    // its close-out task, open in the successor of a feature at its cap, takes the same record
    let own = karo_records::procedure::close_out::title("375", "T06", "XX_FIXTURE");
    task_files(&dir, "- [ ] T05 the bath\n");
    let next = root.join("specs/open/features/376-y");
    std::fs::create_dir_all(&next).unwrap();
    task_files(&next, format!("- [ ] T09 {own}\n"));
    std::fs::write(dir.join("spec.md"), "**Successors**: 376\n").unwrap();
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
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "375 T06"]);
    git(&root, &["update-ref", "refs/karo/done/375-T06", "HEAD"]);
    let (format, triage) = (format.display().to_string(), triage.display().to_string());
    let said = run(&root, &["procedure-close", "375", "T06", &format, &triage]);
    assert_eq!(said.code, 0, "{}", said.stdout);
    let text = std::fs::read_to_string(karo_records::features::review_record::path(&dir)).unwrap();
    let review: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(review["tasks"]["T06"]["as"], "procedure");
    let there =
        std::fs::read_to_string(karo_records::features::review_record::path(&next)).unwrap();
    let there: Value = serde_json::from_str(&there).unwrap();
    assert_eq!(there["tasks"]["T09"], review["tasks"]["T06"]);
    assert!(said.stdout.contains("with its close-out task 376 T09"));
}
