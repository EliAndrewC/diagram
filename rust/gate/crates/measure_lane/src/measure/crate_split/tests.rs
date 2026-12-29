// `measure crate-split`: the passes, the edit, the log's rows and the report by hand; the build end to end on a scratch workspace of two
// crates with a stand-in cargo, and once with the real one (`tests/e2e.rs`); the replay on a scratch history split at its last commit.

use std::collections::{BTreeSet, HashSet};
use std::path::Path;
use std::process::Command;

use super::build::{edited, passes, report, row, Before};
use super::cli;
use super::replay::{built, home, manifest, Crate};

mod e2e;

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
    let out = karo_os::spawn::output(
        Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args),
    )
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
    let lib = "warm\t317332\t9.7\t0\trustc --crate-name karo_base --edition=2021 src/lib.rs --crate-type lib -C opt-level=2";
    assert_eq!(
        row(lib),
        Some(("warm".into(), "karo_base".into(), "lib".into(), 317_332))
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

// The files of a cargo workspace of `a` and `b`, `b` built on `a`, under `at`.
fn workspace(at: &str) -> Vec<(String, &'static str)> {
    let files = [
        ("Cargo.toml", "[workspace]\nmembers = [\"a\", \"b\"]\nresolver = \"2\"\n"),
        ("a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        ("a/src/lib.rs", A_LIB),
        ("b/Cargo.toml", "[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\na = { path = \"../a\" }\n"),
        ("b/src/lib.rs", B_LIB),
    ];
    files
        .map(|(path, text)| (format!("{at}/{path}"), text))
        .into()
}

fn placed(root: &Path, files: &[(String, &str)]) {
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), *t)).collect();
    write(root, &files);
}

// A stand-in cargo in `dir`, over a work directory whose copy is made: `metadata` names the library of `a` and of `b`, and a build logs
// one line a rustc as the wrapper does, its peak the pass's `-j`, and adds what it was asked to `asked`. Where a file `red` stands, a
// build says so and fails.
fn stand_in_cargo(dir: &Path) -> String {
    let at = dir.join("cargo");
    let text = r#"#!/bin/sh
here=$(dirname "$0")
if [ "$1" = metadata ]; then
  p() { printf '{"name": "%s", "targets": [{"kind": ["test"], "src_path": "x"}, {"kind": ["lib"], "src_path": "%s"}]}' "$1" "$PWD/$1/src/lib.rs"; }
  printf '{"packages": [%s, %s]}' "$(p a)" "$(p b)"
  exit
fi
echo "$KARO_SPLIT_PASS $*" >> "$here/asked"
[ -e "$here/red" ] && { echo "error: it is red"; exit 101; }
row() { printf '%s\t%s\t1\t0\trustc --crate-name %s\n' "$KARO_SPLIT_PASS" 1048576 "$1" >> "$KARO_SPLIT_LOG"; }
row "a --crate-type lib"; row "b --test"
"#;
    karo_gate_core::write_executable(&at, text);
    at.display().to_string()
}

