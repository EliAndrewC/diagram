// A measurement saved is owed the entry that names it, wherever that entry is kept.

use super::*;

// A measurement this delta saves is refused until an entry of `docs/process/process-decisions.md` or `docs/process/audits/` names it - its directory, a file in it, or a loose file.
// Asserts DECISION_RECORDED_WHERE_MADE.measurement_named.
#[test]
fn a_measurement_saved_without_its_decision_is_refused_until_an_entry_names_it() {
    let dir = base("measured");
    put(
        &dir,
        "docs/process/NO_POLLING/measurements/2026-12-01/old/results.md",
        "old\n",
    );
    commit(&dir);
    // a measurement already in the base owes nothing here; a new one is refused with both places an entry goes
    put(
        &dir,
        "docs/process/NO_POLLING/measurements/2026-12-01/levers/results.md",
        "r\n",
    );
    put(
        &dir,
        "docs/process/NO_POLLING/measurements/2026-12-01/levers/run.py",
        "p\n",
    );
    put(
        &dir,
        "docs/process/NO_POLLING/measurements/2026-12-01/loose-run.md",
        "l\n",
    );
    let said = judged(&dir);
    assert_eq!(said.code, 1, "{said:?}");
    for want in [
        "measurement `docs/process/NO_POLLING/measurements/2026-12-01/levers/`",
        "measurement `docs/process/NO_POLLING/measurements/2026-12-01/loose-run.md`",
        "docs/process/process-decisions.md",
        "docs/process/audits/<slug>.md",
    ] {
        assert!(said.stderr.contains(want), "{want}: {}", said.stderr);
    }
    assert!(!said.stderr.contains("/old/"), "{}", said.stderr);
    // a name that only starts like it is not its name; the directory named, and a file in the other, pass
    put(
        &dir,
        "docs/process/process-decisions.md",
        "## x\n\nmeasured: docs/process/NO_POLLING/measurements/2026-12-01/levers-two/ and docs/process/NO_POLLING/measurements/2026-12-01/loose-run.md.\n",
    );
    let said = judged(&dir);
    assert!(
        said.stderr.contains("2026-12-01/levers/`") && !said.stderr.contains("loose-run"),
        "{}",
        said.stderr
    );
    put(
        &dir,
        "docs/process/audits/m.md",
        &ENTRY.replace(
            "why\n",
            "why: docs/process/NO_POLLING/measurements/2026-12-01/levers/run.py\n",
        ),
    );
    let said = judged(&dir);
    assert_eq!(said.code, 0, "{said:?}");
    assert!(said.stdout.contains("2 measurement(s)"), "{}", said.stdout);
}

// A results file saved into a measurement directory the base already holds is judged too: refused while no entry names that directory,
// passed once one does.
// Asserts DECISION_RECORDED_WHERE_MADE.measurement_named.
#[test]
fn a_file_added_to_an_unnamed_existing_measurement_is_refused() {
    let dir = base("measured-later");
    put(
        &dir,
        "docs/process/NO_POLLING/measurements/2026-12-01/old/results.md",
        "old\n",
    );
    commit(&dir);
    put(
        &dir,
        "docs/process/NO_POLLING/measurements/2026-12-01/old/later.txt",
        "later\n",
    );
    let said = judged(&dir);
    assert_eq!(said.code, 1, "{said:?}");
    assert!(
        said.stderr
            .contains("measurement `docs/process/NO_POLLING/measurements/2026-12-01/old/`"),
        "{}",
        said.stderr
    );
    put(
        &dir,
        "docs/process/process-decisions.md",
        "declined: docs/process/NO_POLLING/measurements/2026-12-01/old/\n",
    );
    assert_eq!(judged(&dir).code, 0);
}

// The replay over a past delta reads the decisions record and the register at its head, and with no register refuses every measurement it
// saves.
// Asserts DECISION_RECORDED_WHERE_MADE.measurement_named.
#[test]
fn the_replay_reads_a_measurements_entry_at_its_head() {
    let dir = base("measured-replay");
    let root = dir.display().to_string();
    put(
        &dir,
        "docs/process/NO_POLLING/measurements/2026-12-01/a/results.md",
        "a\n",
    );
    put(
        &dir,
        "docs/process/NO_POLLING/measurements/2026-12-01/b.md",
        "b\n",
    );
    put(
        &dir,
        "docs/process/process-decisions.md",
        "declined: docs/process/NO_POLLING/measurements/2026-12-01/a/results.md\n",
    );
    commit(&dir);
    let replay = |extra: &[&str]| {
        let mut args = vec!["--range", "HEAD~1", "HEAD", "--root", &root];
        args.extend(extra);
        cli(&owned(&args), Path::new("/"))
    };
    let said = replay(&[]);
    assert_eq!(said.code, 1, "{said:?}");
    assert!(
        said.stdout
            .contains("measurement: docs/process/NO_POLLING/measurements/2026-12-01/b.md")
            && !said.stdout.contains("2026-12-01/a/"),
        "{}",
        said.stdout
    );
    let raw = replay(&["--empty-register"]);
    assert!(
        raw.stdout.contains("2026-12-01/a/") && raw.stdout.contains("b.md"),
        "{}",
        raw.stdout
    );
    put(
        &dir,
        "docs/process/audits/b.md",
        &ENTRY.replace(
            "why\n",
            "docs/process/NO_POLLING/measurements/2026-12-01/b.md\n",
        ),
    );
    put(&dir, "docs/process/audits/x.md", ENTRY);
    put(&dir, "rust/guard/src/guards/new_hooks.rs", "// new\n");
    commit(&dir);
    assert_eq!(
        cli(
            &owned(&["--range", "HEAD~2", "HEAD", "--root", &root]),
            Path::new("/")
        )
        .code,
        0
    );
}

