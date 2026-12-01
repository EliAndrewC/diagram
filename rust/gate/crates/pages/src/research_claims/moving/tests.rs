//! The sheet's one safe move over a scratch sheet (463 T104): copied under its lock, renamed into place, compared, the switch run inside
//! the hold, the old sealed; and every refusal - a lock held, a line half-written, no sheet, a copy there that differs, a switch that
//! failed - leaving every live claim where a reader finds it.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use super::super::{cli, Env};

const LINES: &str = "# owner | feature | item\nme | 378 | Q=0070 | in progress | 2026-10-02\n";

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

/// A scratch directory holding the old sheet `old/s.md` (with `text`) and its lock, and the env that reads it.
fn world(tag: &str, text: &str) -> (l7r_shared::tempdir::TempDir, Env) {
    let d = l7r_gate_core::ci::fixtures::scratch(tag);
    let old = d.join("old");
    std::fs::create_dir_all(&old).unwrap();
    std::fs::write(old.join("s.md"), text).unwrap();
    std::fs::write(old.join("s.md.lock"), "").unwrap();
    let env = Env {
        cwd: PathBuf::from("/"),
        sheet: old.join("s.md"),
        // never asked by a move; the real clock, so no closure of this file goes unrun
        today: l7r_gate_core::record::bundle::today,
    };
    (d, env)
}

fn writable(p: &Path) -> bool {
    std::fs::metadata(p).unwrap().permissions().mode() & 0o222 != 0
}

fn run(env: &Env, words: &[&str]) -> l7r_gate_core::Reply {
    cli(&args(words), env)
}

#[test]
fn a_move_copies_compares_switches_inside_the_hold_and_seals_the_old() {
    let (d, env) = world("claims-move-ok", LINES);
    let to = d.join("new");
    let marker = d.join("switched");
    // the switch sees the lock held: a non-blocking flock of the old lock fails inside it
    let then = format!(
        "flock -xn {} true || touch {}",
        d.join("old/s.md.lock").display(),
        marker.display()
    );
    let r = run(
        &env,
        &["move", "--to", &to.to_string_lossy(), "--then", &then],
    );
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    assert_eq!(std::fs::read_to_string(to.join("s.md")).unwrap(), LINES);
    assert!(to.join("s.md.lock").is_file());
    assert!(!to.join("s.md.moving").exists());
    // the switch ran while the old lock was held
    assert!(marker.is_file());
    assert!(!writable(&env.sheet), "the old sheet is sealed");
    assert_eq!(std::fs::read_to_string(&env.sheet).unwrap(), LINES);
    assert!(r.stdout.contains("2 line(s)"), "{}", r.stdout);
    assert!(r.stdout.contains("sealed"), "{}", r.stdout);
    // run again: the old is sealed and the copy equal - already moved, nothing done
    let again = run(&env, &["move", "--to", &to.to_string_lossy()]);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert!(again.stdout.contains("already moved"), "{}", again.stdout);
}

