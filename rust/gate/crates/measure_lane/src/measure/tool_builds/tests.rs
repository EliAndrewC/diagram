// `make tool-builds` over fixture event logs, a fixture history, a tools' build log and transcripts: each build counted once with its
// slot wait, each D and E class, each leftover class and the kept-build runs - each figure worked by hand below.

use std::collections::{BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use karo_check_rounds::checks::arbiter::epoch_iso;

use super::classify::{self, crate_of, History, Row};
use super::count::{self, builder_tree, feature_of, Build};
use super::git::{at, of_task, reflog, Git};
use super::kept;
use super::leftover::{self, Kept, Trees};
use super::{cli, report, Inputs};

// Runs of spaces as one: a column is as wide as the longest program's name in it, which is not what these tests ask.
fn squeezed(text: &str) -> String {
    let mut out = text.to_owned();
    while out.contains("  ") {
        out = out.replace("  ", " ");
    }
    out
}

fn holds(out: &str, want: &str) {
    let held = squeezed(out).contains(&squeezed(want));
    assert!(held, "wanted {want:?} in:\n{out}");
}

fn t(utc: &str) -> f64 {
    epoch_iso(utc)
}

fn phase(step: &str, clone: &str, t0: &str, t1: &str, extra: &str) -> String {
    format!(
        r#"{{"ev":"Phase","step":"{step}","t0":"2026-12-20T{t0}Z","t1":"2026-12-20T{t1}Z","clone":"{clone}"{extra}}}"#
    )
}

const B1: &str = "/d/.worktrees/b1";
const B2: &str = "/d/.worktrees/b2";

// Log 499: b1's decide build (10:00:10-10:01:50, 100 s) after a wait ending 10:00:08 (30 s), and a nearer one ending 10:00:11
// (4 s) - the nearer taken; b1's karo-rust build (10:05:00-10:05:20) with no wait in reach (one ending 10:04:00); a karo-rust build of
// b2 under a second (11:00:00-11:00:00.4); a guard build of b2 (no make); the lane's tree's build, a light tree's, a build before
// the window and a line that is no JSON - none counted. Log 497: the decide build again - counted once.
fn logs() -> Vec<(String, String)> {
    let a = [
        phase("slot-wait", B1, "09:59:38", "10:00:08", ""),
        phase("slot-wait", B1, "10:00:07", "10:00:11", ""),
        phase(
            "tool-build",
            B1,
            "10:00:10",
            "10:01:50",
            r#","name":"karo-gate","make":"decide","task":"T7","code":0"#,
        ),
        phase("slot-wait", B1, "10:03:00", "10:04:00", ""),
        phase(
            "tool-build",
            B1,
            "10:05:00",
            "10:05:20",
            r#","name":"karo-rust","make":"rust-test","task":"T7""#,
        ),
        phase(
            "tool-build",
            B2,
            "11:00:00",
            "11:00:00.400",
            r#","name":"karo-rust","make":"builder-checks","task":"T8""#,
        ),
        phase(
            "tool-build",
            B2,
            "11:10:00",
            "11:11:00",
            r#","name":"karo-guard","task":"T8""#,
        ),
        phase(
            "tool-build",
            "/d/.worktrees/lane",
            "10:00:00",
            "10:01:00",
            r#","name":"karo-gate""#,
        ),
        phase(
            "tool-build",
            "/d/.worktrees/light1",
            "10:00:00",
            "10:01:00",
            r#","name":"karo-gate""#,
        ),
        phase(
            "tool-build",
            B1,
            "08:00:00",
            "08:01:00",
            r#","name":"karo-gate""#,
        ),
        r#"not json "Phase" tool-build"#.to_owned(),
    ]
    .join("\n");
    let b = phase(
        "tool-build",
        B1,
        "10:00:10",
        "10:01:50",
        r#","name":"karo-gate","make":"decide","task":"T7","code":0"#,
    );
    vec![("499".to_owned(), a), ("497".to_owned(), b)]
}

fn window() -> (f64, f64) {
    (t("2026-12-20T09:00:00Z"), t("2026-12-20T12:00:00Z"))
}

#[test]
fn each_builder_tree_build_is_counted_once_with_its_nearest_wait() {
    let builds = count::read(&logs(), window());
    let names: Vec<(&str, &str, f64)> = builds
        .iter()
        .map(|b| (b.tree.as_str(), b.name.as_str(), b.wait))
        .collect();
    assert_eq!(
        names,
        [
            ("b1", "karo-gate", 4.0),
            ("b1", "karo-rust", 0.0),
            ("b2", "karo-rust", 0.0),
            ("b2", "karo-guard", 0.0)
        ]
    );
    assert_eq!(builds[0].feature, "499");
    assert_eq!(builds[0].code, Some(0));
    let table = count::table(&builds);
    holds(&table, "all                                           4 builds     180 s building       4 s slot wait");
    holds(
        &table,
        "binary karo-rust                               2 builds      20 s building",
    );
    holds(&table, "D candidates: karo-gate, a paperwork make      1 builds     100 s building       4 s slot wait");
    holds(&table, "  make decide ");
    holds(
        &table,
        "E candidates: karo-rust                        2 builds      20 s building",
    );
    holds(&table, "  make builder-checks ");
}

#[test]
fn a_builder_tree_and_a_feature_are_read_from_their_names() {
    assert_eq!(builder_tree("/d/.worktrees/b12"), Some("b12"));
    assert_eq!(builder_tree("/d/.worktrees/b"), None);
    assert_eq!(builder_tree("/d/.worktrees/bx"), None);
    assert_eq!(builder_tree("/d/other/b1"), None);
    assert_eq!(builder_tree("b1"), None);
    assert_eq!(feature_of("499-lane-builder-followups-7.jsonl"), "499");
    let area = Build {
        name: "karo-gate-checks".to_owned(),
        make: "process-refs".to_owned(),
        ..Build::default()
    };
    assert!(count::is_d(&area));
    let empty = count::table(&[Build {
        name: "karo-rust".to_owned(),
        ..Build::default()
    }]);
    holds(&empty, "  make (none) ");
}

// A history: HEADs by tree, develop's commits, and the files of each (feature, task).
#[derive(Default)]
struct Fake {
    heads: HashMap<String, String>,
    develop: BTreeSet<String>,
    tasks: HashMap<(String, String), Vec<&'static str>>,
}

impl History for Fake {
    fn head_at(&self, tree: &str, _: f64) -> Option<String> {
        self.heads.get(tree).cloned()
    }
    fn on_develop(&self, sha: &str) -> bool {
        self.develop.contains(sha)
    }
    fn task_files(&self, feature: &str, task: &str) -> (usize, BTreeSet<String>) {
        self.tasks
            .get(&(feature.to_owned(), task.to_owned()))
            .map_or((0, BTreeSet::new()), |fs| {
                (1, fs.iter().map(|f| (*f).to_owned()).collect())
            })
    }
}

fn build(tree: &str, name: &str, make: &str, task: &str, secs: f64) -> Build {
    Build {
        a: 100.0,
        b: 100.0 + secs,
        tree: tree.to_owned(),
        name: name.to_owned(),
        make: make.to_owned(),
        feature: "499".to_owned(),
        task: task.to_owned(),
        wait: 2.0,
        ..Build::default()
    }
}

#[test]
fn each_candidate_is_classed_by_its_task_and_its_head() {
    let mut h = Fake::default();
    for (tree, head) in [("b1", "dev"), ("b2", "off"), ("b3", "dev")] {
        h.heads.insert(tree.to_owned(), head.to_owned());
    }
    h.develop.insert("dev".to_owned());
    let mut task = |n: &str, fs: Vec<&'static str>| {
        h.tasks.insert(("499".to_owned(), n.to_owned()), fs);
    };
    task("T1", vec!["rust/gate/crates/lane/src/x.rs"]);
    task("T2", vec!["rust/gate/crates/core/src/x.rs"]);
    task("T3", vec!["rust/gate/src/lib.rs"]);
    task(
        "T4",
        vec!["docs/x.md", "rust/gate/crates/lane/src/tests.rs"],
    );
    let builds = [
        build("b1", "karo-rust", "rust-test", "T1", 0.5),
        build("b2", "karo-rust", "rust-test", "T1", 10.0),
        build("b1", "karo-rust", "rust-test", "T9", 10.0),
        build("b1", "karo-rust", "rust-test", "", 10.0),
        build("b1", "karo-rust", "rust-test", "T2", 10.0),
        build("b1", "karo-gate", "decide", "T3", 10.0),
        build("b3", "karo-rust", "", "T1", 10.0),
        build("b1", "karo-rust", "rust-test", "T4", 10.0),
        build("b9", "karo-gate", "decide", "T1", 10.0),
        build("b1", "karo-guard", "", "T1", 10.0),
    ];
    let rows = classify::classify(&builds, &h);
    let whys: Vec<(char, &str)> = rows.iter().map(|r| (r.kind, r.why)).collect();
    assert_eq!(
        whys,
        [
            ('E', classify::NOTHING),
            ('E', classify::OFF),
            ('E', classify::NO_COMMIT),
            ('E', classify::NO_COMMIT),
            ('E', classify::OWN),
            ('D', classify::OWN),
            ('E', classify::LEFT),
            ('E', classify::NO_SOURCE),
            ('D', classify::LEFT),
        ]
    );
    assert_eq!(rows[8].head, None);
    assert_eq!(rows[1].on_develop, Some(false));
    let table = classify::table(&rows);
    holds(
        &table,
        "E  only a crate it builds on edited                 1 builds      10 s       2 s wait",
    );
    holds(
        &table,
        "E  task has no commit: edit unknown                 2 builds      20 s       4 s wait",
    );
}

