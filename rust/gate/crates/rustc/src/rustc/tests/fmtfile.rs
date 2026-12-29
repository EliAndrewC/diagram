// `make format FILE=<path>`: rustfmt over the one file named, read on its standard input so rustfmt follows none of
// its `mod` children, with its crate's edition; another crate's file, and the file's own children, keep their bytes.

use std::path::Path;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, SystemTime};

use super::fakes::{commit, give, held, reads, rustfmt, says};
use super::{dispatch, two_crates, world_with};
use crate::rustc::fmtfile::written;
use crate::rustc::World;

pub(super) mod e2e;
mod hook_e2e;
mod known;

fn rustfmt_calls(world: &World) -> Vec<String> {
    std::fs::read_to_string(world.path_dir.join("rustfmt-calls"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| (*w).to_owned()).collect()
}

fn read(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap()
}

// Two crates, each with a file rustfmt would change; `a`'s `lib.rs` declares a child module that would change too.
fn unformatted(root: &Path) {
    std::fs::write(
        root.join("rust/a/Cargo.toml"),
        "[package]\nname = \"a\"\nedition = \"2021\"\n",
    )
    .unwrap();
    std::fs::write(root.join("rust/a/src/lib.rs"), "mod k;\nfn  f( ) {}\n").unwrap();
    std::fs::write(root.join("rust/a/src/k.rs"), "fn  g( ) {}\n").unwrap();
    std::fs::write(root.join("rust/b/src/lib.rs"), "fn  h( ) {}\n").unwrap();
}

#[test]
fn a_file_run_formats_that_file_alone_with_its_crates_edition() {
    let (root, ..) = two_crates();
    unformatted(&root);
    let world = world_with(&root, "exit 0");
    rustfmt(&world);
    let done = dispatch(&world, &words(&["format", "--file", "rust/a/src/lib.rs"]));
    assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
    assert_eq!(read(&root, "rust/a/src/lib.rs"), "mod k;\nfn f( ) {}\n");
    // another crate's file and the named file's own child keep their bytes
    assert_eq!(read(&root, "rust/b/src/lib.rs"), "fn  h( ) {}\n");
    assert_eq!(read(&root, "rust/a/src/k.rs"), "fn  g( ) {}\n");
    assert!(
        done.stdout
            .contains("rust-checks: format on rust/a/src/lib.rs: formatted"),
        "{}",
        done.stdout
    );
    // rustfmt, never cargo, from the file's directory (where it finds a rustfmt.toml), with the crate's edition
    assert_eq!(
        rustfmt_calls(&world),
        [format!(
            "{} --edition 2021",
            root.join("rust/a/src").display()
        )]
    );
    assert!(std::fs::read_to_string(world.target.join("calls"))
        .unwrap_or_default()
        .is_empty());
}

#[test]
fn several_files_are_each_formatted_and_an_absolute_path_is_one() {
    let (root, ..) = two_crates();
    unformatted(&root);
    let world = world_with(&root, "exit 0");
    rustfmt(&world);
    let absolute = root.join("rust/b/src/lib.rs").display().to_string();
    let done = dispatch(
        &world,
        &words(&["format", "--file", "rust/a/src/k.rs", "--file", &absolute]),
    );
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(read(&root, "rust/a/src/k.rs"), "fn g( ) {}\n");
    // a crate naming no edition is rustfmt's and cargo's default, 2015
    assert_eq!(read(&root, "rust/b/src/lib.rs"), "fn h( ) {}\n");
    assert!(rustfmt_calls(&world)
        .iter()
        .any(|call| call.ends_with(" --edition 2015")));
    assert!(done
        .stdout
        .contains("format on rust/b/src/lib.rs: formatted"));
}

#[test]
fn a_file_already_formatted_is_not_written() {
    let (root, ..) = two_crates();
    let world = world_with(&root, "exit 0");
    rustfmt(&world);
    let file = root.join("rust/a/src/lib.rs");
    let old = SystemTime::now() - Duration::from_secs(3600);
    std::fs::File::options()
        .write(true)
        .open(&file)
        .unwrap()
        .set_modified(old)
        .unwrap();
    let done = dispatch(&world, &words(&["format", "--file", "rust/a/src/lib.rs"]));
    assert_eq!(done.code, 0);
    assert!(done.stdout.contains("already formatted"), "{}", done.stdout);
    assert_eq!(std::fs::metadata(&file).unwrap().modified().unwrap(), old);
}

#[test]
fn a_check_run_writes_nothing_and_refuses_a_file_rustfmt_would_change() {
    let (root, ..) = two_crates();
    unformatted(&root);
    let world = world_with(&root, "exit 0");
    rustfmt(&world);
    let done = dispatch(
        &world,
        &words(&["format", "--check", "--file", "rust/a/src/lib.rs"]),
    );
    assert_eq!(done.code, 1);
    assert_eq!(read(&root, "rust/a/src/lib.rs"), "mod k;\nfn  f( ) {}\n");
    assert!(
        done.stderr
            .contains("run `make format FILE=rust/a/src/lib.rs`"),
        "{}",
        done.stderr
    );
    std::fs::write(root.join("rust/a/src/lib.rs"), "fn f() {}\n").unwrap();
    let clean = dispatch(
        &world,
        &words(&["format", "--file", "rust/a/src/lib.rs", "--check"]),
    );
    assert_eq!(clean.code, 0, "{}", clean.stderr);
}

#[test]
fn a_file_rustfmt_cannot_parse_is_left_as_it_was_with_rustfmts_words() {
    let (root, ..) = two_crates();
    let world = world_with(&root, "exit 0");
    rustfmt(&world);
    std::fs::write(root.join("rust/a/src/lib.rs"), "fn  f( { BROKEN\n").unwrap();
    let done = dispatch(&world, &words(&["format", "--file", "rust/a/src/lib.rs"]));
    assert_eq!(done.code, 1);
    assert_eq!(read(&root, "rust/a/src/lib.rs"), "fn  f( { BROKEN\n");
    assert!(
        done.stderr.contains("unclosed delimiter"),
        "{}",
        done.stderr
    );
    assert!(done.stderr.contains("format FAILED on rust/a/src/lib.rs"));
}

#[test]
fn a_file_no_crate_owns_or_none_at_all_is_refused_with_the_form() {
    let (root, ..) = two_crates();
    let world = world_with(&root, "exit 0");
    rustfmt(&world);
    std::fs::write(root.join("loose.rs"), "fn  f( ) {}\n").unwrap();
    std::fs::write(root.join("rust/a/notes.md"), "x\n").unwrap();
    std::fs::write(
        root.join("rust/b/Cargo.toml"),
        "[package]\nedition.workspace = true\n",
    )
    .unwrap();
    for (file, why) in [
        ("rust/a/src/gone.rs", "no such file"),
        ("loose.rs", "no crate under the tree owns it"),
        ("rust/a/notes.md", "not a Rust file"),
        ("rust/b/src/lib.rs", "its edition is not a literal"),
        ("/elsewhere/x.rs", "no such file"),
    ] {
        let done = dispatch(&world, &words(&["format", "--file", file]));
        assert_eq!(done.code, 2, "{file}: {}", done.stderr);
        assert!(done.stderr.contains(why), "{file}: {}", done.stderr);
        assert!(done.stderr.contains("make format FILE=<path>"));
    }
    assert!(rustfmt_calls(&world).is_empty());
    assert_eq!(read(&root, "loose.rs"), "fn  f( ) {}\n");
}

#[test]
fn a_file_with_a_crate_or_another_check_or_no_path_is_the_usage() {
    let (root, ..) = two_crates();
    let world = world_with(&root, "exit 0");
    rustfmt(&world);
    for (args, why) in [
        (
            &["format", "--file", "rust/a/src/lib.rs", "--crate", "rust/b"][..],
            "FILE= and CRATE= together",
        ),
        (&["lint", "--file", "rust/a/src/lib.rs"][..], "usage"),
        (&["format", "--file"][..], "usage"),
        (&["format", "--file", "x.rs", "--what"][..], "usage"),
    ] {
        let done = dispatch(&world, &words(args));
        assert_eq!(done.code, 2, "{args:?}");
        assert!(done.stderr.contains(why), "{args:?}: {}", done.stderr);
    }
    assert!(rustfmt_calls(&world).is_empty());
}

#[test]
fn an_unreadable_file_or_a_write_refused_is_said() {
    use std::os::unix::fs::PermissionsExt as _;
    let (root, ..) = two_crates();
    unformatted(&root);
    let world = world_with(&root, "exit 0");
    // not UTF-8: refused before rustfmt is asked
    std::fs::write(root.join("rust/a/src/bin.rs"), [0xff, 0xfe]).unwrap();
    let done = dispatch(&world, &words(&["format", "--file", "rust/a/src/bin.rs"]));
    assert_eq!(done.code, 2);
    assert!(
        done.stderr.contains("rust/a/src/bin.rs: "),
        "{}",
        done.stderr
    );
    // a file rustfmt changed but that cannot be written
    rustfmt(&world);
    let file = root.join("rust/b/src/lib.rs");
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o444)).unwrap();
    let done = dispatch(&world, &words(&["format", "--file", "rust/b/src/lib.rs"]));
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(done.code, 1);
    assert!(
        done.stderr.contains("format FAILED on rust/b/src/lib.rs: "),
        "{}",
        done.stderr
    );
}

