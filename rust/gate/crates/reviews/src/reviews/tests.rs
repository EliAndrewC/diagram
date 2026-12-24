// The reviews' shared fixtures - a scratch git repository with the tools the reviews ask by command stubbed (the gate wrapper, the
// finished-run probe, the engine key) - and the module root's own tests.

use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};

use serde_json::json;

use super::*;

// A fresh directory for one test.
pub(super) fn dir(name: &str) -> l7r_base::tempdir::Held<std::path::PathBuf> {
    let d = l7r_base::tempdir::TempDir::new(&format!("gate-reviews-{name}"));
    let root = std::fs::canonicalize(&d).unwrap();
    d.hold(root)
}

// `sh -c cmd` in `root`, which must succeed.
pub(super) fn sh(root: &Path, cmd: &str) {
    let o = Command::new("sh")
        .arg("-c")
        .arg(cmd)
        .current_dir(root)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&o.stderr);
    assert!(o.status.success(), "{cmd}: {said}");
}

// Write `text` to `root/rel`, its directories made.
pub(super) fn put(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

// `git <args>` in `root`, which must succeed: answered from memory where the test holds a repository there ([`held`]), else started, directly
// and not through `sh`, since a shell's start is a third of a commit's cost.
fn git_ok(root: &Path, args: &[&str]) {
    let o = l7r_base::spawn::output(Command::new("git").args(args).current_dir(root)).unwrap();
    let said = String::from_utf8_lossy(&o.stderr);
    assert!(o.status.success(), "git {args:?}: {said}");
}

// A linked worktree of `root` at its HEAD, `<root>/linked`, as a builder's pool tree is one of the clone.
pub(super) fn linked(root: &Path) -> PathBuf {
    let wt = root.join("linked");
    git_ok(root, &["worktree", "add", "-q", "--detach", "linked"]);
    wt
}

// The directories `rels` of `root`, gone.
pub(super) fn cleared(root: &Path, rels: &[&str]) {
    for rel in rels {
        std::fs::remove_dir_all(root.join(rel)).unwrap();
    }
}

// Commit everything in `root`.
pub(super) fn commit(root: &Path, msg: &str) {
    git_ok(root, &["add", "-A"]);
    git_ok(root, &["commit", "-q", "--allow-empty", "-m", msg]);
}

// The stubs of what the reviews ask by command: the gate wrapper (`stamp --fresh` green while `.git/green` exists; `check spec-lint
// --figure-pattern` a figure with `s` or `px`; the engines' paths) and the finished-run probe (`.git/live`'s lines; exit 1 with nothing
// on stdout while `.git/probe-dead` exists, as the real one fails open with no guard binary), and the Makefile's engine key.
pub(super) fn tools(root: &Path) {
    // written by `install`, another process, never by this one: a script this process writes while another test thread forks is held open
    // by that child until its exec, and running it then fails `Text file busy`, which `gate_state` reads as a red gate
    std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
    l7r_gate_core::write_executable(
        &root.join("scripts/gates/l7r-gate.sh"),
        "#!/bin/sh\nd=$(dirname \"$0\")/../..\ng=\"$d/.git\"\n[ -f \"$g\" ] && read -r _ g < \"$g\"\ncase \"$1\" in hamlet|mode-a) [ -f \"$g/stale-$1\" ] && exit 1; echo \"$(cd \"$g\" && pwd)/engine.bin\"; exit 0;; esac\nif [ \"$1\" = check ]; then [ -f \"$d/.git/no-pattern\" ] && { echo no pattern >&2; exit 1; }; echo '(?<![\\w.])\\d[\\d,]*(?:\\.\\d+)?\\s*(?:px|s)(?![\\w-])'; exit 0; fi\n[ -f .git/green ]\n",
    );
    put(
        root,
        "scripts/hooks/finished-run-hooks.sh",
        "[ -f \"$2/.git/probe-dead\" ] && exit 1\ncat \"$2/.git/live\" 2>/dev/null\nexit 0\n",
    );
    put(
        root,
        "Makefile",
        "engine-key:\n\t@cat .git/key 2>/dev/null || true\n",
    );
}

// The repository `root`'s own steps, each `git ...` joined by ` && `, a word with a space in it in single quotes: a repository held in
// memory (`l7r_base::testkit::git`), which the first `git init` of a thread makes.
pub(super) fn gits(root: &Path, steps: &str) {
    for step in steps.split(" && ") {
        let parts = step.split('\'').enumerate();
        let words = parts.flat_map(|(i, part)| match i % 2 {
            0 => part.split_whitespace().collect(),
            _ => vec![part],
        });
        let words: Vec<&str> = words.collect();
        assert_eq!(words[0], "git", "{step}");
        let said = l7r_base::testkit::git::run(&root.to_string_lossy(), &words[1..]);
        assert_eq!(said.code, 0, "{step}: {}", said.err);
    }
}

// A repository at `root` held in memory, no process started for it nor for what is asked of it: `git`'s questions are answered from its
// values, a commit lock is free, and the gate's launcher, which stands in no such tree, names the engines' binaries as [`tools`]' stub
// does.
pub(super) fn held(root: &Path) {
    let top = root.to_path_buf();
    let answers = move |cmd: &Command, _: &str| {
        // gone with its test, so that a later test of the same thread meets nothing of it
        if !top.exists() {
            return None;
        }
        let program = Path::new(cmd.get_program());
        if program == Path::new("flock") {
            return Some(answer(0, String::new()));
        }
        if !program.ends_with("scripts/gates/l7r-gate.sh") || program.exists() {
            return None;
        }
        let engine = cmd.get_args().next()?.to_string_lossy().into_owned();
        let own = l7r_base::layout::own_git_dir(program.ancestors().nth(3)?);
        Some(if own.join(format!("stale-{engine}")).exists() {
            answer(1, String::new())
        } else {
            answer(0, format!("{}\n", own.join("engine.bin").display()))
        })
    };
    l7r_base::spawn::answering(Some(std::rc::Rc::new(answers)));
    gits(
        root,
        "git init -q && git config user.email t@t && git config user.name 'T Tester'",
    );
}

// A program's answer: its exit and what it printed.
fn answer(code: i32, out: String) -> Output {
    Output {
        status: ExitStatus::from_raw(code << 8),
        stdout: out.into(),
        stderr: Vec::new(),
    }
}

// What the git of a scratch repository does not track: the stubbed tools and what a map's drawing leaves.
const UNTRACKED: &str = "scripts/\nMakefile\n.gencache/\n*.driver.json\n";

// A repository held in memory ([`held`]) with one commit, `origin/main` at it.
pub(super) fn repo(name: &str) -> l7r_base::tempdir::Held<PathBuf> {
    let d = dir(name);
    held(&d);
    put(&d, ".git/info/exclude", UNTRACKED);
    gits(
        &d,
        "git commit -q --allow-empty -m base && git update-ref refs/remotes/origin/main HEAD",
    );
    // the main checkout of the develop branch layout: the registry names the coordinator's tree, so the resolver gives the checkout as
    // its own main, with no mirror
    crate::layout_world::coordinator_of(&d);
    d
}

// [`repo`] on the real `git`, with the stubbed tools (untracked), for a module's `e2e` tests. It starts git as few times as it can: the
// identity is written into the repository's config, and `origin/main` as its ref file, in process.
pub(super) fn real_repo(name: &str) -> l7r_base::tempdir::Held<PathBuf> {
    let d = dir(name);
    git_ok(&d, &["init", "-q"]);
    let config = d.join(".git/config");
    let mut text = std::fs::read_to_string(&config).unwrap();
    text.push_str("[user]\n\temail = t@t\n\tname = T Tester\n");
    std::fs::write(&config, text).unwrap();
    git_ok(&d, &["commit", "-q", "--allow-empty", "-m", "base"]);
    let head = std::fs::read_to_string(d.join(".git/HEAD")).unwrap();
    let branch = head.trim().strip_prefix("ref: ").unwrap().to_owned();
    let id = std::fs::read_to_string(d.join(".git").join(branch)).unwrap();
    put(&d, ".git/refs/remotes/origin/main", &id);
    put(&d, ".git/info/exclude", UNTRACKED);
    tools(&d);
    crate::layout_world::coordinator_of(&d);
    d
}

// The clone's world by its files alone, no `git` started: a scratch directory whose `.git` holds the registry, the develop branch
// layout's as [`repo`]'s is; the readings that take a command are handed in ([`super::readings::tests::stub`]).
pub(super) fn bare(name: &str) -> l7r_base::tempdir::Held<PathBuf> {
    let d = dir(name);
    std::fs::create_dir_all(d.join(".git")).unwrap();
    crate::layout_world::coordinator_of(&d);
    d
}

// A linked worktree of `root` by its files alone, `<root>/linked`: its `.git` file names its git directory, whose `commondir` names the
// clone's, as `git worktree add` writes both.
pub(super) fn linked_files(root: &Path) -> PathBuf {
    linked_at(root, &root.join("linked"));
    root.join("linked")
}

// [`linked_files`] with its top at `tree`.
pub(super) fn linked_at(root: &Path, tree: &Path) {
    let own = root.join(".git/worktrees/linked");
    std::fs::create_dir_all(&own).unwrap();
    std::fs::create_dir_all(tree).unwrap();
    std::fs::write(own.join("commondir"), "../..\n").unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", own.display())).unwrap();
}

// A map folder: its manifest with these ink classes; in the live pool its spec too, which makes it a hamlet to the pool walk (a legacy
// folder with its manifest alone is a frozen exhibit). A live hamlet's elements are its Rust drawing's: `drawn` draws one.
pub(super) fn map(root: &Path, tree: &str, name: &str, classes: &[&str]) {
    if tree == "pool" {
        put(
            root,
            &format!("{tree}/hamlets/{name}/{name}.spec.json"),
            "{}",
        );
    }
    put(
        root,
        &format!("{tree}/hamlets/{name}/{name}.json"),
        &census(classes),
    );
}

fn census(classes: &[&str]) -> String {
    let census: serde_json::Map<String, serde_json::Value> = classes
        .iter()
        .map(|c| ((*c).to_owned(), json!(1)))
        .collect();
    json!({"ink_classes": census}).to_string()
}

// A live hamlet with its tracked manifest and the Rust driver's current drawing, both holding these classes.
pub(super) fn hamlet(root: &Path, name: &str, classes: &[&str]) {
    map(root, "pool", name, classes);
    drawn(root, name, classes);
}

// The Rust driver's drawing of the live hamlet `name` as the generation cache publishes it: its `.driver.json` holding these classes as
// its ink census, the entry's meta naming it and the stand-in engine the stub launcher names, so the drawing is current.
pub(super) fn drawn(root: &Path, name: &str, classes: &[&str]) {
    drawn_as(root, name, &census(classes));
}

// The driver's current drawing of `name` with this record (`drawn`'s, its text given).
pub(super) fn drawn_as(root: &Path, name: &str, record: &str) {
    put(
        root,
        &format!("pool/hamlets/{name}/{name}.driver.json"),
        record,
    );
    entry(
        root,
        "hamlets",
        name,
        "hamlet",
        ".spec.json",
        ".driver.json",
    );
}

// A generated compound, drawn and current: its program, its `.svg` tagging these kinds and the cache entry the building-map engine's
// stand-in names, as `drawn` does for a hamlet.
pub(super) fn compound(root: &Path, name: &str, kinds: &[&str]) {
    sheet(root, "pool", name, kinds);
    put(
        root,
        &format!("pool/compounds/{name}/{name}.compound.json"),
        "{}",
    );
    entry(root, "compounds", name, "mode-a", ".compound.json", ".svg");
}

// Generated compound `name` drawn again as `svg`, and current: a change the code cannot tell is judged on the drawn marks.
pub(super) fn redraw(root: &Path, name: &str, svg: &str) {
    put(root, &format!("pool/compounds/{name}/{name}.svg"), svg);
    entry(root, "compounds", name, "mode-a", ".compound.json", ".svg");
}

// The generation cache's entry for `pool/<tier>/<name>`, drawn by `engine` (the stand-in the stub launcher names) from its spec, with
// its one artifact, so the drawing is served as current.
fn entry(root: &Path, tier: &str, name: &str, engine: &str, spec: &str, artifact: &str) {
    use l7r_gate_pool::cache::{engine as eng, entry, stat, table, DIR, ENTRIES, TABLE};
    use std::os::unix::fs::MetadataExt as _;
    let dir = root.join("pool").join(tier).join(name);
    // the tree's own git directory, a linked worktree's too, as the stand-in launcher names it
    let bin = l7r_base::layout::own_git_dir(root).join("engine.bin");
    std::fs::write(&bin, "a stand-in engine").unwrap();
    let spec = dir.join(format!("{name}{spec}"));
    let artifact = format!("{name}{artifact}");
    let md = std::fs::metadata(dir.join(&artifact)).unwrap();
    let meta = entry::Meta {
        engine: engine.to_owned(),
        engine_id: eng::identity(&bin).unwrap().0,
        skip_render: false,
        spec: entry::Record {
            path: spec.display().to_string(),
            stat: stat::stat(&spec),
            hashed: 0,
            digest: l7r_base::sha256::hex(&std::fs::read(&spec).unwrap()),
        },
        artifacts: vec![entry::Artifact {
            name: artifact,
            size: md.size(),
            mtime: i128::from(md.mtime()) * 1_000_000_000 + i128::from(md.mtime_nsec()),
            ino: md.ino(),
        }],
        key: "k".to_owned(),
        reads: 0,
    };
    let at = root.join(DIR).join(ENTRIES).join(tier).join(name);
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join(entry::META), meta.json()).unwrap();
    std::fs::write(root.join(DIR).join(TABLE), format!("{}\n", table::HEADER)).unwrap();
}

