// A ruling's row filed at once from the coordinator's tree (499 T82).

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_base::builder_pool::{self, Tree, COORDINATOR};

use super::{filed_by, row_filed};

const ROW: &str = "specs/491-x/arbiter.jsonl";

fn git(dir: &Path, args: &[&str]) {
    let ran = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "{args:?}: {err}");
}

fn write(d: &Path, rel: &str, text: &str) {
    let at = d.join(rel);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

// A checkout whose coordinator's tree stands at `staging`, `hand-in-base` at `base`: that tree.
fn world(tag: &str, base: &str) -> l7r_base::tempdir::Held<PathBuf> {
    let d = l7r_base::tempdir::TempDir::new(&format!("gate-arbiter-filed-{tag}"));
    let main = d.canonicalize().unwrap().join("diagram");
    std::fs::create_dir_all(&main).unwrap();
    git(&main, &["init", "-q", "-b", "main"]);
    write(&main, ROW, "{}\n");
    let set = format!("{{\"hand-in-base\": {{\"state\": \"{base}\"}}}}");
    write(&main, "docs/settings/switches.json", &set);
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

// The 2026-12-21 case: a ruling's row written in the coordinator's tree at `staged` is filed by `make file-staged`'s door, MSG the
// ruling's and FILES its arbiter.jsonl; a door that refuses is said with the command; a row committed, or another base, files nothing.
#[test]
fn a_ruling_s_row_in_the_coordinator_s_tree_is_filed_at_once() {
    let d = world("staged", "staged");
    let feature = d.join("specs/491-x");
    let scratch = d
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    assert_eq!(filed_by(&feature, &d, "ask:x", &gate(&scratch, "x", 0)), "");
    write(&d, ROW, "{}\n{\"trigger\": \"ask:x\"}\n");
    let got = filed_by(
        &feature,
        &d,
        "ask:x",
        &gate(&scratch, "file-staged: 1 commit(s) filed", 0),
    );
    let filed =
        got.contains("its row filed onto staging (499 T82) - file-staged: 1 commit(s) filed");
    assert!(filed, "{got}");
    let asked = std::fs::read_to_string(scratch.join("asked")).unwrap();
    assert_eq!(
        asked.trim(),
        format!("land --file-staged|arbiter: the ruling on ask:x recorded (499 T82)|{ROW}|none")
    );
    let got = filed_by(&feature, &d, "ask:x", &gate(&scratch, "refused", 1));
    assert!(got.contains("NOT filed onto staging (refused)"), "{got}");
    assert!(got.contains(&format!("make file-staged MSG=\"arbiter: the ruling on ask:x recorded (499 T82)\" FILES=\"{ROW}\"")), "{got}");
    // the launcher under the tree, here none
    let got = row_filed(&feature, "ask:x");
    assert!(got.contains("could not run"), "{got}");
    // another base, or another tree, files nothing
    let o = world("origin", "origin");
    write(&o, ROW, "{}\n{\"trigger\": \"ask:x\"}\n");
    assert_eq!(
        filed_by(&o.join("specs/491-x"), &o, "ask:x", &gate(&scratch, "x", 0)),
        ""
    );
    let main = o.parent().unwrap().parent().unwrap().to_path_buf();
    write(&main, ROW, "{}\n{\"trigger\": \"ask:x\"}\n");
    assert_eq!(
        filed_by(
            &main.join("specs/491-x"),
            &main,
            "ask:x",
            &gate(&scratch, "x", 0)
        ),
        ""
    );
}