#[test]
fn a_changed_file_is_labeled_by_its_crate() {
    let label = |p: &str| crate_of(p);
    assert_eq!(
        label("rust/gate/crates/plan/src/a.rs").as_deref(),
        Some("plan")
    );
    for p in [
        "rust/gate/crates/plan/src/tests.rs",
        "rust/gate/crates/plan/src/a/tests/b.rs",
        "rust/gate/crates/plan/src/a_tests.rs",
        "rust/gate/crates/plan/src/a_test.rs",
        "rust/gate/crates/plan/CLAUDE.md",
    ] {
        assert_eq!(label(p).as_deref(), Some("plan:test/doc"), "{p}");
    }
    assert_eq!(label("rust/gate/crates/plan").as_deref(), Some("plan"));
    assert_eq!(
        label("rust/guard/shared/base/src/a.rs").as_deref(),
        Some("guard:base")
    );
    assert_eq!(
        label("rust/gate/src/lib.rs").as_deref(),
        Some("gate-dispatch")
    );
    assert_eq!(
        label("rust/gate/Cargo.toml").as_deref(),
        Some("gate-dispatch")
    );
    assert_eq!(label("rust/Cargo.lock").as_deref(), Some("workspace"));
    assert_eq!(label(".cargo/config.toml").as_deref(), Some("workspace"));
    assert_eq!(
        label("rust/building_maps/src/a.rs").as_deref(),
        Some("other:building_maps")
    );
    assert_eq!(label("docs/a.md"), None);
    assert!(classify::paper_own("help").is_empty());
    for m in [
        "plan-delta",
        "process-refs",
        "task-time",
        "task-withdraw",
        "claims-triage",
    ] {
        assert!(!classify::paper_own(m).is_empty(), "{m}");
    }
}

