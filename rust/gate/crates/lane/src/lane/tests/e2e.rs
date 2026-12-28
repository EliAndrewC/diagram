// `make builders-set` over a real repository: what stands in no value here is said at the test.

use l7r_gate_core::ci::fixtures::{git, put, repo};
use serde_json::json;

use crate::lane::cli;
use crate::log;

// The env var that makes [`the_lane_s_command_line_as_the_make_recipe_runs_it`] the gate binary: the lane's command line, its
// words one a line, after `lane`.
const SHIM: &str = "L7R_LANE_TEST_SHIM_ARGS";

// The gate binary as a test's stub `scripts/gates/l7r-gate.sh` runs it: this test binary, asked for this test alone with [`SHIM`]
// set, runs the lane's command line from its working directory and exits with its code. Run as a test of the suite, with no
// [`SHIM`], it does nothing.
#[test]
fn the_lane_s_command_line_as_the_make_recipe_runs_it() {
    let Ok(words) = std::env::var(SHIM) else {
        return;
    };
    // the child stands in for the program, so it reads the environment it was given
    l7r_text::env::started();
    let args: Vec<String> = words.lines().skip(1).map(str::to_owned).collect();
    let cwd = std::env::current_dir().unwrap();
    let said = cli(
        &args,
        &cwd,
        std::path::Path::new("/no/such/l7r-gate"),
        // the commit's subject, which the recipe hands over
        &|name| std::env::var(name).ok().filter(|_| name == "MSG"),
    );
    print!("{}", said.stdout);
    eprint!("{}", said.stderr);
    std::process::exit(said.code);
}

// `make builders-set N= REASON=` end to end in a scratch repository. The Makefile's own recipe runs in the coordinator's tree,
// with this test binary in the gate binary's place ([`the_lane_s_command_line_as_the_make_recipe_runs_it`]). It sets the knob
// `builders`, commits that tree's `.settings/switches.toml` and writes the lane's `knob` line, and every tree of the
// repository reads the count. Real, since the recipe is `make`'s own and what it leaves is a commit. With N missing it is refused naming the command, and nothing is written.
#[test]
fn make_builders_set_commits_the_count_in_the_coordinator_s_tree_and_writes_the_lane_s_knob_line() {
    let dir = repo("lane-builders-set");
    let root = dir.path();
    let common = root.join(".git");
    git(root, &["config", "user.name", "Tester"]);
    let tree = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    l7r_text::makefile::copy(&tree, root);
    let stub = root.join("scripts/gates/l7r-gate.sh");
    std::fs::create_dir_all(stub.parent().unwrap()).unwrap();
    let exe = std::env::current_exe().unwrap();
    std::fs::write(
        &stub,
        format!(
            "#!/bin/sh\n{SHIM}=\"$(printf '%s\\n' \"$@\")\" exec '{}' --exact lane::tests::e2e::the_lane_s_command_line_as_the_make_recipe_runs_it --nocapture --test-threads=1 >&2\n",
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
    assert!(super::builders_set::unwritten(root, &coordinator));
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
        "chore: tiers builders=5 - five at once\n\n.settings/switches.toml"
    );
    assert_eq!(git(&coordinator, &["status", "--porcelain"]), "");
    assert!(!root.join(".settings/switches.toml").exists());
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
        let (got, at) = (l7r_lane::tiers::builders_at(at), at.display());
        assert_eq!(got, Some(5), "{at}");
    }
}
