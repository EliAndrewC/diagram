// The switches' states, how a malformed file closes, and the idle timer's descent.

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::super::fixtures::{commit, held_repo, put, scratch};
use super::{ancestors, cli, describe, idle_context, read, write, LiveTable, Table};

fn sets(dir: &std::path::Path, name: &str, state: &str) {
    write(dir, name, state, "because", "2026-01-01T00:00:00Z").unwrap();
}

fn ask(dir: &std::path::Path, args: &[&str]) -> crate::Reply {
    cli(
        &args.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(),
        dir,
        "2026-01-01T00:00:00Z",
    )
}

#[test]
fn an_absent_file_is_the_defaults_and_refuses_nothing() {
    let dir = scratch("absent");
    let sw = read(&dir);
    assert_eq!(
        (sw.claims.state.as_str(), sw.port.state.as_str()),
        ("report", "rust-only")
    );
    assert!(describe(&sw).contains("(default)"));
}

#[test]
fn an_axis_is_thrown_alone_the_others_kept_and_a_release_returns_the_default() {
    let dir = held_repo("throw");
    sets(&dir, "claims", "clean");
    sets(&dir, "port", "integrated");
    let sw = read(&dir);
    assert!(sw.claims.state == "clean" && sw.port.state == "integrated");
    assert_eq!(
        (sw.claims.who.as_str(), sw.claims.why.as_str()),
        ("t", "because")
    );
    sets(&dir, "claims", "report");
    assert_eq!(read(&dir).port.state, "integrated");
    let text = std::fs::read_to_string(dir.join("docs/settings/switches.json")).unwrap();
    assert!(text.starts_with("{\n  \"claims\": {\n    \"state\": \"report\""));
}

// Asserts RESEARCH_WAITS_ON_SWITCH.thrown_with_reason.
#[test]
fn an_empty_reason_and_an_unknown_state_or_axis_are_refused() {
    let dir = scratch("refuse");
    assert!(write(&dir, "claims", "clean", "  ", "u")
        .unwrap_err()
        .contains("a reason is required"));
    assert!(write(&dir, "claims", "maybe", "w", "u")
        .unwrap_err()
        .contains("unknown switch claims=maybe"));
    assert!(write(&dir, "nonsense", "on", "w", "u").is_err());
}

#[test]
fn a_malformed_file_closes_and_a_throw_repairs_it() {
    let dir = held_repo("bad");
    for body in ["not json", "[]"] {
        put(&dir, "docs/settings/switches.json", body);
        let sw = read(&dir);
        assert!(!sw.error.is_empty() && sw.claims.state == "clean" && sw.port.state == "rust-only",);
        assert!(describe(&sw).contains("MALFORMED"));
    }
    write(&dir, "port", "rust-only", "repair", "u").unwrap();
    assert!(read(&dir).error.is_empty());
    assert_eq!(read(&dir).claims.state, "report");
}

#[test]
fn an_unknown_key_is_ignored_and_a_bad_claims_or_port_entry_closes_alone() {
    // Asserts RESEARCH_CLAIMS_CHECKED.switch_decides.
    let dir = held_repo("unknown");
    put(
        &dir,
        "docs/settings/switches.json",
        "{\"scope\": {\"state\": \"locked\"}}",
    );
    assert!(read(&dir).error.is_empty());
    put(&dir, "docs/settings/switches.json", "{\"claims\": 3}");
    let sw = read(&dir);
    assert!(sw.claims.state == "clean" && sw.claims.why.contains("the claims entry is MALFORMED"));
    commit(
        &dir,
        "docs/settings/switches.json",
        "{\"port\": {\"state\": \"integrated\"}}",
    );
    put(
        &dir,
        "docs/settings/switches.json",
        "{\"port\": {\"state\": \"nonsense\"}}",
    );
    let closed = read(&dir);
    assert_eq!(closed.port.state, "integrated");
    assert!(closed
        .port
        .why
        .contains("the last committed state in force"));
}

