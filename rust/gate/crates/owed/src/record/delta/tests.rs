// One computation's shared reads against the narrow git calls that would each answer one question.

use std::os::unix::process::ExitStatusExt as _;
use std::process::{Command, ExitStatus, Output};

use super::Delta;
use crate::record::repo::git;
use crate::record::testkit::{
    commit, edit_everything, held, move_map_data, put, record, PAGE, WELL,
};

mod e2e;

// What `git diff --name-only` prints when it is asked about `specs` alone.
fn narrow(root: &std::path::Path, base: &str, head: Option<&str>, specs: &[&str]) -> String {
    let mut args = vec!["diff", "--name-only", base];
    args.extend(head);
    args.push("--");
    args.extend(specs);
    git(root, &args)
}

#[test]
fn every_family_s_pathspec_lies_under_the_shared_ones() {
    for spec in ["research/questions", "research/sources/010-works-cited"] {
        assert!(Delta::WATCHED.iter().any(|w| super::under(spec, w)));
    }
    assert!(super::under(
        "\"research/questions/\\303\\251.html\"",
        "research/questions"
    ));
    assert!(!super::under(
        "research/questions2/a.html",
        "research/questions"
    ));
    assert!(super::under("research/x", "research/"));
}

#[test]
fn the_shared_diff_prints_what_each_narrow_diff_printed() {
    let root = held("delta-diff");
    edit_everything(&root);
    let base = git(&root, &["rev-parse", "HEAD"]);
    let base = base.trim();
    let mut delta = Delta::new(&root);
    for specs in [
        &["research/questions"][..],
        &crate::record::units::SOURCE_DIRS[..],
        &Delta::WATCHED[..],
    ] {
        assert_eq!(
            delta.changed(base, None, specs).unwrap(),
            narrow(&root, base, None, specs)
        );
    }
    // A page deleted and another added under one pathspec could pair as a rename: the narrow diff runs itself.
    git(&root, &["checkout", base, "--", PAGE]);
    std::fs::rename(
        root.join(PAGE),
        root.join("research/questions/0099-moved.html"),
    )
    .unwrap();
    git(&root, &["add", "-A"]);
    let mut delta = Delta::new(&root);
    let pages = ["research/questions"];
    assert_eq!(
        delta.changed(base, None, &pages).unwrap(),
        narrow(&root, base, None, &pages)
    );
    assert!(!delta
        .changed(base, None, &pages)
        .unwrap()
        .contains("0094-trade.html\n"));
    let head = commit(&root, "moved");
    assert_eq!(
        delta.changed(base, Some(&head), &pages).unwrap(),
        narrow(&root, base, Some(&head), &pages)
    );
}

#[test]
fn the_revisions_the_listing_and_the_blobs_are_read_once() {
    let root = held("delta-revs");
    let head = git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
    let mut delta = Delta::new(&root);
    assert_eq!(delta.merge_base(), head);
    assert_eq!(delta.translation_base(), head);
    assert!(delta.git_dir().ends_with(".git"));
    git(&root, &["update-ref", "-d", "refs/remotes/origin/main"]);
    let mut delta = Delta::new(&root);
    assert_eq!(delta.merge_base(), head);
    assert_eq!(delta.translation_base(), "");
    let names = vec![PAGE.to_owned(), "research/questions/none.html".to_owned()];
    let texts = delta.texts(&head, &names);
    assert!(texts[0].contains("Trade"));
    assert_eq!(texts[1], "");
    put(&root, PAGE, "changed after the read\n");
    assert!(delta.texts(&head, &names[..1])[0].contains("Trade"));
    let listing = delta.listing(&head, &["research/questions"]);
    assert!(listing.contains(PAGE) && !listing.contains("modals"));
    put(&root, "research/questions/new.html", "x\n");
    assert_eq!(
        delta.others(&["research/questions"]),
        "research/questions/new.html\n"
    );
}