#[test]
fn the_toolchains_rustfmt_is_the_one_run_and_the_paths_where_there_is_none() {
    let (root, ..) = two_crates();
    let world = world_with(&root, "exit 0");
    rustfmt(&world);
    assert_eq!(
        super::super::fmtfile::rustfmt_exe(&world.path_dir),
        world.path_dir.join("rustfmt").display().to_string()
    );
    assert_eq!(
        super::super::fmtfile::rustfmt_exe(&root.join("no-toolchain")),
        "rustfmt"
    );
}

// The builder tier's format rewrites the changed files of the crates named - edited and untracked - and no other,
// and says so in one line.
#[test]
fn a_changed_run_formats_the_tree_s_changed_files_of_the_crates_named_and_names_them_in_one_line() {
    let (root, ..) = two_crates();
    unformatted(&root);
    std::fs::write(root.join("rust/a/src/gone.rs"), "fn  gone( ) {}\n").unwrap();
    std::fs::write(root.join("rust/a/notes.md"), "a  note\n").unwrap();
    held(&root);
    commit(&root, "base");
    // the delta: `a`'s lib edited, a new file untracked, one deleted, a file that is no Rust, and `b`'s lib edited too
    std::fs::write(root.join("rust/a/src/lib.rs"), "mod k;\nfn  f2( ) {}\n").unwrap();
    std::fs::write(root.join("rust/a/src/new.rs"), "fn  n( ) {}\n").unwrap();
    std::fs::write(root.join("rust/a/src/tidy.rs"), "fn t() {}\n").unwrap();
    std::fs::write(root.join("rust/a/notes.md"), "a  second  note\n").unwrap();
    std::fs::remove_file(root.join("rust/a/src/gone.rs")).unwrap();
    std::fs::write(root.join("rust/b/src/lib.rs"), "fn  h2( ) {}\n").unwrap();
    let world = world_with(&root, "exit 0");
    rustfmt(&world);
    let done = dispatch(
        &world,
        &words(&["format", "--changed", "--crate", "rust/a"]),
    );
    assert_eq!((done.code, done.stderr.as_str()), (0, ""));
    assert_eq!(
        done.stdout,
        "rust-checks: format --changed over rust/a: 3 changed Rust file(s), rewrote rust/a/src/lib.rs, rust/a/src/new.rs\n"
    );
    assert_eq!(read(&root, "rust/a/src/lib.rs"), "mod k;\nfn f2( ) {}\n");
    assert_eq!(read(&root, "rust/a/src/new.rs"), "fn n( ) {}\n");
    // an unchanged file of the crate, another crate's changed file and a file that is no Rust keep their bytes
    assert_eq!(read(&root, "rust/a/src/k.rs"), "fn  g( ) {}\n");
    assert_eq!(read(&root, "rust/b/src/lib.rs"), "fn  h2( ) {}\n");
    assert_eq!(read(&root, "rust/a/notes.md"), "a  second  note\n");
    // a second run, both crates in one value: `a` has nothing left, `b`'s file is rewritten
    let done = dispatch(
        &world,
        &words(&["format", "--changed", "--crate", "rust/a rust/b"]),
    );
    assert_eq!(
        (done.code, done.stdout.as_str()),
        (0, "rust-checks: format --changed over rust/a rust/b: 4 changed Rust file(s), rewrote rust/b/src/lib.rs\n")
    );
    let done = dispatch(
        &world,
        &words(&["format", "--changed", "--crate", "rust/b"]),
    );
    assert_eq!(
        done.stdout,
        "rust-checks: format --changed over rust/b: 1 changed Rust file(s), nothing to rewrite\n"
    );
}

