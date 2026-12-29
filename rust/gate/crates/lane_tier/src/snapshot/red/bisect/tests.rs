// A repair and the red changes it is fixed on top of, applied at a prefix that lacks them ([`mended`]).

use karo_gate_core::ci::fixtures::commit;

use super::*;

// A repository whose checkout is its first commit, and the commits after it, one a pair of `files`: each a file and its text.
fn at_first(tag: &str, files: &[(&str, &str)]) -> (karo_gate_task_tree::told::Told, Vec<String>) {
    let dir = karo_os::tempdir::TempDir::new(tag);
    let root = dir.path().to_path_buf();
    let dir = karo_gate_task_tree::told::empty(dir, &root);
    let head = |dir: &Path| {
        let said = git(dir, &["rev-parse", "HEAD"]).unwrap();
        said.trim().to_owned()
    };
    commit(dir.path(), "a.txt", "a\n");
    let first = head(dir.path());
    let mut made = Vec::new();
    for (f, text) in files {
        commit(dir.path(), f, text);
        made.push(head(dir.path()));
    }
    git(dir.path(), &["checkout", "-q", "--detach", &first]).unwrap();
    (dir, made)
}

// The mend `to` of `chain`, fixed on top of `under`.
fn mend(chain: &[String], under: &[usize], to: usize) -> Repair {
    Repair {
        from: 0,
        to,
        commit: chain[to].clone(),
        under: under.iter().map(|i| (*i, chain[*i].clone())).collect(),
        own: true,
    }
}

// The red changes a prefix lacks are applied before the mend, each once, and none that the prefix holds.
// Asserts RED_CHARGED_TO_ITS_CAUSE.absence_not_charged.
#[test]
fn a_mend_is_applied_behind_the_red_changes_the_prefix_lacks() {
    let (dir, c) = at_first(
        "mended-behind",
        &[("half.txt", "1\n"), ("half.txt", "2\n"), ("b.txt", "b\n")],
    );
    let r = mend(&c, &[0, 1], 2);
    let mut repaired = Vec::new();
    mended(dir.path(), &[], 0, &r, &mut repaired).unwrap();
    assert_eq!(repaired, c);
    // a second dependent of the one mend adds nothing
    mended(dir.path(), &[], 0, &r, &mut repaired).unwrap();
    assert_eq!(repaired, c);
    let half = std::fs::read_to_string(dir.path().join("half.txt")).unwrap();
    assert_eq!(half, "2\n");
    git(dir.path(), &["reset", "-q", "--hard"]).unwrap();
    git(dir.path(), &["checkout", "-q", "--detach", &c[0]]).unwrap();
    let mut repaired = Vec::new();
    mended(dir.path(), &[], 1, &r, &mut repaired).unwrap();
    assert_eq!(repaired, c[1..]);
}

// A red change that stops here is left out and the mend tried alone. A mend that stops takes the red changes brought for it out with it,
// and leaves what another repair applied.
// Asserts RED_CHARGED_TO_ITS_CAUSE.absence_not_charged.
#[test]
fn what_does_not_apply_is_left_out() {
    // the second change edits a file the first one adds, which this prefix lacks
    let (dir, c) = at_first(
        "mended-out",
        &[("new.txt", "1\n"), ("new.txt", "2\n"), ("b.txt", "b\n")],
    );
    let has = |f: &str| dir.path().join(f).exists();
    let mut repaired = Vec::new();
    mended(dir.path(), &[], 0, &mend(&c, &[1], 2), &mut repaired).unwrap();
    assert_eq!(repaired, [c[2].clone()]);
    assert!(has("b.txt") && !has("new.txt"));

    let (dir, c) = at_first(
        "mended-whole",
        &[
            ("other.txt", "o\n"),
            ("new.txt", "1\n"),
            ("half.txt", "h\n"),
            ("new.txt", "2\n"),
        ],
    );
    let has = |f: &str| dir.path().join(f).exists();
    let mut repaired = Vec::new();
    mended(dir.path(), &[], 0, &mend(&c, &[], 0), &mut repaired).unwrap();
    mended(dir.path(), &[], 0, &mend(&c, &[2], 3), &mut repaired).unwrap();
    assert_eq!(repaired, [c[0].clone()]);
    assert!(has("other.txt") && !has("half.txt") && !has("new.txt"));
}
