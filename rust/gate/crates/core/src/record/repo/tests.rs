// Tests of the repository reads.

use std::path::Path;

use super::{cat_blobs, git, git_show, read_text, read_universal, tree_of, universal, utc_now};
use crate::ci::fixtures;
use crate::record::testkit::{
    before_the_move, held as record, move_map_data, record as made, PAGE, WELL,
};

#[test]
fn git_reads() {
    let root = record("repo-reads");
    assert!(git(&root, &["rev-parse", "HEAD"]).len() > 30);
    assert_eq!(git(&root, &["rev-parse", "--verify", "none"]), "");
    assert!(git_show(&root, "HEAD", PAGE).is_some());
    assert!(git_show(&root, "HEAD", "none").is_none());
    assert!(git_show(Path::new("/nonexistent/x"), "HEAD", "none").is_none());
    let got = cat_blobs(
        &root,
        &[
            format!("HEAD:{PAGE}"),
            "HEAD:none".to_owned(),
            "HEAD:research/questions/0095-other.html".to_owned(),
        ],
    );
    assert!(got[0].contains("Trade") && got[1].is_empty() && got[2].contains("Other"));
    assert!(cat_blobs(&root, &[]).is_empty());
    assert_eq!(
        cat_blobs(Path::new("/nonexistent/x"), &["HEAD:a".to_owned()]),
        [String::new()]
    );
}

#[test]
fn files_and_the_seam() {
    let root = record("repo-files");
    assert_eq!(universal("a\r\nb\rc"), "a\nb\nc");
    std::fs::write(root.join("crlf.txt"), "a\r\nb").unwrap();
    assert_eq!(read_text(&root.join("crlf.txt")).unwrap(), "a\nb");
    assert!(read_text(&root.join("none")).is_err());
    assert_eq!(read_universal(&root.join("none")).unwrap(), None);
    std::fs::write(root.join("bad.txt"), [0xff, 0xfe]).unwrap();
    assert!(read_universal(&root.join("bad.txt")).is_err());
    assert_eq!(utc_now().len(), 20);
}

#[test]
fn the_mirror_and_the_polled_lock() {
    use super::{flock_within, mirror_of};
    // no `.git` above it: the root itself
    assert_eq!(
        mirror_of(Path::new("/m/.clones/c")),
        Path::new("/m/.clones/c")
    );
    assert_eq!(mirror_of(Path::new("/m/c")), Path::new("/m/c"));
    assert_eq!(mirror_of(Path::new("/")), Path::new("/"));
    let dir = crate::checks::scratch("repo-lock");
    let at = dir.join("deep/x.lock");
    let held = flock_within(&at, 1.0).unwrap().unwrap();
    // a second open file cannot take it: refused after the timeout, a negative one at once
    assert!(flock_within(&at, 0.05).unwrap().is_none());
    assert!(flock_within(&at, -1.0).unwrap().is_none());
    drop(held);
    assert!(flock_within(&at, f64::NAN).unwrap().is_some());
    assert!(flock_within(&dir.join("x.lock/y/z"), 0.0).is_ok());
    std::fs::write(dir.join("file"), "").unwrap();
    assert!(flock_within(&dir.join("file/x.lock"), 0.0).is_err());
    std::fs::create_dir(dir.join("adir")).unwrap();
    assert!(flock_within(&dir.join("adir"), 0.0).is_err());
}

#[test]
fn a_scratch_record_is_its_own_tree() {
    let root = record("repo-tree");
    let tree = tree_of(&root);
    assert_eq!(tree, root.to_path_buf());
}

