// The readers of the second compiles: the event logs' ends, a run's name, a builder's kept output, and what a change reaches.

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::ci::fixtures::git;
use karo_gate_task_tree::told;
use serde_json::json;

use super::super::super::real;
use super::*;

fn at(s: &str) -> f64 {
    karo_os::iso::parse(s).unwrap()
}

fn row(krate: &str, end: &str) -> String {
    json!({"ev": "Phase", "step": "build", "t0": "2026-12-25T10:00:00Z", "t1": end, "t": end, "code": 0, "make": "m", "clone": "/w/b2",
        "run": 7, "crates": [krate], "compiled": 1})
    .to_string()
}

// Catches a long log read whole or a row lost at a step's edge: the rows since a time, from every log written to since, and no other.
// Asserts COORDINATOR_KEPT_AWAKE.compiled_twice_said.
#[test]
fn the_rows_since_a_time_are_read_from_the_logs_ends() {
    let t = told::dir("twice-builds");
    let dir = t.path();
    let mut long = row("old", "2026-12-25T10:01:00Z") + "\n";
    let filler =
        json!({"ev": "Bash", "t": "2026-12-25T10:30:00Z", "cmd": "x".repeat(900)}).to_string();
    for _ in 0..2600 {
        writeln!(long, "{filler}").unwrap();
    }
    writeln!(
        long,
        "{}\nnot json \"Phase\" \"compiled\"",
        row("mid", "2026-12-25T11:00:00Z")
    )
    .unwrap();
    for _ in 0..1300 {
        writeln!(long, "{filler}").unwrap();
    }
    std::fs::write(dir.join("a.jsonl"), long).unwrap();
    std::fs::write(dir.join("b.jsonl"), row("new", "2026-12-25T11:30:00Z")).unwrap();
    std::fs::write(dir.join("c.log"), row("not", "2026-12-25T11:30:00Z")).unwrap();
    std::fs::create_dir(dir.join("d.jsonl")).unwrap();
    let got = |since: f64| {
        let mut all: Vec<String> = builds(dir, since)
            .iter()
            .map(|b| b.crates[0].clone())
            .collect();
        all.sort();
        all
    };
    assert_eq!(got(at("2026-12-25T10:15:00Z")), ["mid", "new"]);
    assert_eq!(got(0.0), ["mid", "new", "old"]);
    assert_eq!(got(real::now() + 60.0), [""; 0]);
    assert_eq!(builds(&dir.join("none"), 0.0), []);
}

// A tier's run by the lane's id, the last begun by its first build; before any had begun, and in a builder's tree, the tree and the pid.
// Asserts COORDINATOR_KEPT_AWAKE.compiled_twice_said.
#[test]
fn a_run_is_named_by_the_lane_s_id_or_by_its_tree() {
    let common = Path::new("/w/.git");
    let lines = [
        json!({"event": "snapshot", "tier": "check", "id": "check-1", "utc": "2026-12-25T10:00:00Z"}),
        json!({"event": "snapshot", "tier": "check", "id": "check-2", "utc": "2026-12-25T11:00:00Z"}),
        json!({"event": "batch", "batch": "lane-3", "utc": "2026-12-25T10:00:00Z"}),
    ];
    let layout = karo_text::layout::Layout::from_common(common);
    let named = |tree: &str, when: &str| {
        let clone = layout.role_tree(tree).display().to_string();
        name(common, &lines, (&clone, 5), at(when))
    };
    let run = |tree: &str, when: &str| named(tree, when).run;
    assert_eq!(run("check", "2026-12-25T10:59:00Z"), "check-1");
    assert_eq!(run("check", "2026-12-25T11:00:00Z"), "check-2");
    assert_eq!(run("land", "2026-12-25T11:00:00Z"), "lane-3");
    assert_eq!(named("land", "2026-12-25T11:00:00Z").tier, Some(LAND));
    let early = named("check", "2026-12-25T09:00:00Z");
    assert_eq!(early.tier, Some(CHECK));
    assert!(early.run.ends_with("-5"), "{}", early.run);
    let own = name(common, &lines, ("/w/.worktrees/b2", 7), 0.0);
    assert_eq!((own.run.as_str(), own.tier), ("b2-7", None));
}

// A builder's output: the live run begun last by the first build, else the first log ended after it; none in a directory of no repository.
// Asserts COORDINATOR_KEPT_AWAKE.compiled_twice_said.
#[test]
fn a_builder_s_output_is_what_its_tree_kept() {
    let t = told::dir("twice-output");
    let repo = t.path().join("b2");
    std::fs::create_dir(&repo).unwrap();
    git(&repo, &["init", "-q"]);
    let store = repo.join(".git/last-run");
    std::fs::create_dir_all(store.join("live")).unwrap();
    assert_eq!(kept_output(&repo, 100.0), None);
    std::fs::write(store.join("aa.log"), "ended").unwrap();
    std::fs::write(store.join("aa.rc"), "0").unwrap();
    assert_eq!(kept_output(&repo, 100.0).as_deref(), Some("ended"));
    assert_eq!(kept_output(&repo, real::now() + 60.0), None);
    for (dir, text) in [
        ("k.1.50", "first"),
        ("k.2.90", "second"),
        ("k.3.120", "later"),
    ] {
        let d = store.join("live").join(dir);
        std::fs::create_dir(&d).unwrap();
        std::fs::write(d.join("part"), text).unwrap();
    }
    std::fs::create_dir(store.join("live/k.4.95")).unwrap();
    std::fs::write(store.join("live/k"), "k.3.120").unwrap();
    assert_eq!(kept_output(&repo, 100.0).as_deref(), Some("second"));
    assert_eq!(kept_output(&t.path().join("none"), 100.0), None);
}

// The change that reaches furthest: `base`, under `mid` and `top` and the tests of `side`, over `top`, which nothing is built on.
// Asserts COORDINATOR_KEPT_AWAKE.compiled_twice_said.
#[test]
fn a_change_s_reach_is_read_from_the_manifests() {
    let t = told::dir("twice-reach");
    let repo = t.path();
    git(repo, &["init", "-q"]);
    git(repo, &["config", "user.email", "t@t"]);
    git(repo, &["config", "user.name", "t"]);
    let put = |path: &str, text: &str| {
        let p = repo.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    };
    let commit = || {
        git(repo, &["add", "-A", "--", "rust"]);
        git(repo, &["commit", "-qm", "x"]);
        git(repo, &["rev-parse", "HEAD"]).trim().to_owned()
    };
    put("rust/base/Cargo.toml", "[package]\nname = \"base\"\n");
    put(
        "rust/g/mid/Cargo.toml",
        "[package]\n[dependencies]\nbase = { path = \"../../base\" }\n",
    );
    put(
        "rust/g/top/Cargo.toml",
        "[package]\n[dependencies]\nmid = { path = \"../mid\" }\n",
    );
    put(
        "rust/side/Cargo.toml",
        "[package]\n[dependencies]\n[dev-dependencies]\nmid = { path = \"../g/mid\" }\n",
    );
    let from = commit();
    put("rust/notes.md", "x");
    let none = commit();
    assert_eq!(reach(repo, &from, &none), None);
    put("rust/base/src/lib.rs", "// a\n");
    put("rust/g/top/src/lib.rs", "// a\n");
    let to = commit();
    assert_eq!(
        reach(repo, &from, &to),
        Some(("rust/base".to_owned(), 3, 2))
    );
    assert_eq!(reach(repo, "0000", &to), None);
}
