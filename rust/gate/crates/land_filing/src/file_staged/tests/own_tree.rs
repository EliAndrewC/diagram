// A tree that the project files by a command of its own (`karo-gate land --file-own`), its commits filed onto `staging` and the tree synced to
// the tip for its next session. The project here is a stand-in with shelf trees, `.worktrees/shelf` and `.worktrees/shelf11`, filed by its
// `make file-shelf`.

use std::path::PathBuf;

use karo_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::super::own_tree::{file_own, file_own_at, synced};
use super::{World, UNSET};
use karo_gate_land_base::testkit::TASKS;

const OWN: &str = "docs/shelf/0001-x.html";

// The answer of the stand-in's `own-tree` for a shelf tree, and nothing for any other; held where `.git/held` stands.
const ANSWERS: &str = r#"case $PWD in */.worktrees/shelf*) ;; *) exit 0 ;; esac
held=; [ ! -e "${0%/*}/held" ] || held=', "held": "the shelf is being filled"'
printf '{"name": "the shelf tree", "command": "make file-shelf", "by_hand": "%s is filed by make file-shelf"%s}' "$PWD" "$held"
"#;

// The first shelf tree of the fixture's layout, a linked tree detached at `staging`.
pub(super) fn shelf_tree(w: &World) -> PathBuf {
    shelf_named(w, "shelf")
}

// The project's program `own-tree` is `script`. Its list stands in the checkout alone, as for a tree from before the line.
fn lists(w: &World, script: &str) {
    let at = w.root.join(".git/own.sh");
    std::fs::write(&at, script).unwrap();
    let line = format!("own-tree = \"sh {}\"\n", at.display());
    put(&w.root, ".settings/project/landing.toml", &line);
}

fn shelf_named(w: &World, role: &str) -> PathBuf {
    let unseen = ".worktrees/\n.settings/project/landing.toml\n";
    put(&w.root, ".git/info/exclude", unseen);
    lists(w, ANSWERS);
    let shelf = w.root.join(".worktrees").join(role);
    git(
        &w.root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &shelf.to_string_lossy(),
            STAGING,
        ],
    );
    shelf
}

fn own_commit(shelf: &std::path::Path, text: &str) -> String {
    put(shelf, OWN, text);
    git(shelf, &["add", "-A"]);
    git(shelf, &["commit", "-qm", "a session's commit"]);
    git(shelf, &["rev-parse", "HEAD"])
}

// Asserts FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout.
// Asserts OWNS_TREE_FILED_AT_QUEUE_END.queue_files_at_end.
#[test]
fn the_shelf_tree_s_commits_are_filed_onto_staging_and_the_tree_stands_at_its_tip() {
    let w = World::new("file-own", UNSET);
    let shelf = shelf_tree(&w);
    let made = own_commit(&shelf, "<p>one</p>\n");
    // the binary's arm, run by the page-session runner in the tree
    let said = super::super::cli("--file-own", &shelf);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(w.rev(STAGING), made);
    assert!(
        said.stdout.contains(&format!(
            "1 commit(s) of the shelf tree filed onto {STAGING}"
        )),
        "{}",
        said.stdout
    );
    assert!(!said.stdout.contains("the clone"), "{}", said.stdout);
    // a hand-in moves staging; the next page commit is replayed onto it, the tree at the tip
    w.hand_in(&[("docs/a.md", "a hand-in\n")]);
    own_commit(&shelf, "<p>two</p>\n");
    let said = file_own(&shelf);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("(replayed, 1 commit(s))"),
        "{}",
        said.stdout
    );
    assert_eq!(git(&shelf, &["rev-parse", "HEAD"]), w.rev(STAGING));
    assert!(shelf.join("docs/a.md").is_file());
}

// Two queues at once, each in a tree of its own: each one's end files its own onto `staging`, the second onto the first's.
// Asserts OWNS_TREE_FILED_AT_QUEUE_END.queue_files_at_end.
// Asserts FILING_REPLAYED_NEVER_MERGED.filed_by_own_door.
#[test]
fn two_queues_trees_are_each_filed_by_their_own_end() {
    let w = World::new("file-own-two", UNSET);
    let (one, two) = (shelf_tree(&w), shelf_named(&w, "shelf11"));
    own_commit(&one, "<p>one</p>\n");
    put(&two, "docs/shelf/0002-y.html", "<p>two</p>\n");
    git(&two, &["add", "-A"]);
    git(&two, &["commit", "-qm", "the second queue's page"]);
    for tree in [&one, &two] {
        let said = file_own(tree);
        assert_eq!(said.code, 0, "{}", said.stderr);
    }
    assert_eq!(git(&two, &["rev-parse", "HEAD"]), w.rev(STAGING));
    assert!(two.join(OWN).is_file());
}