// Catches a guard crate labeled by the folder inside it, or a shared one by the folder that holds them all.
#[test]
fn a_guard_file_is_labeled_by_its_crate_shared_or_not() {
    for (path, want) in [
        (
            "rust/guard/command_rules/src/guards/a.rs",
            "guard:command_rules",
        ),
        ("rust/guard/shared/base/src/a.rs", "guard:base"),
        ("rust/guard/src/main.rs", "guard:src"),
        ("rust/guard/Cargo.toml", "guard:Cargo.toml"),
    ] {
        assert_eq!(crate_of(path).as_deref(), Some(want), "{path}");
    }
}

// Catches a command's own crates here out of step with the launcher's, which decide whether it builds: the lists are read from the
// scripts of this tree.
#[test]
fn a_command_s_own_crates_are_those_the_launcher_names() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let read = |rel: &str| std::fs::read_to_string(root.join(rel)).unwrap();
    let sorted = |crates: &[&str]| {
        let mut out: Vec<String> = crates.iter().map(|c| (*c).to_owned()).collect();
        out.sort();
        out
    };
    let command = read("scripts/hooks/lib/tool-command.sh");
    for (make, arm) in [
        ("decide", "\"plan decide\""),
        ("plan-delta", "\"plan delta\""),
        ("plan-verdict", "\"plan record\""),
        ("process-refs", "\"check process-idents\""),
        ("task-time", "\"measure task-time\""),
        ("task-withdraw", "\"task-withdraw \"*"),
        ("claims-triage", "\"claims --root\""),
    ] {
        let line = command
            .lines()
            .find(|l| l.contains(arm) && l.contains(" c="))
            .unwrap();
        let named = line
            .split(" c=")
            .nth(1)
            .unwrap()
            .split(";;")
            .next()
            .unwrap();
        let named: Vec<&str> = named.trim().trim_matches('"').split(' ').collect();
        assert_eq!(sorted(classify::paper_own(make)), sorted(&named), "{make}");
    }
    let gate = read("scripts/gates/karo-gate.sh");
    let rust = gate.split("PKG=(-p karo_gate_rustc").nth(1).unwrap();
    let rust = rust
        .split("SOURCES=(")
        .nth(1)
        .unwrap()
        .split("scripts/")
        .next()
        .unwrap();
    let named: Vec<&str> = rust
        .split("rust/gate/crates/")
        .skip(1)
        .map(|c| c.split_whitespace().next().unwrap())
        .collect();
    assert_eq!(sorted(&classify::RUST_OWN), sorted(&named));
}

// Catches a run of an older commit's kept build left uncounted: the launcher names that commit before the comma (499 T78).
#[test]
fn a_kept_build_of_an_older_commit_is_counted() {
    let older = " (of an older commit than this tree's abcdef0123, its own crates the same)";
    let text = [
        ("karo-rust is", "T66", "10:02"),
        ("this command runs", "T65", "10:03"),
    ]
    .map(|(what, rule, at)| {
        let said = format!("karo-gate: {what} develop's kept build, 0123456789{older}, without this tree's edits of the crates it builds on (489 {rule})");
        serde_json::json!({"timestamp": format!("2026-12-20T{at}:00Z"), "message": {"content": [{"type": "tool_result", "tool_use_id": "u1", "content": said}]}}).to_string()
    })
    .join("\n");
    let got: Vec<(String, String)> = kept::runs("a.jsonl", &text, window())
        .into_iter()
        .map(|r| (r.rule, r.sha))
        .collect();
    let sha = "0123456789".to_owned();
    assert_eq!(
        got,
        [("T66".to_owned(), sha.clone()), ("T65".to_owned(), sha)]
    );
}

// The tools' build log: a start then a kept develop build (a, begun 10:00:00), a kept staging build with no start line (s), a's line
// again (counted once), a build begun at 10:10:00 then kept (late), a start with no stamp, and lines of other kinds.
const BUILD_LOG: &str =
    "l7r-tools: building develop's aaaa from /d (2026-12-20T10:00:00Z) with cargo c
