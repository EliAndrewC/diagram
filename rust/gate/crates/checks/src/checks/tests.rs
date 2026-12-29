// The shared helpers and the command line.

use super::cli;

// `git <args>` in a repository held in memory ([`karo_os::testkit::git`]), what it said; no process is started.
pub(super) fn git(dir: &std::path::Path, args: &[&str]) -> String {
    let said = karo_os::testkit::git::run(&dir.to_string_lossy(), args);
    assert!(said.ok(), "{args:?}: {}", said.err);
    said.out
}

// A repository held in memory, which each check asks through `karo_os::spawn` as it asks the real git.
pub(super) fn repo(tag: &str) -> karo_os::tempdir::TempDir {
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
    karo_project::testkit::shop();
    let dir = repo("cli");
    assert_eq!(cli(&owned(&["nonsense"]), &dir).code, 2);
    let tree = dir.display().to_string();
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
    for name in ["file-scale", "stale-dirs"] {
        assert_eq!(cli(&owned(&[name, "--selftest"]), &dir).code, 0, "{name}");
    }
}

// The self-test that reads a delta of its own, by name. It stands apart from the test above because the two
// together ran past the tenth of a second a test may take.
#[test]
fn the_delta_check_answers_its_self_test_by_name() {
    let dir = repo("cli-selftests");
    let said = cli(&owned(&["house-style-delta", "--selftest"]), &dir);
    assert_eq!(said.code, 0);
}

// The remaining checks by name, and each run recorded, apart from the tests above for the same limit. `file-scale` is asked here again
// so that its run is recorded beside `rust-tooling`'s.
#[test]
fn each_run_is_recorded() {
    let dir = repo("cli-recorded");
    assert_eq!(cli(&owned(&["file-scale", "--selftest"]), &dir).code, 0);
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

// A crate that names the guard is rebuilt at every edit of a hook. So a gate crate whose manifest names `karo_guard` is refused, the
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
        "[package]\nname = \"karo_guard\"\n\n[lib]\nname = \"karo_guard\"\n",
    );
    put(
        &tree,
        "rust/guard/shared/base/Cargo.toml",
        "[package]\nname = \"karo_base\"\n",
    );
    put(
        &tree,
        "rust/gate/crates/fixture/Cargo.toml",
        "[package]\nname = \"karo_gate_fixture\"\n\n[dependencies]\nkaro_guard = { path = \"../../../guard\" }\n",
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
                .contains("karo_base = { path = \"../../../guard/shared/base\" }"),
        "{}",
        refused.stderr
    );
    put(
        &tree,
        "rust/gate/crates/fixture/Cargo.toml",
        "[package]\nname = \"karo_gate_fixture\"\n",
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
    let dir = karo_os::tempdir::TempDir::new("check-timed");
    let events = dir.join("events").display().to_string();
    let root = karo_text::env::Rooted::with(dir.path(), &[("KARO_EVENTS_DIR", &events)]);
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
