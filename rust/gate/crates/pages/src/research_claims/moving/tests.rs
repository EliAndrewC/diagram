// The sheet's one safe move over a scratch sheet: copied under its lock, renamed into place, compared, the switch run inside the hold,
// the old sealed; and every refusal - a lock held, a line half-written, no sheet, a copy there that differs, a switch that failed -
// leaving every live claim where a reader finds it.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use super::super::{cli, Env};
use super::HOLD_WAIT_S;

const LINES: &str = "# owner | feature | item\nme | 378 | Q=0070 | in progress | 2026-10-02\n";

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

// A scratch directory holding the old sheet `old/s.md` (with `text`) and its lock, and the env that reads it.
fn world(tag: &str, text: &str) -> (karo_os::tempdir::TempDir, Env) {
    let d = karo_gate_core::ci::fixtures::scratch(tag);
    let old = d.join("old");
    std::fs::create_dir_all(&old).unwrap();
    std::fs::write(old.join("s.md"), text).unwrap();
    std::fs::write(old.join("s.md.lock"), "").unwrap();
    let env = Env {
        cwd: PathBuf::from("/"),
        sheet: old.join("s.md"),
        // never asked by a move; the real clock, so no closure of this file goes unrun
        today: karo_gate_core::record::bundle::today,
        // the program's own: a child another test starts holds the lock's open file for a moment
        hold_wait: HOLD_WAIT_S,
    };
    (d, env)
}

fn writable(p: &Path) -> bool {
    std::fs::metadata(p).unwrap().permissions().mode() & 0o222 != 0
}

