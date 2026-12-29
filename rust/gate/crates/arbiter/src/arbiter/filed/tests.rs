// A ruling's row filed at once from the coordinator's tree.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use karo_text::builder_pool::{self, Tree, COORDINATOR};

use super::{filed_by, row_filed};

const ROW: &str = "specs/open/features/491-x/arbiter.jsonl";

fn git(dir: &Path, args: &[&str]) {
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let mut ask = Command::new("git");
    let ran = karo_os::spawn::output(ask.arg("-C").arg(dir).args(who).args(args)).unwrap();
    let err = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "{args:?}: {err}");
}

fn write(d: &Path, rel: &str, text: &str) {
    let at = d.join(rel);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

// A ruling's row of a feature of the new layout, asked with the feature directory alone, is committed in the feature's own tree.
#[test]
fn a_ruling_s_row_in_the_new_layout_is_committed_where_it_stands() {
    let d = world("moved");
    let row = "specs/open/features/492-y/arbiter.jsonl";
    write(&d, row, "{}\n");
    // no launcher serves the tree, so the filing after the commit is what is said to fail
    let (got, code) = row_filed(&d.join("specs/open/features/492-y"), "ask:x");
    assert!(code == 1 && got.contains("could not run"), "{got}");
    assert_eq!(
        out(&d, &["show", "--name-only", "--format=", "HEAD"]).trim(),
        row
    );
    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    // with the running build's, the row is filed by it, told the tree
    let kept = d.parent().unwrap().join("kept");
    std::fs::create_dir_all(kept.join("scripts/gates")).unwrap();
    karo_gate_core::write_executable(
        &kept.join("scripts/gates/karo-gate.sh"),
        "#!/bin/sh\necho \"$2 of $KARO_PROJECT_TREE\"\n",
    );
    karo_text::env::set("KARO_GATE_STARTED", kept.join("karo-gate"));
    write(&d, row, "{}\n{}\n");
    let (got, code) = row_filed(&d.join("specs/open/features/492-y"), "ask:x");
    let told = format!("--file-staged of {}", d.display());
    assert!(code == 0 && got.contains(&told), "{got}");
}

// A checkout whose coordinator's tree stands at `staging`: that tree.
fn world(tag: &str) -> karo_os::tempdir::Held<PathBuf> {
    let d = karo_os::tempdir::TempDir::new(&format!("gate-arbiter-filed-{tag}"));
    let main = d.canonicalize().unwrap().join("karo");
    std::fs::create_dir_all(&main).unwrap();
    // held in memory, the files on disk
    karo_os::testkit::git::run(&main.to_string_lossy(), &["init", "-q", "-b", "main"]);
    git(&main, &["config", "user.name", "t"]);
    git(&main, &["config", "user.email", "t@t"]);
    write(&main, ROW, "{}\n");
    git(&main, &["add", "-A"]);
    git(&main, &["commit", "-q", "-m", "base"]);
    git(&main, &["branch", "staging"]);
    let tree = main.join(".worktrees/coordinator");
    let at = tree.to_string_lossy().into_owned();
    git(
        &main,
        &["worktree", "add", "-q", "--detach", &at, "staging"],
    );
    let entry = Tree {
        tree: tree.clone(),
        feature: String::new(),
        tasks: vec![COORDINATOR.to_owned()],
        since: String::new(),
    };
    builder_pool::write(&main.join(".git"), &[entry]).unwrap();
    d.hold(tree)
}

// A stand-in for the gate's launcher: it writes what it was asked and its `MSG` and `FILES` beside it, says `said` and exits `code`.
fn gate(at: &Path, said: &str, code: i32) -> PathBuf {
    let script = at.join("gate.sh");
    let asked = at.join("asked");
    let body = format!(
        "#!/bin/sh\necho \"$@|$MSG|$FILES|${{COMMITTED:-none}}\" > '{}'\necho '{said}'\necho '{said}' >&2\nexit {code}\n",
        asked.display()
    );
    std::fs::write(&script, body).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    script
}

// A ruling's row written in the coordinator's tree is committed and filed by `make file-staged COMMITTED=1`'s
// door; a door that refuses is said with the command; a row already committed, or one of another tree, files nothing.
#[test]
fn a_ruling_s_row_in_the_coordinator_s_tree_is_filed_at_once() {
    let d = world("staged");
    let feature = d.join("specs/open/features/491-x");
    let scratch = d
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    assert_eq!(
        filed_by(&feature, &d, "ask:x", &gate(&scratch, "x", 0)),
        (String::new(), 0)
    );
    write(&d, ROW, "{}\n{\"trigger\": \"ask:x\"}\n");
    let (got, code) = filed_by(
        &feature,
        &d,
        "ask:x",
        &gate(&scratch, "file-staged: 1 commit(s) filed", 0),
    );
    let filed =
        got.contains("its row filed onto staging (499 T82) - file-staged: 1 commit(s) filed");
    assert!(filed && code == 0);
    let asked = std::fs::read_to_string(scratch.join("asked")).unwrap();
    assert_eq!(asked.trim(), "land --file-staged|||1");
    // a second ruling, whose door refuses: its row is committed, so the command named files HEAD
    write(
        &d,
        ROW,
        "{}\n{\"trigger\": \"ask:x\"}\n{\"trigger\": \"ask:y\"}\n",
    );
    let (got, code) = filed_by(&feature, &d, "ask:x", &gate(&scratch, "refused", 1));
    assert!(code == 1 && got.contains("NOT filed onto staging (refused)"));
    assert!(got.contains("make file-staged COMMITTED=1"), "{got}");
    // the launcher under the tree, here none
    write(&d, ROW, "{}\n");
    let (got, code) = row_filed(&feature, "ask:x");
    assert!(code == 1 && got.contains("could not run"), "{got}");
    // another tree files nothing
    let main = d.parent().unwrap().parent().unwrap().to_path_buf();
    write(&main, ROW, "{}\n{\"trigger\": \"ask:x\"}\n");
    assert_eq!(
        filed_by(
            &main.join("specs/open/features/491-x"),
            &main,
            "ask:x",
            &gate(&scratch, "x", 0)
        ),
        (String::new(), 0)
    );
}

fn out(dir: &Path, args: &[&str]) -> String {
    let ran = karo_os::spawn::output(Command::new("git").arg("-C").arg(dir).args(args));
    String::from_utf8(ran.unwrap().stdout).unwrap()
}

// r711 (2026-12-24): the session was writing a reviewer note, its index line down and its new part not yet added, when an arbiter's
// ruling filed itself and took the index line with it, so `staging` held a link to a part it lacked. A ruling's commit holds its own
// row alone; the session's edits, staged and not, stand as they were.
#[test]
fn a_ruling_s_commit_leaves_the_session_s_half_made_edits() {
    const HEAD_MD: &str = "docs/process/reviewer-notes.md";
    let d = world("alone");
    write(&d, HEAD_MD, "# notes\n");
    write(&d, "docs/a.md", "a\n");
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-q", "-m", "notes"]);
    write(
        &d,
        HEAD_MD,
        "# notes\n- [part-2.md](reviewer-notes/part-2.md)\n",
    );
    write(&d, "docs/process/reviewer-notes/part-2.md", "a note\n");
    write(&d, "docs/a.md", "b\n");
    git(&d, &["add", "docs/a.md"]);
    write(&d, ROW, "{}\n{\"trigger\": \"ask:x\"}\n");
    let gate = gate(&d.join("../.."), "file-staged: 1 commit(s) filed", 0);
    let (got, code) = filed_by(&d.join("specs/open/features/491-x"), &d, "ask:x", &gate);
    assert!(code == 0 && got.contains("its row filed onto staging"));
    assert_eq!(
        out(&d, &["show", "--format=%s", "--name-only", "HEAD"]),
        format!("arbiter: the ruling on ask:x recorded (499 T82)\n\n{ROW}\n")
    );
    assert_eq!(
        out(&d, &["status", "--porcelain"]),
        format!("M  docs/a.md\n M {HEAD_MD}\n?? docs/process/reviewer-notes/\n")
    );
}

// A feature that stands in the new layout has its ruling's row found, committed and filed where it stands, its tree told from there.
#[test]
fn a_ruling_s_row_is_filed_from_the_new_layout() {
    const MOVED: &str = "specs/open/features/491-x/arbiter.jsonl";
    let d = world("moved");
    write(&d, MOVED, "{\"trigger\": \"ask:x\"}\n");
    let (got, code) = row_filed(&d.join("specs/open/features/491-x"), "ask:x");
    assert!(code == 1 && got.contains("could not run"), "{got}");
    assert_eq!(
        out(&d, &["show", "--format=%s", "--name-only", "HEAD"]),
        format!("arbiter: the ruling on ask:x recorded (499 T82)\n\n{MOVED}\n")
    );
}

// A row git refuses to commit (here an index another git holds) is said with the command that commits and files it, and no filing is asked.
#[test]
fn a_row_not_committed_is_said_and_not_filed() {
    let d = world("uncommitted");
    // another git holds the index, so nothing is added
    std::fs::write(d.join("../../.git/worktrees/coordinator/index.lock"), "").unwrap();
    write(&d, ROW, "{}\n{\"trigger\": \"ask:x\"}\n");
    let at = d.join("../..");
    let (got, code) = filed_by(
        &d.join("specs/open/features/491-x"),
        &d,
        "ask:x",
        &gate(&at, "x", 0),
    );
    let why = "written but NOT committed (fatal: Unable to create '";
    assert!(code == 1 && got.contains(why), "{got}");
    assert!(got.contains(&format!("make file-staged MSG=\"arbiter: the ruling on ask:x recorded (499 T82)\" FILES=\"{ROW}\"")), "{got}");
    assert!(!at.join("asked").exists());
}

// 2026-12-24: 281c92fe84 and 21427cb051, two rulings whose filing stopped on another commit of the tree, stood on the detached HEAD
// alone, and the next checkout onto `staging` left them on nothing, the command having exited 0. A row not filed stands on a ref after
// that checkout and the command exits 1; one the filing brought there alone is said so, exit 0.
// Asserts COMMITS_TAKE_TURNS_IN_A_TREE.tool_commit_kept.
#[test]
fn a_ruling_whose_filing_is_refused_is_kept_past_the_next_checkout() {
    use karo_gate_reviews::reviews::clone_kept::every;
    let d = world("refused");
    let at = d.join("../..");
    write(&d, ROW, "{}\n{\"trigger\": \"ask:x\"}\n");
    let feature = d.join("specs/open/features/491-x");
    let (got, code) = filed_by(&feature, &d, "ask:x", &gate(&at, "refused", 1));
    assert!(code == 1 && got.contains("never record it again"), "{got}");
    let made = out(&d, &["rev-parse", "HEAD"]).trim().to_owned();
    git(&d, &["checkout", "-q", "--detach", "refs/heads/staging"]);
    assert_eq!(every(&d), [made]);
    // a filing that dropped the row's ref filed it alone
    let (got, code) = super::refused(true, "another commit", &d);
    let alone = "filed onto staging alone - the tree's other commits are not filed: another commit";
    assert!(code == 0 && got.contains(alone), "{got}");
}

// 2026-12-25 04:15Z: another filing, waited on for the tree's lock, had committed the row with its own work, and the ruling was said
// "NOT committed ()". The row stands on HEAD, so it is no refusal and no second commit is made.
#[test]
fn a_row_the_lock_s_holder_committed_is_no_refusal() {
    let d = world("swept");
    let head = out(&d, &["rev-parse", "HEAD"]);
    super::committed_alone(&d, &[ROW.to_owned()], "x").unwrap();
    assert_eq!(out(&d, &["rev-parse", "HEAD"]), head);
}

// Would catch: a ruling in a task's own file, or in its subject's new one, left uncommitted; and a commit of it that takes a plan section
// half written in the same file.
#[test]
fn a_ruling_in_a_task_s_file_is_filed_unless_the_file_is_being_edited() {
    const TASK: &str = "specs/open/standalone-tasks/S5.md";
    const SUBJECT: &str = "specs/open/standalone-tasks/rulings/red-gate.jsonl";
    let d = world("task");
    let home = d.join("specs/open/standalone-tasks");
    let own = "---\nid: S5\ntitle: a\ntype: Lane\n---\n\nWhy.\n";
    let ruled = "\n## Rulings\n\n```jsonl\n{\"trigger\": \"ask:S5\"}\n```\n";
    write(&d, TASK, own);
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-q", "-m", "S5"]);
    let gate = gate(&d.join("../.."), "file-staged: 1 commit(s) filed", 0);
    let committed = || out(&d, &["show", "--format=", "--name-only", "HEAD"]);
    write(&d, TASK, &format!("{own}{ruled}"));
    let (got, code) = filed_by(&home, &d, "ask:S5", &gate);
    assert!(code == 0 && got.contains("its row filed onto staging"));
    assert_eq!(committed(), format!("{TASK}\n"));
    write(&d, TASK, &format!("{own}\nHalf a plan.\n{ruled}"));
    let none = (String::new(), 0);
    assert_eq!(filed_by(&home, &d, "ask:S5", &gate), none);
    write(&d, SUBJECT, "{\"trigger\": \"red-gate@1\"}\n");
    assert_eq!(filed_by(&home, &d, "red-gate@1", &gate).1, 0);
    assert_eq!(committed(), format!("{SUBJECT}\n"));
    assert_eq!(out(&d, &["status", "--porcelain"]), format!(" M {TASK}\n"));
}