#[derive(Default)]
struct Pretend(BTreeMap<u32, (Option<u32>, &'static str)>);

impl Table for Pretend {
    fn parent(&self, pid: u32) -> Option<u32> {
        self.0.get(&pid).and_then(|(p, _)| *p)
    }

    fn cmdline(&self, pid: u32) -> String {
        self.0.get(&pid).map_or("", |(_, c)| c).to_owned()
    }
}

#[test]
fn the_walk_ends_at_init_at_a_vanished_process_and_at_its_depth_cap() {
    let mut t = Pretend::default();
    t.0.insert(5, (Some(4), ""));
    t.0.insert(4, (Some(1), ""));
    assert_eq!(ancestors(5, &t), [4, 1]);
    assert_eq!(ancestors(9, &t), Vec::<u32>::new());
    t.0.insert(7, (Some(0), ""));
    assert_eq!(ancestors(7, &t), Vec::<u32>::new());
    let mut deep = Pretend::default();
    for pid in 2..100 {
        deep.0.insert(pid, (Some(pid + 1), ""));
    }
    assert_eq!(ancestors(2, &deep).len(), 64);
}

// Asserts IDLE_SESSION_RUNS_TESTS.own_record.
#[test]
fn idle_needs_the_marker_an_ancestor_and_the_timer_s_command_line() {
    let dir = scratch("idle");
    let mut t = Pretend::default();
    t.0.insert(5, (Some(4), ""));
    t.0.insert(4, (Some(1), "l7r-guard --idle-tests timer x"));
    assert!(!idle_context(&dir, 5, &t));
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    std::fs::write(dir.join(".git/idle-tests.running"), "4\n").unwrap();
    assert!(idle_context(&dir, 5, &t));
    assert!(!idle_context(&dir, 9, &t));
    t.0.insert(4, (Some(1), "something else"));
    assert!(!idle_context(&dir, 5, &t));
    assert!(!LiveTable.cmdline(std::process::id()).is_empty());
    assert_eq!(LiveTable.parent(u32::MAX), None);
    assert!(LiveTable.parent(std::process::id()).is_some());
}

#[test]
fn the_command_line_answers_bare_for_the_makefile_and_refuses() {
    let dir = held_repo("cli");
    assert_eq!(ask(&dir, &["state", "port"]).stdout, "rust-only\n");
    assert_eq!(ask(&dir, &["state", "claims"]).stdout, "report\n");
    assert_eq!(ask(&dir, &["idle"]).stdout, "0\n");
    assert!(ask(&dir, &["show"])
        .stdout
        .starts_with("switches (docs/settings/switches.json):"));
    assert!(ask(&dir, &["set", "claims", "clean", "--why", "w"])
        .stdout
        .contains("clean"));
    assert!(ask(&dir, &["set", "claims", "clean", "--why", " "])
        .stderr
        .starts_with("switches: REFUSED"));
    assert_eq!(ask(&dir, &["nonsense"]).code, 2);
}

#[test]
fn the_guard_refuses_outside_make_and_answers_under_it() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_under_make.
    use l7r_gate_core::via_make::Procs;
    struct Tree(&'static str, String);
    impl Procs for Tree {
        fn ancestry(&self) -> Vec<u32> {
            vec![2]
        }
        fn comm(&self, _pid: u32) -> String {
            self.0.to_owned()
        }
        fn cwd(&self, _pid: u32) -> String {
            self.1.clone()
        }
        fn cmdline(&self, _pid: u32) -> Vec<String> {
            Vec::new()
        }
    }
    let dir = held_repo("guard");
    let args = ["state".to_owned(), "port".to_owned()];
    assert_eq!(
        super::guarded(&args, &dir, &Tree("bash", dir.display().to_string())).code,
        2
    );
    assert_eq!(
        super::guarded(&args, &dir, &Tree("make", dir.display().to_string())).stdout,
        "rust-only\n"
    );
}

// The research axis is read, thrown and shown like the others, and kept by a later throw of another axis: a `write` that knows only
// some of the axes erases the rest.
// Asserts RESEARCH_WAITS_ON_SWITCH.thrown_with_reason.
#[test]
fn the_research_axis_is_thrown_shown_and_kept_by_another_throw() {
    let dir = held_repo("research");
    assert_eq!(read(&dir).research.state, "open");
    assert!(describe(&read(&dir)).contains("research open"));
    sets(&dir, "research", "deferred");
    sets(&dir, "claims", "clean");
    let sw = read(&dir);
    assert_eq!(
        (sw.research.state.as_str(), sw.research.why.as_str()),
        ("deferred", "because")
    );
    assert!(describe(&sw).contains("research deferred"));
    assert_eq!(ask(&dir, &["state", "research"]).stdout, "deferred\n");
    assert!(write(&dir, "research", "later", "w", "u").is_err());
    put(
        &dir,
        "docs/settings/switches.json",
        "{\"research\": {\"state\": \"later\"}}",
    );
    let bad = read(&dir);
    assert!(bad.research.state == "open" && bad.research.why.contains("MALFORMED"));
}

// The tiers' knobs are axes of the same file, set by `make tiers`. A throw of a switch keeps each as it stands, and `make switches`
// shows them from the switch home's file.
#[test]
fn a_throw_keeps_the_tiers_knobs_and_the_show_lists_them() {
    let dir = held_repo("tiers-kept");
    let knob = "{\"state\":\"builder\",\"why\":\"w\",\"who\":\"E\",\"utc\":\"t\"}";
    put(
        &dir,
        "docs/settings/switches.json",
        &format!("{{\"review-tier\": {knob}, \"scope\": {{\"state\": \"locked\"}}}}"),
    );
    sets(&dir, "research", "deferred");
    let text = std::fs::read_to_string(dir.join("docs/settings/switches.json")).unwrap();
    let now: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        now["review-tier"],
        serde_json::from_str::<serde_json::Value>(knob).unwrap()
    );
    assert_eq!(now["research"]["state"], "deferred");
    // a key no reader names is dropped
    assert!(now.get("scope").is_none());
    // a knob the tree's own list alone names is kept; and where that list does not read, every key is
    for (list, kept) in [("{\"later\": {}}", false), ("{", true)] {
        let d = held_repo("tiers-kept-listed");
        let record = "{\"later\": {\"state\": \"1\"}, \"scope\": {\"state\": \"locked\"}}";
        put(&d, "docs/settings/switches.json", record);
        put(&d, "docs/settings/knobs.json", list);
        sets(&d, "research", "deferred");
        let text = std::fs::read_to_string(d.join("docs/settings/switches.json")).unwrap();
        let now: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(now["later"]["state"], "1");
        assert_eq!(now.get("scope").is_some(), kept, "{list}");
    }
    let shown = ask(&dir, &["show"]).stdout;
    assert!(shown.contains("\ntiers (the coordinator's tree's docs/settings/switches.json;"));
    assert!(shown.contains("  review-tier        builder                since t by E: w\n"));
    // outside a repository the directory's own file is read; a malformed file is replaced whole
    let bare = scratch("tiers-kept-bare");
    assert!(ask(&bare, &["show"])
        .stdout
        .contains("  review-tier        develop-to-main        (default)\n"));
    put(&dir, "docs/settings/switches.json", "{");
    sets(&dir, "claims", "report");
    assert!(
        std::fs::read_to_string(dir.join("docs/settings/switches.json"))
            .unwrap()
            .starts_with("{\n  \"claims\"")
    );
}

// A worktree at `tree` of the repository whose common directory is `common`, from the files alone, as git writes it.
fn worktree(common: &std::path::Path, tree: &std::path::Path, id: &str) {
    let gd = common.join("worktrees").join(id);
    std::fs::create_dir_all(&gd).unwrap();
    std::fs::create_dir_all(tree).unwrap();
    std::fs::write(gd.join("commondir"), "../..\n").unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
}

// The develop branch layout, from the files alone: the checkout `<dir>/diagram` holding the common directory, the registry naming
// `.worktrees/coordinator` as the coordinator's tree, and a builder's `.worktrees/b1`. Answers (checkout, coordinator, b1).
fn develop_layout(dir: &std::path::Path) -> (PathBuf, PathBuf, PathBuf) {
    let checkout = std::fs::canonicalize(dir).unwrap().join("diagram");
    let common = checkout.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let coordinator = checkout.join(".worktrees/coordinator");
    worktree(&common, &coordinator, "coordinator");
    let entry = l7r_text::builder_pool::Tree {
        tree: coordinator.clone(),
        feature: String::new(),
        tasks: vec![l7r_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_text::builder_pool::write(&common, &[entry]).unwrap();
    let b1 = checkout.join(".worktrees/b1");
    worktree(&common, &b1, "b1");
    (checkout, coordinator, b1)
}

// A tree whose `.git` is a file, as every worktree's is, reads the idle timer's mark from the git common directory, where the timer
// writes it (`idle_tests_hooks::state_file`), never `<tree>/.git/...`.
// Asserts IDLE_SESSION_RUNS_TESTS.own_record.
#[test]
fn a_worktree_reads_the_idle_timer_s_mark_from_the_common_directory() {
    let dir = scratch("idle-layout");
    let (checkout, coordinator, b1) = develop_layout(&dir);
    let mut t = Pretend::default();
    t.0.insert(5, (Some(4), ""));
    t.0.insert(4, (Some(1), "l7r-guard --idle-tests timer x"));
    assert!(!idle_context(&coordinator, 5, &t));
    std::fs::write(checkout.join(".git/idle-tests.running"), "4\n").unwrap();
    for tree in [&checkout, &coordinator, &b1] {
        assert!(idle_context(tree, 5, &t), "{}", tree.display());
    }
}

// The launchers of a tree that began before S2147 read the row `hand-in-base` of the record, until S2158 takes it out. Over this repository's
// own list of settings a throw keeps it: a list without it would have the next throw delete the row, and those trees leave develop's tools.
#[test]
fn a_throw_keeps_the_row_the_shell_launchers_still_read() {
    let dir = held_repo("launchers-row");
    let list = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../.settings/knobs.json"
    );
    put(
        &dir,
        "docs/settings/knobs.json",
        &std::fs::read_to_string(list).unwrap(),
    );
    let row =
        "{\"hand-in-base\": {\"state\":\"staged\",\"why\":\"w\",\"who\":\"E\",\"utc\":\"t\"}}";
    put(&dir, "docs/settings/switches.json", row);
    sets(&dir, "research", "deferred");
    let text = std::fs::read_to_string(dir.join("docs/settings/switches.json")).unwrap();
    let now: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(now["hand-in-base"]["state"], "staged");
}

// `make switches` shows the tiers' knobs from the switch record's home that the layout resolver names: the coordinator's tree,
// whichever tree asks.
#[test]
fn the_show_reads_the_tiers_from_the_resolver_s_switch_home() {
    let dir = scratch("tiers-layout");
    let (_checkout, coordinator, b1) = develop_layout(&dir);
    let knob =
        "{\"review-tier\": {\"state\":\"builder\",\"why\":\"w\",\"who\":\"E\",\"utc\":\"t\"}}";
    put(&coordinator, "docs/settings/switches.json", knob);
    for tree in [&coordinator, &b1] {
        let shown = ask(tree, &["show"]).stdout;
        assert!(shown.contains("  review-tier        builder "), "{tree:?}");
    }
}

// Asserts MISSING_SETTINGS_RECORD_SAID.rule_kept_meanwhile.
#[test]
fn a_record_missing_from_a_tree_of_this_project_closes_and_says_it_is_missing() {
    let dir = held_repo("missing");
    // a scratch world: no manifest, so a missing record is the defaults
    assert!(read(&dir).error.is_empty());
    commit(&dir, "rust/Cargo.toml", "");
    commit(
        &dir,
        "docs/settings/switches.json",
        "{\"port\": {\"state\": \"integrated\"}}",
    );
    std::fs::remove_file(dir.join("docs/settings/switches.json")).unwrap();
    let sw = read(&dir);
    assert!(sw
        .error
        .contains("switches.json is missing: deleted (git -C"));
    assert_eq!(
        (sw.claims.state.as_str(), sw.port.state.as_str()),
        ("clean", "integrated")
    );
    assert!(sw.port.why.starts_with("switches.json is MISSING"));
    assert!(sw.research.why.contains("is missing") && sw.research.state == "open");
    let shown = describe(&sw);
    assert!(shown.contains("\n  MISSING - ") && !shown.contains("MALFORMED"));
}

// A map path's skip says its line and exits 0 where the clone's record reads map-work off; 1 and silent where it runs.
// Asserts MAP_CHECKS_WAIT_ON_SWITCH.map_paths_skipped.
#[test]
fn the_map_skip_answers_by_the_map_work_knob() {
    let dir = scratch("map-skip");
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    let runs = ask(&dir, &["map-skip", "render-sync's maps"]);
    assert_eq!((runs.code, runs.stdout.as_str()), (1, ""));
    put(
        &dir,
        "docs/settings/switches.json",
        r#"{"map-work": {"state": "off", "why": "w"}}"#,
    );
    let skips = ask(&dir, &["map-skip", "render-sync's maps"]);
    assert_eq!(skips.code, 0);
    assert!(
        skips
            .stdout
            .starts_with("map-work off: render-sync's maps skipped"),
        "{}",
        skips.stdout
    );
}

// Catches a throw that says nothing of what it holds, and a show that hides it.
// Asserts RESEARCH_WAITS_ON_SWITCH.tasks_passed_over.
#[test]
fn a_throw_of_research_and_the_show_say_how_many_tasks_wait() {
    let dir = held_repo("research-waits");
    let task = "---\nid: S1\ntitle: t\ntype: Lane\nresearch: sources\n---\n";
    put(&dir, "specs/open/standalone-tasks/S1.md", task);
    let line = "\non hold: research since 2026-01-01T00:00:00Z, 1 open tasks wait";
    assert!(!ask(&dir, &["show"]).stdout.contains("on hold"));
    let throw =
        |axis: &str, state: &str| ask(&dir, &["set", axis, state, "--why", "tokens"]).stdout;
    assert!(throw("research", "deferred").contains(line));
    assert!(ask(&dir, &["show"]).stdout.contains(line));
    assert!(!throw("claims", "clean").contains("on hold"));
    assert!(!throw("research", "open").contains("on hold"));
}

// A throw of any switch is refused outside the coordinator's tree, whose record the sessions read, and writes nothing there: accepted,
// it was committed in the other tree and changed nothing. The refusal names both trees. The coordinator's own tree takes it, and so
// does any tree where the registry names no coordinator's, each reading its own record there.
// Asserts RESEARCH_WAITS_ON_SWITCH.thrown_with_reason.
#[test]
fn a_throw_outside_the_coordinator_s_tree_is_refused_and_writes_nothing() {
    let dir = scratch("throw-layout");
    let (checkout, coordinator, b1) = develop_layout(&dir);
    let throws = [
        ("research", "deferred"),
        ("claims", "clean"),
        ("port", "integrated"),
    ];
    for (axis, state) in throws {
        let throw = |tree: &std::path::Path| ask(tree, &["set", axis, state, "--why", "w"]);
        for tree in [&checkout, &b1] {
            let said = throw(tree);
            assert_eq!(said.code, 1, "{axis} in {}", tree.display());
            assert!(said
                .stderr
                .starts_with("switches: REFUSED - nothing written: "));
            let trees = format!(
                "this tree is {} - run it in {}\n",
                tree.display(),
                coordinator.display()
            );
            assert!(said.stderr.ends_with(&trees), "{}", said.stderr);
            assert!(!tree.join(super::FILE).exists());
        }
        assert_eq!(throw(&coordinator).code, 0, "{axis}");
    }
    let old = std::fs::canonicalize(&dir).unwrap().join("clone");
    std::fs::create_dir_all(old.join(".git")).unwrap();
    worktree(&old.join(".git"), &old.join("tree"), "tree");
    assert_eq!(
        ask(&old.join("tree"), &["set", "claims", "clean", "--why", "w"]).code,
        0
    );
}
