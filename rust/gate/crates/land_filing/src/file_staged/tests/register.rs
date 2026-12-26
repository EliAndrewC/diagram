// A filing is asked the audit register's delta check over what it would put on `staging`, as a hand-in is: a measurement or a mechanism no
// entry names stops it, `staging` unmoved; one carrying its entry files; an older entry's fault is told; a spec-only one is not asked.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_task_base::testkit::quiet_census;

use super::super::super::branches::STAGING;
use super::super::file;
use super::{with_task, World, STAGED, TASKS_MD};

const FIGURES: &str = "docs/process/NO_POLLING/measurements/2026-12-18/trials/results.md";
const ENTRY: &str = "docs/process/audits/trials.md";
const FIELDS: &str = "kind: adopted\ntitle: t\nfor: f\nmeasured: 2026-12-18\nmeasurement: m\ncommand: c\nfalsifier: f\nthreshold: t\ncost: c\nlast-audited: never\ncadence-days: 7\n";

// Whether the tests' own guard log holds the refusal of a filing from `root`: left in the live log, a fixture's refusal counts as a
// real one there.
fn logged_apart(root: &Path) -> bool {
    let root = root.to_string_lossy();
    std::fs::read_dir(quiet_census())
        .unwrap()
        .map_while(Result::ok)
        .filter_map(|f| std::fs::read_to_string(f.path()).ok())
        .any(|row| row.contains("audit-register") && row.contains(root.as_ref()))
}

// Figures filed with no entry would stop a whole lane batch at its first pass.
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.filing_asked.
#[test]
fn a_filing_of_a_measurement_no_entry_names_is_refused_and_one_with_its_entry_files() {
    let w = World::new("file-staged-register", STAGED);
    let tip = w.rev(STAGING);
    put(&w.root, FIGURES, "48.2 min\n");
    let said = file(&w.root, "the trials", &[FIGURES.to_owned()], None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    for part in [
        "file-staged: STOPPED - refs/heads/staging unmoved",
        "saves the measurement `docs/process/NO_POLLING/measurements/2026-12-18/trials/` that no entry names",
        "kind: <adopted (in force)",
        "the Edit tool, at most 6 lines and 1200 bytes a side",
        "make file-staged MSG=\"<subject>\" FILES=\"<the entry>\"",
    ] {
        assert!(said.stderr.contains(part), "{part}\n{}", said.stderr);
    }
    assert_eq!(w.rev(STAGING), tip);
    assert!(logged_apart(&w.root));
    // the held tree's door, which a handout files the clone's commit by, refuses the same
    let said = super::file_from(&w.tool, &w.rev("HEAD"));
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(
        said.stderr.contains("saves the measurement"),
        "{}",
        said.stderr
    );
    assert_eq!(w.rev(STAGING), tip);
    // the entry written: the next filing takes the figures with it
    put(
        &w.root,
        ENTRY,
        &format!("---\n{FIELDS}---\nThe figures: {FIGURES}.\n"),
    );
    let said = file(&w.root, "the trials' entry", &[ENTRY.to_owned()], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&w.root, &["show", &format!("{STAGING}:{FIGURES}")]),
        "48.2 min"
    );
}

// A mechanism the filing adds with no `covers:` line stops it too, with the line to write.
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.filing_asked.
#[test]
fn a_filing_of_a_mechanism_no_entry_covers_is_refused() {
    let w = World::new("file-staged-register-agent", STAGED);
    let tip = w.rev(STAGING);
    let agent = ".claude/agents/new-check.md";
    put(&w.root, agent, "---\nname: new-check\n---\n");
    let said = file(&w.root, "an agent", &[agent.to_owned()], None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(said.stderr.contains("covers: "), "{}", said.stderr);
    assert!(said.stderr.contains("new-check"), "{}", said.stderr);
    assert_eq!(w.rev(STAGING), tip);
}

// The entry another's work left malformed on `staging` stops no filing that leaves it as it was, whose reply tells of it; one that edits
// it and leaves it malformed is refused. A spec-only filing adds no mechanism, measurement or entry and is not asked.
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.filing_asked.
#[test]
fn an_older_entrys_fault_is_told_to_a_filing_and_refuses_the_one_that_edits_it() {
    let w = World::new("file-staged-register-older", STAGED);
    put(&w.root, ENTRY, "---\nkind: adopted\n---\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "a malformed entry"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    let fault = format!("{ENTRY}: `title:` is missing or empty");
    put(&w.root, TASKS_MD, &with_task("T10"));
    let said = file(&w.root, "451: T10 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains(&fault), "{}", said.stdout);
    put(&w.root, "docs/x.md", "x\n");
    let said = file(&w.root, "a doc", &["docs/x.md".to_owned()], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let told = format!("audit-register: told, not refused - {fault}");
    assert!(said.stdout.contains(&told), "{}", said.stdout);
    let tip = w.rev(STAGING);
    put(&w.root, ENTRY, "---\nkind: declined\n---\n");
    let said = file(&w.root, "the entry", &[ENTRY.to_owned()], None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(said.stderr.contains(&fault), "{}", said.stderr);
    assert_eq!(w.rev(STAGING), tip);
}
