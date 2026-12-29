// The close-out's own uncommitted work, asked its scope before the record.

use super::*;

// A close-out's fix round that changed another decision's directory and a Rust file is refused, each file named and no row written,
// where only the hand-in used to refuse it. What the close-out may change, staged or not, is passed: its ident's directory, a
// comment citing the ident, and the tasks it files. The tree's own index is left as it was. A tree whose work git cannot read is
// refused.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.scope_asked_at_hand_in.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_close_out_s_own_work_out_of_scope_is_refused_at_the_record() {
    let root = repo();
    let put = |p: &str, text: &str| {
        let to = root.join(p);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(to, text).unwrap();
    };
    put("docs/process/procedures/conv.md", CONV);
    let dir = feature_at(&root, Some(PLAN_TASKS), "375-x");
    let own = karo_records::procedure::close_out::title("375", "T06", "XX_FIXTURE");
    task_files(
        &dir,
        format!("- [ ] T06 [procedure: conv] convert `XX_FIXTURE`\n- [ ] T08 {own}\n"),
    );
    let said = verdict(&root, "20261212T000000Z", "XX_FIXTURE", 0, "");
    put("format.md", &said);
    put("triage.md", "TOUCHES rust/x.rs::f#XX_FIXTURE - the rule\n");
    put("docs/process/XX_FIXTURE/why.md", "a\n");
    put("docs/process/Y_OTHER/why.md", "a\n");
    let cited =
        |c: &str, body: &str| format!("// {c}\n// PROCESS: XX_FIXTURE\nfn f() {{{body}}}\n");
    put("rust/x.rs", &cited("one", ""));
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    put("docs/process/XX_FIXTURE/why.md", "b\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "375 T06"]);
    git(&root, &["update-ref", "refs/karo/done/375-T06", "HEAD"]);
    let (format, triage) = (root.join("format.md"), root.join("triage.md"));
    let (format, triage) = (format.display().to_string(), triage.display().to_string());
    let close = || run(&root, &["procedure-close", "375", "T06", &format, &triage]);
    let record = karo_records::features::review_record::path(&dir);

    put("docs/process/XX_FIXTURE/why.md", "c\n");
    put("docs/process/Y_OTHER/why.md", "c\n");
    git(&root, &["add", "-A"]);
    put("rust/x.rs", &cited("two", " g(); "));
    put("specs/open/features/375-x/filed.md", "a task\n");
    let staged = git(&root, &["diff", "--cached", "--name-only"]);
    let said = close();
    let named: Vec<&str> = said
        .stdout
        .lines()
        .filter(|l| l.contains("T08's work, uncommitted in "))
        .collect();
    let ok = said.code == 1
        && named.len() == 2
        && named[0].contains(": docs/process/Y_OTHER/why.md is outside")
        && named[1].contains(": rust/x.rs ");
    assert!(ok, "{}", said.stdout);
    assert!(!record.exists());
    assert_eq!(git(&root, &["diff", "--cached", "--name-only"]), staged);

    put("docs/process/Y_OTHER/why.md", "a\n");
    put("rust/x.rs", &cited("two", ""));
    let index = root.join(".git/index");
    std::fs::rename(&index, root.join(".git/index-away")).unwrap();
    let said = close();
    let ok = said.code == 1 && said.stdout.contains("the work's scope could not be read");
    assert!(ok, "{}", said.stdout);
    std::fs::rename(root.join(".git/index-away"), &index).unwrap();

    let said = close();
    assert_eq!(said.code, 0, "{}", said.stdout);
    let row: Value = serde_json::from_str(&std::fs::read_to_string(record).unwrap()).unwrap();
    assert_eq!(row["tasks"]["T08"], row["tasks"]["T06"]);
}
