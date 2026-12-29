// Work of a task set aside at a ref no branch holds is left out of its commits once a later hand-in of the task has landed.

use karo_os::testkit::git::dated;

use super::super::super::super::tests::{feature_at, git, repo, unreadable};
use super::super::tests::session_records::commit;
use super::super::{commits_of, refusals};

const MARK: &str = "\n\nLedger-rows: written by the hand-in (486 T09)";

// Catches the fault of 519 T86's close-out: its put-back, a test moved to another file, stood at `refs/karo/keep/back34` alone and was
// judged beside the later hand-in that landed. The same commit is read where no hand-in has landed after it, where the later
// commit is no hand-in, and where a branch or the tree's own HEAD holds it too.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.own_reds_stop.
#[test]
fn work_set_aside_is_not_judged_once_a_later_hand_in_has_landed() {
    for aside in [
        "refs/karo/keep/back34",
        "refs/karo/hand-in/375-T06",
        "refs/karo/hand-in-work/375-T06",
    ] {
        let root = repo();
        let dir = feature_at(&root, None, "375-x");
        let made = |when: u64, message: &str, files: &[(&str, &str)]| {
            dated(Some(when), || commit(&root, message, files));
            git(&root, &["rev-parse", "HEAD"])
        };
        let base = [
            ("docs/process/X_Y/why.md", "a\n"),
            ("rust/d.rs", "fn g() {}\n"),
        ];
        made(1_000, "base", &base);
        for branch in ["develop", "staging", "work"] {
            git(&root, &["branch", branch]);
        }
        git(&root, &["checkout", "-q", "work"]);
        let put_back = made(
            2_000,
            "375 T06 put back",
            &[("rust/d.rs", "fn g() { 1; }\n")],
        );
        git(&root, &["update-ref", aside, &put_back]);
        git(&root, &["checkout", "-q", "staging"]);
        git(&root, &["update-ref", "-d", "refs/heads/work"]);
        let judged = || {
            let got = refusals(&root, &dir, "T06", "X_Y");
            let of_it = got.iter().any(|r| r.starts_with("rust/d.rs is outside"));
            let read = commits_of(&root, "375", "T06").unwrap();
            assert_eq!(read.contains(&put_back), of_it, "{aside}: {got:?}");
            of_it
        };
        // an earlier hand-in and a session's later commit supersede nothing
        let why = "docs/process/X_Y/why.md";
        made(
            1_500,
            &format!("375 T06: X_Y converted{MARK}"),
            &[(why, "b\n")],
        );
        made(2_500, "375 T06: its words mended", &[(why, "c\n")]);
        assert!(judged(), "{aside}");
        // a later hand-in not landed yet
        git(&root, &["checkout", "-q", "-b", "task/375-T06"]);
        let message = format!("375 T06: X_Y converted (repair r705){MARK}");
        let handed = made(3_000, &message, &[(why, "d\n")]);
        assert!(judged(), "{aside}");
        // landed
        git(&root, &["update-ref", "refs/heads/staging", &handed]);
        assert!(!judged(), "{aside}");
        let read = commits_of(&root, "375", "T06").unwrap();
        assert!(read.contains(&handed) && read.len() == 3, "{read:?}");
        // held by a branch too, then by the tree's HEAD alone
        git(&root, &["branch", "other", &put_back]);
        assert!(judged(), "{aside}");
        git(&root, &["checkout", "-q", "--detach", &put_back]);
        git(&root, &["update-ref", "-d", "refs/heads/other"]);
        assert!(judged(), "{aside}");
        // where git cannot say what is landed, it is read
        git(&root, &["checkout", "-q", "staging"]);
        assert!(!judged(), "{aside}");
        unreadable("merge-base");
        assert!(judged(), "{aside}");
        karo_os::spawn::answering(None);
    }
}
