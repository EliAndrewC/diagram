// The shared helpers and the command line.

use super::cli;

// `git <args>` in a repository held in memory ([`l7r_os::testkit::git`]), what it said; no process is started.
pub(super) fn git(dir: &std::path::Path, args: &[&str]) -> String {
    let said = l7r_os::testkit::git::run(&dir.to_string_lossy(), args);
    assert!(said.ok(), "{args:?}: {}", said.err);
    said.out
}

// A repository held in memory, which each check asks through `l7r_os::spawn` as it asks the real git.
pub(super) fn repo(tag: &str) -> l7r_os::tempdir::TempDir {
    let dir = super::scratch(tag);
    git(&dir, &["init", "-q", "-b", "main"]);
    dir
}

pub(super) fn put(dir: &std::path::Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

pub(super) fn commit(dir: &std::path::Path) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", "c"]);
}

pub(super) fn based(dir: &std::path::Path) {
    git(dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
}

// The reading of `dir` that a builder's checks hand on, as `builder-green.sh tree` makes it.
pub(super) fn reading(dir: &std::path::Path) -> String {
    git(dir, &["add", "-A"]);
    let tree = git(dir, &["write-tree"]);
    git(dir, &["reset", "-q"]);
    format!("{} {}", tree.trim(), dir.display())
}

fn owned(args: &[&str]) -> Vec<String> {
    args.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn each_check_answers_by_name_and_its_run_is_recorded() {
    let dir = repo("cli");
    assert_eq!(cli(&owned(&["nonsense"]), &dir).code, 2);
    let tree = dir.display().to_string();
    assert_eq!(cli(&owned(&["partial-citations", &tree]), &dir).code, 0);
    assert_eq!(cli(&owned(&["process-coverage", &tree]), &dir).code, 0);
    assert_eq!(cli(&owned(&["process-idents", &tree]), &dir).code, 0);
    // an empty tree has no measure crate, so it is not the measured tree and there is nothing to check
    assert_eq!(cli(&owned(&["measurement-doc", &tree]), &dir).code, 0);
    put(&dir, "reply.md", "- [x] An item.\n  evidence: e\n  origin: o\n  verdict: NEEDS-MEASUREMENT\n\n## What is wrong that no item covers?\n");
    assert_eq!(
        cli(
            &owned(&[
                "process-self-assessment",
                &dir.join("reply.md").display().to_string()
            ]),
            &dir
        )
        .code,
        0
    );
    assert_eq!(cli(&[], &dir).code, 2);
    assert_eq!(cli(&owned(&["needs", "duplicate-defs"]), &dir).code, 0);
    assert_eq!(cli(&owned(&["needs"]), &dir).code, 0);
    // the claims' own command, answered by this program
    let bad = cli(&owned(&["claims-rekey", "--root"]), &dir);
    let claims = l7r_gate_claims::claims::cli(&["--root".to_owned()]);
    assert_eq!((bad.code, bad.stderr), (claims.code, claims.stderr));
    for name in ["file-scale", "stale-dirs"] {
        assert_eq!(cli(&owned(&[name, "--selftest"]), &dir).code, 0, "{name}");
    }
}

// The self-tests that read a record, a registry or a delta of their own, by name. They stand apart from the test above because the two
// together ran past the tenth of a second a test may take.
#[test]
fn the_record_registry_and_delta_checks_answer_their_self_tests_by_name() {
    let dir = repo("cli-selftests");
    for name in [
        "research-pointers",
        "house-style-delta",
        // the registry's check: a tree with no engine runs its form half
        "entry-headings",
    ] {
        assert_eq!(cli(&owned(&[name, "--selftest"]), &dir).code, 0, "{name}");
    }
}

// The remaining checks by name, and each run recorded, apart from the tests above for the same limit. `file-scale` is asked here again
// so that its run is recorded beside `rust-tooling`'s.
#[test]
fn a_tree_whose_registry_does_not_load_is_refused_and_each_run_is_recorded() {
    let dir = repo("cli-recorded");
    assert_eq!(cli(&owned(&["file-scale", "--selftest"]), &dir).code, 0);
    // a tree whose registry does not load is refused, and no run is recorded
    let engine = repo("cli-engine");
    std::fs::create_dir_all(engine.join("map-data")).unwrap();
    let crashed = cli(&owned(&["entry-headings", "--selftest"]), &engine);
    assert!(crashed.code == 1 && !engine.join(".git/tool-usage.jsonl").exists());
    assert_eq!(cli(&owned(&["question-size"]), &dir).code, 0);
    assert_eq!(cli(&owned(&["rust-tooling"]), &dir).code, 0);
    let usage = std::fs::read_to_string(dir.join(".git/tool-usage.jsonl")).unwrap();
    assert!(
        usage.contains("\"tool\": \"check-file-scale\"")
            && usage.contains("\"tool\": \"check-rust-tooling\"")
    );
}

#[test]
fn a_refused_check_is_recorded_refused_and_a_failed_self_test_refuses() {
    let dir = repo("refused");
    assert_eq!(
        cli(&owned(&["file-scale", &dir.display().to_string()]), &dir).code,
        1
    );
    let usage = std::fs::read_to_string(dir.join(".git/tool-usage.jsonl")).unwrap();
    assert!(usage.contains("\"outcome\": \"refused\""));
    assert_eq!(
        super::Outcome::selftest(false, "ok", "bad".to_owned()).stderr,
        "bad"
    );
    assert_eq!(
        super::Outcome::selftest(true, "ok", "bad".to_owned()).stdout,
        "ok"
    );
}

// A crate that names the guard is rebuilt at every edit of a hook. So a gate crate whose manifest names `l7r_guard` is refused, the
// refusal naming the shared crates and their path from that crate, and the real tree, where no crate but the guard names it, passes.
// Asserts GUARD_CRATE_NOT_DEPENDED_ON.no_dependent.
// Asserts GUARD_CRATE_NOT_DEPENDED_ON.shared_crate_instead.
#[test]
fn a_crate_naming_the_guard_is_refused_naming_the_shared_crates_and_one_that_does_not_passes() {
    let dir = repo("guard-deps");
    let tree = super::scratch("guard-deps-tree");
    put(
        &tree,
        "rust/guard/Cargo.toml",
        "[package]\nname = \"l7r_guard\"\n\n[lib]\nname = \"l7r_guard\"\n",
    );
    put(
        &tree,
        "rust/guard/shared/base/Cargo.toml",
        "[package]\nname = \"l7r_base\"\n",
    );
    put(
        &tree,
        "rust/gate/crates/fixture/Cargo.toml",
        "[package]\nname = \"l7r_gate_fixture\"\n\n[dependencies]\nl7r_guard = { path = \"../../../guard\" }\n",
    );
    let at = tree.display().to_string();
    let refused = cli(&owned(&["guard-deps", "--root", &at]), &dir);
    assert_eq!(refused.code, 1, "{}", refused.stderr);
    assert!(
        refused
            .stderr
            .contains("rust/gate/crates/fixture/Cargo.toml:5")
            && refused
                .stderr
                .contains("l7r_base = { path = \"../../../guard/shared/base\" }"),
        "{}",
        refused.stderr
    );
    put(
        &tree,
        "rust/gate/crates/fixture/Cargo.toml",
        "[package]\nname = \"l7r_gate_fixture\"\n",
    );
    let passed = cli(&owned(&["guard-deps", "--root", &at]), &dir);
    assert_eq!(passed.code, 0, "{}", passed.stderr);
    let usage = std::fs::read_to_string(dir.join(".git/tool-usage.jsonl")).unwrap();
    assert!(
        usage.contains("\"tool\": \"check-guard-deps\"")
            && usage.contains("\"outcome\": \"refused\"")
    );
}

// A builder's check leaves its time in the event log, by which its cost is read each day, and the processor seconds it used, without which
// the four-hourly look sets its clock on a busy machine against a sum of processor seconds (S2391).
#[test]
fn a_builder_s_check_leaves_its_time_in_the_log() {
    let dir = l7r_os::tempdir::TempDir::new("check-timed");
    let events = dir.join("events").display().to_string();
    let root = l7r_text::env::Rooted::with(dir.path(), &[("L7R_EVENTS_DIR", &events)]);
    super::line(
        &root,
        ("builder-checks", "file-scale"),
        (std::time::SystemTime::now(), Some(1.25)),
        1,
    );
    let log = std::fs::read_dir(dir.join("events"))
        .unwrap()
        .flatten()
        .next()
        .unwrap();
    let said = std::fs::read_to_string(log.path()).unwrap();
    let step = said.contains("\"step\":\"check:file-scale\"");
    let make = said.contains("\"make\":\"builder-checks\"");
    let cpu = said.contains("\"cpu\":1.25");
    assert!(step && make && cpu, "{said}");
}
