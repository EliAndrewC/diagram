// 468 T73: a fix-up's lint head start read from the lane's `linted` lines - the last naming it, while its ref holds the commit.

use serde_json::{json, Value};

use super::*;
use l7r_base::tempdir::TempDir;

fn git(at: &Path, args: &[&str]) -> String {
    let out = l7r_base::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(at)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args),
    )
    .unwrap();
    assert!(out.status.success(), "{args:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

fn line(repair: &str, commit: &str) -> Value {
    json!({"event": EVENT, "repair": repair, "batch": "lane-4", "commit": commit, "crates": ["rust/a", "rust/b"]})
}

#[test]
fn a_fix_up_s_lint_head_start_is_its_last_linted_line_while_the_ref_holds_it() {
    let dir = TempDir::new("builder-queue-repairs-linted");
    let clone = dir.join("c");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    git(&clone, &["commit", "-q", "--allow-empty", "-m", "one"]);
    let one = git(&clone, &["rev-parse", "HEAD"]);
    git(&clone, &["commit", "-q", "--allow-empty", "-m", "two"]);
    let two = git(&clone, &["rev-parse", "HEAD"]);
    let common = clone.join(".git");
    let lines = [
        line("r3", &one),
        json!({"event": "fixup", "repair": "r3"}),
        line("r3", &two),
        line("r4", &one),
    ];
    // no ref: none
    assert_eq!(of(&common, &lines, "r3"), None);
    git(&clone, &["update-ref", &format!("{KEPT}lane-4"), &two]);
    let got = of(&common, &lines, "r3").unwrap();
    assert_eq!(
        got,
        Linted {
            commit: two.clone(),
            crates: vec!["rust/a".to_owned(), "rust/b".to_owned()]
        }
    );
    assert_eq!(got.pick(), format!("git cherry-pick -n {two}"));
    // the ref holds another commit than the line names: none; a fix-up with no line: none
    assert_eq!(of(&common, &lines, "r4"), None);
    assert_eq!(of(&common, &lines, "r5"), None);
    // a line missing its commit or batch: none
    let bare = [json!({"event": EVENT, "repair": "r6"})];
    assert_eq!(of(&common, &bare, "r6"), None);
    let no_batch = [json!({"event": EVENT, "repair": "r7", "commit": two})];
    assert_eq!(of(&common, &no_batch, "r7"), None);
}
