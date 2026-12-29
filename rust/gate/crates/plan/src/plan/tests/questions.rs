// A section's question lists at `make decide`, in the reviewer's bundle, after its verdict and in `make plan-section`.

use std::path::Path;

use serde_json::json;

use super::super::sections::{digest, task_sections};
use super::super::status::{owed_for, task_current};
use super::{feature_at, git, repo, run, write_json};

const PAGE: &str = "docs/process/question-lists/measurements.md";
const HEAD: &str = "## T05 the bath\n\n- the bath by the door\n\n";
const LIST: &str = "### T05 Questions: Measurement, quick count (docs/process/question-lists/measurements.md)\n\nHow to answer: x. Asked: 1, 10.\n\n1. **What will be decided from it?** (when: before)\n   - **Answer**: RN-213 waits for it.\n10. **Is everything that was asked answered, and the rest written down?** (when: after)\n   - **Answer**: <what>\n   - **Trial**: <yes or no>\n\n**What this list cost**: <minutes>\n";

// The page of the list, in a test's repository.
fn put_page(root: &Path) {
    let page = super::super::questions::tests::root().join(PAGE);
    let to = root.join(PAGE);
    std::fs::create_dir_all(to.parent().unwrap()).unwrap();
    std::fs::copy(page, to).unwrap();
}

// Would catch: a speed-up's reviewer not told what refuses its sum, and one of other work told of a sum it does not hold.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.reviewer_judges.
#[test]
fn the_reviewer_of_a_speed_up_is_told_what_refuses_its_sum() {
    let root = repo();
    let line = "**Should take.** 3 git starts at 15 ms, 0.045 processor seconds (GUESS)\n\n";
    for (more, told) in [(line, true), ("", false)] {
        feature_at(&root, Some(&format!("{HEAD}{more}")), None, "375-x");
        let said = run(&root, &["decide", "375", "T05"]);
        let at = said.stdout.split_once("read ").expect(&said.stderr).1;
        let at = at.split_once("MANIFEST.md").unwrap().0;
        let manifest = std::fs::read_to_string(Path::new(at).join("MANIFEST.md")).unwrap();
        assert_eq!(manifest.contains("(1) a time with no size"), told);
    }
}

// Would catch: `make decide` refusing a small speed-up for its sum with the refusal counted nowhere, or a passed one counted.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none.
#[test]
fn decide_counts_a_refusal_over_a_small_speed_up_s_sum() {
    let root = repo();
    let dir = root.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::create_dir_all(root.join("specs/open/features")).unwrap();
    let decide = |line: &str| {
        let text = format!("---\nid: S7\ntitle: a start less\ntype: Speed-up\nkind: speed/tooling\nresearch: rendering\n---\n\n### S7 (it)\n\n**Small change.** Fewer starts.\n\n**Aims.** (1) no complaint (2) no amount (3) `a.log` shows the cause gone\n\n{line}\n");
        std::fs::write(dir.join("S7.md"), text).unwrap();
        run(&root, &["decide", "standalone", "S7"])
    };
    let kept =
        || std::fs::read_to_string(root.join(".git/karo-speed-aims.jsonl")).unwrap_or_default();
    let refused = decide("");
    let why = "`**Should take.**` is not written";
    assert!(refused.stderr.contains(why), "{}", refused.stderr);
    assert_eq!(kept().lines().count(), 1);
    assert!(kept().contains("\"S7\""));
    let said = decide("**Should take.** 3 git starts at 15 ms, 0.045 processor seconds");
    assert!(!said.stderr.contains(why), "{}", said.stderr);
    assert_eq!(kept().lines().count(), 1);
}