// Asserts OWNS_TREE_FILED_AT_QUEUE_END.synced_for_next_queue.
// Asserts FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout.
#[test]
fn a_queue_that_committed_nothing_still_syncs_the_tree_to_staging_s_tip() {
    let w = World::new("file-own-sync", UNSET);
    let shelf = shelf_tree(&w);
    let tip = w.hand_in(&[("docs/a.md", "a hand-in\n")]);
    // a session's uncommitted edit of a file the tip did not change rides along
    put(&shelf, "docs/b.md", "tracked\n");
    git(&shelf, &["add", "-A"]);
    git(&shelf, &["commit", "-qm", "b"]);
    git(
        &w.root,
        &["update-ref", STAGING, &git(&shelf, &["rev-parse", "HEAD"])],
    );
    let tip = {
        let _ = tip;
        w.hand_in(&[("docs/a.md", "a second hand-in\n")])
    };
    put(&shelf, "docs/b.md", "edited\n");
    let said = file_own(&shelf);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("nothing to file"), "{}", said.stdout);
    assert!(
        said.stdout
            .contains(&format!("the shelf tree synced to {STAGING}'s tip")),
        "{}",
        said.stdout
    );
    assert_eq!(git(&shelf, &["rev-parse", "HEAD"]), tip);
    assert_eq!(
        std::fs::read_to_string(shelf.join("docs/b.md")).unwrap(),
        "edited\n"
    );
    // at the tip already: nothing to file, nothing moved, no sync said
    let again = file_own(&shelf);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert!(!again.stdout.contains("synced"), "{}", again.stdout);
}

// Asserts OWNS_TREE_FILED_AT_QUEUE_END.own_door.
// Asserts FILING_REPLAYED_NEVER_MERGED.filed_by_own_door.
#[test]
fn only_the_shelf_tree_files_by_its_door_and_the_hand_door_refuses_it() {
    let w = World::new("file-own-doors", UNSET);
    let shelf = shelf_tree(&w);
    own_commit(&shelf, "<p>one</p>\n");
    let before = w.rev(STAGING);
    // a builder's tree, or the coordinator's, is not the shelf tree: its refusal names the clone, the door it files by, whole - the pages
    // tree's rewrite of the filing's words never reaches it
    for tree in [&w.tool, &w.root] {
        let said = file_own(tree);
        assert_eq!(said.code, 2, "{}", said.stdout);
        assert_eq!(
            said.stderr,
            format!(
                "file-staged: refused - nothing done: {} is no tree that the project files by a command of its own - file the clone by make file-staged\n",
                tree.display()
            )
        );
    }
    // make file-staged in the shelf tree names the queue's end, which files it; a running queue's tree is never moved by hand
    for said in [
        super::super::file(&shelf, "file it", &[], None),
        super::super::file_committed(&shelf, None),
    ] {
        assert_eq!(said.code, 2, "{}", said.stdout);
        assert!(
            said.stderr
                .contains("/.worktrees/shelf is filed by make file-shelf"),
            "{}",
            said.stderr
        );
    }
    assert_eq!(w.rev(STAGING), before);
    assert_eq!(file_own(&w.dir.join("nowhere")).code, 1);
}

// Asserts FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout.
#[test]
fn a_sync_stopped_by_a_session_s_untracked_file_says_so_and_leaves_the_tree() {
    let w = World::new("file-own-stopped", UNSET);
    let shelf = shelf_tree(&w);
    let head = git(&shelf, &["rev-parse", "HEAD"]);
    w.hand_in(&[("docs/a.md", "a hand-in\n")]);
    // a session's untracked file where the tip adds one: the checkout stops, and no edit of a tracked file is there to carry
    put(&shelf, "docs/a.md", "a session's own\n");
    let said = file_own(&shelf);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains(&format!(
            "the shelf tree left at its commit {}, which {STAGING} holds",
            &head[..10]
        )),
        "{}",
        said.stdout
    );
    assert_eq!(git(&shelf, &["rev-parse", "HEAD"]), head);
    assert_eq!(
        std::fs::read_to_string(shelf.join("docs/a.md")).unwrap(),
        "a session's own\n"
    );
}

