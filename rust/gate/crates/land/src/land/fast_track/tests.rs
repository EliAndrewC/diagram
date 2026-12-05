//! 468 T192: the fast track's grounds - what is spec-only, each wait said, nothing said where nothing is new - and the correctness
//! tier's move of `develop` over a filing put there while it ran: merged and held by `staging`, a move by code still the caller's
//! error.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::branches::{DEVELOP, STAGING};
use super::super::unfinished::tests::{repo, TASKS};
use super::{filed, promote, spec_only, Track};

const TASKS_MD: &str = "specs/451-x/tasks.md";

/// A repository at `start-base` `develop`, `staging` and `develop` at its HEAD, the tree detached.
fn tiers(tag: &str) -> (l7r_shared::tempdir::TempDir, std::path::PathBuf) {
    let (dir, root) = repo(tag);
    put(
        &root,
        "dev/switches.json",
        "{\"hand-in-base\": {\"state\": \"staged\"}, \"start-base\": {\"state\": \"develop\"}}\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the switch"]);
    git(&root, &["checkout", "-q", "--detach"]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    (dir, root)
}

/// `files` committed on `at`, the commit's id; the tree left there.
fn on(root: &Path, at: &str, files: &[(&str, &str)]) -> String {
    git(root, &["checkout", "-q", "--detach", at]);
    for (rel, text) in files {
        put(root, rel, text);
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "a commit"]);
    git(root, &["rev-parse", "HEAD"])
}

fn line(id: &str) -> String {
    TASKS.replace(
        "- [ ] T9 nine\n",
        &format!("- [ ] T9 nine\n- [ ] {id} filed\n"),
    )
}

fn holds(root: &Path, a: &str, b: &str) -> bool {
    l7r_gate_core::spawn::output(std::process::Command::new("git").arg("-C").arg(root).args([
        "merge-base",
        "--is-ancestor",
        a,
        b,
    ]))
    .unwrap()
    .status
    .success()
}

#[test]
fn spec_only_is_the_record_of_the_work_and_nothing_beside_it() {
    for p in [
        "specs/451-x/tasks.md",
        "specs/451-x/plan.md",
        "dev/audits/x.md",
        "dev/review-ledger.md",
    ] {
        assert!(spec_only(p), "{p}");
    }
    for p in [
        "rust/lib.rs",
        "scripts/x.sh",
        "Makefile",
        "l7r/diagram/x.py",
        "dev/switches.json",
    ] {
        assert!(!spec_only(p), "{p}");
    }
}

#[test]
fn each_ground_of_a_wait_is_said_and_nothing_new_is_silent() {
    let (_d, root) = tiers("fast-track-grounds");
    let tip = git(&root, &["rev-parse", STAGING]);
    // nothing new for develop: silent, as is a missing develop and another start base
    assert_eq!(filed(&root, &tip, &tip).unwrap(), Track::Silent);
    assert_eq!(Track::Silent.said(), "");
    // a staging that does not hold develop
    let aside = on(&root, &tip, &[("specs/451-x/other.md", "x\n")]);
    git(&root, &["update-ref", DEVELOP, &aside]);
    let to = on(&root, &tip, &[(TASKS_MD, &line("T10"))]);
    let said = filed(&root, &tip, &to).unwrap().said();
    assert!(said.contains("does not hold develop"), "{said}");
    git(&root, &["update-ref", DEVELOP, &tip]);
    // a change that does not lay onto develop: a hand-in on staging edited the line the filing writes beside
    let d = on(&root, &tip, &[(TASKS_MD, &line("T11"))]);
    git(&root, &["update-ref", DEVELOP, &d]);
    let edited = line("T11").replace("T9 nine", "T9 nine, edited");
    let s = on(
        &root,
        &d,
        &[("rust/x.rs", "fn x() {}\n"), (TASKS_MD, &edited)],
    );
    let to = on(
        &root,
        &s,
        &[(
            TASKS_MD,
            &edited.replace("edited\n", "edited\n- [ ] T12 filed\n"),
        )],
    );
    let said = filed(&root, &s, &to).unwrap().said();
    let laid = said.contains("its change does not lay onto develop");
    assert!(laid, "{said}");
    // a second task line develop would take
    git(&root, &["update-ref", DEVELOP, &s]);
    let twice = edited.replace("edited\n", "edited\n- [ ] T9 again\n");
    let to = on(&root, &s, &[(TASKS_MD, &twice)]);
    let said = filed(&root, &s, &to).unwrap().said();
    assert!(said.contains("a second task line on develop: "), "{said}");
    // at start-base origin, and with no develop: silent
    git(&root, &["update-ref", "-d", DEVELOP]);
    assert_eq!(filed(&root, &s, &to).unwrap(), Track::Silent);
    git(&root, &["update-ref", DEVELOP, &d]);
    put(
        &root,
        "dev/switches.json",
        "{\"hand-in-base\": {\"state\": \"staged\"}}\n",
    );
    assert_eq!(filed(&root, &s, &to).unwrap(), Track::Silent);
}

#[test]
fn the_tier_s_move_takes_a_spec_only_filing_develop_took_meanwhile_and_a_move_by_code_is_the_caller_s(
) {
    let (_d, root) = tiers("fast-track-promote");
    let d = git(&root, &["rev-parse", DEVELOP]);
    // the tier froze S, a hand-in on staging, over develop d
    let s = on(&root, &d, &[("rust/x.rs", "fn x() {}\n")]);
    git(&root, &["update-ref", STAGING, &s]);
    // nothing moved develop: develop goes to S
    assert_eq!(promote(&root, &s, &d, &d).unwrap(), Ok(s.clone()));
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), s);
    // a filing put a line onto develop while the next snapshot ran
    let s2 = on(&root, &s, &[("rust/y.rs", "fn y() {}\n")]);
    git(&root, &["update-ref", STAGING, &s2]);
    let f = on(&root, &s, &[(TASKS_MD, &line("T10"))]);
    git(&root, &["update-ref", DEVELOP, &f]);
    let to = promote(&root, &s2, &s, &f).unwrap().unwrap();
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), to);
    assert!(holds(&root, &s2, &to) && holds(&root, &f, &to));
    assert!(holds(&root, &to, STAGING), "staging holds develop");
    assert!(git(&root, &["show", &format!("{to}:{TASKS_MD}")]).contains("T10 filed"));
    // develop moved by code: the caller's error, naming where it stands
    let c = on(&root, &to, &[("rust/z.rs", "fn z() {}\n")]);
    git(&root, &["update-ref", DEVELOP, &c]);
    let s3 = on(&root, &to, &[("rust/w.rs", "fn w() {}\n")]);
    assert_eq!(promote(&root, &s3, &to, &c).unwrap(), Err(c));
}
