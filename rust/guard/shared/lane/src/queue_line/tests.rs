use super::*;

const QUEUE: &str = "# the queue\n\nT1 fix crates=rust/guard files=- note=the first, with files=none\nT2,T3 build-half jobs=2 crates=rust/gate/crates/task/ files=Makefile,docs/guards.md waits=T1,GM,alone\nT4\tmeasurement measures=4 load=1 files=-\n";

// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn a_line_is_read_field_by_field_and_written_back_as_it_was_read() {
    let q = parse(QUEUE).unwrap();
    assert_eq!(q.len(), 3);
    assert_eq!(
        (q[0].line, q[0].name(), q[0].kind.as_str()),
        (3, "T1".to_owned(), "fix")
    );
    assert_eq!(q[0].crates, vec!["rust/guard"]);
    assert!(q[0].files.is_empty() && q[0].waits.is_empty() && !q[0].gm && !q[0].alone);
    assert_eq!(q[0].note, "the first, with files=none");
    assert_eq!(q[1].tasks, vec!["T2", "T3"]);
    assert_eq!(q[1].crates, vec!["rust/gate/crates/task"]);
    assert_eq!(q[1].files, vec!["Makefile", "docs/guards.md"]);
    assert_eq!(
        (q[1].waits.clone(), q[1].gm, q[1].alone),
        (vec!["T1".to_owned()], true, true)
    );
    assert_eq!(
        (q[2].measures.as_str(), q[2].load, q[2].line),
        ("4", true, 5)
    );
    // each line written back reads as the same entry
    for e in &q {
        let again = parse(&e.text()).unwrap();
        assert_eq!(
            Entry {
                line: e.line,
                ..again[0].clone()
            },
            *e
        );
    }
    assert_eq!(
        q[0].text(),
        "T1 fix crates=rust/guard files=- note=the first, with files=none"
    );
    assert_eq!(
        q[1].text(),
        "T2,T3 build-half jobs=2 crates=rust/gate/crates/task files=Makefile,docs/guards.md waits=T1,GM,alone"
    );
    assert_eq!(
        q[2].text(),
        "T4 measurement measures=4 load=1 crates=- files=-"
    );
}

// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn an_entry_s_procedure_is_read_and_written_back_and_a_bad_name_refused() {
    // the procedure its task's line names, copied by make queue-add
    let line =
        "T7 fix crates=- files=docs/a.md procedure=process-decision-conversion waits=T1 note=x";
    let q = parse(line).unwrap();
    assert_eq!(q[0].procedure, "process-decision-conversion");
    assert_eq!(q[0].text(), line);
    let refused = parse("T7 fix files=- procedure=Big").unwrap_err();
    assert!(refused.contains("`procedure=Big` is no field of an entry"));
}

// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn an_entry_s_command_is_the_brief_it_asks_for() {
    let q = parse(QUEUE).unwrap();
    assert_eq!(
        q[0].command("451"),
        "make builder-brief T=T1 F=451 KIND=fix CRATE=\"rust/guard\" ENTRY=1"
    );
    assert_eq!(
        q[1].command("451"),
        "make builder-brief T=T2,T3 F=451 KIND=build-half JOBS=2 CRATE=\"rust/gate/crates/task\" ENTRY=1"
    );
    assert_eq!(
        q[2].command("9"),
        "make builder-brief T=T4 F=9 KIND=measurement MEASURES=4 LOAD=1 ENTRY=1"
    );
}

// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn a_malformed_line_is_an_error_naming_the_line() {
    let bad = [
        ("T1 fix", "2 field(s) found, at least 3 expected"),
        ("T1", "1 field(s) found"),
        ("task1 fix files=-", "`task1` is no task or bundle"),
        ("T fix files=-", "`T` is no task or bundle"),
        (", fix files=-", "`,` is no task or bundle"),
        (
            "T1 repair files=-",
            "`repair` is no kind (fix, measurement, build-half, closing-half)",
        ),
        ("T1 fix files", "`files` is no key=value field"),
        ("T1 fix files=- files=a", "`files=` is given twice"),
        ("T1 fix files=- jobs=4", "`jobs=4` is no field of an entry"),
        (
            "T1 fix files=- measures=many",
            "`measures=many` is no field",
        ),
        ("T1 fix files=- load=yes", "`load=yes` is no field"),
        (
            "T1 fix files=- waits=T2,soon",
            "`waits=T2,soon` is no field",
        ),
        ("T1 fix files=- after=T2", "`after=T2` is no field"),
        ("T1 fix jobs=1", "names neither crates= nor files="),
        ("T1 measurement files=-", "a measurement names measures="),
    ];
    for (line, why) in bad {
        let said = parse(&format!("# head\n{line}\n")).unwrap_err();
        assert!(said.starts_with("queue.txt line 2: "), "{said}");
        assert!(said.contains(why), "{line}: {said}");
        assert!(said.ends_with(line), "{said}");
    }
    // every bad line is named, not the first alone
    let two = parse("T1 fix\nT2 fix files=-\nT3 mend files=-\n").unwrap_err();
    assert_eq!(two.lines().count(), 2);
    assert!(two.contains("line 1: ") && two.contains("line 3: "));
}

