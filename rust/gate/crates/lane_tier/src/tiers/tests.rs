// `make tiers` on a repository described (`task_tree`'s `told`): the record shown; a set written in the coordinator's tree with its `knob` line on the lane's
// log; each refusal, nothing written. Every world is in the develop branch layout: the main checkout holding the common directory,
// the coordinator's tree under its `.worktrees/` named in the registry.

use l7r_gate_core::ci::fixtures::git;
use l7r_gate_task_tree::told::repo;
use serde_json::json;

use crate::log;

const NOW: &str = "2026-11-28T20:00:00Z";

// A repository of real `git` with nothing in it, for the recipes `make` runs: they ask its top.
fn made(tag: &str) -> l7r_base::tempdir::TempDir {
    let dir = l7r_base::tempdir::TempDir::new(tag);
    git(dir.path(), &["init", "-q"]);
    dir
}

// Neither the coordinator's tree nor the main checkout holds a record, and the lane's log has no line.
fn unwritten(checkout: &std::path::Path, coordinator: &std::path::Path) -> bool {
    let record = "docs/settings/switches.json";
    let none = !coordinator.join(record).exists() && !checkout.join(record).exists();
    none && log::read(&checkout.join(".git")).to_vec().is_empty()
}

// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn the_record_is_shown_and_a_set_writes_it_with_a_knob_line_on_the_lane_s_log() {
    let dir = repo("lane-tiers");
    let common = dir.path().join(".git");
    let coordinator = l7r_gate_core::ci::layout_world::coordinator_tree(dir.path());
    git(dir.path(), &["config", "user.name", "Tester"]);
    let shown = super::show(&common);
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
        l7r_lane_facts::knobs::hand_in_base(&common),
        Ok(l7r_base::builder_pool::Base::Clone)
    );
    let line = log::read(&common).to_vec().pop().unwrap();
    let want = json!({"utc": NOW, "event": "knob", "knob": "hand-in-base", "from": "origin", "to": "clone", "why": "phase 1 again", "who": "Tester"});
    assert_eq!(line, want);
    let staged = super::set(
        &common,
        &coordinator,
        "hand-in-base=staged",
        "the three branches",
        NOW,
    );
    assert_eq!(staged.code, 0);
    // the change and the record, no note between them
    assert!(
        staged
            .stdout
            .starts_with("tiers: hand-in-base clone -> staged\ntiers ("),
        "{}",
        staged.stdout
    );
    let develop = super::set(&common, &coordinator, "start-base=develop", "w", NOW);
    // the change and the record, no note between them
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

// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn a_set_is_refused_with_nothing_written_outside_the_clone_and_on_a_pair_or_a_value_the_record_refuses(
) {
    let dir = repo("lane-tiers-refused");
    let common = dir.path().join(".git");
    let coordinator = l7r_gate_core::ci::layout_world::coordinator_tree(dir.path());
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
        l7r_lane::tiers::seconds(&common, "land-tier-wait-s"),
        Ok(60)
    );
}

// The correctness tier lints its delta's own crates, so that a lint red, which it reports and never ejects, is named before the
// develop-to-main batch meets it at the landing. Every target of `check-tier-checks`' default is a rule of the real Makefile, a
// lint among them, and `make check-tier lint-changed` runs `l7r-gate rust lint --own develop` - the changed crates' own lint, the
// crates built on them not linted - and nothing else.
#[test]
fn the_correctness_tier_s_default_checks_lint_the_delta_s_own_crates() {
    use l7r_lane::tiers::CHECK_TIER_CHECKS;
    use l7r_lane_facts::knobs::knob;
    let dir = made("lane-check-tier-lint");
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
    let default = knob(root, CHECK_TIER_CHECKS).unwrap().default;
    let targets: Vec<&str> = default.split(' ').collect();
    assert!(targets.contains(&"lint-changed"), "{default}");
    // one start for them all: a target with no rule is named by `make` itself
    let dry = make(&[&["-n", "check-tier"][..], &targets].concat());
    let (code, err) = (dry.status.code(), String::from_utf8_lossy(&dry.stderr));
    assert_eq!(code, Some(0), "{targets:?}: {err}");
    let ran = make(&["--no-print-directory", "check-tier", "lint-changed"]);
    let (code, err) = (ran.status.code(), String::from_utf8_lossy(&ran.stderr));
    assert_eq!(code, Some(0), "{err}");
    // the Makefile's own goal logging (`log goals ...`) aside, the recipe's one call
    let calls = std::fs::read_to_string(&seen).unwrap();
    let called: Vec<&str> = calls.lines().filter(|l| !l.starts_with("log ")).collect();
    assert_eq!(called, ["rust lint --own develop"], "{calls}");
}

