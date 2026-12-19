// 468 T60: a fix-up's head start read from the lane's `folded` lines - the parked commit, else the ref a late hand-in is parked
// at; a carried commit, a fold into another fix-up and a line of another event none.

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

fn line(repair: &str, batch: &str, into: &str, commit: Option<&str>, parked: &[&str]) -> Value {
    json!({"event": EVENT, "repair": repair, "batch": batch, "into": into, "into_batch": "lane-9", "units": [], "commit": commit, "parked": parked})
}

#[test]
fn a_fix_up_s_head_start_is_its_folded_fix_ups_parked_commits() {
    let dir = TempDir::new("builder-queue-repairs-folded");
    let clone = dir.join("c");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    git(&clone, &["commit", "-q", "--allow-empty", "-m", "late"]);
    let late = git(&clone, &["rev-parse", "HEAD"]);
    let common = clone.join(".git");
    let lines = [
        // parked at the fold: its commit
        line(
            "r1",
            "lane-1",
            "r9",
            Some("aaa"),
            &["refs/l7r/done/468-T01"],
        ),
        // carried already at the fold: none to take
        line("r2", "lane-2", "r9", Some("bbb"), &[]),
        // folded while its builder worked, handed in later and parked at the ref
        line("r3", "lane-3", "r9", None, &[]),
        // folded while its builder worked, never handed in: none yet
        line("r4", "lane-4", "r9", None, &[]),
        // folded into another fix-up, and a line of another event
        line(
            "r5",
            "lane-5",
            "r8",
            Some("ccc"),
            &["refs/l7r/done/468-T05"],
        ),
        json!({"event": "fixup", "repair": "r9", "batch": "lane-9", "into": "r9", "commit": "ddd", "parked": ["x"]}),
    ];
    git(&clone, &["update-ref", &format!("{KEPT}lane-3"), &late]);
    let got = into(&common, &lines, "r9");
    let want = [("r1", "lane-1", "aaa"), ("r3", "lane-3", late.as_str())];
    let got: Vec<(&str, &str, &str)> = got
        .iter()
        .map(|f| (f.repair.as_str(), f.batch.as_str(), f.commit.as_str()))
        .collect();
    assert_eq!(got, want);
    assert!(into(&common, &lines, "r7").is_empty());
    let f = Folded {
        commit: "aaa".to_owned(),
        ..Folded::default()
    };
    assert_eq!(f.pick(), "git cherry-pick -n aaa");
}