// Asserts FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout.
#[test]
fn a_tree_with_no_staging_branch_is_not_synced() {
    let w = World::new("file-own-no-staging", UNSET);
    let shelf = shelf_tree(&w);
    git(&w.root, &["update-ref", "-d", STAGING]);
    assert_eq!(synced(&shelf), Ok(String::new()));
}

// Asserts OWNS_TREE_FILED_AT_QUEUE_END.synced_for_next_queue.
// Asserts FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout.
#[test]
fn a_filing_its_merge_stops_is_not_synced() {
    let w = World::new("file-own-merge-stops", UNSET);
    let shelf = shelf_tree(&w);
    put(&shelf, "docs/c.md", "the session's line\n");
    git(&shelf, &["add", "-A"]);
    git(&shelf, &["commit", "-qm", "a session's commit"]);
    let head = git(&shelf, &["rev-parse", "HEAD"]);
    let tip = w.hand_in(&[("docs/c.md", "a hand-in's line\n")]);
    let said = file_own(&shelf);
    assert_ne!(said.code, 0, "{}", said.stdout);
    assert!(!said.stdout.contains("synced"), "{}", said.stdout);
    assert_eq!(w.rev(STAGING), tip);
    assert_eq!(git(&shelf, &["rev-parse", "HEAD"]), head);
}

const TASKS_MD: &str = "specs/open/features/451-x/tasks.md";
const BRIEF: &str = "specs/open/features/451-x/briefs/c8-checks.md";
const STUB: &str = "# C8 checks: session C8 appends one line per check below.\n";

// `files` committed in `tree` on `from`, as `msg`: its sha.
pub(super) fn commit_on(
    tree: &std::path::Path,
    from: &str,
    files: &[(&str, &str)],
    msg: &str,
) -> String {
    git(tree, &["checkout", "-q", "--detach", from]);
    for (rel, text) in files {
        put(tree, rel, text);
    }
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-qm", msg]);
    git(tree, &["rev-parse", "HEAD"])
}

// `theirs` merged onto `ours` in `tree`, its conflict settled by hand to `files`, as `msg`: its sha.
pub(super) fn merged_on(
    tree: &std::path::Path,
    ours: &str,
    theirs: &str,
    files: &[(&str, &str)],
    msg: &str,
) -> String {
    git(tree, &["checkout", "-q", "--detach", ours]);
    // the merge conflicts: its rc is the hand's, never asserted
    let _ = crate::held::asked(tree, &["merge", "-q", "--no-commit", "--no-ff", theirs]);
    for (rel, text) in files {
        put(tree, rel, text);
    }
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-qm", msg]);
    git(tree, &["rev-parse", "HEAD"])
}

