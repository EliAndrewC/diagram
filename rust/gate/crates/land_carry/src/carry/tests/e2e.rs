// The carry on the real git: where a commit is fetched from another clone, where a hook of the clone's acts, and where an apply's stops
// are foreseen, since for that git writes a merged tree that a scratch index then reads (`foresee`). The repository in memory does none.

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_land_base::testkit::repo;

use super::super::apply::{apply, apply_onto, resolve_kept, Applied};
use super::super::foresee::{beside, rows_of, stopped_index, stops};
use super::claims_rows::{block, met_in, read, row, unmerged, BLOCKS, INDEX};
use super::{carried, cli, commit, has, trees_in, with_line, TASKS_MD};

// 519 T68's hand-in against `staging` at 727bfc8146 (2026-12-24): the row both changed, some that one side alone added, changed or
// dropped, and the blocks they cite, each block's text cut short. `resolved` is what the hand merge left.
macro_rules! side {
    ($file:literal, $side:literal) => {
        include_str!(concat!("../fixtures/519-t68/", $file, ".json.", $side))
    };
}

#[test]
fn two_close_outs_rows_are_merged_as_the_hand_merge_of_them_was() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
    let (_dir, root, sha) = met_in(
        trees_in(repo("claims-rows")),
        [
            (side!("index", "base"), side!("blocks", "base")),
            (side!("index", "ours"), side!("blocks", "ours")),
            (side!("index", "theirs"), side!("blocks", "theirs")),
        ],
    );
    // a builder asks it before the hand-in, and is told of no stop: one file's rule reads the other
    assert_eq!(beside(INDEX), beside(BLOCKS));
    // and a standalone task's file is no feature's, so nothing is read beside it
    assert_eq!(beside("specs/open/standalone-tasks/S8.md"), [""; 0]);
    assert_eq!(
        stops(&root, &sha, &git(&root, &["rev-parse", "HEAD"])),
        Ok(Vec::new())
    );
    assert_eq!(
        apply(&root, &sha, false),
        Ok(Applied::Verified {
            files: 2,
            resolved: vec![
                format!("{INDEX} (each record by its key)"),
                format!("{BLOCKS} (the blocks the merged index cites)"),
            ],
        })
    );
    assert_eq!(read(&root, INDEX), side!("index", "resolved"));
    assert_eq!(read(&root, BLOCKS), side!("blocks", "resolved"));
    assert_eq!(git(&root, &["diff", "--name-only"]), "");
}

#[test]
fn a_row_of_one_days_two_verdicts_stops_both_files_and_is_named() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
    let (_dir, root, sha) = met_in(
        trees_in(repo("claims-rows-stop")),
        [
            (&row("a", ""), &block("a")),
            (&row("b", "  \"verdict\": \"DRIFTED\",\n"), &block("b")),
            (&row("c", "  \"verdict\": \"IN-STEP\",\n"), &block("c")),
        ],
    );
    let why = "both sides checked a claim on one day, with different verdicts: k";
    assert_eq!(
        stops(&root, &sha, &git(&root, &["rev-parse", "HEAD"])),
        Ok(vec![format!("{INDEX} ({why})")])
    );
    assert_eq!(
        apply(&root, &sha, false),
        Ok(Applied::Conflict(vec![
            format!("{BLOCKS} (its rule would resolve it; left with the rest)"),
            format!("{INDEX} ({why})"),
        ]))
    );
    // resolved as far as the rules go, the blocks wait for the index they are read from
    let both = vec![BLOCKS.to_owned(), INDEX.to_owned()];
    assert_eq!(resolve_kept(&root, &sha), Ok((Vec::new(), both)));
    // the index merged by hand, the blocks are then written for it
    std::fs::write(root.join(INDEX), row("c", "")).unwrap();
    git(&root, &["add", "--", INDEX]);
    let done = format!("{BLOCKS} (the blocks the merged index cites)");
    assert_eq!(resolve_kept(&root, &sha), Ok((vec![done], Vec::new())));
    assert_eq!(read(&root, BLOCKS), block("c"));
    assert_eq!(unmerged(&root), "");
}

// 27 asks of 2026-12-24 ended in "git update-index refused the stages": both sides had changed a feature's plan, whose driver says on
// stderr that it leaves the file to git's merge, and that line was read as a stage of the conflict beside it.
#[test]
fn a_merge_drivers_words_are_no_stage_and_a_refused_stage_is_in_gits_words() {
    let (_dir, root, builder) = trees_in(repo("foresee-loud"));
    // it writes down where it ran too: git's files for a driver stand there, and an ask ended at its limit left them in the root
    let at = root.with_file_name("ran-in");
    let loud = format!(
        "ls -a > '{}'; pwd >> '{0}'; echo left to git >&2; true %O %A %B",
        at.display()
    );
    git(&root, &["config", "merge.loud.driver", &loud]);
    let base = [
        (".gitattributes", "loud.txt merge=loud\n"),
        ("loud.txt", "base\n"),
    ];
    commit(&root, "base", &base);
    let first = git(&root, &["rev-parse", "HEAD"]);
    git(&builder, &["checkout", "-q", "--detach", &first]);
    let side = |t: &str| (format!("{t}\n"), format!("fn {t}() {{}}\n"));
    for (tree, t) in [(&root, "theirs"), (&builder, "mine")] {
        let (text, code) = side(t);
        commit(tree, t, &[("loud.txt", &text), ("rust/lib.rs", &code)]);
    }
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    let onto = git(&root, &["rev-parse", "HEAD"]);
    let met = stops(&root, &sha, &onto).unwrap();
    assert_eq!(met.len(), 1, "{met:?}");
    has(&met[0], "rust/lib.rs (");
    let ran = std::fs::read_to_string(&at).unwrap();
    has(&ran, ".merge_file_");
    has(&ran, "/karo-karo-foresee-p");
    let refused = stopped_index(&root, &onto, "no stage\n", &[]).unwrap_err();
    has(
        &refused,
        "git update-index refused: fatal: malformed index info no stage",
    );
    let no_tree = stopped_index(&root, "0000000", "", &[]).unwrap_err();
    has(&no_tree, "git ls-tree said: fatal: ");
}