l7r-tools: develop's aaaa is the tools' build
l7r-tools: staging's ssss is kept for the trees that stand there
l7r-tools: develop's aaaa is the tools' build
l7r-tools: building develop's late from /d (2026-12-20T10:10:00Z) with cargo c
l7r-tools: develop's late is the tools' build
l7r-tools: building develop's odd from /d with cargo c
l7r-tools: waiting on a compiler token
other line
";

#[test]
fn the_kept_builds_are_read_with_their_starts() {
    let k = leftover::kept(BUILD_LOG);
    assert_eq!(
        k,
        [
            Kept {
                sha: "aaaa".to_owned(),
                begun: Some(t("2026-12-20T10:00:00Z"))
            },
            Kept {
                sha: "ssss".to_owned(),
                begun: None
            },
            Kept {
                sha: "late".to_owned(),
                begun: Some(t("2026-12-20T10:10:00Z"))
            },
        ]
    );
}

// Each commit's entries: by name, `none` knowing no commit.
struct Entries(HashMap<&'static str, &'static str>);

impl Trees for Entries {
    fn entries(&self, sha: &str, _: &[String]) -> Option<String> {
        self.0.get(sha).map(|e| (*e).to_owned())
    }
}

fn row(kind: char, head: Option<&str>, a: f64) -> Row {
    let name = if kind == 'E' {
        "karo-rust"
    } else {
        "karo-gate"
    };
    let mut b = build("b1", name, "decide", "T1", 50.0);
    b.a = a;
    b.b = a + 50.0;
    Row {
        build: b,
        kind,
        why: classify::LEFT,
        head: head.map(str::to_owned),
        on_develop: Some(true),
        crates: BTreeSet::new(),
    }
}

#[test]
fn a_leftover_is_classed_by_the_kept_builds_that_held_its_head() {
    let at10 = t("2026-12-20T10:05:00Z");
    let trees = Entries(HashMap::from([
        ("h1", "x"),
        ("h2", "y"),
        ("h3", "z"),
        ("h4", "w"),
        ("aaaa", "x"),
        ("ssss", "w"),
        ("late", "y"),
    ]));
    let kept = leftover::kept(BUILD_LOG);
    let p: Vec<String> = Vec::new();
    assert_eq!(
        leftover::why(&row('E', None, at10), &kept, &p, &trees),
        (leftover::NO_HEAD, None)
    );
    assert_eq!(
        leftover::why(&row('E', Some("gone"), at10), &kept, &p, &trees),
        (leftover::NO_HEAD, None)
    );
    assert_eq!(
        leftover::why(&row('E', Some("h3"), at10), &kept, &p, &trees),
        (leftover::NEVER, None)
    );
    assert_eq!(
        leftover::why(&row('E', Some("h1"), at10), &kept, &p, &trees),
        (leftover::STOOD, None)
    );
    assert_eq!(
        leftover::why(&row('E', Some("h4"), at10), &kept, &p, &trees),
        (leftover::STOOD, None)
    );
    assert_eq!(
        leftover::why(&row('D', Some("h2"), at10), &kept, &p, &trees),
        (leftover::LATER, Some(300.0))
    );
    let (r1, r2, r3) = (
        row('D', Some("h2"), at10),
        row('E', Some("h3"), at10),
        row('E', Some("h2"), at10 + 100.0),
    );
    let table = leftover::table(&[
        (&r1, leftover::LATER, Some(300.0)),
        (&r2, leftover::NEVER, None),
        (&r3, leftover::LATER, Some(200.0)),
    ]);
    holds(
        &table,
        "HEAD's kept build began after the build began       1     50      2    1     50      2",
    );
    holds(
        &table,
        "no kept build ever held HEAD's tool sources         0      0      0    1     50      2",
    );
    holds(
        &table,
        "HEAD's kept build began 200 to 300 s after the build began",
    );
    assert!(!leftover::table(&[(&r2, leftover::NEVER, None)]).contains("s after the build began"));
}

// HEAD's tool sources held by a build begun at 09:00 and none since: with 8 others begun between it and the build (10:05) it was
// pruned; with 7 it stood.
#[test]
fn a_kept_build_with_eight_newer_before_the_build_was_pruned() {
    let log = |others: usize| {
        let mut l = "l7r-tools: building develop's old from /d (2026-12-20T09:00:00Z) with c\nl7r-tools: develop's old is the tools' build\n".to_owned();
        for i in 0..others {
            let _ = write!(l, "l7r-tools: building develop's n{i} from /d (2026-12-20T09:{:02}:00Z) with c\nl7r-tools: develop's n{i} is the tools' build\n", i + 1);
        }
        leftover::kept(&l)
    };
    let trees = Entries(HashMap::from([("h1", "x"), ("old", "x")]));
    let r = row('E', Some("h1"), t("2026-12-20T10:05:00Z"));
    assert_eq!(
        leftover::why(&r, &log(8), &[], &trees),
        (leftover::PRUNED, None)
    );
    assert_eq!(
        leftover::why(&r, &log(7), &[], &trees),
        (leftover::STOOD, None)
    );
}