#[test]
fn a_one_page_delta_asks_git_for_that_page_alone() {
    // Only the edited page is asked of git: an unchanged page reads the same in the working tree, and asking git for every page at the base
    // would slow each computation.
    let root = held("delta-one-page");
    let text = std::fs::read_to_string(root.join(PAGE)).unwrap();
    put(
        &root,
        PAGE,
        &text.replace("A short way apart.", "A long way apart."),
    );
    let mut delta = Delta::new(&root);
    let families = crate::record::owed::FAMILIES;
    let owed = crate::record::owed::units_in(&mut delta, None, None, &families, "").unwrap();
    let slugs: Vec<&str> = owed.iter().map(|u| u.slug.as_str()).collect();
    assert!(!slugs.is_empty(), "{slugs:?}");
    assert_eq!(delta.blobs_asked(), 1, "{slugs:?}");
}

#[test]
fn a_file_read_from_the_tree_is_the_blob_git_would_give() {
    // Every state a page can be in against the base, each file's text equal to what `cat-file` reads of it.
    let root = held("delta-same-bytes");
    put(&root, "research/questions/0095-crlf.html", "a\r\nb\r\n");
    put(&root, "research/questions/0096-sparse.html", "kept\n");
    put(&root, "research/questions/0097-staged.html", "staged\n");
    put(&root, "research/questions/0098-gone.html", "gone\n");
    put(&root, "research/questions/0099-linked.html", "target\n");
    put(&root, "research/questions/0101-assumed.html", "assumed\n");
    let base = commit(&root, "states");
    let text = std::fs::read_to_string(root.join(PAGE)).unwrap();
    put(
        &root,
        PAGE,
        &text.replace("A short way apart.", "A long way apart."),
    );
    put(
        &root,
        "research/questions/0097-staged.html",
        "staged again\n",
    );
    git(&root, &["add", "research/questions/0097-staged.html"]);
    put(&root, "research/questions/0097-staged.html", "staged\n");
    std::fs::remove_file(root.join("research/questions/0098-gone.html")).unwrap();
    git(
        &root,
        &[
            "update-index",
            "--skip-worktree",
            "research/questions/0096-sparse.html",
        ],
    );
    std::fs::remove_file(root.join("research/questions/0096-sparse.html")).unwrap();
    let link = root.join("research/questions/0099-linked.html");
    std::fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink("0094-trade.html", &link).unwrap();
    git(
        &root,
        &[
            "update-index",
            "--assume-unchanged",
            "research/questions/0099-linked.html",
        ],
    );
    put(&root, "research/questions/0100-new.html", "untracked\n");
    // A file git is told not to compare, edited: its diff is silent, and its blob is still the base's.
    git(
        &root,
        &[
            "update-index",
            "--assume-unchanged",
            "research/questions/0101-assumed.html",
        ],
    );
    put(&root, "research/questions/0101-assumed.html", "edited\n");
    let mut delta = Delta::new(&root);
    let mut names: Vec<String> = delta
        .listing(&base, &["research/questions"])
        .lines()
        .map(str::to_owned)
        .collect();
    names.push("research/questions/0100-new.html".to_owned());
    let objects: Vec<String> = names.iter().map(|n| format!("{base}:{n}")).collect();
    assert_eq!(
        delta.texts(&base, &names),
        crate::record::repo::cat_blobs(&root, &objects)
    );
    // The edited page, the gone one, the skip-worktree one, the link, the carriage return, the untracked one and the assumed-unchanged one
    // went to git.
    assert_eq!(delta.blobs_asked(), 7, "{names:?}");
}