// A building sheet: its SVG tagging these kinds, in a tier the building types declaration declares, by which the pool walk tells a hand
// sheet.
pub(super) fn sheet(root: &Path, tree: &str, name: &str, kinds: &[&str]) {
    put(
        root,
        l7r_gate_pool::DECLARATION,
        r#"[{"tier": "compounds"}]"#,
    );
    let tags = kinds.iter().fold(String::new(), |mut t, k| {
        let _ = std::fmt::Write::write_fmt(&mut t, format_args!("<g data-kind=\"{k}\"/>"));
        t
    });
    put(
        root,
        &format!("{tree}/compounds/{name}/{name}.svg"),
        &format!("<svg>{tags}</svg>"),
    );
}

// The feature `.tooling/feature.json` names, with a spec and these tasks.
pub(super) fn feature(root: &Path, name: &str, tasks: &str) {
    put(
        root,
        &format!("specs/{name}/spec.md"),
        "# x\n\n**Status**: Draft\n",
    );
    put(root, &format!("specs/{name}/tasks.md"), tasks);
    put(
        root,
        ".tooling/feature.json",
        &json!({"feature_directory": format!("specs/{name}")}).to_string(),
    );
}

// The clone's started task (`make task-start F=<feature> T=<task>`): its mark in the git common directory, as `task_start.rs` writes it.
pub(super) fn started(root: &Path, feature: &str, task: &str) {
    // the tree's own mark, as `make task-start` writes it, and its only one: a second would leave two tasks started
    unstarted(root);
    l7r_records::features::marks::write(
        &root.join(".git"),
        root,
        json!({"feature": feature, "task": task}),
        "2026-12-06T00:00:00Z",
    )
    .unwrap();
}