#[test]
fn a_command_s_paths_are_its_crates_what_they_build_on_and_the_workspace() {
    let root = crate::checks::scratch("tool-builds-paths");
    let put = |rel: &str, text: &str| {
        std::fs::create_dir_all(root.join(rel)).unwrap();
        std::fs::write(root.join(rel).join("Cargo.toml"), text).unwrap();
    };
    put(
        "rust/gate/crates/rustc",
        "[dependencies]\nkaro_gate_core = { path = \"../core\" }\n",
    );
    put(
        "rust/gate/crates/core",
        "[dependencies]\nkaro_base = { path = \"../../../guard/shared/base\" }\n",
    );
    let e = leftover::paths(&root, &row('E', None, 0.0));
    assert_eq!(
        e,
        [
            ".cargo/config.toml",
            "rust/Cargo.lock",
            "rust/Cargo.toml",
            "rust/gate/crates/comments",
            "rust/gate/crates/core",
            "rust/gate/crates/memory",
            "rust/gate/crates/rustc",
            "rust/gate/crates/rustc_base",
            "rust/gate/crates/tree",
            "rust/guard/shared/base",
        ]
    );
    let d = leftover::paths(&root, &row('D', None, 0.0));
    for want in [
        "rust/gate/src",
        "rust/gate/Cargo.toml",
        "rust/gate/crates/plan",
    ] {
        assert!(d.contains(&want.to_owned()), "{want}: {d:?}");
    }
}

// Catches a standalone task's kept-build runs counted under no task.
#[test]
fn a_standalone_task_s_run_carries_its_task() {
    let text = transcript().replace("BUILDER-BRIEF 499 T7", "BUILDER-BRIEF standalone S2,S3a");
    let found = super::kept::runs("a", &text, (0.0, 1e12));
    let all = found
        .iter()
        .all(|r| r.task.as_deref() == Some("standalone S2,S3a"));
    assert!(all && !found.is_empty(), "{found:?}");
}

// A builder's transcript: its brief, a make call whose result carries the `T66` line twice (counted once), a second call (no make)
// carrying the `T65` line as a block list, a result before the window, a line that is no JSON and a message of no content.
fn transcript() -> String {
    // the setting is named to a task that changed the tool, and to no other
    let line = |rule: &str| {
        let own = "; KARO_GATE_OWN_BUILD=1 builds and runs the tree's own";
        let own = if rule == "T66" { own } else { "" };
        format!("karo-gate: karo-rust is develop's kept build, 0123456789, without this tree's edits of a, b{own} (489 {rule})")
    };
    let t66 = line("T66");
    [
        r#"{"timestamp":"2026-12-20T10:00:00Z","message":{"content":"BUILDER-BRIEF 499 T7 KIND=fix"}}"#.to_owned(),
        r#"{"timestamp":"2026-12-20T10:00:01Z","message":{"content":[{"type":"text","text":"BUILDER-BRIEF 1 T1"}]}}"#.to_owned(),
        r#"{"timestamp":"2026-12-20T10:01:00Z","message":{"content":[{"type":"tool_use","id":"u1","input":{"command":"cd /x && make -C /x rust-test CRATE=y"}},{"type":"tool_use","id":"u2","input":{"command":"ls"}}]}}"#.to_owned(),
        serde_json::json!({"timestamp": "2026-12-20T10:02:00Z", "message": {"content": [{"type": "tool_result", "tool_use_id": "u1", "content": format!("{t66}\n{t66}")}]}}).to_string(),
        serde_json::json!({"timestamp": "2026-12-20T10:03:00Z", "message": {"content": [{"type": "tool_result", "tool_use_id": "u2", "content": [{"type": "text", "text": line("T65")}]}]}}).to_string(),
        serde_json::json!({"timestamp": "2026-12-20T08:00:00Z", "message": {"content": [{"type": "tool_result", "tool_use_id": "u1", "content": t66}]}}).to_string(),
        serde_json::json!({"timestamp": "2026-12-20T10:04:00Z", "message": {"content": [{"type": "tool_result", "tool_use_id": "u1", "content": 5}]}}).to_string(),
        serde_json::json!({"timestamp": "2026-12-20T10:04:30Z", "message": {"content": [{"type": "tool_result", "tool_use_id": "u1", "content": "karo-guard: a kept build, 0123456789, without what this tree or its base changes in the guard (its crates' own tests try the change)"}]}}).to_string(),
        serde_json::json!({"timestamp": "2026-12-20T10:04:40Z", "message": {"content": [{"type": "tool_result", "tool_use_id": "u2", "content": "karo-gate: karo-gate is a kept build, 0123456789, without what this tree or its base changes in that program"}]}}).to_string(),
        r#"{"timestamp":"2026-12-20T10:05:00Z","message":{}}"#.to_owned(),
        "not json".to_owned(),
    ]
    .join("\n")
}