#[test]
fn a_move_with_no_switch_still_seals_and_an_equal_copy_there_is_reused() {
    let (d, env) = world("claims-move-noswitch", LINES);
    let to = d.join("new");
    std::fs::create_dir_all(&to).unwrap();
    std::fs::write(to.join("s.md"), LINES).unwrap();
    let r = run(&env, &["move", "--to", &to.to_string_lossy()]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(!writable(&env.sheet));
    assert!(r.stdout.contains("no switch"), "{}", r.stdout);
}

#[test]
fn a_held_lock_is_a_claim_mid_write_and_refuses_with_nothing_copied() {
    let (d, env) = world("claims-move-held", LINES);
    let lock = std::fs::OpenOptions::new()
        .append(true)
        .open(d.join("old/s.md.lock"))
        .unwrap();
    assert!(l7r_shared::tool::flock(&lock, "-x"));
    let to = d.join("new");
    let r = run(&env, &["move", "--to", &to.to_string_lossy()]);
    assert_eq!(r.code, 1, "{}", r.stdout);
    assert!(r.stderr.contains("mid-write"), "{}", r.stderr);
    assert!(!to.exists());
    assert!(writable(&env.sheet));
    drop(lock);
}

#[test]
fn a_half_written_last_line_refuses() {
    let (d, env) = world("claims-move-half", "me | 378 | Q=0070 | in prog");
    let to = d.join("new");
    let r = run(&env, &["move", "--to", &to.to_string_lossy()]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("newline"), "{}", r.stderr);
    assert!(!to.exists());
    assert!(writable(&env.sheet));
}

#[test]
fn no_sheet_refuses() {
    let (d, mut env) = world("claims-move-none", LINES);
    env.sheet = d.join("old/missing.md");
    let r = run(&env, &["move", "--to", &d.join("new").to_string_lossy()]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("no sheet"), "{}", r.stderr);
}

#[test]
fn a_different_copy_there_refuses_and_a_sealed_sheet_with_no_equal_copy_too() {
    let (d, env) = world("claims-move-differs", LINES);
    let to = d.join("new");
    std::fs::create_dir_all(&to).unwrap();
    std::fs::write(to.join("s.md"), "other\n").unwrap();
    let r = run(&env, &["move", "--to", &to.to_string_lossy()]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("differs"), "{}", r.stderr);
    assert_eq!(std::fs::read_to_string(to.join("s.md")).unwrap(), "other\n");
    assert!(writable(&env.sheet));
    // sealed by hand, the copy unequal: refused, nothing written
    std::fs::set_permissions(&env.sheet, std::fs::Permissions::from_mode(0o444)).unwrap();
    let sealed = run(&env, &["move", "--to", &to.to_string_lossy()]);
    assert_eq!(sealed.code, 1);
    assert!(
        sealed.stderr.contains("already sealed"),
        "{}",
        sealed.stderr
    );
}

#[test]
fn a_failed_switch_leaves_the_old_live_and_the_equal_copy_in_place() {
    let (d, env) = world("claims-move-switchfails", LINES);
    let to = d.join("new");
    let r = run(
        &env,
        &["move", "--to", &to.to_string_lossy(), "--then", "exit 3"],
    );
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("switch failed"), "{}", r.stderr);
    assert!(writable(&env.sheet), "not sealed");
    assert_eq!(std::fs::read_to_string(to.join("s.md")).unwrap(), LINES);
    // rerun once the switch is fixed: the equal copy is reused
    let fixed = run(
        &env,
        &["move", "--to", &to.to_string_lossy(), "--then", "true"],
    );
    assert_eq!(fixed.code, 0, "{}", fixed.stderr);
    assert!(!writable(&env.sheet));
}

#[test]
fn a_destination_that_cannot_be_made_raises_and_a_move_onto_itself_refuses() {
    let (d, env) = world("claims-move-raise", LINES);
    std::fs::write(d.join("afile"), "").unwrap();
    let r = run(
        &env,
        &["move", "--to", &d.join("afile/new").to_string_lossy()],
    );
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("Traceback"), "{}", r.stderr);
    assert!(writable(&env.sheet));
    let same = run(&env, &["move", "--to", &d.join("old").to_string_lossy()]);
    assert_eq!(same.code, 1);
    assert!(
        same.stderr.contains("is the sheet's own"),
        "{}",
        same.stderr
    );
}

#[test]
fn a_move_names_its_destination() {
    let (_d, env) = world("claims-move-usage", LINES);
    let r = run(&env, &["move"]);
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("--to"), "{}", r.stderr);
}

#[test]
fn a_copy_read_back_unequal_or_unreadable_is_an_error() {
    let (d, _env) = world("claims-move-verify", LINES);
    let copy = d.join("copy.md");
    std::fs::write(&copy, "short\n").unwrap();
    let why = super::verify(LINES.as_bytes(), &copy).unwrap_err();
    assert!(why.contains("differs"), "{why}");
    assert!(super::verify(LINES.as_bytes(), &d.join("gone.md")).is_err());
    assert!(super::verify(b"short\n", &copy).is_ok());
}
