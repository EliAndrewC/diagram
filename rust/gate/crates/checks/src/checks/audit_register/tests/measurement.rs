// A measurement saved is owed the entry that names it, wherever that entry is kept.

use super::*;

// A measurement this delta saves under `docs/records/measurements/` is refused until an entry of `docs/process/process-decisions.md` or
// `docs/process/audits/` names it - its directory, a file in it, or a loose file.
#[test]
fn a_measurement_saved_without_its_decision_is_refused_until_an_entry_names_it() {
    let dir = base("measured");
    put(
        &dir,
        "docs/records/measurements/2026-12-01/old/results.md",
        "old\n",
    );
    commit(&dir);
    // a measurement already in the base owes nothing here; a new one is refused with both places an entry goes
    put(
        &dir,
        "docs/records/measurements/2026-12-01/levers/results.md",
        "r\n",
    );
    put(
        &dir,
        "docs/records/measurements/2026-12-01/levers/run.py",
        "p\n",
    );
    put(
        &dir,
        "docs/records/measurements/2026-12-01/loose-run.md",
        "l\n",
    );
    let said = judged(&dir);
    assert_eq!(said.code, 1, "{said:?}");
    for want in [
        "measurement `docs/records/measurements/2026-12-01/levers/`",
        "measurement `docs/records/measurements/2026-12-01/loose-run.md`",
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
        "## x\n\nmeasured: docs/records/measurements/2026-12-01/levers-two/ and docs/records/measurements/2026-12-01/loose-run.md.\n",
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
            "why: docs/records/measurements/2026-12-01/levers/run.py\n",
        ),
    );
    let said = judged(&dir);
    assert_eq!(said.code, 0, "{said:?}");
    assert!(said.stdout.contains("2 measurement(s)"), "{}", said.stdout);
}

// A results file saved into a measurement directory the base already holds is judged too: refused while no entry names that directory,
// passed once one does.
#[test]
fn a_file_added_to_an_unnamed_existing_measurement_is_refused() {
    let dir = base("measured-later");
    put(
        &dir,
        "docs/records/measurements/2026-12-01/old/results.md",
        "old\n",
    );
    commit(&dir);
    put(
        &dir,
        "docs/records/measurements/2026-12-01/old/later.txt",
        "later\n",
    );
    let said = judged(&dir);
    assert_eq!(said.code, 1, "{said:?}");
    assert!(
        said.stderr
            .contains("measurement `docs/records/measurements/2026-12-01/old/`"),
        "{}",
        said.stderr
    );
    put(
        &dir,
        "docs/process/process-decisions.md",
        "declined: docs/records/measurements/2026-12-01/old/\n",
    );
    assert_eq!(judged(&dir).code, 0);
}

// The replay over a past delta reads the decisions record and the register at its head, and with no register refuses every measurement it
// saves.
#[test]
fn the_replay_reads_a_measurements_entry_at_its_head() {
    let dir = base("measured-replay");
    let root = dir.display().to_string();
    put(
        &dir,
        "docs/records/measurements/2026-12-01/a/results.md",
        "a\n",
    );
    put(&dir, "docs/records/measurements/2026-12-01/b.md", "b\n");
    put(
        &dir,
        "docs/process/process-decisions.md",
        "declined: docs/records/measurements/2026-12-01/a/results.md\n",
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
            .contains("measurement: docs/records/measurements/2026-12-01/b.md")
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
        &ENTRY.replace("why\n", "docs/records/measurements/2026-12-01/b.md\n"),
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
        "docs/records/measurements/2026-12-08/split/results.md",
        "r\n",
    );
    put(
        &dir,
        "docs/process/process-decisions/part-1.md",
        "## x\n\nadopted: docs/records/measurements/2026-12-08/split/\n",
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
#[test]
fn an_entry_in_a_part_of_a_register_entry_names_its_measurement() {
    let dir = base("measured-audit-part");
    let root = dir.display().to_string();
    put(
        &dir,
        "docs/records/measurements/2026-12-08/slot/results.md",
        "r\n",
    );
    put(
        &dir,
        "docs/process/audits/x/part-1.md",
        "## x\n\nmeasured: docs/records/measurements/2026-12-08/slot/\n",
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