fn run(env: &Env, words: &[&str]) -> karo_gate_core::Reply {
    cli(&args(words), env)
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.moved_under_lock.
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

// Asserts LARGE_FILE_EDITED_BY_TOOL.moved_under_lock.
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

// Asserts LARGE_FILE_EDITED_BY_TOOL.moved_under_lock.
#[test]
fn a_held_lock_is_a_claim_mid_write_and_refuses_with_nothing_copied() {
    let (d, mut env) = world("claims-move-held", LINES);
    env.hold_wait = 0.0;
    let lock = std::fs::OpenOptions::new()
        .append(true)
        .open(d.join("old/s.md.lock"))
        .unwrap();
    assert!(karo_os::tool::flock(&lock, "-x"));
    let to = d.join("new");
    let r = run(&env, &["move", "--to", &to.to_string_lossy()]);
    assert_eq!(r.code, 1, "{}", r.stdout);
    assert!(r.stderr.contains("held past 0 s"), "{}", r.stderr);
    assert!(r.stderr.contains("mid-write"), "{}", r.stderr);
    assert!(!to.exists());
    assert!(writable(&env.sheet));
    drop(lock);
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.moved_under_lock.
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

// Asserts LARGE_FILE_EDITED_BY_TOOL.moved_under_lock.
#[test]
fn no_sheet_refuses() {
    let (d, mut env) = world("claims-move-none", LINES);
    env.sheet = d.join("old/missing.md");
    let r = run(&env, &["move", "--to", &d.join("new").to_string_lossy()]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("no sheet"), "{}", r.stderr);
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.moved_under_lock.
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

// Asserts LARGE_FILE_EDITED_BY_TOOL.moved_under_lock.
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

// Asserts LARGE_FILE_EDITED_BY_TOOL.moved_under_lock.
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

// Asserts LARGE_FILE_EDITED_BY_TOOL.moved_under_lock.
#[test]
fn a_move_names_its_destination() {
    let (_d, env) = world("claims-move-usage", LINES);
    let r = run(&env, &["move"]);
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("--to"), "{}", r.stderr);
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.moved_under_lock.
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

// One tree's live claims change owner at the move - one release line and one reclaim line for each (feature, status) of FROM's live
// claims, written under the hold before the copy - so the tree named TO claims what FROM held and another owner's claim still refuses it.
const OWNED: &str = "# owner | feature | item\n\
diagram-backlog | 463 | Q=0070,0071 | in progress | 2026-12-01\n\
diagram-backlog | 378 | Q=0072 | checking | 2026-12-01\n\
diagram-backlog | 378 | Q=0073 | released by diagram-backlog: gone | 2026-12-01\n\
other | 378 | Q=0080 | in progress | 2026-12-01\n";

// A claim of `qs` on feature 463, in progress.
fn ask(qs: &[String]) -> super::super::Ask<'_> {
    super::super::Ask {
        qs,
        feature: "463",
        status: "in progress",
        release: "",
        why: "",
    }
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.owner_moved.
#[test]
fn a_reown_moves_the_live_claims_to_the_new_owner_under_the_hold() {
    let (d, env) = world("claims-move-reown", OWNED);
    let to = d.join("new");
    let r = run(
        &env,
        &[
            "move",
            "--to",
            &to.to_string_lossy(),
            "--reown",
            "diagram-backlog=coordinator",
        ],
    );
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    assert!(
        r.stdout
            .contains("2 claim line(s) reowned from diagram-backlog to coordinator"),
        "{}",
        r.stdout
    );
    let moved = std::fs::read_to_string(to.join("s.md")).unwrap();
    assert_eq!(moved, std::fs::read_to_string(&env.sheet).unwrap());
    assert!(moved.starts_with(OWNED));
    // one release and one reclaim line each (feature, status) of the live claims; the released Q=0073 and the other owner's untouched
    let day = (env.today)();
    let want: Vec<String> = [
        "diagram-backlog | 378 | Q=0072 | released by diagram-backlog: reowned to coordinator at the claims sheet's move",
        "diagram-backlog | 463 | Q=0070,0071 | released by diagram-backlog: reowned to coordinator at the claims sheet's move",
        "coordinator | 378 | Q=0072 | checking",
        "coordinator | 463 | Q=0070,0071 | in progress",
    ]
    .iter()
    .map(|l| format!("{l} | {day}"))
    .collect();
    let added: Vec<&str> = moved[OWNED.len()..].lines().collect();
    assert_eq!(added, want);
    // a rerun is already moved, and writes nothing more
    let again = run(
        &env,
        &[
            "move",
            "--to",
            &to.to_string_lossy(),
            "--reown",
            "diagram-backlog=coordinator",
        ],
    );
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert!(again.stdout.contains("already moved"), "{}", again.stdout);
    // the coordinator, a tree named so, now holds them: its claim stands, another owner's still refuses
    let top = d.join("coordinator");
    std::fs::create_dir_all(&top).unwrap();
    let sheet = to.join("s.md");
    let mine = ["0070".to_owned(), "0072".to_owned()];
    assert_eq!(
        super::super::claim(&ask(&mine), &top, &sheet, "2026-12-02")
            .unwrap()
            .0,
        0
    );
    let theirs = ["0080".to_owned()];
    assert_eq!(
        super::super::claim(&ask(&theirs), &top, &sheet, "2026-12-02")
            .unwrap()
            .0,
        1
    );
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.owner_moved.
#[test]
fn a_reown_after_a_failed_switch_replaces_the_copy_it_left_and_a_bad_reown_is_refused() {
    let (d, env) = world("claims-move-reown-rerun", OWNED);
    let to = d.join("new");
    let failed = run(
        &env,
        &["move", "--to", &to.to_string_lossy(), "--then", "exit 3"],
    );
    assert_eq!(failed.code, 1, "{}", failed.stderr);
    // the rerun with the reown: the copy left equal to the sheet before its lines is replaced, not refused as differing
    let r = run(
        &env,
        &[
            "move",
            "--to",
            &to.to_string_lossy(),
            "--reown",
            "diagram-backlog=coordinator",
        ],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        std::fs::read_to_string(to.join("s.md")).unwrap(),
        std::fs::read_to_string(&env.sheet).unwrap()
    );
    for bad in ["coordinator", "a=a", "=b", "a=", "a=b c", "a=b|c"] {
        let (d2, env2) = world("claims-move-reown-bad", OWNED);
        let r = run(
            &env2,
            &[
                "move",
                "--to",
                &d2.join("new").to_string_lossy(),
                "--reown",
                bad,
            ],
        );
        assert_eq!(r.code, 2, "{bad}: {}", r.stderr);
        assert!(r.stderr.contains("--reown FROM=TO"), "{bad}: {}", r.stderr);
        assert!(!d2.join("new").exists(), "{bad}");
    }
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.owner_moved.
#[test]
fn a_switch_failed_after_a_reown_gives_the_claims_back_and_the_live_tree_still_claims() {
    let (d, env) = world("claims-move-reown-fails", OWNED);
    let to = d.join("new");
    let r = run(
        &env,
        &[
            "move",
            "--to",
            &to.to_string_lossy(),
            "--then",
            "exit 3",
            "--reown",
            "diagram-backlog=coordinator",
        ],
    );
    assert_eq!(r.code, 1, "{}", r.stderr);
    assert!(
        r.stderr.contains("2 reowned claim line(s) given back"),
        "{}",
        r.stderr
    );
    assert!(writable(&env.sheet), "not sealed");
    let sheet = std::fs::read_to_string(&env.sheet).unwrap();
    assert_eq!(std::fs::read_to_string(to.join("s.md")).unwrap(), sheet);
    let day = (env.today)();
    let back: Vec<String> = [
        "coordinator | 378 | Q=0072 | released by coordinator: reowned back to diagram-backlog - the claims sheet's move failed",
        "coordinator | 463 | Q=0070,0071 | released by coordinator: reowned back to diagram-backlog - the claims sheet's move failed",
        "diagram-backlog | 378 | Q=0072 | checking",
        "diagram-backlog | 463 | Q=0070,0071 | in progress",
    ]
    .iter()
    .map(|l| format!("{l} | {day}"))
    .collect();
    let added: Vec<&str> = sheet[OWNED.len()..].lines().skip(4).collect();
    assert_eq!(added, back);
    // the tree named FROM, whose sheet is still the live one, claims its own questions on it
    let top = d.join("diagram-backlog");
    std::fs::create_dir_all(&top).unwrap();
    let mine = ["0070".to_owned()];
    assert_eq!(
        super::super::claim(&ask(&mine), &top, &env.sheet, "2026-12-02")
            .unwrap()
            .0,
        0
    );
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.owner_moved.
#[test]
fn a_reown_with_no_live_claim_of_its_owner_writes_nothing_and_reuses_an_equal_copy() {
    let (d, env) = world("claims-move-reown-none", LINES);
    let to = d.join("new");
    std::fs::create_dir_all(&to).unwrap();
    std::fs::write(to.join("s.md"), LINES).unwrap();
    let r = run(
        &env,
        &[
            "move",
            "--to",
            &to.to_string_lossy(),
            "--reown",
            "diagram-backlog=coordinator",
        ],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.contains("0 claim line(s) reowned"), "{}", r.stdout);
    assert_eq!(std::fs::read_to_string(&env.sheet).unwrap(), LINES);
    assert!(!writable(&env.sheet));
}

// An I/O error after the reown - the copy's placement, the new lock's opening - gives the claims back on the still-live sheet, as a
// failed switch does, so the tree named FROM still claims its own questions there.
// Asserts LARGE_FILE_EDITED_BY_TOOL.owner_moved.
#[test]
fn an_error_after_a_reown_gives_the_claims_back_on_the_live_sheet() {
    for blocked in ["s.md.moving", "s.md.lock"] {
        let (d, env) = world("claims-move-reown-raises", OWNED);
        let to = d.join("new");
        std::fs::create_dir_all(to.join(blocked)).unwrap();
        let r = run(
            &env,
            &[
                "move",
                "--to",
                &to.to_string_lossy(),
                "--reown",
                "diagram-backlog=coordinator",
            ],
        );
        assert_eq!(r.code, 1, "{blocked}: {}", r.stderr);
        assert!(r.stderr.contains("given back"), "{blocked}: {}", r.stderr);
        assert!(writable(&env.sheet), "{blocked}: not sealed");
        let sheet = std::fs::read_to_string(&env.sheet).unwrap();
        let day = (env.today)();
        let back: Vec<String> = [
            "coordinator | 378 | Q=0072 | released by coordinator: reowned back to diagram-backlog - the claims sheet's move failed",
            "coordinator | 463 | Q=0070,0071 | released by coordinator: reowned back to diagram-backlog - the claims sheet's move failed",
            "diagram-backlog | 378 | Q=0072 | checking",
            "diagram-backlog | 463 | Q=0070,0071 | in progress",
        ]
        .iter()
        .map(|l| format!("{l} | {day}"))
        .collect();
        let added: Vec<&str> = sheet[OWNED.len()..].lines().skip(4).collect();
        assert_eq!(added, back, "{blocked}");
        let top = d.join("diagram-backlog");
        std::fs::create_dir_all(&top).unwrap();
        let mine = ["0070".to_owned()];
        let code = super::super::claim(&ask(&mine), &top, &env.sheet, "2026-12-02")
            .unwrap()
            .0;
        assert_eq!(code, 0, "{blocked}");
    }
}

// Asserts LARGE_FILE_EDITED_BY_TOOL.owner_moved.
#[test]
fn a_give_back_that_cannot_place_the_copy_again_says_both() {
    let (d, _env) = world("move-give-back-raises", LINES);
    let sheet = d.join("old/s.md");
    let to = d.join("new");
    std::fs::create_dir_all(&to).unwrap();
    let dest = to.join("s.md");
    std::fs::write(&dest, LINES).unwrap();
    // the copy's directory read-only: the copy cannot be placed again to match the sheet
    std::fs::set_permissions(&to, std::fs::Permissions::from_mode(0o555)).unwrap();
    let undo = args(&["a | 1 | Q=0001 | given back | 2026-12-02", "b"]);
    let said = super::given_back("the switch broke", &sheet, &dest, &undo);
    std::fs::set_permissions(&to, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(said.starts_with("the switch broke; then "), "{said}");
    let tail =
        "; its 1 reowned claim line(s) given back on the sheet, the copy not placed again to match";
    assert!(said.ends_with(tail), "{said}");
    // with nothing to give back, the error stands alone
    assert_eq!(super::given_back("e", &sheet, &dest, &[]), "e");
}

// The sheet cannot be read again once the reown's lines are on it (here made write-only): the move goes on with the lines it wrote and
// holds what gives them back. Catches: a step that fails between the reown and its give-back, leaving the claims with the new owner
// while the old sheet is live.
// Asserts LARGE_FILE_EDITED_BY_TOOL.owner_moved.
#[test]
fn a_reown_needs_no_second_read_of_the_sheet() {
    let (d, env) = world("claims-move-reown-unread", OWNED);
    std::fs::set_permissions(&env.sheet, std::fs::Permissions::from_mode(0o200)).unwrap();
    let mut bytes = OWNED.as_bytes().to_vec();
    let reown = super::Reown {
        from: "diagram-backlog",
        to: "coordinator",
        top: &d,
        today: "2026-12-02",
    };
    let (pairs, undo) = super::reown_at(&env.sheet, &mut bytes, &reown).unwrap();
    assert_eq!((pairs, undo.len()), (2, 4));
    std::fs::set_permissions(&env.sheet, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(std::fs::read(&env.sheet).unwrap(), bytes);
}