#[test]
fn each_kept_build_run_is_read_with_its_task_and_make() {
    let runs = kept::runs("a.jsonl", &transcript(), window());
    let got: Vec<(&str, &str, &str)> = runs
        .iter()
        .map(|r| (r.rule.as_str(), r.make.as_str(), r.t.as_str()))
        .collect();
    assert_eq!(
        got,
        [
            ("T66", "rust-test", "2026-12-20T10:02:00Z"),
            ("T65", "?", "2026-12-20T10:03:00Z"),
            ("any", "rust-test", "2026-12-20T10:04:30Z"),
            ("any", "?", "2026-12-20T10:04:40Z")
        ]
    );
    assert_eq!(runs[0].task.as_deref(), Some("499 T7"));
    assert_eq!(runs[0].sha, "0123456789");
    let mut more = runs.clone();
    more.push(kept::Run {
        task: None,
        ..runs[0].clone()
    });
    let table = kept::table(&more);
    holds(
        &table,
        "5 tool results carrying the kept build's line in the window",
    );
    holds(&table, "  T66 make rust-test               2");
    holds(
        &table,
        "episodes (task, rule, kept build): 4 (T65 1, T66 2, any 1)",
    );
    holds(&table, "tasks: 2");
    holds(&table, "  (no brief) 1");
}

#[test]
fn the_transcripts_are_walked_for_those_that_carry_the_line() {
    let dir = crate::checks::scratch("tool-builds-transcripts");
    std::fs::create_dir_all(dir.join("p/subagents")).unwrap();
    std::fs::write(dir.join("p/subagents/a.jsonl"), transcript()).unwrap();
    std::fs::write(dir.join("p/b.jsonl"), "no line here").unwrap();
    std::fs::write(dir.join("p/c.txt"), transcript()).unwrap();
    assert_eq!(kept::transcripts(&dir, 0.0).len(), 2);
    assert!(kept::transcripts(&dir, 9.0e9).is_empty());
    let runs = kept::read(&dir, window());
    // the runs that took a kept build, never a build: the fixture's four lines, one a rule and stamp
    assert_eq!(runs.len(), 4);
    assert_eq!(runs[0].file, "a.jsonl");
}

#[test]
fn a_reflog_gives_head_at_a_time_and_a_subject_its_task() {
    let moves = reflog("0 aaa N <e> 100 -0500\tclone\n\nbad\naaa bbb N <e> 200 -0500\tcheckout: x\naaa ccc N <e> x -0500\n");
    assert_eq!(
        moves,
        [(100.0, "aaa".to_owned()), (200.0, "bbb".to_owned())]
    );
    assert_eq!(at(&moves, 50.0), None);
    assert_eq!(at(&moves, 150.0).as_deref(), Some("aaa"));
    assert_eq!(at(&moves, 200.0).as_deref(), Some("bbb"));
    assert!(of_task("499 T7: x", "499", "T7"));
    assert!(of_task("499 T7", "499", "T7"));
    assert!(!of_task("499 T71: x", "499", "T7"));
    assert!(!of_task("498 T7: x", "499", "T7"));
    assert!(!of_task("499T7", "499", "T7"));
}

// A scratch repository: develop with one commit of feature 499's T7 (a lane source), a side branch with T8's, b1's reflog. Each commit
// is dated 2001 (1,000,000,000 s), long before the test runs, so that if git read the reader's `since` as now it would find none.
fn repo(dir: &Path) -> (String, String) {
    let git = |args: &[&str]| {
        let done = karo_os::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(dir)
                .args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .env("GIT_AUTHOR_DATE", "@1000000000 +0000")
                .env("GIT_COMMITTER_DATE", "@1000000000 +0000")
                .args(args),
        )
        .unwrap();
        String::from_utf8_lossy(&done.stdout).trim().to_owned()
    };
    karo_gate_core::ci::fixtures::held(dir, &["-b", "develop"]);
    std::fs::create_dir_all(dir.join("rust/gate/crates/lane/src")).unwrap();
    std::fs::write(dir.join("rust/gate/crates/lane/src/a.rs"), "a").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-qm", "499 T7: the lane"]);
    let dev = git(&["rev-parse", "HEAD"]);
    git(&["checkout", "-q", "-b", "side"]);
    std::fs::write(dir.join("rust/gate/crates/lane/src/a.rs"), "b").unwrap();
    git(&["commit", "-qam", "499 T8: more"]);
    let side = git(&["rev-parse", "HEAD"]);
    git(&["checkout", "-q", "develop"]);
    let logs = dir.join(".git/worktrees/b1/logs");
    std::fs::create_dir_all(&logs).unwrap();
    std::fs::write(
        logs.join("HEAD"),
        format!("0 {dev} N <e> 100 +0000\tclone\n{dev} {side} N <e> 300 +0000\tmove\n"),
    )
    .unwrap();
    std::fs::create_dir_all(dir.join(".git/karo-events")).unwrap();
    (dev, side)
}