// No task started in `root`: every mark gone.
pub(super) fn unstarted(root: &Path) {
    let marks = root.join(".git").join(l7r_records::features::marks::DIR);
    if marks.exists() {
        std::fs::remove_dir_all(marks).unwrap();
    }
}

// The feature's event log: one event a row, `(seconds ago, ev, gm)`.
pub(super) fn events(root: &Path, feature: &str, rows: &[(i64, &str, bool)]) {
    let now = l7r_base::iso::now();
    let lines: String = rows
        .iter()
        .map(|(ago, ev, gm)| {
            #[expect(clippy::cast_precision_loss, reason = "a test's few seconds")]
            let at = now - *ago as f64;
            let secs = int_of(at);
            #[expect(clippy::cast_sign_loss, reason = "past the epoch")]
            let (year, month, day, hour, minute, second) =
                l7r_base::log::civil(secs as u64);
            let mut e =
                json!({"t": format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z"), "ev": ev});
            if *gm {
                e["gm"] = json!(true);
            }
            e.to_string() + "\n"
        })
        .collect();
    put(root, &format!(".git/l7r-events/{feature}.jsonl"), &lines);
}

#[test]
fn the_helpers_read_as_python_did() {
    assert_eq!(py_path("./a/./b/"), PathBuf::from("a/b"));
    assert_eq!(py_path(""), PathBuf::from("."));
    assert_eq!(py_path("."), PathBuf::from("."));
    let d = dir("helpers");
    put(&d, "o.json", "{\"a\": 1}");
    put(&d, "l.json", "[1]");
    put(&d, "bad.json", "{");
    assert_eq!(read_object(Some(&d.join("o.json")))["a"], json!(1));
    assert!(read_object(Some(&d.join("l.json"))).is_empty());
    assert!(read_object(Some(&d.join("bad.json"))).is_empty());
    assert!(read_object(Some(&d.join("none.json"))).is_empty());
    assert!(read_object(None).is_empty());
    assert!((as_float(Some(&json!(2.5))) - 2.5).abs() < 1e-9);
    assert!((as_float(Some(&json!(true))) - 1.0).abs() < 1e-9);
    assert!((as_float(Some(&json!(" 3 "))) - 3.0).abs() < 1e-9);
    assert!(as_float(Some(&json!("x"))).abs() < 1e-9);
    assert!(as_float(None).abs() < 1e-9);
    assert_eq!(int_of(-2.5), -2);
    assert_eq!(local_time(0.0, "%Y").len(), 4);
    assert_eq!(
        iso_seconds(Some(&json!("1970-01-01T00:01:00Z"))),
        Some(60.0)
    );
    assert_eq!(iso_seconds(Some(&json!(5))), None);
    assert_eq!(iso_seconds(None), None);
    write_json(&d.join("w.json"), &json!({"k": [1, 2.0]})).unwrap();
    assert_eq!(
        std::fs::read_to_string(d.join("w.json")).unwrap(),
        "{\n \"k\": [\n  1,\n  2.0\n ]\n}\n"
    );
    let _in_memory = l7r_base::testkit::git::elsewhere();
    assert!(git(&d, &["rev-parse", "HEAD"]).is_none());
    assert!(gitdir(&d).is_none());
    assert!(top_of(&d).is_none() && top_of(&d.join("o.json")).is_none());
    let r = bare("git");
    assert_eq!(gitdir(&r), Some(r.join(".git")));
    assert!(now() > 1.0e9);
}

// The review state is the clone's - its verdicts, clock, pairing and event log - so a linked worktree of it (a builder's pool tree, the
// landing worktree) reads it from the COMMON git directory, not the tree's own.
#[test]
fn a_linked_worktree_finds_the_clones_git_dir() {
    let r = bare("gitdir-linked");
    let wt = linked_files(&r);
    assert_eq!(gitdir(&wt), Some(r.join(".git")));
    std::fs::create_dir_all(wt.join("sub")).unwrap();
    assert_eq!(top_of(&wt.join("sub")), Some(wt));
}
