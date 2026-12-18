// `make tiers` on a real repository (461 T130): the record shown; a set written in the coordinator's tree with its `knob` line on
// the lane's log; each refusal, nothing written. Every world in the develop branch layout (476 T38, step 11's unit R-T13): the
// main checkout holding the common directory, the coordinator's tree under its `.worktrees/` named in the registry.

use l7r_gate_core::ci::fixtures::{git, repo};
use serde_json::json;

use crate::lane::tests::ask;
use crate::log;

const NOW: &str = "2026-11-28T20:00:00Z";

// Neither the coordinator's tree nor the main checkout holds a record, and the lane's log has no line.
fn unwritten(checkout: &std::path::Path, coordinator: &std::path::Path) -> bool {
    let record = "docs/settings/switches.json";
    let none = !coordinator.join(record).exists() && !checkout.join(record).exists();
    none && log::read(&checkout.join(".git")).to_vec().is_empty()
}

#[test]
fn the_record_is_shown_and_a_set_writes_it_with_a_knob_line_on_the_lane_s_log() {
    let dir = repo("lane-tiers");
    let common = dir.path().join(".git");
    let coordinator = crate::layout_world::coordinator_tree(dir.path());
    git(dir.path(), &["config", "user.name", "Tester"]);
    let shown = ask(&["tiers"], &coordinator);
    assert_eq!(shown.code, 0);
    assert!(shown
        .stdout
        .contains("  hand-in-base       origin                 (default)\n"));
    let set = super::set(
        &common,
        &coordinator,
        "hand-in-base=clone",
        " phase 1 again ",
        NOW,
    );
    assert_eq!((set.code, set.stderr.as_str()), (0, ""));
    assert!(set.stdout.starts_with(
        "tiers: hand-in-base origin -> clone\ntiers (the coordinator's tree's docs/settings/switches.json;"
    ));
    assert!(set.stdout.contains("  hand-in-base       clone                  since 2026-11-28T20:00:00Z by Tester: phase 1 again\n"), "{}", set.stdout);
    assert_eq!(
        l7r_shared::tiers::hand_in_base(&common),
        Ok(l7r_shared::builder_pool::Base::Clone)
    );
    let line = log::read(&common).to_vec().pop().unwrap();
    let want = json!({"utc": NOW, "event": "knob", "knob": "hand-in-base", "from": "origin", "to": "clone", "why": "phase 1 again", "who": "Tester"});
    assert_eq!(line, want);
    // the command line's own form, its time the clock's
    let staged = ask(
        &[
            "tiers",
            "set",
            "hand-in-base=staged",
            "--why",
            "the three branches",
        ],
        &coordinator,
    );
    assert_eq!(staged.code, 0);
    // built since 461 T133: no note (464 T05 took it out)
    assert!(
        staged
            .stdout
            .starts_with("tiers: hand-in-base clone -> staged\ntiers ("),
        "{}",
        staged.stdout
    );
    let develop = super::set(&common, &coordinator, "start-base=develop", "w", NOW);
    // built since 461 T134: no note
    assert!(
        develop
            .stdout
            .starts_with("tiers: start-base origin -> develop\ntiers ("),
        "{}",
        develop.stdout
    );
    assert_eq!(log::read(&common).to_vec().len(), 3);
    // a knob line is no batch's and no hand-in's: the lane reads as it did
    assert!(log::batches(&log::read(&common).to_vec()).is_empty());
    // the record is the coordinator's tree's, never the main checkout's
    assert!(coordinator.join("docs/settings/switches.json").is_file());
    assert!(!dir.path().join("docs/settings/switches.json").exists());
    let shown = super::show(&common).stdout;
    assert!(shown.contains("  hand-in-base       staged "), "{shown}");
}

