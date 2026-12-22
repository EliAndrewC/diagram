// `measure crate-split` (497 T26): the passes, the edit, the log's rows and the report by hand; the build end to end on a scratch
// workspace of two crates with the real cargo and GNU time; the replay on a scratch history split at its last commit.

use std::collections::{BTreeSet, HashSet};
use std::path::Path;
use std::process::Command;

use super::build::{edited, passes, report, row, Before};
use super::cli;
use super::replay::{built, home, manifest, Crate};

fn ask(words: &[&str]) -> crate::Reply {
    cli(&words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>())
}

fn write(root: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let file = root.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
}

fn git(root: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{err}");
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

// Everything under `root` committed, the commit's id returned.
fn commit(root: &Path, files: &[(&str, &str)]) -> String {
    write(root, files);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "c"]);
    git(root, &["rev-parse", "HEAD"])
}

#[test]
fn the_passes_run_warm_then_clean_twice_then_each_edit_twice() {
    let ps = passes(3, &[("s".to_owned(), "b/src/lib.rs".to_owned())]);
    let names: Vec<&str> = ps.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["warm", "clean1", "clean2", "s1", "s2"]);
    assert_eq!(
        ps.iter().map(|p| p.jobs).collect::<Vec<_>>(),
        [3, 1, 1, 1, 1]
    );
    assert_eq!(ps[0].before, Before::Nothing);
    assert_eq!(ps[1].before, Before::Clean);
    assert_eq!(ps[4].before, Before::Edit("b/src/lib.rs".to_owned()));
}

#[test]
fn the_edit_opens_the_first_top_level_function_and_a_file_with_none_is_said() {
    let text =
        "use x;\n\nstruct S;\n\npub(crate) fn one(a: u32) -> u32 {\n    a\n}\n\nfn two() {\n}\n";
    let want = "use x;\n\nstruct S;\n\npub(crate) fn one(a: u32) -> u32 {\n    let _split_probe = std::hint::black_box(7u64);\n    a\n}\n\nfn two() {\n}\n";
    assert_eq!(edited(text, 7).as_deref(), Some(want));
    assert_eq!(edited("const A: u32 = 1;\n", 7), None);
}

#[test]
fn a_log_line_gives_its_pass_crate_kind_and_peak() {
    let lib = "warm\t317332\t9.7\t0\trustc --crate-name l7r_base --edition=2021 src/lib.rs --crate-type lib -C opt-level=2";
    assert_eq!(
        row(lib),
        Some(("warm".into(), "l7r_base".into(), "lib".into(), 317_332))
    );
    let test = "clean1\t705080\t165.2\t0\trustc --crate-name run_state src/lib.rs --test";
    assert_eq!(row(test).unwrap().2, "test");
    let bare = "clean1\t2000\t1.0\t0\trustc --crate-name m src/main.rs";
    assert_eq!(row(bare).unwrap().2, "lib");
    // a rustc that named no crate (cargo's `-vV`), GNU time's status line and a peak not a number are no rows
    assert_eq!(row("warm\t100\t0.1\t0\trustc -vV"), None);
    assert_eq!(row("Command exited with non-zero status 1"), None);
    assert_eq!(row("warm\tx\t0.1\t0\trustc --crate-name a"), None);
}

#[test]
fn the_report_is_a_crate_and_kind_a_row_and_a_pass_a_column() {
    let rss = "warm\t1048576\t1\t0\trustc --crate-name a --crate-type lib\n\
               warm\t524288\t1\t0\trustc --crate-name a --crate-type lib\n\
               clean1\t2097152\t1\t0\trustc --crate-name a --test\n\
               clean1\t1572864\t1\t0\trustc --crate-name a --crate-type lib\n";
    let out = report(rss, "warm ok=true wall=1.0 load 1->2\n");
    let head = "| crate | kind | warm | clean1 |\n|---|---|---|---|\n";
    assert!(out.starts_with(head), "{out}");
    assert!(out.contains("| a | lib | 1.00 | 1.50 |\n"), "{out}");
    assert!(out.contains("| a | test | - | 2.00 |\n"), "{out}");
    assert!(out.ends_with("warm ok=true wall=1.0 load 1->2\n"), "{out}");
}

