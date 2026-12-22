// The hand-in that would not compile on `staging` (501 T42): 501 T07 onto 499 T97 on 2026-12-21, on a scratch clone's three crates -
// `core`, `rounds` built on it and `watch` built on both - with a stand-in `rust-compiles.sh` that writes what it is asked and is
// red while `watch` names the moved function at its old place.

use std::path::{Path, PathBuf};

use l7r_base::builder_pool::Base;
use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::{write_executable, Reply};

use super::super::super::tests::has;
use super::super::tests::staged::{second, two, Seam};
use super::super::tests::{commit, handed_out};
use super::super::{none as clear, run};
use super::meet::{met, Met};
use super::{errors, keep_first, CHECK};

const STAGING: &str = "refs/heads/staging";
const CORE: &str = "rust/core/src/arbiter.rs";
const WATCH: &str = "rust/watch/src/placed.rs";
const OLD_USE: &str = "use l7r_core::arbiter::rulings_of;\npub fn placed() { rulings_of(1) }\n";
const NEW_USE: &str = "use l7r_rounds::rulings_of;\npub fn placed() { rulings_of(1) }\n";
const MOVED: &str = "pub fn rulings_of(n: u8) {}\n";

fn krate(name: &str, deps: &[&str]) -> String {
    let line = |d: &&str| format!("l7r_{d} = {{ path = \"../{d}\" }}\n");
    let deps = deps.iter().map(line).collect::<Vec<_>>().concat();
    format!("[package]\nname = \"l7r_{name}\"\n\n[dependencies]\n{deps}")
}

// Two trees handed out at a base of the three crates, `staging` there.
fn world(tag: &str) -> (TempDir, PathBuf, PathBuf, PathBuf) {
    let (dir, root, t01, t02) = two(tag);
    let check = "printf '%s\\n' \"$*\" >> \"$(git rev-parse --git-common-dir)/asked\"\nif grep -rqs 'l7r_core::arbiter::rulings_of' rust/watch; then printf 'warning: w\\n\\nerror[E0432]: unresolved import\\n --> watch\\n\\nerror: could not compile\\n' >&2; exit 101; fi\n";
    // `put` for its directories, its mode after
    put(&root, CHECK, "");
    write_executable(&root.join(CHECK), &format!("#!/usr/bin/env bash\n{check}"));
    commit(
        &root,
        "the crates",
        &[
            ("rust/core/Cargo.toml", &krate("core", &[])),
            ("rust/core/src/lib.rs", "pub mod arbiter;\n"),
            (CORE, &format!("{MOVED}pub fn kept() {{}}\n")),
            ("rust/rounds/Cargo.toml", &krate("rounds", &["core"])),
            ("rust/rounds/src/lib.rs", "pub fn r() {}\n"),
            (
                "rust/watch/Cargo.toml",
                &krate("watch", &["core", "rounds"]),
            ),
            ("rust/watch/src/lib.rs", "pub fn w() {}\n"),
        ],
    );
    git(&root, &["update-ref", STAGING, "HEAD"]);
    handed_out(&root, &t01);
    handed_out(&root, &t02);
    (dir, root, t01, t02)
}

// 499 T97's change in `tree`: the function moved from `core` to `rounds`.
fn move_it(tree: &Path) {
    put(tree, CORE, "pub fn kept() {}\n");
    put(
        tree,
        "rust/rounds/src/lib.rs",
        &format!("pub fn r() {{}}\n{MOVED}"),
    );
}

fn first(tree: &Path) -> Reply {
    let args = ["T01".to_owned(), "9001".to_owned()];
    let words = ("9001 T01: a", "", "");
    run(&args, tree, words, &Ok(Base::Staged), &clear)
}

// The crates the stand-in check was asked, a line a run.
fn asked(root: &Path) -> String {
    std::fs::read_to_string(root.join(".git/asked")).unwrap_or_default()
}

fn tip(root: &Path) -> String {
    git(root, &["rev-parse", STAGING])
}