#[test]
fn a_diff_git_cannot_run_is_refused_not_read_as_nothing_changed() {
    // Were a failed `git diff` read as an empty delta, the pop-ups that cite a reworded page would go unowed. It refuses with git's error, and
    // does not owe everything instead.
    let root = held("delta-diff-refused");
    let text = std::fs::read_to_string(root.join(PAGE)).unwrap();
    put(
        &root,
        PAGE,
        &text.replace("A short way apart.", "A long way apart."),
    );
    let families = crate::record::owed::FAMILIES;
    let whole =
        crate::record::owed::units_in(&mut Delta::new(&root), None, None, &families, "").unwrap();
    assert!(whole.iter().any(|u| u.slug.starts_with("modal-")));
    // git's own words for a corrupt index (`e2e.rs` corrupts a real one)
    let corrupt = |cmd: &Command, _: &str| {
        cmd.get_args().any(|a| a == "diff").then(|| Output {
            status: ExitStatus::from_raw(128 << 8),
            stdout: Vec::new(),
            stderr: b"fatal: index file corrupt\n".to_vec(),
        })
    };
    let before = l7r_os::spawn::answering(Some(std::rc::Rc::new(corrupt)));
    let repair = format!(
        "; repair the index, e.g. git -C {} reset -q",
        root.display()
    );
    let refused = crate::record::owed::units_in(&mut Delta::new(&root), None, None, &families, "")
        .unwrap_err();
    l7r_os::spawn::answering(before);
    let said = refused.starts_with("cannot tell what changed: git diff failed: ")
        && refused.contains("index")
        && refused.ends_with(&repair);
    assert!(said, "{refused}");
}

#[test]
fn a_tree_with_no_repository_has_nothing_changed() {
    // No repository at all is nothing to judge; only a repository whose diff fails is refused.
    let dir = crate::checks::scratch("delta-no-repo");
    std::fs::create_dir_all(dir.join("research/questions")).unwrap();
    assert_eq!(
        Delta::new(&dir).changed("HEAD", None, &["research/questions"]),
        Ok(String::new())
    );
}

// At a hand-in every reader of the base takes the one it names, so `record-owed` judges the work applied on it and not another task's staged
// batch below it.
#[test]
fn at_a_hand_in_the_record_owed_is_read_from_the_base_it_names() {
    let root = held("delta-hand-in");
    edit_everything(&root);
    let base = commit(&root, "another task's staged batch");
    put(&root, "scripts/work.sh", "true\n");
    let owed = || {
        let all = ["--root".to_owned(), root.to_string_lossy().into_owned()];
        crate::record::owed::cli_in(&all, &l7r_text::env::Rooted::with(".", &[])).stdout
    };
    assert!(owed().contains("unit(s) owed"));
    let at = |f: &dyn Fn() -> String| l7r_gate_core::delta_base::with(&base, f);
    assert_eq!(at(&owed), "record-owed: no record check is owed\n");
    assert_eq!(at(&|| crate::record::owed::merge_base(&root)), base);
    assert_eq!(at(&|| Delta::new(&root).merge_base()), base);
}

// Every path that differs is named, a renamed page's old path with its new one, where a diff that pairs renames names the new one alone.
// What was read once is not asked for again.
#[test]
fn the_touched_paths_hold_a_rename_s_two_sides() {
    let root = held("delta-touched");
    let base = git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
    let to = "research/questions/9990-trade.html";
    git(&root, &["mv", PAGE, to]);
    let mut delta = Delta::new(&root);
    let mut both = [PAGE.to_owned(), to.to_owned()];
    both.sort();
    let pages = ["research/questions"];
    assert_eq!(delta.touched(&base, &pages).unwrap(), both);
    assert_eq!(
        delta.changed(&base, None, &pages).unwrap(),
        format!("{to}\n")
    );
    assert!(delta.touched(&base, &["rust/gate/"]).unwrap().is_empty());
    let first = delta.texts(&base, &[PAGE.to_owned()]);
    let asked = delta.blobs_asked();
    assert_eq!(delta.texts(&base, &[PAGE.to_owned()]), first);
    assert_eq!(delta.blobs_asked(), asked);
    // let go of, it is read again, the same
    delta.forget(&base);
    assert_eq!(delta.texts(&base, &[PAGE.to_owned()]), first);
    assert!(delta.blobs_asked() > asked);
}