#[test]
fn another_clones_commit_is_fetched_and_one_out_of_reach_is_refused() {
    let (dir, root, _builder) = trees_in(repo("carry-fetch"));
    let other = dir.join("other");
    git(
        &dir,
        &[
            "clone",
            "-q",
            &root.to_string_lossy(),
            &other.to_string_lossy(),
        ],
    );
    git(&other, &["config", "user.email", "t@t"]);
    git(&other, &["config", "user.name", "t"]);
    commit(
        &other,
        "another clone's",
        &[("rust/other.rs", "fn other() {}\n")],
    );
    let (code, out, err) = carried(&root, &other);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert!(root.join("rust/other.rs").exists());
    // a commit on no branch that HEAD reaches cannot be fetched, and the refusal names it
    git(&other, &["checkout", "-q", "-b", "aside", "HEAD~1"]);
    commit(&other, "aside", &[("rust/aside.rs", "fn aside() {}\n")]);
    let aside = git(&other, &["rev-parse", "HEAD"]);
    git(&other, &["checkout", "-q", "main"]);
    let said = cli(&[other.to_string_lossy().into_owned(), aside], &root);
    assert_eq!(said.code, 2);
    has(&said.stderr, "so it cannot be fetched from there\n");
}

#[test]
fn a_pick_that_cannot_start_or_continue_is_stopped_with_gits_words() {
    // an uncommitted edit of the clone's stands in the pick's way: git refuses to start, and nothing is in progress
    let (_dir, root, builder) = trees_in(repo("carry-in-the-way"));
    commit(&builder, "b", &[("rust/lib.rs", "fn builder() {}\n")]);
    put(&root, "rust/lib.rs", "fn half_done() {}\n");
    let (code, _, err) = carried(&root, &builder);
    assert_eq!(code, 2);
    has(&err, "carry: STOPPED - ");
    has(&err, "git cherry-pick said: error: ");
    assert!(!root.join(".git/CHERRY_PICK_HEAD").exists());
    // the tree's commit hook refuses the continue: the conflicts are resolved and staged, and the pick stands
    let (_dir, root, builder) = trees_in(repo("carry-hook"));
    commit(&builder, "b", &[(TASKS_MD, &with_line("T269"))]);
    commit(&root, "c", &[(TASKS_MD, &with_line("T270"))]);
    std::fs::create_dir_all(root.join(".git/hooks")).unwrap();
    karo_gate_core::write_executable(
        &root.join(".git/hooks/pre-commit"),
        "#!/bin/sh\necho the hook says no >&2\nexit 1\n",
    );
    let (code, _, err) = carried(&root, &builder);
    assert_eq!(code, 2);
    has(&err, "its continue failed: the hook says no");
    has(
        &err,
        "(CHERRY_PICK_HEAD, 1 staged path(s) uncommitted) - finish it: `git -C ",
    );
}

// The work and its base are joined while the tree still stands at the work, whose own attributes may lack a file's merge driver. This
// test catches a join that reads those: it would merge by text a file that the base leaves to its keyed driver, and stage it as clean.
#[test]
fn a_join_reads_the_base_s_attributes_as_a_pick_made_there_does() {
    let (_dir, root, builder) = trees_in(repo("join-attributes"));
    let lines = |first: &str, last: &str| format!("{first}\na\nb\nc\nd\ne\n{last}\n");
    commit(&root, "base", &[("data.txt", &lines("one", "two"))]);
    let first = git(&root, &["rev-parse", "HEAD"]);
    git(&builder, &["checkout", "-q", "--detach", &first]);
    commit(&builder, "work", &[("data.txt", &lines("one", "work"))]);
    let theirs = lines("theirs", "two");
    let own = [
        (".gitattributes", "data.txt merge=keyed\n"),
        ("data.txt", &*theirs),
    ];
    commit(&root, "own", &own);
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    let base = git(&root, &["rev-parse", "HEAD"]);
    let picked = apply(&root, &sha, false);
    // git's merge stopped on the file, and the carry's own rule settled it
    assert!(
        matches!(&picked, Ok(Applied::Verified { resolved, .. }) if resolved.len() == 1),
        "{picked:?}"
    );
    assert_eq!(apply_onto(&builder, &sha, &base, false), picked);
    let text = |tree: &std::path::Path| std::fs::read_to_string(tree.join("data.txt")).unwrap();
    assert_eq!(text(&builder), text(&root));
    assert_eq!(git(&builder, &["rev-parse", "HEAD"]), base);
}

// Would catch a list of many paths read otherwise than one of a few: the whole tree is listed for it, and picked from (S1924).
#[test]
fn the_rows_at_many_paths_are_those_at_a_few() {
    let (_dir, root, _builder) = trees_in(repo("foresee-rows"));
    let files = [
        ("a/one", "1\n"),
        ("a/two", "2\n"),
        ("ab", "3\n"),
        ("é \"b", "4\n"),
    ];
    commit(&root, "base", &files);
    let mut paths = ["a", "é \"b", "gone"].map(str::to_owned).to_vec();
    let few = rows_of(&root, "HEAD", &paths).unwrap();
    assert_eq!(few.matches('\0').count(), 3);
    has(&few, "\té \"b\0");
    paths.extend((0..1000).map(|n| format!("none/{n}")));
    assert_eq!(rows_of(&root, "HEAD", &paths).unwrap(), few);
}