// A queue's end after a criss-cross, each side having merged the same two commits: the replay leaves the shelf tree's merge out, so
// tasks.md stays as `staging` has it. A checks brief that `staging` holds as a stub and the session appended to takes the session's text.
// Asserts FILING_REPLAYED_NEVER_MERGED.own_commits_replayed.
#[test]
fn a_criss_cross_merge_and_a_checks_brief_the_session_appended_to_file_by_the_rules() {
    let w = World::new("file-own-crossed", UNSET);
    let at = |extra: &str| TASKS.replace("- [ ] T9 nine\n", &format!("- [ ] T9 nine\n{extra}"));
    let r = w.hand_in(&[(TASKS_MD, &at("- [ ] T19 r\n"))]);
    let shelf = shelf_tree(&w);
    // two commits on r, each merged by both sides: the tick of T19 on one, two tasks filed under it on the other
    let c = commit_on(&w.tool, &r, &[(TASKS_MD, TASKS)], "T19 ticked");
    let e = commit_on(
        &w.tool,
        &r,
        &[(TASKS_MD, &at("- [ ] T19 r\n- [ ] T21 e\n- [ ] T22 f\n"))],
        "T21, T22 filed",
    );
    let settled = at("- [ ] T22 f\n");
    let staged = merged_on(&w.tool, &c, &e, &[(TASKS_MD, &settled)], "staging's merge");
    let tip = commit_on(
        &w.tool,
        &staged,
        &[(TASKS_MD, &at("- [ ] T22 f\n- [ ] T23 g\n")), (BRIEF, STUB)],
        "T23 filed, C8's brief",
    );
    git(&w.root, &["update-ref", STAGING, &tip]);
    let own = merged_on(
        &shelf,
        &c,
        &e,
        &[(TASKS_MD, &settled)],
        "the shelf tree's merge",
    );
    let appended = format!("{STUB}- translation-check:0018 - FAITHFUL 1\nSTILL OWED: none\n");
    commit_on(&shelf, &own, &[(BRIEF, &appended)], "C8's checks");
    let said = file_own(&shelf);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert_eq!(git(&shelf, &["rev-parse", "HEAD"]), w.rev(STAGING));
    let filed = |rel: &str| git(&w.root, &["show", &format!("{STAGING}:{rel}")]) + "\n";
    assert_eq!(filed(TASKS_MD), at("- [ ] T22 f\n- [ ] T23 g\n"));
    assert_eq!(filed(BRIEF), appended);
    assert!(
        said.stdout.contains(&format!(
            "{BRIEF} (the checks brief its session appended to)"
        )),
        "{}",
        said.stdout
    );
}

// A filing the rules cannot finish names the shelf tree's own door to run again once it is merged by hand: `make file-staged` refuses that
// tree.
// Asserts OWNS_TREE_FILED_AT_QUEUE_END.own_door.
// Asserts FILING_REPLAYED_NEVER_MERGED.filed_by_own_door.
#[test]
fn a_stopped_filing_names_make_file_own() {
    let w = World::new("file-own-stop-door", UNSET);
    let shelf = shelf_tree(&w);
    commit_on(
        &shelf,
        "HEAD",
        &[("a.rs", "fn one() {}\n")],
        "a session's code",
    );
    w.hand_in(&[("a.rs", "fn two() {}\n")]);
    let said = file_own(&shelf);
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(
        said.stderr.contains("merge it by hand in the shelf tree"),
        "{}",
        said.stderr
    );
    assert!(
        said.stderr.contains(
            "then make file-shelf (staging takes that merge with its own tip first, 477 T433)"
        ),
        "{}",
        said.stderr
    );
    assert!(!said.stderr.contains("make file-staged"), "{}", said.stderr);
}

// Every other reply `filing` can give from the pages door names `make file-shelf` too, never `make file-staged`, which refuses that tree: a
// directory held back, a swap lost past the bound and a commit made in the tree under the filing.
// Asserts OWNS_TREE_FILED_AT_QUEUE_END.own_door.
// Asserts FILING_REPLAYED_NEVER_MERGED.filed_by_own_door.
#[test]
fn no_shelf_tree_reply_names_make_file_staged() {
    let names_its_own_door = |said: &karo_gate_core::Reply, what: &str| {
        let text = format!("{}{}", said.stdout, said.stderr);
        assert!(text.contains(what), "{text}");
        assert!(text.contains("make file-shelf"), "{text}");
        assert!(!text.contains("make file-staged"), "{text}");
    };
    // a draft spec a session committed: held back, the tree keeping it
    let w = World::new("file-own-held-door", UNSET);
    let shelf = shelf_tree(&w);
    commit_on(
        &shelf,
        "HEAD",
        &[(
            "specs/open/features/467-a/spec.md",
            "# Feature\n\n**Status**: Draft\n**Affects**: tooling\n",
        )],
        "a session's draft",
    );
    let said = file_own(&shelf);
    assert_eq!(said.code, 0, "{}", said.stderr);
    names_its_own_door(&said, "held back");
    // every swap lost to a hand-in: the tree's commit left unfiled
    let w = World::new("file-own-lost-door", UNSET);
    let shelf = shelf_tree(&w);
    own_commit(&shelf, "<p>one</p>\n");
    let (tool, k) = (w.tool.clone(), std::cell::Cell::new(0));
    let always = || {
        k.set(k.get() + 1);
        super::hand_in_at(&tool, &[(&format!("rust/n{}.rs", k.get()), "fn n() {}\n")]);
    };
    let said = file_own_at(&shelf, Some(&always));
    assert_eq!(said.code, 1, "{}", said.stdout);
    names_its_own_door(&said, "times running");
    // a commit made in the tree while the filing ran: left there
    let w = World::new("file-own-under-door", UNSET);
    let shelf = shelf_tree(&w);
    own_commit(&shelf, "<p>one</p>\n");
    let tree = shelf.clone();
    let writer = move || {
        put(&tree, "docs/late.md", "a late session's line\n");
        git(&tree, &["add", "-A"]);
        git(&tree, &["commit", "-qm", "a commit under the filing"]);
    };
    let said = file_own_at(&shelf, Some(&writer));
    assert_eq!(said.code, 0, "{}", said.stderr);
    names_its_own_door(&said, "moved under the filing");
}