#[test]
fn a_listing_after_an_edit_reads_the_tree_again_and_the_base_no_more() {
    // `make apply-edits` lists what is owed before its blocks and after them on one `Delta`. A read of the working tree kept past the
    // blocks would settle a unit at words that no longer stand; a base read again would double the run.
    use crate::record::owed::{units_in, FAMILIES};
    let list = |delta: &mut Delta| {
        let before = l7r_os::testkit::git::asked();
        let rows: Vec<(String, String)> = units_in(delta, None, None, &FAMILIES, "")
            .unwrap()
            .into_iter()
            .map(|u| (u.slug, u.fingerprint))
            .collect();
        (rows, l7r_os::testkit::git::asked() - before)
    };
    let root = held("delta-edited");
    let mut delta = Delta::new(&root);
    let (clean, _) = list(&mut delta);
    // a page, a note, a write-up and a pop-up edited, and files git does not track yet
    edit_everything(&root);
    put(
        &root,
        "research/questions/0096-new.html",
        "<h2>New</h2>\n<p>New words.</p>\n",
    );
    delta.edited();
    let (kept, second) = list(&mut delta);
    let (fresh, whole) = list(&mut Delta::new(&root));
    assert_eq!(kept, fresh);
    assert_ne!(kept, clean);
    assert!(second < whole, "{second} against {whole}");
}

#[test]
fn a_revision_s_words_are_read_once_and_another_s_apart() {
    // The words of one revision handed for another would leave a changed block owing nothing.
    let mut delta = Delta::new(std::path::Path::new("none"));
    let mut read = Vec::new();
    for rev in ["a", "a", "b"] {
        let _ = delta.index_at(rev, |_| {
            read.push(rev);
            crate::record::units::Index::default()
        });
    }
    assert_eq!(read, ["a", "b"]);
}

// The map data's folder moved between the base and now: a file the move alone touched owes nothing, and one edited, added or deleted is
// told once, by the name the code uses, whether it is committed or not. Catches a listing that comes back empty at the old path, and
// a move that reads as every file deleted and added.
#[test]
fn over_the_map_data_s_move_each_file_is_told_once_by_its_old_name() {
    let root = record("delta-moved");
    let base = git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
    let listed = Delta::new(&root).listing(&base, &Delta::LISTED);
    let after = move_map_data(&root);
    let mut delta = Delta::new(&root);
    assert_eq!(delta.changed(&base, None, &Delta::WATCHED).unwrap(), "");
    assert_eq!(delta.moved(&base, Some(&after)).unwrap().len(), 0);
    assert_eq!(delta.listing(&after, &Delta::LISTED), listed);
    let at = |name: &str| format!("l7r/diagram/interactive/assets/modals/hamlet/{name}.md");
    let new = |name: &str| at(name).replace("l7r/diagram", "map-data");
    put(&root, &new("well"), "About: altered.\n");
    std::fs::remove_file(root.join(new("notice-board"))).unwrap();
    put(&root, &new("untracked"), "About: new.\n");
    let mut delta = Delta::new(&root);
    let hold = |names: &str| {
        let mut names: Vec<String> = names.lines().map(str::to_owned).collect();
        names.sort();
        names
    };
    let two = [at("notice-board"), at("well")];
    assert_eq!(
        hold(&delta.changed(&base, None, &Delta::WATCHED).unwrap()),
        two
    );
    assert_eq!(
        hold(&delta.changed(&after, None, &Delta::WATCHED).unwrap()),
        two
    );
    assert_eq!(delta.others(&Delta::WATCHED), at("untracked") + "\n");
    let read = delta.texts(&base, &[WELL.to_owned()]);
    assert!(!read[0].is_empty() && !read[0].contains("altered"));
    // committed, with a file added: an addition and a deletion could pair as a rename, so the narrow diff runs itself
    let last = commit(&root, "edited");
    let told = Delta::new(&root).changed(&base, Some(&last), &Delta::WATCHED);
    assert_eq!(
        hold(&told.unwrap()),
        [at("notice-board"), at("untracked"), at("well")]
    );
    let back = Delta::new(&root).changed(&last, Some(&base), &Delta::WATCHED);
    assert_eq!(
        hold(&back.unwrap()),
        [at("notice-board"), at("untracked"), at("well")]
    );
    // a file git is told not to compare is found at its new place
    git(&root, &["update-index", "--assume-unchanged", &new("well")]);
    assert!(Delta::new(&root).moved(&last, None).unwrap().contains(WELL));
}