#[test]
fn git_answers_the_history_and_the_entries() {
    let dir = crate::checks::scratch("tool-builds-git");
    let (dev, side) = repo(&dir);
    let g = Git::new(&dir.join(".git"), 0.0);
    assert_eq!(g.head_at("b1", 200.0).as_deref(), Some(dev.as_str()));
    assert_eq!(g.head_at("b1", 400.0).as_deref(), Some(side.as_str()));
    assert_eq!(g.head_at("b9", 400.0), None);
    for _ in 0..2 {
        assert!(g.on_develop(&dev));
        assert!(!g.on_develop(&side));
        assert_eq!(
            g.task_files("499", "T7"),
            (
                1,
                BTreeSet::from(["rust/gate/crates/lane/src/a.rs".to_owned()])
            )
        );
    }
    assert_eq!(g.task_files("499", "T9").0, 0);
    // since is epoch seconds, a commit before it left out (2002 is after the commits' 2001)
    assert_eq!(
        Git::new(&dir.join(".git"), 1.02e9)
            .task_files("499", "T7")
            .0,
        0
    );
    assert_eq!(
        Git::new(&dir.join(".git"), -5.0).task_files("499", "T7").0,
        1
    );
    let paths = vec!["rust/gate/crates/lane".to_owned()];
    let (d, s) = (g.entries(&dev, &paths), g.entries(&side, &paths));
    let named = d
        .as_deref()
        .is_some_and(|e| e.contains("rust/gate/crates/lane"));
    assert!(named, "{d:?}");
    assert_ne!(d, s);
    assert_eq!(g.entries(&dev, &paths), d);
    assert_eq!(g.entries("0123456789abcdef", &paths), None);
}

#[test]
fn the_report_reads_every_source_and_the_door_says_how_to_use_it() {
    let dir = crate::checks::scratch("tool-builds-door");
    let (dev, _) = repo(&dir);
    let common = dir.join(".git");
    // b1 builds at 200 s, its HEAD then develop's commit (the reflog's first move, at 100 s), which the kept build begun at 1 s holds
    let line = r#"{"ev":"Phase","step":"tool-build","t0":"1970-01-01T00:03:20Z","t1":"1970-01-01T00:04:20Z","clone":"/d/.worktrees/b1","name":"karo-rust","make":"rust-test","task":"T7"}"#;
    std::fs::write(common.join("karo-events/499-x.jsonl"), line).unwrap();
    std::fs::write(common.join("karo-events/notes.txt"), "x").unwrap();
    let log = format!("l7r-tools: building develop's {dev} from /d (1970-01-01T00:00:01Z) with c\nl7r-tools: develop's {dev} is the tools' build\n");
    std::fs::write(dir.join("build.log"), log).unwrap();
    std::fs::create_dir_all(dir.join("projects")).unwrap();
    let input = Inputs {
        events: common.join("karo-events"),
        root: dir.to_path_buf(),
        build_log: dir.join("build.log"),
        projects: dir.join("projects"),
    };
    let g = Git::new(&common, 0.0);
    let (out, tsv) = report(&input, (0.0, 1000.0), &g, &g);
    holds(&out, "== the builder trees' tool builds\nall");
    holds(&out, "E  only a crate it builds on edited");
    holds(&out, "a kept build of HEAD stood (unexplained)");
    holds(&out, "0 tool results carrying");
    assert_eq!(tsv.lines().count(), 2, "{tsv}");
    let args = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let c = common.to_string_lossy().into_owned();
    let tsv_path = dir.join("rows.tsv").to_string_lossy().into_owned();
    let bl = dir.join("build.log").to_string_lossy().into_owned();
    let pj = dir.join("projects").to_string_lossy().into_owned();
    let base = [
        "--common",
        c.as_str(),
        "--build-log",
        bl.as_str(),
        "--projects",
        pj.as_str(),
    ];
    let done = cli(
        &args(&[&base[..], &["--tsv", tsv_path.as_str()]].concat()),
        &dir,
        &dir,
        100_000.0,
    );
    assert_eq!(done.code, 0, "{}", done.stderr);
    holds(
        &std::fs::read_to_string(&tsv_path).unwrap(),
        "kind\twhy\tleftover",
    );
    let bad_tsv = dir.join("no/such/dir/x.tsv").to_string_lossy().into_owned();
    assert_eq!(
        cli(
            &args(&[&base[..], &["--tsv", bad_tsv.as_str()]].concat()),
            &dir,
            &dir,
            100_000.0
        )
        .code,
        1
    );
    let defaults = cli(
        &args(&[
            "--common",
            c.as_str(),
            "--from",
            "1970-01-01T00:00:01Z",
            "--to",
            "1970-01-02T00:00:00Z",
        ]),
        &dir,
        &dir,
        0.0,
    );
    assert_eq!(defaults.code, 0, "{}", defaults.stderr);
    assert_eq!(cli(&args(&["--bogus"]), &dir, &dir, 100_000.0).code, 2);
    assert_eq!(
        cli(
            &args(&[
                "--common",
                c.as_str(),
                "--from",
                "2026-12-21T00:00:00Z",
                "--to",
                "2026-12-20T00:00:00Z"
            ]),
            &dir,
            &dir,
            0.0
        )
        .code,
        2
    );
    let none = cli(&args(&["--common", "/no/such"]), &dir, &dir, 1.0e9);
    assert_eq!(none.code, 2);
    holds(&none.stderr, "no karo-events directory");
}