// A whole test run is left only to a coverage run that comes: `--cover-next` lets the test step leave a crate's whole run to the
// coverage after it, so a recipe passing it with no coverage step behind would end green on tests nobody ran. With no coverage
// behind it the first tier runs the tests the change reaches (`--reaching`), the correctness tier each changed crate whole. The
// real recipes over a gate that notes its calls.
#[test]
fn the_first_tier_s_recipes_leave_the_whole_run_only_where_their_coverage_follows() {
    let dir = made("lane-cover-next");
    let root = dir.path();
    let makefile = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../Makefile");
    std::fs::copy(&makefile, root.join("Makefile")).unwrap();
    let (stub, seen) = (root.join("scripts/gates/l7r-gate.sh"), root.join("seen"));
    std::fs::create_dir_all(stub.parent().unwrap()).unwrap();
    let noting = format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\n", seen.display());
    std::fs::write(&stub, noting).unwrap();
    std::fs::set_permissions(&stub, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    // the recipes keep their green by it; what it keeps is its own tests' (`land_hand_in`'s `confirmed`)
    let green = root.join("scripts/gates/builder-green.sh");
    l7r_gate_core::write_executable(&green, "#!/bin/sh\nexit 0\n");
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

// `review-tier=staged-to-develop` is refused while `develop`'s first-parent line past `origin/main` holds a commit, no merge, whose
// message carries a `Decisions:` list - a hand-in past the builder's tier, owed its review at the develop-to-main batch - whatever
// paths it touches; a filing (no list) holds nothing, and once main holds develop's commits the switch is taken.
#[test]
fn the_switch_to_staged_to_develop_is_refused_while_develop_holds_unreviewed_commits() {
    let dir = repo("lane-tiers-staged");
    let common = dir.path().join(".git");
    let coordinator = l7r_gate_core::ci::layout_world::coordinator_tree(dir.path());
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

// `compiler-places` is laid beside the tokens as it is recorded, so the next build reads it, and taken back the same way. A refused
// set lays nothing, another knob lays nothing, and a count that builds do not read is said with its fix.
#[test]
fn the_compiler_places_are_laid_where_builds_read_them_and_only_as_they_are_recorded() {
    let dir = repo("lane-tiers-places");
    let common = dir.path().join(".git");
    let coordinator = l7r_gate_core::ci::layout_world::coordinator_tree(dir.path());
    let slots = l7r_lane::compiler_places::dir(dir.path());
    let read = || l7r_lane::compiler_places::read(&slots);
    let set =
        |at: &std::path::Path, pair: &str| super::set_here(&common, at, pair, "w", NOW, &slots);
    for (at, pair) in [
        (coordinator.as_path(), "compiler-places=100"),
        (coordinator.as_path(), "compiler-places=8"),
        (coordinator.as_path(), "compiler-places"),
        (dir.path(), "compiler-places=10"),
    ] {
        let said = set(at, pair);
        assert_eq!(said.code, 2, "{pair}");
        assert!(said
            .stderr
            .starts_with("tiers: refused - nothing written: "));
    }
    assert!(unwritten(dir.path(), &coordinator));
    assert_eq!(set(&coordinator, "builders=5").code, 0);
    assert!(!slots.exists());
    for (to, count) in [("compiler-places=10", 10), ("compiler-places=8", 8)] {
        let said = set(&coordinator, to);
        assert_eq!((said.code, said.stderr.as_str()), (0, ""));
        let recorded = l7r_lane::compiler_places::recorded(&common);
        assert_eq!((recorded, read()), (count, Some(count)));
        let shown = super::show_here(&common, &slots).stdout;
        assert_eq!(shown, super::show(&common).stdout);
    }
    // the builds' other counts are laid the same way, each in its own file
    let short = l7r_lane::compiler_places::SHORT;
    assert_eq!(set(&coordinator, "short-places=100").code, 2);
    assert_eq!(set(&coordinator, "short-places=3").code, 0);
    let told = (short.recorded(&common), short.read(&slots), read());
    assert_eq!(told, (3, Some(3), Some(8)));
    // a file that cannot be written: the record stands, and both the set and the next look say what builds read
    let file = dir.path().join("file");
    std::fs::write(&file, "").unwrap();
    let lost = super::set_here(&common, &coordinator, "compiler-places=9", "w", NOW, &file);
    assert_eq!(lost.code, 1);
    let want = "tiers: the record is written and builds do not read it yet (";
    assert!(lost.stderr.starts_with(want), "{}", lost.stderr);
    let shown = super::show_here(&common, &slots).stdout;
    let want = "compiler-places: the record says 9 and builds read 8 - echo 9 > ";
    assert!(shown.contains(want), "{shown}");
}

// Asserts BUILDER_SCHEDULING_POLICY.category_held.
#[test]
fn the_map_work_knob_says_what_it_puts_on_hold() {
    let dir = repo("lane-tiers-map");
    let common = dir.path().join(".git");
    let coordinator = l7r_gate_core::ci::layout_world::coordinator_tree(dir.path());
    let set = |pair: &str| super::set(&common, &coordinator, pair, "tooling first", NOW).stdout;
    let line = format!("\non hold: map since {NOW}, 0 open tasks wait");
    let off = set("map-work=off");
    assert!(off.contains(&line), "{off}");
    assert!(!set("map-work=on").contains("on hold"));
}
