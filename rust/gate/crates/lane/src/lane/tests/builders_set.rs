// `make tiers` and `make builders-set` through the lane's command line (461 T161; the knobs' own tests are the tier crate's, 494 T35).

use l7r_gate_core::ci::fixtures::{git, repo};
use serde_json::json;

use super::ask;
use crate::log;

// Neither the coordinator's tree nor the main checkout holds a record, and the lane's log has no line.
fn unwritten(checkout: &std::path::Path, coordinator: &std::path::Path) -> bool {
    let record = "docs/settings/switches.json";
    let none = !coordinator.join(record).exists() && !checkout.join(record).exists();
    none && log::read(&checkout.join(".git")).to_vec().is_empty()
}

// `make lane-eject` reads its batch, change and reason from the environment (477 T146): a ruling it cannot find is named back.
#[test]
fn the_eject_verb_reads_batch_change_and_reason_from_the_environment() {
    let dir = repo("lane-eject-cli");
    let vars = [
        ("BATCH", "lane-1"),
        ("C", "abc"),
        ("REASON", "as ask:gone says"),
    ];
    let env = |k: &str| vars.iter().find(|v| v.0 == k).map(|v| v.1.to_owned());
    let exe = std::path::Path::new("/nonexistent");
    let said = crate::lane::cli(&["eject".to_owned()], dir.path(), exe, &env);
    let want = "no ruling of the round arbiter holds the trigger ask:gone";
    assert_eq!(said.code, 1);
    assert!(said.stderr.contains(want), "{}", said.stderr);
}

// `make tiers`, `make tiers-staged` and `make tiers-origin` reach the tier crate's own functions: the record shown, the switch
// refused with its grounds where nothing it needs stands, and the way back refused where both bases are origin already.
#[test]
fn the_tiers_verbs_are_asked_of_the_clone() {
    let dir = repo("lane-tiers-verbs");
    let coordinator = l7r_gate_core::ci::layout_world::coordinator_tree(dir.path());
    let shown = ask(&["tiers"], &coordinator);
    assert_eq!(shown.code, 0);
    assert!(shown.stdout.contains("hand-in-base       origin"));
    let staged = ask(&["tiers", "staged", "--why", "go"], &coordinator);
    assert_ne!(staged.code, 0);
    let back = ask(&["tiers", "origin", "--why", "go"], &coordinator);
    let said = "both bases are origin already";
    assert!(back.stderr.contains(said), "{}", back.stderr);
    assert!(unwritten(dir.path(), &coordinator));
}

// The env var that makes [`the_lane_s_command_line_as_the_make_recipe_runs_it`] the gate binary: the lane's command line, its
// words one a line, after `lane`.
const SHIM: &str = "L7R_LANE_TEST_SHIM_ARGS";

// The gate binary as a test's stub `scripts/gates/l7r-gate.sh` runs it (461 T161): this test binary, asked for this test alone
// with [`SHIM`] set, runs the lane's command line from its working directory and exits with its code. Run as a test of the
// suite, with no [`SHIM`], it does nothing.
#[test]
fn the_lane_s_command_line_as_the_make_recipe_runs_it() {
    let Ok(words) = std::env::var(SHIM) else {
        return;
    };
    let args: Vec<String> = words.lines().skip(1).map(str::to_owned).collect();
    let cwd = std::env::current_dir().unwrap();
    let said = crate::lane::cli(
        &args,
        &cwd,
        std::path::Path::new("/no/such/l7r-gate"),
        &super::no_env,
    );
    print!("{}", said.stdout);
    eprint!("{}", said.stderr);
    std::process::exit(said.code);
}

// `make builders-set N= REASON=` end to end in a scratch repository (461 T161): the Makefile's own recipe, run in the coordinator's
// tree, the gate binary stood in for by this test binary ([`the_lane_s_command_line_as_the_make_recipe_runs_it`]), sets the knob
// `builders`, commits that tree's `docs/settings/switches.json` and writes the lane's `knob` line; every tree of the repository reads the
// count; N missing is refused naming the command, nothing written.
#[test]
fn make_builders_set_commits_the_count_in_the_coordinator_s_tree_and_writes_the_lane_s_knob_line() {
    let dir = repo("lane-builders-set");
    let root = dir.path();
    let common = root.join(".git");
    git(root, &["config", "user.name", "Tester"]);
    let makefile = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../Makefile");
    std::fs::copy(&makefile, root.join("Makefile")).unwrap();
    let stub = root.join("scripts/gates/l7r-gate.sh");
    std::fs::create_dir_all(stub.parent().unwrap()).unwrap();
    let exe = std::env::current_exe().unwrap();
    std::fs::write(
        &stub,
        format!(
            "#!/bin/sh\n{SHIM}=\"$(printf '%s\\n' \"$@\")\" exec '{}' --exact lane::tests::builders_set::the_lane_s_command_line_as_the_make_recipe_runs_it --nocapture --test-threads=1 >&2\n",
            exe.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&stub, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "the recipe and its stub"]);
    let coordinator = l7r_gate_core::ci::layout_world::coordinator_tree(root);
    let make = |args: &[&str]| {
        std::process::Command::new("make")
            .args(args)
            .current_dir(&coordinator)
            .env_remove("MAKEFLAGS")
            .env_remove("MFLAGS")
            .env_remove("MAKELEVEL")
            .output()
            .unwrap()
    };
    let head = || git(&coordinator, &["rev-parse", "HEAD"]);
    let before = head();
    // N missing: refused naming the command, nothing set or committed
    let bare = make(&["builders-set", "REASON=five"]);
    assert_eq!(bare.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&bare.stderr).starts_with(
        "make builders-set: N=<count> is required - make builders-set N=<count> REASON=\"<why>\""
    ));
    assert_eq!(head(), before);
    assert!(unwritten(root, &coordinator));
    // N=5: the record written and committed, the knob line on the lane's log
    let set = make(&["builders-set", "N=5", "REASON=five at once"]);
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&set.stdout),
        String::from_utf8_lossy(&set.stderr)
    );
    let (code, want) = (
        set.status.code(),
        "committed: tiers builders=5 - five at once\n",
    );
    assert_eq!(code, Some(0), "{said}");
    assert!(said.contains(want), "{said}");
    assert_eq!(
        git(&coordinator, &["log", "-1", "--format=%s", "--name-only"]),
        "chore: tiers builders=5 - five at once\n\ndocs/settings/switches.json"
    );
    assert_eq!(git(&coordinator, &["status", "--porcelain"]), "");
    assert!(!root.join("docs/settings/switches.json").exists());
    let line = log::read(&common).to_vec().pop().unwrap();
    assert_eq!(
        (
            line["event"].clone(),
            line["knob"].clone(),
            line["from"].clone(),
            line["to"].clone()
        ),
        (json!("knob"), json!("builders"), json!("4"), json!("5"))
    );
    assert_eq!(
        (line["why"].clone(), line["who"].clone()),
        (json!("five at once"), json!("Tester"))
    );
    // every tree of the repository reads it
    let tree = root.join(".worktrees/tree");
    git(
        root,
        &["worktree", "add", "-q", "--detach", &tree.to_string_lossy()],
    );
    for at in [tree.as_path(), root, coordinator.as_path()] {
        let (got, at) = (l7r_shared::tiers::builders_at(at), at.display());
        assert_eq!(got, Some(5), "{at}");
    }
}