// A moved line's `waits=477:T5` is read, kept and written back as it was read.
// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn a_qualified_wait_is_read_and_written_back() {
    let q = parse("T3 fix files=a waits=477:T5,T1,GM\n").unwrap();
    assert_eq!(q[0].waits, vec!["477:T5", "T1"]);
    assert!(q[0].gm);
    assert_eq!(q[0].text(), "T3 fix crates=- files=a waits=477:T5,T1,GM");
    // a qualified word that names no task, or no feature number, is no wait
    assert!(parse("T3 fix files=a waits=477:X5\n").is_err());
    assert!(parse("T3 fix files=a waits=x:T5\n").is_err());
    assert!(parse("T3 fix files=a waits=:T5\n").is_err());
}

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_gm_wait_names_its_question_by_id_or_by_none() {
    let q = parse("T3 fix files=a waits=GM:Q2,T1\nT4 fix files=b waits=GM\n").unwrap();
    assert_eq!(q[0].text(), "T3 fix crates=- files=a waits=T1,GM:Q2");
    assert!(q[0].gm && q[1].gm);
    assert_eq!(q[1].text(), "T4 fix crates=- files=b waits=GM");
    for bad in ["GM:468", "GM:Qx", "GM:#2", "GM:x#2", "GM:468#"] {
        let why = parse(&format!("T3 fix files=a waits={bad}\n")).unwrap_err();
        assert!(why.contains("is no field of an entry"), "{bad}: {why}");
    }
}

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_lane_wait_names_a_batch_or_a_repair() {
    let q = parse("T3 fix files=a waits=lane:r164,T1\nT4 fix files=b waits=lane:lane-9,lane:r2\n")
        .unwrap();
    assert_eq!(q[0].text(), "T3 fix crates=- files=a waits=T1,lane:r164");
    assert_eq!(q[0].lane, ["r164"]);
    assert_eq!(
        q[1].text(),
        "T4 fix crates=- files=b waits=lane:lane-9,lane:r2"
    );
    for bad in ["lane:", "lane:a/b", "lane:a.b", "lane"] {
        let why = parse(&format!("T3 fix files=a waits={bad}\n")).unwrap_err();
        assert!(why.contains("is no field of an entry"), "{bad}: {why}");
    }
}

// Catches a closed task's entry left in the queue, an open task's lost with it, and a queue of another form rewritten.
// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn a_closed_task_s_entries_are_taken_out_and_every_other_line_stays() {
    let dir = l7r_base::tempdir::TempDir::new("queue-line-out");
    let d = dir.path();
    assert_eq!(take_out(d, &["S1"]), Ok(false));
    let at = d.join(QUEUE_FILE);
    let text = "# S1 fix files=-\nS1 build-half files=a\nS1 closing-half files=a\nS2,S1 fix files=b note=S1 with it\nS10 fix files=- waits=S1\nS1 no entry\nS3 fix files=-";
    std::fs::write(&at, text).unwrap();
    assert_eq!(take_out(d, &["S1", "S3"]), Ok(true));
    let kept =
        "# S1 fix files=-\nS2 fix files=b note=S1 with it\nS10 fix files=- waits=S1\nS1 no entry\n";
    assert_eq!(std::fs::read_to_string(&at).unwrap(), kept);
    assert_eq!(take_out(d, &["S1", "S3"]), Ok(false));
    std::fs::remove_file(&at).unwrap();
    std::fs::create_dir(&at).unwrap();
    assert!(take_out(d, &["S1"]).is_err());
}