#[test]
fn a_hand_in_naming_what_staging_moved_is_refused_and_goes_once_mended() {
    let (_dir, root, t01, t02) = world("crossed-forward");
    move_it(&t02);
    assert_eq!(second(&t02).code, 0);
    // nothing had moved under T02: no compile
    assert_eq!(asked(&root), "");
    let moved = tip(&root);
    put(&t01, WATCH, OLD_USE);
    let said = first(&t01);
    assert_eq!(said.code, 2, "{}", said.stdout);
    has(
        &said.stderr,
        "hand-in: refused - nothing committed: the work does not compile on staging's tip ",
    );
    has(&said.stderr, "rust/watch (rust/watch/src/placed.rs names `rulings_of` of rust/core/src/arbiter.rs)\nerror[E0432]: unresolved import\n --> watch\n\nerror: could not compile\n");
    has(&said.stderr, "make builder-done T=T01 F=9001");
    assert!(!said.stderr.contains("warning"));
    assert_eq!(
        (tip(&root), asked(&root).as_str()),
        (moved.clone(), "rust/watch\n")
    );
    // run again unmended it is asked again: a stop never counts as a check passed
    assert_eq!(first(&t01).code, 2);
    // mended where it was left, it names the function's new home
    put(&t01, WATCH, NEW_USE);
    let said = first(&t01);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_ne!(tip(&root), moved);
}

// The other way round: the hand-in that moves the function a landed one names.
#[test]
fn a_hand_in_moving_what_staging_s_new_code_names_is_refused() {
    let (_dir, root, t01, t02) = world("crossed-back");
    put(&t02, WATCH, OLD_USE);
    assert_eq!(second(&t02).code, 0);
    let was = tip(&root);
    move_it(&t01);
    let said = first(&t01);
    assert_eq!((said.code, tip(&root)), (2, was));
    assert_eq!(asked(&root), "rust/watch\n");
}

// A swap lost to the move: the carry onto the new tip, whose first pass is not asked again, is compiled.
#[test]
fn a_lost_swap_s_carry_is_asked_over_the_new_tip() {
    let (_dir, root, t01, t02) = world("crossed-carry");
    move_it(&t02);
    let _seam = Seam::set(move || {
        // each later pass finds T02 handed in already
        second(&t02);
    });
    put(&t01, WATCH, OLD_USE);
    let said = first(&t01);
    assert_eq!(said.code, 2, "{}", said.stdout);
    has(&said.stderr, "does not compile on staging's tip");
    assert_eq!(asked(&root), "rust/watch\n");
    put(&t01, WATCH, NEW_USE);
    let said = first(&t01);
    assert_eq!(said.code, 0, "{}", said.stderr);
}

// A check that cannot run refuses, never clears.
#[test]
fn a_check_that_cannot_run_refuses() {
    let (_dir, root, t01, t02) = world("crossed-no-check");
    move_it(&t02);
    std::fs::remove_file(t02.join(CHECK)).unwrap();
    assert_eq!(second(&t02).code, 0);
    let was = tip(&root);
    put(&t01, WATCH, OLD_USE);
    let said = first(&t01);
    assert_eq!((said.code, tip(&root)), (2, was));
    has(&said.stderr, "rust-compiles.sh");
}

#[test]
fn the_errors_are_shown_without_the_warnings_the_rest_counted() {
    assert_eq!(errors("no cargo\n"), "no cargo");
    let out = "warning: a\n\n".to_owned() + &"error: b\n\n".repeat(7);
    let shown = "error: b\n\n".repeat(5) + "(+2 more)";
    assert_eq!(errors(&out), shown);
}

// The crates met of the world's tree with `theirs` committed on `staging` and `ours` applied there.
fn met_of(tag: &str, theirs: &[(&str, &str)], ours: &[(&str, &str)]) -> Vec<Met> {
    let (_dir, root, t01, _t02) = world(tag);
    let from = tip(&root);
    commit(&root, "theirs", theirs);
    let tip = git(&root, &["rev-parse", "HEAD"]);
    handed_out(&root, &t01);
    for (path, text) in ours {
        put(&t01, path, text);
    }
    git(&t01, &["add", "-A"]);
    met(&t01, &from, &tip).unwrap()
}

fn dirs(met: &[Met]) -> Vec<&str> {
    met.iter().map(|m| m.dir.as_str()).collect()
}