// What a format cannot mend stays red, each file said, the rest still formatted; and the words it does not take are refused.
#[test]
fn a_changed_run_is_red_on_a_file_rustfmt_cannot_read_and_refuses_other_words() {
    let (root, ..) = two_crates();
    unformatted(&root);
    held(&root);
    commit(&root, "base");
    std::fs::write(root.join("rust/a/src/lib.rs"), "fn  BROKEN( {\n").unwrap();
    std::fs::write(root.join("rust/a/src/bin.rs"), [0xff, 0xfe]).unwrap();
    std::fs::write(root.join("rust/a/src/new.rs"), "fn  n( ) {}\n").unwrap();
    let world = world_with(&root, "exit 0");
    rustfmt(&world);
    let done = dispatch(
        &world,
        &words(&["format", "--changed", "--crate", "rust/a"]),
    );
    assert_eq!(done.code, 1);
    assert!(done
        .stderr
        .contains("rust-checks: format FAILED on rust/a/src/lib.rs\nerror: this file"));
    assert!(done
        .stderr
        .contains("rust-checks: format FAILED on rust/a/src/bin.rs: "));
    assert!(done.stdout.ends_with("rewrote rust/a/src/new.rs\n"));
    for args in [
        &["format", "--changed"][..],
        &["format", "--changed", "--crate"][..],
        &["format", "--changed", "--check", "--crate", "rust/a"][..],
        &["lint", "--changed", "--crate", "rust/a"][..],
    ] {
        let done = dispatch(&world, &words(args));
        assert_eq!(done.code, 2, "{args:?}");
        assert!(done.stderr.contains("--changed"));
    }
}

