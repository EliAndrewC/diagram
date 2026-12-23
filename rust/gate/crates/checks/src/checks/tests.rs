// The shared helpers and the command line.

use std::process::Command;

use super::cli;

pub(super) fn repo(tag: &str) -> l7r_base::tempdir::TempDir {
    let dir = super::scratch(tag);
    for args in [
        vec!["init", "-q", "-b", "main"],
        vec!["config", "user.email", "t@t"],
        vec!["config", "user.name", "t"],
    ] {
        assert!(Command::new("git")
            .arg("-C")
            .arg(&dir)
            .args(args)
            .output()
            .unwrap()
            .status
            .success());
    }
    dir
}

pub(super) fn put(dir: &std::path::Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

pub(super) fn commit(dir: &std::path::Path) {
    for args in [vec!["add", "-A"], vec!["commit", "-qm", "c"]] {
        assert!(Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .output()
            .unwrap()
            .status
            .success());
    }
}

pub(super) fn based(dir: &std::path::Path) {
    assert!(Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["update-ref", "refs/remotes/origin/main", "HEAD"])
        .output()
        .unwrap()
        .status
        .success());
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
    std::fs::create_dir_all(engine.join("l7r")).unwrap();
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
#[test]
fn a_crate_naming_the_guard_is_refused_naming_the_shared_crates_and_the_real_tree_passes() {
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
    let real = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let passed = cli(
        &owned(&["guard-deps", "--root", &real.display().to_string()]),
        &dir,
    );
    assert_eq!(passed.code, 0, "{}", passed.stderr);
    let usage = std::fs::read_to_string(dir.join(".git/tool-usage.jsonl")).unwrap();
    assert!(
        usage.contains("\"tool\": \"check-guard-deps\"")
            && usage.contains("\"outcome\": \"refused\"")
    );
}

// A builder's check leaves its time in the event log, by which its cost is read each day.
#[test]
fn a_builder_s_check_leaves_its_time_in_the_log() {
    let dir = l7r_base::tempdir::TempDir::new("check-timed");
    let events = dir.join("events").display().to_string();
    let root = l7r_base::env::Rooted::with(dir.path(), &[("L7R_EVENTS_DIR", &events)]);
    super::line(
        &root,
        ("builder-checks", "file-scale"),
        std::time::SystemTime::now(),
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
    assert!(step && make, "{said}");
}