#[test]
fn a_set_is_refused_with_nothing_written_outside_the_clone_and_on_a_pair_or_a_value_the_record_refuses(
) {
    let dir = repo("lane-tiers-refused");
    let common = dir.path().join(".git");
    let coordinator = crate::layout_world::coordinator_tree(dir.path());
    let tree = dir.path().join(".worktrees/tree");
    git(
        dir.path(),
        &["worktree", "add", "-q", "--detach", &tree.to_string_lossy()],
    );
    let nothing = |said: &l7r_gate_core::Reply, why: &str| {
        assert_eq!((said.code, said.stdout.as_str()), (2, ""));
        assert!(
            said.stderr
                .starts_with("tiers: refused - nothing written: ")
                && said.stderr.contains(why),
            "{}",
            said.stderr
        );
        assert!(unwritten(dir.path(), &coordinator));
    };
    // a pool tree and the main checkout alike are told the coordinator's tree
    for elsewhere in [tree.as_path(), dir.path()] {
        nothing(
            &super::set(&common, elsewhere, "hand-in-base=clone", "w", NOW),
            &format!(
                "and this tree is {} - run it in {}",
                elsewhere.display(),
                coordinator.display()
            ),
        );
    }
    nothing(
        &super::set(&common, &coordinator, "hand-in-base", "w", NOW),
        "SET=hand-in-base names no value - make tiers SET=<knob>=<value>",
    );
    nothing(
        &super::set(&common, &coordinator, "hand-in-base=soon", "w", NOW),
        "hand-in-base takes clone, origin, staged, not \"soon\"",
    );
    nothing(
        &super::set(&common, &coordinator, "base=clone", "w", NOW),
        "no knob \"base\": the knobs are hand-in-base, start-base",
    );
    nothing(
        &super::set(&common, &coordinator, "hand-in-base=clone", "", NOW),
        "a reason is required (REASON=...)",
    );
    nothing(
        &super::set(&common, &coordinator, "hand-in-base=origin", "w", NOW),
        "hand-in-base is origin already",
    );
    // no user.name: the record says unknown; a lane log that cannot be written is said, the record standing (exit 1)
    git(dir.path(), &["config", "user.name", ""]);
    std::fs::write(common.join(log::DIR), "").unwrap();
    let unlogged = super::set(&common, &coordinator, "land-tier-wait-s=60", "w", NOW);
    assert_eq!(unlogged.code, 1);
    assert!(unlogged
        .stdout
        .contains("since 2026-11-28T20:00:00Z by unknown: w"));
    assert!(unlogged.stderr.starts_with(
        "tiers: the record is written and the lane's log has no knob line for land-tier-wait-s"
    ));
    assert_eq!(
        l7r_shared::tiers::seconds(&common, "land-tier-wait-s"),
        Ok(60)
    );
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
        &crate::lane::tests::no_env,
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
            "#!/bin/sh\n{SHIM}=\"$(printf '%s\\n' \"$@\")\" exec '{}' --exact tiers::tests::the_lane_s_command_line_as_the_make_recipe_runs_it --nocapture --test-threads=1 >&2\n",
            exe.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&stub, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "the recipe and its stub"]);
    let coordinator = crate::layout_world::coordinator_tree(root);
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