// The first tier names an assert's message a builder WROTE on a line of its own, though the file was already formatted: such a line
// is never reached while the assert holds, so the batch gate's coverage would refuse it, and a check that asked only what the
// format pass made would let it through. A message the tree's HEAD already had, and a file under a `tests/` directory (which the
// coverage report leaves out), are not named.
// Asserts COVERAGE_FLOOR_FULL.unrun_message_named.
#[test]
fn a_changed_run_names_an_assert_message_written_on_a_line_of_its_own_though_already_formatted() {
    let (root, ..) = two_crates();
    unformatted(&root);
    let old = "#[test]\nfn old() {\nassert_eq!(\ngot,\nwant,\n\"old message\"\n);\n}\n";
    std::fs::write(root.join("rust/a/src/k.rs"), old).unwrap();
    std::fs::create_dir_all(root.join("rust/a/tests")).unwrap();
    held(&root);
    commit(&root, "base");
    let new = format!("{old}#[test]\nfn new() {{\nassert_eq!(\ngot,\nwant,\n\"new message {{got}}\"\n);\nassert_eq!(got, want, \"one line\");\n}}\n");
    std::fs::write(root.join("rust/a/src/k.rs"), &new).unwrap();
    std::fs::write(root.join("rust/a/tests/it.rs"), &new).unwrap();
    let world = world_with(&root, "exit 0");
    rustfmt(&world);
    let done = dispatch(
        &world,
        &words(&["format", "--changed", "--crate", "rust/a"]),
    );
    let want = format!(
        "rust-checks: an assert's message stands on a line of its own, a line that runs only when the assert fails, so cover would name it (451 T114, 468 T04):\n  rust/a/src/k.rs:14: assert_eq! message \"new message {{got}}\"\n  fix: {}\n",
        super::super::assertline::FIX
    );
    assert_eq!((done.code, done.stderr.as_str()), (1, want.as_str()));
    assert_eq!(read(&root, "rust/a/src/k.rs"), new);
}

// The changed files as HEAD holds them are read by one git however many they are, each file set against its own text: one git a file
// would be thousands of starts where a tree has merged, and an answer read out of turn would name a message HEAD already had, or
// miss a new one. The file HEAD does not hold stands between the two it does, since its answer has no text to step over.
#[test]
fn a_changed_run_reads_every_file_at_head_from_one_git_and_sets_each_against_its_own() {
    let (root, ..) = two_crates();
    unformatted(&root);
    let with =
        |message: &str| format!("fn k() {{\nassert_eq!(\ngot,\nwant,\n\"{message}\"\n);\n}}\n");
    std::fs::write(root.join("rust/a/src/k.rs"), with("old message")).unwrap();
    std::fs::write(root.join("rust/a/src/m.rs"), "fn m() {}\n").unwrap();
    held(&root);
    commit(&root, "base");
    let edited = with("old message") + "fn more() {}\n";
    std::fs::write(root.join("rust/a/src/k.rs"), edited).unwrap();
    std::fs::write(root.join("rust/a/src/l.rs"), "fn l() {}\n").unwrap();
    std::fs::write(root.join("rust/a/src/m.rs"), with("new message {got}")).unwrap();
    let world = world_with(&root, "exit 0");
    rustfmt(&world);
    let reads = reads();
    let done = dispatch(
        &world,
        &words(&["format", "--changed", "--crate", "rust/a"]),
    );
    assert_eq!(done.code, 1);
    assert!(
        done.stderr
            .contains("rust/a/src/m.rs:5: assert_eq! message \"new message {got}\""),
        "{}",
        done.stderr
    );
    assert!(!done.stderr.contains("rust/a/src/k.rs"), "{}", done.stderr);
    assert_eq!(
        *reads.borrow(),
        ["HEAD:rust/a/src/k.rs\nHEAD:rust/a/src/l.rs\nHEAD:rust/a/src/m.rs\n"]
    );
}