// A filing from the pages door whose tree's move to the tip stops on a session's untracked file the tip adds: the tree left at its own
// commit and the move named - to `staging` where nothing was held, to its own merge with the tip where a session's draft spec was held
// back.
// Asserts FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout.
#[test]
fn a_pages_filing_whose_move_stops_leaves_the_tree_and_names_where_to_go() {
    for (tag, held) in [
        ("file-own-move-stops", false),
        ("file-own-held-move-stops", true),
    ] {
        let w = World::new(tag, UNSET);
        let shelf = shelf_tree(&w);
        let mut files = vec![(OWN, "<p>one</p>\n")];
        if held {
            files.push((
                "specs/open/features/467-a/spec.md",
                "# Feature\n\n**Status**: Draft\n**Affects**: tooling\n",
            ));
        }
        let head = commit_on(&shelf, "HEAD", &files, "a session's commit");
        w.hand_in(&[("docs/a.md", "a hand-in\n")]);
        put(&shelf, "docs/a.md", "a session's own\n");
        let said = file_own(&shelf);
        assert_eq!(said.code, 0, "{}", said.stderr);
        let then = if held {
            "checkout --detach "
        } else {
            "checkout --detach refs/heads/staging"
        };
        assert!(
            said.stdout
                .contains(&format!("left at its commit {}", &head[..10]))
                && said.stdout.contains(then),
            "{}",
            said.stdout
        );
        assert_eq!(
            said.stdout.contains("which keeps what was held"),
            held,
            "{}",
            said.stdout
        );
        assert_eq!(git(&shelf, &["rev-parse", "HEAD"]), head);
    }
}

// Would catch a filing that moves the checkout of a tree while its sessions run, or that reads a broken answer of the project's as none.
// Asserts FILING_REPLAYED_NEVER_MERGED.not_under_a_session.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn a_tree_the_project_holds_or_does_not_answer_for_is_not_filed() {
    let w = World::new("file-own-held-now", UNSET);
    let shelf = shelf_tree(&w);
    own_commit(&shelf, "<p>one</p>\n");
    let before = w.rev(STAGING);
    let held = w.root.join(".git/held");
    std::fs::write(&held, "").unwrap();
    let said = file_own(&shelf);
    let why = "file-staged: refused - nothing done: the shelf is being filled\n";
    assert_eq!((said.code, said.stderr.as_str()), (2, why));
    std::fs::remove_file(&held).unwrap();
    for (script, words) in [
        ("echo no such thing >&2; exit 3", "failed: no such thing"),
        ("echo '{}'", "failed: its answer cannot be read: {}"),
        ("echo a tree", "failed: its answer cannot be read: a tree"),
    ] {
        lists(&w, script);
        for said in [
            file_own(&shelf),
            super::super::file(&shelf, "file it", &[], None),
        ] {
            assert_eq!(said.code, 1, "{}", said.stdout);
            assert!(said.stderr.contains(words), "{}", said.stderr);
        }
    }
    // unfinished work stops it as it does the clone
    lists(&w, ANSWERS);
    put(&shelf, "docs/b.md", "begun\n");
    git(&shelf, &["add", "-A"]);
    let said = file_own(&shelf);
    assert_eq!(said.code, 2, "{}", said.stdout);
    let open = "unfinished work in the shelf tree";
    assert!(said.stderr.contains(open), "{}", said.stderr);
    assert_eq!(w.rev(STAGING), before);
}