// THE CORRECTNESS TIER LINTS ITS DELTA'S OWN CRATES (464 T101): lane-26, -27 and -29 each reached `develop` with a lint red the tier
// never ran, turning a whole batch red at the landing. Every target of `check-tier-checks`' default is a rule of the real Makefile,
// a lint among them, and `make check-tier lint-changed` runs `l7r-gate rust lint --own develop` - 462 T609's own-crate lint, the
// crates built on them not linted - and nothing else.
#[test]
fn the_correctness_tier_s_default_checks_lint_the_delta_s_own_crates() {
    use l7r_shared::tiers::{knob, CHECK_TIER_CHECKS};
    let dir = repo("lane-check-tier-lint");
    let root = dir.path();
    let makefile = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../Makefile");
    std::fs::copy(&makefile, root.join("Makefile")).unwrap();
    let (stub, seen) = (root.join("scripts/gates/l7r-gate.sh"), root.join("seen"));
    std::fs::create_dir_all(stub.parent().unwrap()).unwrap();
    std::fs::write(
        &stub,
        format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\n", seen.display()),
    )
    .unwrap();
    std::fs::set_permissions(&stub, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let make = |args: &[&str]| {
        std::process::Command::new("make")
            .args(args)
            .current_dir(root)
            .env_remove("MAKEFLAGS")
            .env_remove("MFLAGS")
            .env_remove("MAKELEVEL")
            .env_remove("LINT_OWN")
            .output()
            .unwrap()
    };
    let default = knob(CHECK_TIER_CHECKS).unwrap().default;
    let targets: Vec<&str> = default.split(' ').collect();
    assert!(targets.contains(&"lint-changed"), "{default}");
    for t in &targets {
        let dry = make(&["-n", "check-tier", t]);
        let (code, err) = (dry.status.code(), String::from_utf8_lossy(&dry.stderr));
        assert_eq!(code, Some(0), "{t}: {err}");
    }
    let ran = make(&["--no-print-directory", "check-tier", "lint-changed"]);
    let (code, err) = (ran.status.code(), String::from_utf8_lossy(&ran.stderr));
    assert_eq!(code, Some(0), "{err}");
    // the Makefile's own goal logging (`log goals ...`) aside, the recipe's one call
    let calls = std::fs::read_to_string(&seen).unwrap();
    let called: Vec<&str> = calls.lines().filter(|l| !l.starts_with("log ")).collect();
    assert_eq!(called, ["rust lint --own develop"], "{calls}");
}

// A WHOLE TEST RUN IS LEFT ONLY TO A COVERAGE RUN THAT COMES (489 T61): `--cover-next` lets the test step leave a crate's whole run to
// the coverage after it, so a recipe passing it with no coverage step behind would end green on tests nobody ran - 489 T69 turned
// `make builder-checks`' coverage off by default while the flag was being added. With no coverage behind it the first tier runs the
// tests the change reaches (`--reaching`, 489 T80), the correctness tier each changed crate whole. The real recipes over a gate that
// notes its calls.
#[test]
fn the_first_tier_s_recipes_leave_the_whole_run_only_where_their_coverage_follows() {
    let dir = repo("lane-cover-next");
    let root = dir.path();
    let makefile = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../Makefile");
    std::fs::copy(&makefile, root.join("Makefile")).unwrap();
    let (stub, seen) = (root.join("scripts/gates/l7r-gate.sh"), root.join("seen"));
    std::fs::create_dir_all(stub.parent().unwrap()).unwrap();
    let noting = format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\n", seen.display());
    std::fs::write(&stub, noting).unwrap();
    std::fs::set_permissions(&stub, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    for (target, cover, left) in [
        ("builder-checks", "", false),
        ("builder-checks", "BUILDER_COVER=0", false),
        ("builder-checks", "BUILDER_COVER=1", true),
        ("crate-checks", "", true),
    ] {
        let _ = std::fs::remove_file(&seen);
        let mut make = std::process::Command::new("make");
        make.args([target, "CRATE=rust/x"]).current_dir(root);
        make.args(Some(cover).filter(|c| !c.is_empty()));
        for name in ["MAKEFLAGS", "MFLAGS", "MAKELEVEL", "BUILDER_COVER"] {
            make.env_remove(name);
        }
        let ran = make.output().unwrap();
        let err = String::from_utf8_lossy(&ran.stderr);
        assert_eq!(ran.status.code(), Some(0), "{target} {cover}: {err}");
        let calls = std::fs::read_to_string(&seen).unwrap();
        let at = |words: &str| calls.lines().position(|l| l.starts_with(words));
        let told = at("rust test --cover-next --crate rust/x");
        assert_eq!(told.is_some(), left, "{target} {cover}: {calls}");
        let reaching = at("rust test --reaching --crate rust/x");
        assert_eq!(reaching.is_none(), left, "{target} {cover}: {calls}");
        assert!(told.is_none() || at("rust cover") > told, "{calls}");
    }
}

// 483 T55 (its plan review, rounds 1 and 2): `review-tier=staged-to-develop` is refused while `develop`'s first-parent line past
// `origin/main` holds a commit, no merge, whose message carries a `Decisions:` list - a hand-in past the builder's tier, owed its
// review at the develop-to-main batch - whatever paths it touches; a filing (no list) holds nothing, and once main holds develop's
// commits the switch is taken.
#[test]
fn the_switch_to_staged_to_develop_is_refused_while_develop_holds_unreviewed_commits() {
    let dir = repo("lane-tiers-staged");
    let common = dir.path().join(".git");
    let coordinator = crate::layout_world::coordinator_tree(dir.path());
    git(dir.path(), &["config", "user.name", "Tester"]);
    let head = git(dir.path(), &["rev-parse", "HEAD"]);
    git(
        dir.path(),
        &["update-ref", "refs/remotes/origin/main", head.trim()],
    );
    let side = dir.path().join(".worktrees/side");
    git(
        dir.path(),
        &["worktree", "add", "-q", "--detach", &side.to_string_lossy()],
    );
    let commit = |file: &str, message: &str| {
        let path = side.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "x\n").unwrap();
        git(&side, &["add", "-A"]);
        git(&side, &["commit", "-qm", message]);
        let sha = git(&side, &["rev-parse", "HEAD"]).trim().to_owned();
        git(dir.path(), &["update-ref", "refs/heads/develop", &sha]);
        sha
    };
    // a filing and a builder-tier hand-in: no Decisions list, nothing owed
    commit("specs/1-x/tasks.md", "file-staged: T9 filed");
    commit("src/a.rs", "1 T01: built");
    let set = |pair: &str| super::set(&common, &coordinator, pair, "the trial", NOW);
    let said = set("review-tier=staged-to-develop");
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert_eq!(set("review-tier=develop-to-main").code, 0);
    // a hand-in past the builder's tier touching specs/ alone still holds the switch
    let listed = commit("specs/1-x/plan.md", "1 T02: a plan line\n\nDecisions: none");
    let said = set("review-tier=staged-to-develop");
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert!(
        said.stderr
            .contains("develop holds 1 commit(s) not on origin/main"),
        "{}",
        said.stderr
    );
    assert!(said.stderr.contains(&listed[..7]), "{}", said.stderr);
    // main holds develop's commits: taken
    git(
        dir.path(),
        &["update-ref", "refs/remotes/origin/main", &listed],
    );
    let said = set("review-tier=staged-to-develop");
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    // already at the tier: no backlog is asked again
    commit("src/b.rs", "1 T03: more\n\nDecisions: none");
    assert_eq!(
        super::unreviewed_at_switch(&common, "review-tier", "staged-to-develop"),
        None
    );
}