#[test]
fn changes_that_do_not_meet_ask_no_compile() {
    // another function of the same module changed; one of another name; a name the file declares itself
    let theirs = [(CORE, "pub fn rulings_of(n: u8) {}\npub fn kept(m: u8) {}\n")];
    let found = met_of("crossed-apart", &theirs, &[(WATCH, OLD_USE)]);
    assert_eq!(found, []);
    let own = "use l7r_core::arbiter;\nfn kept() {}\npub fn placed() { kept() }\n";
    assert_eq!(met_of("crossed-own", &theirs, &[(WATCH, own)]), []);
    // the name in a file that does not name the crate, and in a crate not built on it
    let stray = "pub fn placed() { x::kept() }\n";
    assert_eq!(met_of("crossed-stray", &theirs, &[(WATCH, stray)]), []);
    let theirs = [("rust/watch/src/lib.rs", "")];
    let ours = [("rust/core/src/w.rs", "fn c() { l7r_watch::w() }\n")];
    assert_eq!(met_of("crossed-under", &theirs, &ours), []);
    // no Rust of the work's
    assert_eq!(met_of("crossed-docs", &theirs, &[("a.md", "w\n")]), []);
}

#[test]
fn changes_of_one_crate_meet_through_the_module_s_name_its_children_and_the_file_itself() {
    let theirs = [(CORE, "pub(crate) fn kept(m: u8) {}\nfn hid(n: u8) {}\n")];
    let named = ("rust/core/src/a.rs", "fn a() { crate::arbiter::kept() }\n");
    assert_eq!(
        dirs(&met_of("crossed-named", &theirs, &[named])),
        ["rust/core"]
    );
    let child = ("rust/core/src/arbiter/b.rs", "fn b() { super::kept() }\n");
    assert_eq!(
        dirs(&met_of("crossed-child", &theirs, &[child])),
        ["rust/core"]
    );
    let same = (CORE, "fn hid(n: u8) {}\npub fn c() { kept() }\n");
    assert_eq!(
        dirs(&met_of("crossed-same", &theirs, &[same])),
        ["rust/core"]
    );
    // a crate root's name stands under `crate`
    let theirs = [("rust/watch/src/lib.rs", "")];
    let ours = [(WATCH, "fn p() { crate::w() }\n")];
    assert_eq!(
        dirs(&met_of("crossed-root", &theirs, &ours)),
        ["rust/watch"]
    );
}

#[test]
fn a_method_meets_where_its_module_is_named() {
    let ours = |text: &'static str| {
        let was = "impl A { pub fn kept(&self) {} }\npub fn go() {}\n";
        // the work alters the method, `staging`'s new code calls it
        met_of(
            "crossed-method",
            &[(CORE, was), (WATCH, text)],
            &[(CORE, "impl A { pub fn kept(&self, n: u8) {} }\n")],
        )
    };
    assert_eq!(
        dirs(&ours(
            "use l7r_core::arbiter::A;\nfn p(a: &A) { a.kept() }\n"
        )),
        ["rust/watch"]
    );
    assert_eq!(dirs(&ours("fn p(a: &l7r_core::A) { a.kept() }\n")), [""; 0]);
}

// A dependency taken out of the manifest whose crate the work's code names, and a crate gone that a manifest still names.
#[test]
fn a_manifest_s_change_meets_the_code_and_the_manifests_that_need_it() {
    let bare = krate("watch", &["rounds"]);
    let found = met_of(
        "crossed-dep",
        &[("rust/watch/Cargo.toml", &bare)],
        &[(WATCH, OLD_USE)],
    );
    let why = "rust/watch/src/placed.rs names `l7r_core` of rust/watch/Cargo.toml".to_owned();
    let dir = "rust/watch".to_owned();
    assert_eq!(found, [Met { dir, why }]);
    let gone = krate("watch", &["core", "rounds", "gone"]);
    let ours = [("rust/watch/Cargo.toml", gone.as_str())];
    let found = met_of("crossed-gone", &[("a.md", "a\n")], &ours);
    assert_eq!(found[0].why, "its manifest names rust/gone, which is gone");
    // a library named otherwise than its package
    let lib = "[package]\nname = \"p\"\n[lib]\nname = \"l7r-core\"\n";
    let theirs = [("rust/core/Cargo.toml", lib), (CORE, "")];
    let found = met_of("crossed-lib", &theirs, &[(WATCH, OLD_USE)]);
    assert_eq!(dirs(&found), ["rust/watch"]);
}

#[test]
fn a_repair_s_first_base_is_kept_over_a_later_carry_s() {
    let d = TempDir::new("crossed-first");
    let mark = d.join("files/461-T01.from");
    keep_first(&mark, "a").unwrap();
    keep_first(&mark, "b").unwrap();
    assert_eq!(std::fs::read_to_string(&mark).unwrap(), "a");
}