#[test]
fn the_door_refuses_what_it_cannot_run() {
    assert_eq!(ask(&[]).code, 2);
    assert_eq!(ask(&["nope"]).code, 2);
    assert_eq!(ask(&["build", "--work", "w"]).code, 2);
    assert_eq!(ask(&["build", "--bogus"]).code, 2);
    let base = ["build", "--work", "w", "--rev", "r", "--crates", "a"];
    let with = |more: &[&str]| ask(&[&base[..], more].concat()).code;
    assert_eq!(with(&["--edit", "nolabel"]), 2);
    assert_eq!(with(&["--warm-jobs", "x"]), 2);
    assert_eq!(ask(&["report", "--work", "/nonexistent"]).code, 2);
    assert_eq!(ask(&["report", "--bogus"]).code, 2);
    assert_eq!(ask(&["replay", "--rev", "r"]).code, 2);
    assert_eq!(ask(&["replay", "--bogus"]).code, 2);
    let r = ask(&[
        "replay",
        "--rev",
        "r",
        "--since",
        "2000-01-01",
        "--old",
        "x/src",
        "--crates",
        "y",
    ]);
    assert!(
        r.stderr
            .contains("--old x/src is no --crates directory's src"),
        "{}",
        r.stderr
    );
}

const A_LIB: &str = "pub fn one() -> u32 {\n    1\n}\n";
const B_LIB: &str = "pub fn two() -> u32 {\n    a::one() + 1\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn two() {\n        assert_eq!(super::two(), 2);\n    }\n}\n";

