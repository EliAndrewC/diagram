// The base's modules, each by a test of this crate's own: a carried fix-up's copies, the rule of a held commit, a filing's box, the
// repository root, and the fixtures' own helpers.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};

use crate::testkit::{env_of, held_repo, root_of};

// A commit on `root`'s HEAD writing `rel` with `text` under `subject`; its sha.
fn committed(root: &Path, rel: &str, text: &str, subject: &str) -> String {
    put(root, rel, text);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", subject]);
    git(root, &["rev-parse", "HEAD"])
}

// Catches the carry's rule missing a commit a revision holds by author's time and subject, or holding one it does not.
#[test]
fn a_commit_is_held_where_a_revision_holds_its_time_and_subject() {
    let dir = held_repo("held-rule");
    let root = root_of(&dir);
    let base = git(&root, &["rev-parse", "HEAD"]);
    let one = committed(&root, "scripts/one.py", "x = 2\n", "fix one");
    git(&root, &["reset", "-q", "--hard", &base]);
    committed(&root, "scripts/own.py", "x = 5\n", "the clone's own");
    git(&root, &["cherry-pick", &one]);
    assert_ne!(git(&root, &["rev-parse", "HEAD"]), one);
    assert!(crate::held::holds(&root, &one));
    assert!(!crate::held::holds_at(&root, &base, &one));
    let (held, subjects) = crate::held::held_and_subjects(&root, "HEAD", &[one.clone()]);
    assert_eq!(held.into_iter().collect::<Vec<_>>(), [one.clone()]);
    assert_eq!(subjects.get(&one).map(String::as_str), Some("fix one"));
    // none asked, or none git knows: nothing held
    assert!(crate::held::held_by(&root, "HEAD", &[]).is_empty());
    assert!(crate::held::held_by(&root, "HEAD", &["0".repeat(40)]).is_empty());
    // a git that did not start is no success, said
    let (ok, out, err) = crate::held::answered(Err(std::io::Error::other("gone")));
    assert_eq!(
        (ok, out.as_str(), err.as_str()),
        (false, "", "git did not start: gone")
    );
}

// Catches a lane-end carry not read from its copy's subject, a batch's own carry or one its batch holds counted as lacked.
#[test]
fn a_carried_fix_up_is_read_from_its_copy_s_subject() {
    let dir = held_repo("carried-copies");
    let root = root_of(&dir);
    let base = git(&root, &["rev-parse", "HEAD"]);
    let fixup = "0123456789abcdef0123456789abcdef01234567".to_owned();
    let subject = format!(
        "lane-end: batch lane-1's fix-up r1 {} - the delta",
        crate::carried::mark(&fixup)
    );
    assert!(subject.contains("(0123456789) carried onto staging"));
    let copy = committed(&root, "scripts/copy.py", "x = 3\n", &subject);
    committed(
        &root,
        "scripts/other.py",
        "x = 4\n",
        "carried onto staging, but no lane end",
    );
    let copies = crate::carried::copies(&root, "HEAD", std::slice::from_ref(&fixup));
    assert_eq!(copies.get(&fixup), Some(&copy));
    assert!(crate::carried::copies(&root, "HEAD", &[]).is_empty());
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    assert_eq!(
        crate::carried::lacked(&root, &base, "lane-2"),
        [(copy.clone(), subject.clone())]
    );
    assert!(crate::carried::lacked(&root, &base, "lane-1").is_empty());
    assert!(crate::carried::lacked(&root, "HEAD", "lane-2").is_empty());
    assert!(crate::carried::lacked(&root, "no-such-rev", "lane-2").is_empty());
    // a copy the batch holds by another sha: its subject is in the batch's history, so it is not lacked
    let again = committed(&root, "scripts/again.py", "x = 6\n", &subject);
    git(&root, &["update-ref", "refs/heads/staging", &again]);
    assert!(crate::carried::lacked(&root, &copy, "lane-2").is_empty());
}

// Catches a fix-up its builder merged into staging left out, named by the merge and not by the fix, or named where the batch is its own,
// holds the fix without the merge, or can take it from no second parent.
#[test]
fn a_fix_up_merged_into_staging_is_lacked_until_the_batch_holds_its_fix() {
    let dir = held_repo("merged-fixups");
    let root = root_of(&dir);
    let base = git(&root, &["rev-parse", "HEAD"]);
    let fix = committed(&root, "scripts/fix.py", "x = 7\n", "the fix");
    let subject = crate::carried::merged("lane-1", "r1", &fix, &base);
    assert_eq!(
        subject,
        format!(
            "take fix-up: batch lane-1's r1 {} merged into staging {}",
            &fix[..10],
            &base[..10]
        )
    );
    git(&root, &["checkout", "-q", "--detach", &base]);
    git(&root, &["merge", "-q", "--no-ff", "-m", &subject, &fix]);
    let copied = crate::carried::merged("lane-3", "r3", &base, &base);
    committed(&root, "scripts/copied.py", "x = 8\n", &copied);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    let lacked = |at: &str, batch: &str| crate::carried::lacked(&root, at, batch);
    assert_eq!(lacked(&base, "lane-2"), [(fix.clone(), subject)]);
    assert!(lacked(&base, "lane-1").is_empty());
    assert!(lacked(&fix, "lane-2").is_empty());
}

// Catches a root found outside git that is not the nearest ancestor holding `specs/`, or a feature keyed by more than its number.
#[test]
fn the_root_and_a_feature_s_key_are_found_as_the_tick_finds_them() {
    let dir = held_repo("place");
    let root = root_of(&dir);
    let canon = |p: &Path| p.canonicalize().unwrap();
    assert_eq!(
        canon(&crate::place::repo_root(&root.join("specs"))),
        canon(&root)
    );
    let plain = dir.join("plain");
    std::fs::create_dir_all(plain.join("specs")).unwrap();
    std::fs::create_dir_all(plain.join("a/b")).unwrap();
    assert_eq!(crate::place::repo_root(&plain.join("a/b")), canon(&plain));
    let none = dir.join("none");
    std::fs::create_dir_all(&none).unwrap();
    assert_eq!(crate::place::repo_root(&none), canon(&none));
    assert_eq!(crate::place::spec_dir(&root, ""), Some(root.join("specs")));
    assert_eq!(crate::place::spec_dir(&none, ""), None);
    assert_eq!(
        crate::place::feature_key("specs/open/features/451-slug/"),
        "451"
    );
    assert_eq!(crate::place::feature_key(" 9001 "), "9001");
    assert_eq!(crate::place::feature_key("word"), "word");
}

// Catches the fixtures' environment answering a name it was not given.
#[test]
fn the_fixtures_environment_holds_its_names_alone() {
    let env = env_of(&[("A", "1")]);
    assert_eq!(env("A").as_deref(), Some("1"));
    assert_eq!(env("B"), None);
}