#[test]
fn the_build_runs_each_pass_once_and_logs_each_rustc_s_peak() {
    let work = crate::checks::scratch("crate-split-work");
    placed(&work, &workspace("src/rust"));
    let cargo = stand_in_cargo(&work);
    let w = work.display().to_string();
    let args = [
        "build",
        "--work",
        &w,
        "--rev",
        "r",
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
    // the built crates' incremental directories, and another crate's: a clean pass removes the first and leaves the other
    let incremental = |name: &str| work.join("target/debug/incremental").join(name);
    for name in ["a-1", "b-1", "other-1"] {
        std::fs::create_dir_all(incremental(name)).unwrap();
    }
    let lib = work.join("src/rust/a/src/lib.rs");
    let old = std::time::UNIX_EPOCH;
    let opened = std::fs::File::options().append(true).open(&lib).unwrap();
    opened.set_modified(old).unwrap();
    let first = ask(&args);
    assert_eq!(first.code, 0, "{}", first.stderr);
    let stands = ["a-1", "b-1", "other-1"].map(|n| incremental(n).is_dir());
    assert_eq!(stands, [false, false, true]);
    // its library root is touched too, so that cargo builds it again
    assert!(lib.metadata().unwrap().modified().unwrap() > old);
    let said = &first.stdout;
    for pass in ["warm", "clean1", "clean2", "e1", "e2"] {
        assert!(said.contains(&format!("{pass} ok=true wall=")), "{said}");
    }
    let asked = "warm test --no-run -j 2 -p a -p b\nclean1 test --no-run -j 1 -p a -p b\nclean2 test --no-run -j 1 -p a -p b\n\
                 e1 test --no-run -j 1 -p a -p b\ne2 test --no-run -j 1 -p a -p b\n";
    let seen = || std::fs::read_to_string(work.join("asked")).unwrap();
    assert_eq!(seen(), asked);
    let row = "| 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |";
    assert!(said.contains(&format!("| b | test {row}")), "{said}");
    assert!(said.contains(&format!("| a | lib {row}")), "{said}");
    let edited = std::fs::read_to_string(work.join("src/rust/b/src/lib.rs")).unwrap();
    assert_eq!(edited.matches("_split_probe").count(), 2, "{edited}");
    // each pass is done: a second run builds nothing and reports the same logs
    let again = ask(&args);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert_eq!(seen(), asked);
    let said = &again.stdout;
    let head = "| crate | kind | warm | clean1 | clean2 | e1 | e2 |";
    assert!(said.starts_with(head), "{said}");
    assert_eq!(said.matches("ok=true").count(), 5, "{said}");
    let report = ask(&["report", "--work", &w]);
    assert_eq!(report.stdout, again.stdout);
    // a package the workspace has no library of
    let none = ask(&[
        "build", "--work", &w, "--rev", "r", "--crates", "zz", "--cargo", &cargo,
    ]);
    let why = "no library package zz";
    assert!(none.stderr.contains(why), "{}", none.stderr);
}

#[test]
fn a_build_that_fails_an_edit_with_no_function_and_a_bad_copy_are_said() {
    let work = crate::checks::scratch("crate-split-broken-work");
    placed(&work, &workspace("src/rust"));
    let cargo = stand_in_cargo(&work);
    let w = work.display().to_string();
    let build = |more: &[&str]| {
        let base = [
            "build", "--work", &w, "--rev", "r", "--cargo", &cargo, "--crates", "a",
        ];
        ask(&[&base[..], more].concat())
    };
    std::fs::write(work.join("red"), "").unwrap();
    let failed = build(&[]);
    assert_eq!(failed.code, 1);
    let said = &failed.stderr;
    assert!(said.starts_with("FAILED warm ok=false"), "{said}");
    assert!(said.contains("error: it is red"), "{said}");
    // the pass that failed is not done
    assert!(!work.join("done").exists());
    std::fs::write(work.join("done"), "warm\nclean1\nclean2\n").unwrap();
    std::fs::write(work.join("src/rust/a/src/lib.rs"), "const A: u32 = 1;\n").unwrap();
    let no_fn = build(&["--edit", "e=a/src/lib.rs"]);
    let why = "a/src/lib.rs has no top-level fn to edit";
    assert!(no_fn.stderr.contains(why), "{}", no_fn.stderr);
    let missing = build(&["--edit", "e=a/src/gone.rs"]);
    assert_eq!(missing.code, 1, "{}", missing.stderr);
    // a directory that is no repository has no such commit to copy
    let other = crate::checks::scratch("crate-split-bad-copy");
    let o = other.display().to_string();
    let bad = ask(&[
        "build",
        "--work",
        &o,
        "--repo",
        &o,
        "--rev",
        "no-such-rev",
        "--crates",
        "a",
        "--cargo",
        &cargo,
    ]);
    let why = "the copy of no-such-rev";
    assert!(bad.stderr.contains(why), "{}", bad.stderr);
    std::fs::create_dir_all(other.join("src/rust")).unwrap();
    let no_cargo = ask(&[
        "build",
        "--work",
        &o,
        "--rev",
        "r",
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
    karo_gate_core::ci::fixtures::held(repo, &[]);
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

// A stand-in cargo: what it was run with - its words, whether a slot mark and the pool's jobserver were handed it, whether a compiler
// token is held, and whether the shell that runs it has another child, which is the pool's broker - one line to `$SEEN`.
const STAND_IN: &str = "#!/bin/bash\nheld=no\nfor f in \"$KARO_BUILD_SLOT_DIR\"/token-[0-9]*; do [ -e \"$f\" ] && ! flock -n \"$f\" true && held=yes; done\nread -ra kids < \"/proc/$PPID/task/$PPID/children\"\nbroker=no; [ ${#kids[@]} -gt 1 ] && broker=yes\necho \"words=$* held=${KARO_BUILD_SLOT_HELD:-} jobserver=${CARGO_MAKEFLAGS:-} token=$held broker=$broker\" >> \"$SEEN\"\n";

// The pass's command run with a stand-in cargo and a scratch slot directory, the stand-in's line and the slot marks returned.
fn pass_seen(tag: &str, root: &Path, pass: &super::build::Pass) -> (String, String) {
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
        root: Some(root.to_path_buf()),
    };
    let ran = work
        .pass(pass)
        .env_remove("KARO_BUILD_SLOT_HELD")
        .env_remove("KARO_BUILD_CRITICAL")
        .env("SEEN", &seen)
        .env("KARO_BUILD_SLOT_DIR", &slots)
        .env("KARO_TOOLS_HOME", &*scratch)
        .env("KARO_BUILD_SLOTS", "1")
        .env("KARO_BUILD_TOKENS", "4")
        .env("KARO_TOOL_PHASE_GATE", scratch.join("no-gate"))
        .status()
        .unwrap();
    assert!(ran.success());
    let read = |p: &Path| std::fs::read_to_string(p).unwrap_or_default();
    (read(&seen), read(&slots.join("holds.jsonl")))
}

// Under the live tree's slot library a pass's cargo holds a build slot and a compiler token, its start mark written. The warm pass builds
// on the pool's jobserver, its broker beside it; a `-j 1` pass on cargo's own, the broker ended before cargo starts, since one left offering
// would hold a second token.
#[test]
fn each_pass_s_cargo_takes_a_build_slot_and_the_pool_s_tokens() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let all = passes(3, &[]);
    let (warm, marks) = pass_seen("crate-split-slot-warm", &root, &all[0]);
    let pooled = "words=test --no-run -j 3 -p a held=1 jobserver=-j --jobserver-auth=fifo:";
    assert!(warm.starts_with(pooled), "{warm}");
    assert!(warm.ends_with(" token=yes broker=yes\n"), "{warm}");
    let named = "\"step\":\"build\",\"name\":\"crate-split\"";
    assert!(marks.contains(named), "{marks}");
    assert!(marks.contains("crate-split (pid "), "{marks}");
    let (clean, _) = pass_seen("crate-split-slot-clean", &root, &all[1]);
    let alone = "words=test --no-run -j 1 -p a held=1 jobserver= token=yes broker=no\n";
    assert_eq!(clean, alone);
}

// With no live tree, or no slot library in it, a pass runs its cargo bare.
#[test]
fn a_pass_with_no_slot_library_runs_its_cargo_bare() {
    for root in [None, Some("/nonexistent")] {
        let work = super::build::Work {
            dir: "/w".into(),
            workspace: "/w/src".into(),
            cargo: vec!["cargo".to_owned(), "+x".to_owned()],
            crates: vec!["a".to_owned()],
            root: root.map(Into::into),
        };
        let ran = work.pass(&passes(3, &[])[1]);
        let words: Vec<&str> = ran.get_args().map(|a| a.to_str().unwrap()).collect();
        assert_eq!(ran.get_program(), "cargo");
        assert_eq!(words, ["+x", "test", "--no-run", "-j", "1", "-p", "a"]);
    }
}