// The files are formatted side by side, never more than eight at once, and answered in their own order: one after another, 500 files
// took 26 s. Each stand-in rustfmt waits for a second beside it, so files formatted one by one fail here and do not hang.
#[test]
fn many_files_are_formatted_side_by_side_eight_at_most_and_answered_in_order() {
    let (root, ..) = two_crates();
    held(&root);
    commit(&root, "base");
    let names: Vec<String> = (10..30).map(|n| format!("rust/a/src/f{n}.rs")).collect();
    for name in &names {
        std::fs::write(root.join(name), "fn  f( ) {}\n").unwrap();
    }
    let world = world_with(&root, "exit 0");
    let exe = world.path_dir.join("rustfmt");
    std::fs::write(&exe, "# rustfmt\n").unwrap();
    // how many run now, and the most that ever did
    let running = Arc::new((Mutex::new((0_usize, 0_usize)), Condvar::new()));
    let seen = Arc::clone(&running);
    give(&exe, move |c| {
        if c.line() == "--version" {
            return says(0, "");
        }
        let (count, came) = &*seen;
        let mut now = count.lock().unwrap();
        now.0 += 1;
        now.1 = now.1.max(now.0);
        came.notify_all();
        let wait = Duration::from_secs(20);
        let (mut now, _) = came.wait_timeout_while(now, wait, |n| n.1 < 2).unwrap();
        now.0 -= 1;
        says(0, "fn f() {}\n")
    });
    let done = dispatch(
        &world,
        &words(&["format", "--changed", "--crate", "rust/a"]),
    );
    let most = running.0.lock().unwrap().1;
    assert!((2..=8).contains(&most), "{most}");
    assert_eq!((done.code, done.stderr.as_str()), (0, ""));
    assert_eq!(
        done.stdout,
        format!(
            "rust-checks: format --changed over rust/a: 20 changed Rust file(s), rewrote {}\n",
            names.join(", ")
        )
    );
    assert!(names.iter().all(|name| read(&root, name) == "fn f() {}\n"));
}

// A file named twice, by two spellings, is formatted once: two formats of it side by side could read what the other had half written.
#[test]
fn a_file_named_twice_is_formatted_once() {
    let (root, ..) = two_crates();
    unformatted(&root);
    let world = world_with(&root, "exit 0");
    rustfmt(&world);
    let absolute = root.join("rust/a/src/k.rs").display().to_string();
    let done = dispatch(
        &world,
        &words(&["format", "--file", "rust/a/src/k.rs", "--file", &absolute]),
    );
    assert_eq!(
        (done.code, done.stdout.as_str()),
        (0, "rust-checks: format on rust/a/src/k.rs: formatted\n")
    );
    assert_eq!(rustfmt_calls(&world).len(), 1);
}

// An edit made between the file's reading and its writing, while the code is read, is never written over.
#[test]
fn an_edit_made_while_a_file_is_formatted_is_kept() {
    let (root, ..) = two_crates();
    let file = root.join("rust/a/src/lib.rs");
    let text = read(&root, "rust/a/src/lib.rs");
    let edit = || std::fs::write(&file, "fn edited() {}\n").unwrap();
    let refused = written(&file, &text, "fn f() {}\n", &edit).unwrap_err();
    assert!(refused.to_string().contains("edited while"), "{refused}");
    assert_eq!(read(&root, "rust/a/src/lib.rs"), "fn edited() {}\n");
    written(&file, "fn edited() {}\n", "fn f() {}\n", &|| ()).unwrap();
    assert_eq!(read(&root, "rust/a/src/lib.rs"), "fn f() {}\n");
}