// A repository holding a cargo workspace `rust/` of `a` and `b`, `b` built on `a`, `b`'s library as `b_lib` says.
fn workspace(tag: &str, b_lib: &str) -> (l7r_base::tempdir::TempDir, String) {
    let repo = crate::checks::scratch(tag);
    git(&repo, &["init", "-q"]);
    let rev = commit(
        &repo,
        &[
            ("rust/Cargo.toml", "[workspace]\nmembers = [\"a\", \"b\"]\nresolver = \"2\"\n"),
            ("rust/a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
            ("rust/a/src/lib.rs", A_LIB),
            ("rust/b/Cargo.toml", "[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\na = { path = \"../a\" }\n"),
            ("rust/b/src/lib.rs", b_lib),
        ],
    );
    (repo, rev)
}

#[test]
fn the_build_runs_each_pass_once_on_a_copy_and_logs_each_rustc_s_peak() {
    let (repo, rev) = workspace("crate-split-build", B_LIB);
    let work = crate::checks::scratch("crate-split-work");
    let cargo = option_env!("CARGO").unwrap_or("cargo").to_owned();
    let (w, r) = (work.display().to_string(), repo.display().to_string());
    let args = [
        "build",
        "--work",
        &w,
        "--repo",
        &r,
        "--rev",
        &rev,
        "--crates",
        "a",
        "b",
        "--edit",
        "e=b/src/lib.rs",
        "--cargo",
        &cargo,
        "--warm-jobs",
        "2",
    ];
    // another crate's incremental directory: a clean pass leaves it
    let other = work.join("target/debug/incremental/other-1");
    std::fs::create_dir_all(&other).unwrap();
    let first = ask(&args);
    assert!(other.is_dir());
    assert_eq!(first.code, 0, "{}", first.stderr);
    let said = &first.stdout;
    for pass in ["warm", "clean1", "clean2", "e1", "e2"] {
        assert!(said.contains(&format!("{pass} ok=true wall=")), "{said}");
    }
    assert!(first.stdout.contains("| b | test |"), "{}", first.stdout);
    assert!(first.stdout.contains("| a | lib |"), "{}", first.stdout);
    let edited = std::fs::read_to_string(work.join("src/rust/b/src/lib.rs")).unwrap();
    assert_eq!(edited.matches("_split_probe").count(), 2, "{edited}");
    // each pass is done: a second run builds nothing and reports the same logs
    let again = ask(&args);
    assert_eq!(again.code, 0, "{}", again.stderr);
    let said = &again.stdout;
    let head = "| crate | kind | warm | clean1 | clean2 | e1 | e2 |";
    assert!(said.starts_with(head), "{said}");
    assert_eq!(said.matches("ok=true").count(), 5, "{said}");
    let report = ask(&["report", "--work", &w]);
    assert_eq!(report.stdout, again.stdout);
    // a package the workspace has no library of
    std::fs::remove_file(work.join("done")).unwrap();
    let none = ask(&[
        "build", "--work", &w, "--rev", &rev, "--crates", "zz", "--cargo", &cargo,
    ]);
    assert!(
        none.stderr.contains("no library package zz"),
        "{}",
        none.stderr
    );
}

#[test]
fn a_build_that_fails_an_edit_with_no_function_and_a_bad_copy_are_said() {
    let (repo, rev) = workspace("crate-split-broken", "pub fn two() -> u32 {\n    nope\n}\n");
    let work = crate::checks::scratch("crate-split-broken-work");
    let cargo = option_env!("CARGO").unwrap_or("cargo").to_owned();
    let (w, r) = (work.display().to_string(), repo.display().to_string());
    let failed = ask(&[
        "build", "--work", &w, "--repo", &r, "--rev", &rev, "--crates", "b", "--cargo", &cargo,
    ]);
    assert_eq!(failed.code, 1);
    assert!(
        failed.stderr.starts_with("FAILED warm ok=false"),
        "{}",
        failed.stderr
    );
    assert!(failed.stderr.contains("error"), "{}", failed.stderr);
    std::fs::write(work.join("done"), "warm\nclean1\nclean2\n").unwrap();
    std::fs::write(work.join("src/rust/a/src/lib.rs"), "const A: u32 = 1;\n").unwrap();
    let no_fn = ask(&[
        "build",
        "--work",
        &w,
        "--rev",
        &rev,
        "--crates",
        "a",
        "--edit",
        "e=a/src/lib.rs",
        "--cargo",
        &cargo,
    ]);
    assert!(
        no_fn
            .stderr
            .contains("a/src/lib.rs has no top-level fn to edit"),
        "{}",
        no_fn.stderr
    );
    let missing = ask(&[
        "build",
        "--work",
        &w,
        "--rev",
        &rev,
        "--crates",
        "a",
        "--edit",
        "e=a/src/gone.rs",
        "--cargo",
        &cargo,
    ]);
    assert_eq!(missing.code, 1, "{}", missing.stderr);
    let other = crate::checks::scratch("crate-split-bad-copy");
    let o = other.display().to_string();
    let bad = ask(&[
        "build",
        "--work",
        &o,
        "--repo",
        &r,
        "--rev",
        "no-such-rev",
        "--crates",
        "a",
        "--cargo",
        &cargo,
    ]);
    assert!(
        bad.stderr.contains("the copy of no-such-rev"),
        "{}",
        bad.stderr
    );
    std::fs::create_dir_all(other.join("src/rust")).unwrap();
    let no_cargo = ask(&[
        "build",
        "--work",
        &o,
        "--rev",
        &rev,
        "--crates",
        "a",
        "--cargo",
        "/nonexistent/cargo",
        "--toolchain",
        "x",
    ]);
    assert_eq!(no_cargo.code, 1, "{}", no_cargo.stderr);
}

#[test]
fn a_manifest_gives_its_name_and_dependencies() {
    let text = "[package]\nname = \"g\"\nversion = \"0.1.0\"\n\n[dependencies]\n# a note\nga = { path = \"a\" }\ngb.workspace = true\n\n[dev-dependencies]\ngc = \"1\"\n";
    let (name, deps) = manifest(text);
    assert_eq!(name, "g");
    assert_eq!(deps.into_iter().collect::<Vec<_>>(), ["ga", "gb.workspace"]);
}

fn crate_of(dir: &str, name: &str, deps: &[&str]) -> Crate {
    Crate {
        dir: dir.to_owned(),
        name: name.to_owned(),
        deps: deps.iter().map(|d| (*d).to_owned()).collect(),
        lines: 1,
    }
}

#[test]
fn a_file_is_the_deepest_holder_s_and_a_commit_compiles_what_is_built_on_it() {
    let crates = [
        crate_of("g/a", "ga", &[]),
        crate_of("g/b", "gb", &["ga"]),
        crate_of("g", "g", &["ga", "gb"]),
    ];
    let held: HashSet<String> = [
        "g/a/src/guards",
        "g/a/src/guards/x.rs",
        "g/b/src/guards",
        "g/b/src/guards/y",
        "g/src/lib.rs",
        "g/a/src/lib.rs",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert_eq!(home(&crates, &held, &["guards", "x"], 2), 0);
    assert_eq!(home(&crates, &held, &["guards", "y", "z"], 2), 1);
    assert_eq!(home(&crates, &held, &["guards"], 2), 2);
    assert_eq!(home(&crates, &held, &["lib"], 2), 2);
    assert_eq!(home(&crates, &held, &["gone"], 2), 2);
    let all = built(&crates, &BTreeSet::from([0]));
    assert_eq!(all.into_iter().collect::<Vec<_>>(), [0, 1, 2]);
    assert_eq!(built(&crates, &BTreeSet::from([1])).len(), 2);
}

// The history: c1 adds the old crate `g` (x, y, lib, guards); c2 edits x; c3 edits y and lib; c4 a test file alone; c5 adds a file
// the split does not keep; c6 splits it - `ga` holding x (5 lines), `gb` built on `ga` holding y (5), the leaf `g` (6, its
// `guards.rs` kept) on both.
fn history(repo: &Path) -> (String, String) {
    git(repo, &["init", "-q"]);
    let old = [
        ("g/Cargo.toml", "[package]\nname = \"g\"\n"),
        ("g/src/lib.rs", "a\n"),
        ("g/src/guards.rs", "a\n"),
        ("g/src/guards/x.rs", "a\n"),
        ("g/src/guards/y.rs", "a\n"),
    ];
    commit(repo, &old);
    commit(repo, &[("g/src/guards/x.rs", "b\n")]);
    commit(
        repo,
        &[
            ("g/src/guards/y.rs", "b\n"),
            ("g/src/lib.rs", "b\n"),
            ("g/notes.md", "n\n"),
        ],
    );
    commit(repo, &[("g/src/guards/x/tests.rs", "t\n")]);
    let rev = commit(repo, &[("g/src/gone.rs", "g\n")]);
    for gone in [
        "g/src/guards/x.rs",
        "g/src/guards/y.rs",
        "g/src/guards/x/tests.rs",
        "g/src/gone.rs",
    ] {
        std::fs::remove_file(repo.join(gone)).unwrap();
    }
    let split = commit(
        repo,
        &[
            ("g/a/Cargo.toml", "[package]\nname = \"ga\"\n"),
            ("g/a/src/lib.rs", "1\n2\n"),
            ("g/a/src/guards/x.rs", "1\n2\n3"),
            ("g/b/Cargo.toml", "[package]\nname = \"gb\"\n\n[dependencies]\nga = { path = \"../a\" }\n"),
            ("g/b/src/lib.rs", "1\n"),
            ("g/b/src/guards/y.rs", "1\n2\n3\n4\n"),
            ("g/Cargo.toml", "[package]\nname = \"g\"\n\n[dependencies]\nga = { path = \"a\" }\ngb = { path = \"b\" }\n"),
            ("g/src/lib.rs", "1\n2\n3\n4\n5\n"),
        ],
    );
    (rev, split)
}

#[test]
fn the_replay_counts_what_each_commit_compiles_after_the_split() {
    let repo = crate::checks::scratch("crate-split-replay");
    let (rev, split) = history(&repo);
    let r = repo.display().to_string();
    let out = ask(&[
        "replay",
        "--repo",
        &r,
        "--rev",
        &rev,
        "--layout",
        &split,
        "--since",
        "2000-01-01",
        "--old",
        "g/src/",
        "--crates",
        "g/a",
        "g/b/",
        "g",
    ]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    let want = format!(
        "lines at {split}: a 5, b 5, g 6; whole 16\n\
         built on each: a [b g], b [g], g []\n\
         4 commits touched a source file of g/src; commits touching each: a 2, b 2, g 3\n\
         before: 1 crate, 16 lines a commit; after: a mean of 2.25 crates, 12 lines (77%)\n\
         counted as the leaf's: gone 1, guards 1, lib 2\n"
    );
    assert_eq!(out.stdout, want);
    let none = ask(&[
        "replay",
        "--repo",
        &r,
        "--rev",
        &rev,
        "--layout",
        &split,
        "--since",
        "2000-01-01",
        "--old",
        "g/b/src",
        "--crates",
        "g/b",
    ]);
    let said = &none.stdout;
    let want = format!("no commit of {rev} since 2000-01-01 touched a source file of g/b/src\n");
    assert!(said.ends_with(&want), "{said}");
    let bad = ask(&[
        "replay",
        "--repo",
        &r,
        "--rev",
        "no-such",
        "--since",
        "2000-01-01",
        "--old",
        "g/src",
        "--crates",
        "g",
    ]);
    assert_eq!(bad.code, 1, "{}", bad.stderr);
}

// A stand-in cargo: what it was run with - its words, whether a slot mark and the pool's jobserver were handed it, and the most of
// the slot directory's compiler tokens held at any of 15 looks 30 ms apart, past one broker's offer and read-back (275 ms) - one line
// to `$SEEN`.
const STAND_IN: &str = "#!/bin/bash\nheld=0\nfor _ in {1..15}; do n=0; for f in \"$L7R_BUILD_SLOT_DIR\"/token-[0-9]*; do [ -e \"$f\" ] && ! flock -n \"$f\" true && n=$((n + 1)); done; [ $n -gt $held ] && held=$n; sleep 0.03; done\necho \"words=$* held=${L7R_BUILD_SLOT_HELD:-} jobserver=${CARGO_MAKEFLAGS:-} tokens=$held\" >> \"$SEEN\"\n";

// The pass's command run with a stand-in cargo and a scratch slot directory, the stand-in's line and the slot marks returned.
fn pass_seen(tag: &str, root: Option<&Path>, pass: &super::build::Pass) -> (String, String) {
    let scratch = crate::checks::scratch(tag);
    let (cargo, seen, slots) = (
        scratch.join("cargo"),
        scratch.join("seen"),
        scratch.join("slots"),
    );
    std::fs::write(&cargo, STAND_IN).unwrap();
    std::fs::set_permissions(&cargo, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let work = super::build::Work {
        dir: scratch.join("work"),
        workspace: scratch.to_path_buf(),
        cargo: vec![cargo.display().to_string()],
        crates: vec!["a".to_owned()],
        root: root.map(Path::to_path_buf),
    };
    let ran = work
        .pass(pass)
        .env_remove("L7R_BUILD_SLOT_HELD")
        .env_remove("L7R_BUILD_CRITICAL")
        .env("SEEN", &seen)
        .env("L7R_BUILD_SLOT_DIR", &slots)
        .env("L7R_TOOLS_HOME", &*scratch)
        .env("L7R_BUILD_SLOTS", "1")
        .env("L7R_BUILD_TOKENS", "4")
        .env("L7R_TOOL_PHASE_GATE", scratch.join("no-gate"))
        .status()
        .unwrap();
    assert!(ran.success());
    let read = |p: &Path| std::fs::read_to_string(p).unwrap_or_default();
    (read(&seen), read(&slots.join("holds.jsonl")))
}

// 499 T52: under the live tree's slot library a pass's cargo holds a build slot and a compiler token, its start mark written; the
// warm pass builds on the pool's jobserver, a -j 1 pass on cargo's own and its one token alone, no broker's offer held beside it
// (501 T28: the clean pass saw 2 on 2026-12-21); with no live tree it runs bare, as a test's build does
#[test]
fn each_pass_s_cargo_takes_a_build_slot_and_the_pool_s_tokens() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let all = passes(3, &[]);
    let (warm, marks) = pass_seen("crate-split-slot-warm", Some(&root), &all[0]);
    let pooled = "words=test --no-run -j 3 -p a held=1 jobserver=-j --jobserver-auth=fifo:";
    assert!(warm.starts_with(pooled), "{warm}");
    // its first token, and the broker's where an offer to the jobserver stood at a look (a stand-in reads none)
    let first_or_offered =
        warm.trim_end().ends_with("tokens=1") || warm.trim_end().ends_with("tokens=2");
    assert!(first_or_offered, "{warm}");
    let named = "\"step\":\"build\",\"name\":\"crate-split\"";
    assert!(marks.contains(named), "{marks}");
    assert!(marks.contains("crate-split (pid "), "{marks}");
    let (clean, _) = pass_seen("crate-split-slot-clean", Some(&root), &all[1]);
    assert_eq!(
        clean,
        "words=test --no-run -j 1 -p a held=1 jobserver= tokens=1\n"
    );
    let (bare, marks) = pass_seen("crate-split-slot-bare", None, &all[1]);
    assert_eq!(
        bare,
        "words=test --no-run -j 1 -p a held= jobserver= tokens=0\n"
    );
    assert_eq!(marks, "");
    let (no_lib, _) = pass_seen(
        "crate-split-slot-no-lib",
        Some(Path::new("/nonexistent")),
        &all[1],
    );
    assert_eq!(no_lib, bare);
}