// The decisions record is a head and its parts (`docs/process/process-decisions/part-N.md`): an entry written in a part names its
// measurement - in the tree and in the replay at a commit - as one in the head does.
// Asserts DECISION_RECORDED_WHERE_MADE.measurement_named.
#[test]
fn an_entry_in_a_part_of_the_decisions_record_names_its_measurement() {
    let dir = base("measured-part");
    let root = dir.display().to_string();
    put(
        &dir,
        "docs/process/process-decisions.md",
        "# head\n\n- [part-1.md](process-decisions/part-1.md): x\n",
    );
    put(
        &dir,
        "docs/process/NO_POLLING/measurements/2026-12-08/split/results.md",
        "r\n",
    );
    put(
        &dir,
        "docs/process/process-decisions/part-1.md",
        "## x\n\nadopted: docs/process/NO_POLLING/measurements/2026-12-08/split/\n",
    );
    let said = judged(&dir);
    assert_eq!(said.code, 0, "{said:?}");
    commit(&dir);
    let replay = cli(
        &owned(&["--range", "HEAD~1", "HEAD", "--root", &root]),
        Path::new("/"),
    );
    assert_eq!(replay.code, 0, "{replay:?}");
}

// A register entry split into parts (`docs/process/audits/<stem>/part-N.md`) names its measurement in the tree as it does at a commit: a
// flat reading of the register's directory would miss the parts.
// Asserts DECISION_RECORDED_WHERE_MADE.measurement_named.
#[test]
fn an_entry_in_a_part_of_a_register_entry_names_its_measurement() {
    let dir = base("measured-audit-part");
    let root = dir.display().to_string();
    put(
        &dir,
        "docs/process/NO_POLLING/measurements/2026-12-08/slot/results.md",
        "r\n",
    );
    put(
        &dir,
        "docs/process/audits/x/part-1.md",
        "## x\n\nmeasured: docs/process/NO_POLLING/measurements/2026-12-08/slot/\n",
    );
    let said = judged(&dir);
    assert_eq!(said.code, 0, "{said:?}");
    commit(&dir);
    let replay = cli(
        &owned(&["--range", "HEAD~1", "HEAD", "--root", &root]),
        Path::new("/"),
    );
    assert_eq!(replay.code, 0, "{replay:?}");
}

// A measurement stands with what it was made for, so its decision's own history names it from there, and a feature's is named by the
// feature's number: catches a check that reads the old records alone and refuses every measurement saved in its place.
// Asserts DECISION_RECORDED_WHERE_MADE.measurement_named.
#[test]
fn a_decision_s_own_history_names_its_measurement_and_a_feature_s_is_named_by_number() {
    let dir = base("measured-own");
    let root = dir.display().to_string();
    let feature = "specs/open/features/451-x/measurements/2026-12-08/census/results.md";
    put(
        &dir,
        "docs/process/NO_POLLING/measurements/2026-12-08/slot/results.md",
        "r\n",
    );
    put(&dir, feature, "r\n");
    // another decision's `measurements/...` is its own
    let beside = "- **Measurements**: `measurements/2026-12-08/slot/`\n";
    put(&dir, "docs/process/OTHER_ONE/history.md", beside);
    let said = judged(&dir);
    for want in [
        "`docs/process/NO_POLLING/measurements/2026-12-08/slot/`",
        "`F451/measurements/2026-12-08/census/`",
        "the history.md of the process decision",
    ] {
        assert!(said.stderr.contains(want), "{want}: {}", said.stderr);
    }
    let both = format!("{beside}- `F451/measurements/2026-12-08/census/results.md`\n");
    put(&dir, "docs/process/NO_POLLING/history.md", &both);
    let said = judged(&dir);
    assert_eq!(said.code, 0, "{said:?}");
    commit(&dir);
    let replay = cli(
        &owned(&["--range", "HEAD~1", "HEAD", "--root", &root]),
        Path::new("/"),
    );
    assert_eq!(replay.code, 0, "{replay:?}");
}

// A feature's folder moves when it closes, its unnamed older measurements with it: catches a close refused for a move that saves nothing.
// Asserts DECISION_RECORDED_WHERE_MADE.measurement_named.
#[test]
fn a_measurement_whose_folder_moves_is_not_a_new_one() {
    let dir = base("measured-moved");
    let at = |state: &str| format!("specs/{state}/features/451-x/measurements/2026-12-01/a/r.md");
    put(&dir, &at("open"), "r\n");
    commit(&dir);
    std::fs::remove_file(dir.join(at("open"))).unwrap();
    put(&dir, &at("closed"), "r\n");
    let said = judged(&dir);
    assert_eq!(said.code, 0, "{said:?}");
    assert!(said.stdout.contains("0 measurement(s)"), "{}", said.stdout);
}

// Some 790 open tasks' stubs still named the old folder when it was emptied: catches one of them bringing it back.
// Asserts DECISION_RECORDED_WHERE_MADE.measurement_named.
#[test]
fn a_file_saved_in_the_old_folder_is_refused_though_an_entry_names_it() {
    let dir = base("measured-old");
    let old = "docs/records/measurements/2026-12-27/a/results.md";
    put(&dir, old, "r\n");
    put(&dir, "docs/process/process-decisions.md", old);
    let said = judged(&dir);
    assert_eq!(said.code, 1, "{said:?}");
    let want = format!("saves `{old}` where measurements no longer go: move it to docs/process/<IDENT>/measurements/");
    assert!(said.stderr.contains(&want), "{}", said.stderr);
}
