//! The pulls' tasks.md driver (461 T240), on its three sides alone.

use std::os::unix::fs::PermissionsExt as _;

const BASE: &str = include_str!("../fixtures/t240-tasks/tasks.md.base");
const OURS: &str = include_str!("../fixtures/t240-tasks/tasks.md.ours");
const THEIRS: &str = include_str!("../fixtures/t240-tasks/tasks.md.theirs");
const RESOLVED: &str = include_str!("../fixtures/t240-tasks/tasks.md.resolved");

/// The driver's three sides written under a scratch directory: the paths git would give it, `%O %A %B`.
fn sides(tag: &str, [b, o, t]: [&str; 3]) -> (l7r_shared::tempdir::TempDir, [String; 3]) {
    let dir = l7r_shared::tempdir::TempDir::new(tag);
    let files = [("base", b), ("ours", o), ("theirs", t)].map(|(name, text)| {
        let f = dir.path().join(name);
        std::fs::write(&f, text).unwrap();
        f.to_string_lossy().into_owned()
    });
    (dir, files)
}

fn drive(files: &[String; 3]) -> l7r_gate_core::Reply {
    let mut args = files.to_vec();
    args.push("specs/464-x/tasks.md".to_owned());
    super::driver(&args)
}

#[test]
fn the_real_pull_merges_as_the_session_resolved_it_by_hand() {
    // the coordinator's clone at 4fd1e60161 (T126-T128 filed after T125) pulling main's tick 5918d55993 (T125 archived), their merge
    // base ae9dbef0c7: git's text merge stopped there; the driver gives the session's hand resolution 315824d64d
    let (_dir, files) = sides("t240-real", [BASE, OURS, THEIRS]);
    let got = drive(&files);
    assert_eq!((got.code, got.stderr.as_str()), (0, ""));
    assert_eq!(std::fs::read_to_string(&files[1]).unwrap(), RESOLVED);
}

#[test]
fn a_clean_merge_is_written_as_git_merges_it() {
    let (_dir, files) = sides(
        "t240-clean",
        [
            "- [ ] T01 one\n- [ ] T02 two\n- [ ] T03 three\n",
            "- [ ] T01 one\n- [ ] T02 two\n- [ ] T03 three\n- [ ] T04 four\n",
            "- [ ] T02 two\n- [ ] T03 three\n",
        ],
    );
    assert_eq!(drive(&files).code, 0);
    assert_eq!(
        std::fs::read_to_string(&files[1]).unwrap(),
        "- [ ] T02 two\n- [ ] T03 three\n- [ ] T04 four\n"
    );
}

#[test]
fn a_hunk_no_rule_settles_is_left_to_git_untouched() {
    // both sides edited one open box differently: a choice, not the tick's rule
    let ours = "# T\n- [ ] T01 one, ours\n";
    let (_dir, files) = sides(
        "t240-choice",
        ["# T\n- [ ] T01 one\n", ours, "# T\n- [ ] T01 one, theirs\n"],
    );
    let got = drive(&files);
    assert_eq!(got.code, 1);
    assert!(
        got.stderr
            .starts_with("land --merge-tasks: specs/464-x/tasks.md left to git's merge - "),
        "{}",
        got.stderr
    );
    assert_eq!(std::fs::read_to_string(&files[1]).unwrap(), ours);
}

#[test]
fn a_wrong_call_and_an_unreadable_side_are_refused() {
    assert_eq!(super::driver(&[]).code, 2);
    let (dir, files) = sides("t240-gone", ["a\n", "a\n", "a\n"]);
    let mut gone = files.clone();
    gone[2] = dir.path().join("nowhere").to_string_lossy().into_owned();
    let got = drive(&gone);
    assert_eq!(got.code, 1, "{}", got.stderr);
    assert!(
        got.stderr.contains("git merge-file exited"),
        "{}",
        got.stderr
    );
    assert_eq!(std::fs::read_to_string(&files[1]).unwrap(), "a\n");
    // a side the driver cannot write back: read only
    std::fs::set_permissions(&files[1], std::fs::Permissions::from_mode(0o444)).unwrap();
    let got = drive(&files);
    assert_eq!(got.code, 1);
    assert!(got.stderr.contains("cannot write"), "{}", got.stderr);
}

#[test]
fn a_withdrawn_box_and_the_other_side_s_open_copy_stand_once_withdrawn() {
    // 468 T72 (T70's pair, on a pull): each side filed T67 after the base, ours open, theirs withdrawn with T68 filed after it
    let base = "# T\n- [ ] T66 six\n";
    let open = "- [ ] T67 seven\n  research: rendering\n";
    let gone = "- [x] T67 seven Withdrawn 2026-12-02: a duplicate\n  research: rendering\n";
    let ours = format!("{base}{open}");
    let theirs = format!("{base}{gone}- [ ] T68 eight\n");
    for (o, t) in [(&ours, &theirs), (&theirs, &ours)] {
        let (_dir, files) = sides("t72-pull", [base, o, t]);
        let got = drive(&files);
        assert_eq!((got.code, got.stderr.as_str()), (0, ""));
        let merged = std::fs::read_to_string(&files[1]).unwrap();
        assert_eq!(merged.matches(" T67 ").count(), 1, "{merged}");
        let kept = merged.contains(gone) && merged.contains("- [ ] T68 eight\n");
        assert!(kept, "{merged}");
        assert_eq!(merged.matches("research: rendering").count(), 1, "{merged}");
    }
    // a pair one side already held is that side's, not the merge's: left for spec-lint
    let both = format!("{base}{open}{gone}");
    let (_dir, files) = sides("t72-held", [base, &both, base]);
    assert_eq!(drive(&files).code, 0);
    assert_eq!(std::fs::read_to_string(&files[1]).unwrap(), both);
}

/// A side the driver cannot read (a race once `git merge-file` has read it): said, naming the file.
#[test]
fn a_side_that_cannot_be_read_is_said() {
    let dir = l7r_shared::tempdir::TempDir::new("t240-side");
    let gone = dir.path().join("gone").to_string_lossy().into_owned();
    let why = super::side(&gone).unwrap_err();
    assert!(why.starts_with(&format!("cannot read {gone}: ")), "{why}");
}