#[test]
fn the_mirror_is_the_resolver_s_main_checkout() {
    use super::mirror_of;
    let dir = crate::checks::scratch("repo-mirror");
    let checkout = dir.join("diagram");
    std::fs::create_dir_all(&checkout).unwrap();
    fixtures::held(&checkout, &[]);
    fixtures::git(&checkout, &["commit", "-q", "--allow-empty", "-m", "c"]);
    let checkout = std::fs::canonicalize(&checkout).unwrap();
    // a worktree, its `.git` a file: the mirror is the checkout, not the tree
    fixtures::git(
        &checkout,
        &["worktree", "add", "-q", "--detach", ".worktrees/b1"],
    );
    let tree = checkout.join(".worktrees/b1");
    assert!(tree.join(".git").is_file());
    assert_eq!(mirror_of(&tree), checkout);
    assert_eq!(mirror_of(&tree.join("research")), checkout);
    // and the checkout itself
    assert_eq!(mirror_of(&checkout), checkout);
}

// A file of the map data's folder is read at a commit from before its move and at one after it, by either name. Catches a base that
// reads as empty once the folder has moved, so that every pop-up looks new.
#[test]
fn a_map_data_file_is_read_on_both_sides_of_its_move() {
    let root = made("repo-map-data");
    let before = before_the_move(&root);
    let after = move_map_data(&root);
    let (before, old) = (before.trim(), l7r_text::map_data::other(WELL).unwrap());
    let text = git_show(&root, before, WELL).unwrap();
    assert!(!text.is_empty());
    for (rev, path) in [(before, old.as_str()), (&after, WELL), (&after, &old)] {
        let got = git_show(&root, rev, path);
        assert_eq!(got.as_ref(), Some(&text), "{rev} {path}");
    }
    let asked = [
        format!("{after}:{WELL}"),
        format!("{after}:map-data/none.md"),
        format!("{after}:{PAGE}"),
        format!("{before}:{WELL}"),
    ];
    let read = cat_blobs(&root, &asked);
    assert_eq!((&read[0], &read[3], read[1].as_str()), (&text, &text, ""));
    assert!(read[2].contains("Trade"));
}

// A commit from before the settings' folder moved holds the old name alone, a later one the new, and either is asked by the old.
#[test]
fn a_setting_is_read_from_a_commit_on_either_side_of_its_folder_s_move() {
    let root = record("repo-settings-moved");
    let file = "docs/settings/switches.json";
    fixtures::commit(&root, file, "1\n");
    fixtures::settings_moved(&root);
    fixtures::commit(&root, file, "2\n");
    let at = |rev: &str, path: &str| git_show(&root, rev, path);
    assert_eq!(at("HEAD~1", file).as_deref(), Some("1\n"));
    assert_eq!(at("HEAD", file).as_deref(), Some("2\n"));
    assert_eq!(
        at("HEAD~1", ".settings/switches.json").as_deref(),
        Some("1\n")
    );
    assert_eq!(at("HEAD", "docs/settings/none.json"), None);
    let both = ["HEAD~1", "HEAD"].map(|rev| format!("{rev}:{file}"));
    assert_eq!(cat_blobs(&root, &both), ["1\n", "2\n"]);
}

// Catches many files read by the ids of one listing answered otherwise than a few are by their paths: a missing one, one of another
// commit, one with a space in its name, an object that is no path, and a commit git cannot read.
#[test]
fn many_files_are_read_as_a_few_are() {
    let root = fixtures::repo("repo-many-blobs");
    fixtures::commit(&root, "d/a b.txt", "old\n");
    let was = git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
    fixtures::commit(&root, "d/a b.txt", "new\n");
    let few = [
        "HEAD:d/a b.txt".to_owned(),
        "HEAD:d/none".to_owned(),
        format!("{was}:d/a b.txt"),
        "none:d/a".to_owned(),
        "HEAD^{commit}".to_owned(),
    ];
    let read = cat_blobs(&root, &few);
    assert_eq!(read[..4], ["new\n", "", "old\n", ""]);
    assert!(read[4].contains("tree "), "{}", read[4]);
    let times = crate::blobs::NAMED / few.len() + 1;
    let many =
        |some: &[String]| -> Vec<String> { (0..times).flat_map(|_| some.to_vec()).collect() };
    assert_eq!(cat_blobs(&root, &many(&few)), many(&read));
}