// Would catch: a section sent to its review with a question open that is due before the work, its own or that of a task built inside it;
// and a bundle whose reviewer is not told to judge the answers, or not shown what settles them.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked, QUESTIONS_ANSWERED_IN_PROPORTION.reviewer_judges.
#[test]
fn decide_asks_the_answers_due_and_the_reviewer_judges_them() {
    let root = repo();
    put_page(&root);
    let bare = LIST.replace("RN-213 waits for it.", "Yes.");
    feature_at(&root, Some(&format!("{HEAD}{bare}")), None, "375-x");
    let refused = run(&root, &["decide", "375", "T05"]);
    assert_eq!(refused.code, 2, "{}", refused.stdout);
    let why =
        "T05's questions due before the work are not all answered - Measurement: 1 names nothing";
    assert!(refused.stderr.contains(why), "{}", refused.stderr);

    let inner = format!("## T06 the wells\n\n{}", LIST.replace("T05", "T06"));
    let built = format!("{HEAD}Built here: T06 - the wells\n\n{LIST}\n{inner}");
    feature_at(&root, Some(&built), None, "375-x");
    let refused = run(&root, &["decide", "375", "T05"]);
    let why = "Measurement: not in T05's section, where T06 is built";
    assert!(refused.stderr.contains(why), "{}", refused.stderr);

    feature_at(&root, Some(&format!("{HEAD}{LIST}")), None, "375-x");
    let said = run(&root, &["decide", "375", "T05"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said
        .stdout
        .contains("nothing in the repository but what an answer names."));
    let at = said.stdout.split_once("read ").unwrap().1;
    let manifest = Path::new(at.split_once("MANIFEST.md").unwrap().0);
    let read = |name: &str| std::fs::read_to_string(manifest.join(name)).unwrap();
    assert!(read("MANIFEST.md").contains("what ONE OR TWO of the answers name"));
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.aim_asked_first: the reviewer rules on the aim by name, and blocks one that hides a fault.
    for words in [
        "`Aim 1`: work begun by a complaint",
        "`Aim 2`: the thing",
        "`Aim 3`: the change takes the cause away",
        "hides a\nfault in place of mending it is `narrowing` and NOT LEGITIMATE",
    ] {
        assert!(read("MANIFEST.md").contains(words), "{words}");
    }
    assert!(read("blocks.md").contains("RN-213 waits for it."));
    assert!(
        read("blocks.md").contains("   - **SETTLED BY**: one or two sentences, before the start")
    );

    feature_at(&root, Some(HEAD), None, "375-x");
    let said = run(&root, &["decide", "375", "T05"]);
    assert!(
        said.stdout.contains("nothing in the repository."),
        "{}",
        said.stderr
    );
}

// Would catch: a CLEAR voided by the answers written once the work is done, or standing over an answer changed since the review.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.later_answers_void_nothing.
#[test]
fn an_answer_due_after_the_work_leaves_the_verdict_standing() {
    let root = repo();
    let plan = format!("{HEAD}{LIST}");
    let dir = feature_at(&root, Some(&plan), None, "375-x");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    let sha = digest(task_sections(&plan)["T05"].as_bytes());
    let verdict = json!({"section_sha256": sha, "decisions": []});
    let src = write_json(&root, "v.json", &verdict);
    let said = run(
        &root,
        &["record-task", "375", "T05", &src, "--as", "spec-fidelity"],
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    let review: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(karo_records::features::review_record::path(&dir)).unwrap(),
    )
    .unwrap();
    let history = super::super::history::History::new(&dir.join("plan.md"), "HEAD");
    let stands = |plan: &str| {
        std::fs::write(dir.join("plan.md"), plan).unwrap();
        (
            task_current(&review, plan, "T05", Some(&history)),
            owed_for(&dir, &["T05"]).is_none(),
        )
    };
    let done = plan
        .replace("<what>", "all of it, in `results.md` of 2026-12-25,\n     and nothing is left over from the first count")
        .replace("<yes or no>", "cheap look settled it: yes; changed what was done: no")
        .replace("<minutes>", "9 minutes, 4,000 tokens");
    assert_eq!(stands(&plan), (true, true));
    assert_eq!(stands(&done), (true, true));
    // and block by block, as `make plan-delta` judges it
    let delta = || run(&root, &["delta", "375"]);
    let said = delta();
    assert!(!said.stdout.contains("-blocks-"), "{}", said.stdout);
    // and `make decide` sends the section to no reviewer again
    let decided = run(&root, &["decide", "375", "T05"]);
    let told = format!("{}{}", decided.stdout, decided.stderr);
    assert!(decided.stdout.contains("T05's section stands"), "{told}");
    let changed = done.replace(
        "RN-213 waits for it.",
        "S12 will choose the cheaper of the two ways.",
    );
    assert_eq!(stands(&changed), (false, false));
    let said = delta();
    assert!(said.stdout.contains("-blocks-"), "{}", said.stdout);
}

// Would catch: a builder who reads a task by `make plan-section` never shown its questions, or not what settles them.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
#[test]
fn plan_section_prints_what_settles_each_question_of_a_stub_too() {
    let root = repo();
    put_page(&root);
    let dir = root.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::create_dir_all(root.join("specs/open/features")).unwrap();
    let list = super::super::questions::tests::block("Measurement", &["quick count"]);
    let stub = super::super::template::TEMPLATE.replace("{T}", "S7");
    let text = format!(
        "---\nid: S7\ntitle: a count\ntype: Measurement\n---\n\n{stub}{}",
        list.replace("T07", "S7")
    );
    std::fs::write(dir.join("S7.md"), text).unwrap();
    let said = super::super::show::show(&dir, "S7", false, true);
    assert!(said.contains("S7: no plan section for S7"), "{said}");
    assert_eq!(said.matches("   - **SETTLED BY**: ").count(), 4, "{said}");
    assert_eq!(
        said.matches("### S7 Questions: Measurement, quick count")
            .count(),
        1
    );
}

// Would catch: a builder who owes no answer made to read every list, one who has begun a list or owes the questions on a process change
// not shown them, and a list set aside that nothing names.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
#[test]
fn a_list_nobody_has_begun_is_named_and_printed_only_when_asked_for() {
    use super::super::questions::{change_block, tests};
    let root = repo();
    put_page(&root);
    let change = "docs/process/tooling-checklist.md";
    std::fs::copy(tests::root().join(change), root.join(change)).unwrap();
    let dir = root.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::create_dir_all(root.join("specs/open/features")).unwrap();
    let stub = super::super::template::TEMPLATE.replace("{T}", "S7");
    let list = tests::block("Measurement", &["quick count"]).replace("T07", "S7");
    let block = change_block(&root, "none").unwrap().replace("{T}", "S7");
    let put = |stub: &str, list: &str| {
        let head = "---\nid: S7\ntitle: a count\ntype: Measurement\n---\n\n";
        std::fs::write(dir.join("S7.md"), format!("{head}{stub}{list}{block}")).unwrap();
    };
    let shown = |more: &[&str]| {
        let words = [&["section", "standalone-tasks", "S7"], more].concat();
        run(&root, &words).stdout
    };
    let named = "S7: question lists not begun: Measurement. ";
    let (count, process) = (
        "### S7 Questions: Measurement,",
        "### S7 Questions: Process change,",
    );
    // the stub, and a section written over it
    let written = "### S7 (the bath)\n\n- **Approach**: the bath by the door.\n";
    for stub in [stub.as_str(), written] {
        put(stub, &list);
        let brief = shown(&[]);
        assert!(brief.contains(named), "{brief}");
        assert!(brief.contains("`make plan-section T=S7 LISTS=1`"));
        assert!(!brief.contains(count), "{brief}");
        assert!(brief.contains(process), "{brief}");
        assert_eq!(brief.matches("**SETTLED BY**").count(), 6, "{brief}");
        for more in [&["--lists"][..], &["--cited", "--lists"]] {
            let whole = shown(more);
            assert!(!whole.contains(named), "{whole}");
            assert!(whole.contains(count) && whole.contains(process), "{whole}");
            assert_eq!(whole.matches("**SETTLED BY**").count(), 10, "{whole}");
        }
    }
    // the form of an answer, beside the lists named and the lists printed
    let form = "Each answer names what was seen, as code or a test's name in backquotes, ";
    for more in [&[][..], &["--lists"][..]] {
        assert_eq!(shown(more).matches(form).count(), 1);
    }
    // one answer written: its builder is at work on the list
    let begun = list.replacen(
        "<one or two sentences naming what you saw>",
        "RN-213 waits.",
        1,
    );
    assert_ne!(begun, list);
    put(written, &begun);
    let brief = shown(&[]);
    assert!(brief.contains(count) && !brief.contains(named), "{brief}");
}