// A row the report writes to the table: its leftover class beside, a head cut to 10 characters, no make said `(none)`.
#[test]
fn a_row_of_the_table_carries_its_leftover_class() {
    let mut r = row('E', Some("0123456789abcdef"), 0.0);
    r.build.make = String::new();
    r.build.code = Some(1);
    r.crates.insert("lane".to_owned());
    let mut other = row('D', Some("ab"), 0.0);
    other.on_develop = None;
    let table = super::tsv(&[r.clone(), other], &[]);
    holds(&table, "\t(none)\t");
    holds(&table, "\t0123456789\tyes\tlane");
    holds(&table, "\tab\t-\t");
    let rows = [r];
    let classed = super::tsv(&rows, &[(&rows[0], leftover::NEVER, None)]);
    holds(&classed, leftover::NEVER);
}

// A build line's `kept_why` - why the launcher ran no kept build in its place - is read, splits its leftover class in the table (a line
// without one keeps the class alone) and is the table's last column, `-` where the line does not say.
#[test]
fn the_launchers_reason_splits_a_leftover_class() {
    let said = phase(
        "tool-build",
        B1,
        "10:00:10",
        "10:01:50",
        r#","name":"karo-rust","make":"rust-test","kept_why":"own paths edited""#,
    );
    let builds = count::read(
        &[("499".to_owned(), said)],
        (t("2026-12-20T00:00:00Z"), t("2026-12-21T00:00:00Z")),
    );
    assert_eq!(builds[0].kept_why, "own paths edited");
    let mut r1 = row('E', Some("h2"), 0.0);
    r1.build.kept_why = "own paths edited".to_owned();
    let r2 = row('E', Some("h2"), 0.0);
    let table = leftover::table(&[(&r1, leftover::STOOD, None), (&r2, leftover::STOOD, None)]);
    holds(
        &table,
        "a kept build of HEAD stood (unexplained) - the launcher: own paths edited",
    );
    holds(
        &table,
        "a kept build of HEAD stood (unexplained)            0      0      0    1",
    );
    let rows = [r1, r2];
    let tsv = super::tsv(&rows, &[]);
    holds(&tsv, "\ttask_crates\tkept_why\n");
    holds(&tsv, "\town paths edited\n");
    assert!(tsv.lines().last().unwrap().ends_with("\t-"));
}

// Asserts TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built.
#[test]
fn a_build_of_an_unchanged_tool_is_counted_by_day_and_reason() {
    let said = |t0: &str, t1: &str, why: &str| {
        phase(
            "tool-build",
            B1,
            t0,
            t1,
            &format!(r#","name":"karo-gate","kept_why":"{why}""#),
        )
    };
    let read =
        |lines: &[String]| count::read(&[("499".to_owned(), lines.join("\n"))], (0.0, f64::MAX));
    let needed = said("10:00:00", "10:01:00", "own build asked");
    let builds = read(std::slice::from_ref(&needed));
    assert_eq!(count::needless(&builds), "none\n");
    let spare = said("11:00:00", "11:02:00", "own build asked (tool unchanged)");
    let builds = read(&[needed, spare]);
    assert_eq!(
        (builds[1].unchanged, builds[1].kept_why.as_str()),
        (true, "own build asked")
    );
    let table = count::needless(&builds);
    assert_eq!(table.lines().count(), 1);
    holds(&table, " own build asked");
    holds(&table, "1 builds     120 s building");
}

// A build its builder gave a reason for is left out of the count whose bar is none, and stands in its own by day, task and reason.
// Asserts TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built.
#[test]
fn a_build_with_a_reason_is_counted_apart() {
    let said = |t0: &str, t1: &str, task: &str, why: &str| {
        let more = format!(
            r#","name":"karo-guard","kept_why":"own build asked (tool unchanged, built for: {why})"{task}"#
        );
        phase("tool-build", B1, t0, t1, &more)
    };
    let timing = "the timing (tool unchanged) of both";
    let lines = [
        said("10:00:00", "10:01:00", r#","task":"S9""#, timing),
        said("11:00:00", "11:02:00", r#","task":"S9""#, timing),
        said("12:00:00", "12:01:00", "", "a trial"),
    ];
    let builds = count::read(&[("499".to_owned(), lines.join("\n"))], (0.0, f64::MAX));
    let first = &builds[0];
    assert_eq!(
        (first.unchanged, &*first.kept_why, &*first.reason),
        (true, "own build asked", timing)
    );
    assert_eq!(count::needless(&builds), "none\n");
    let table = count::reasoned(&builds);
    let rows: Vec<&str> = table.lines().collect();
    assert_eq!(rows.len(), 3, "{table}");
    holds(rows[0], "3 builds     240 s building");
    holds(rows[1], "  no task named: a trial");
    holds(rows[2], &format!("  S9: {timing}"));
    holds(rows[2], "2 builds     180 s building");
    assert_eq!(count::reasoned(&[]), "none\n");
}

// A Phase line of another step that names a tool build in its text is neither a build nor a wait.
#[test]
fn a_line_of_another_step_is_no_build() {
    let line = r#"{"ev":"Phase","step":"test-run","name":"after tool-build","clone":"/karo/.worktrees/b1","t0":"2026-12-20T00:00:00Z","t1":"2026-12-20T00:00:01Z"}"#;
    let logs = [("499".to_owned(), line.to_owned())];
    assert!(count::read(&logs, (0.0, f64::MAX)).is_empty());
}
