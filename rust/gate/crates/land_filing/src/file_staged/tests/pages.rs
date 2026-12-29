// The pages tree's commits filed onto `staging` at its page-session queue's end (`l7r-gate land --file-pages`), and the tree synced to
// `staging`'s tip for the next queue. `make file-staged` refuses that tree, so without this door its commits would wait for somebody to
// carry them by hand.

use std::path::PathBuf;

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::super::pages::{file_pages, file_pages_in, synced};
use super::{World, UNSET};
use l7r_gate_land_base::testkit::TASKS;

const PAGE: &str = "research/questions/0001-x.html";

// A hand filing of the pages tree under a running page-session queue is refused, nothing done, since a filing moves the tree's checkout
// under the running session. The runner's mark (`page-queue.running` in the tree's own git directory: its pid and run log) names a live
// process whose argv holds that run log; here this test's own process, its binary standing for the log.
// Asserts PAGES_TREE_FILED_AT_QUEUE_END.running_queue_held.
// Asserts FILING_REPLAYED_NEVER_MERGED.not_under_a_session.
#[test]
fn a_hand_filing_under_a_running_queue_is_refused() {
    let w = World::new("file-pages-running", UNSET);
    let pages = pages_tree(&w);
    page_commit(&pages, "<p>one</p>\n");
    let before = w.rev(STAGING);
    let me = std::process::id();
    let argv = std::fs::read("/proc/self/cmdline").unwrap();
    let log = String::from_utf8_lossy(argv.split(|b| *b == 0).next().unwrap()).into_owned();
    let mark = l7r_text::layout::own_git_dir(&pages).join("page-queue.running");
    std::fs::write(&mark, format!("{me} {log}\n")).unwrap();
    let said = file_pages(&pages);
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert_eq!(
        said.stderr,
        format!("file-staged: refused - nothing done: the pages tree's page-session queue is running (pid {me}, its run log {log}) and a filing would move its checkout under it; its end files the tree itself - make file-pages once the queue has ended (ALL DONE in its run log)\n")
    );
    assert_eq!(w.rev(STAGING), before);
    // another queue's pid named is no pass; the queue's own filing at its end, its pid named, goes through
    let proc = std::path::Path::new("/proc");
    assert_eq!(file_pages_in(&pages, proc, Some("1")).code, 2);
    let said = file_pages_in(&pages, proc, Some(&me.to_string()));
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_ne!(w.rev(STAGING), before);
}

// A mark its runner left when it was killed outright - its run log in no live process's argv - holds nothing.
// Asserts PAGES_TREE_FILED_AT_QUEUE_END.running_queue_held.
#[test]
fn a_mark_left_by_a_killed_runner_holds_nothing() {
    let w = World::new("file-pages-stale", UNSET);
    let pages = pages_tree(&w);
    let made = page_commit(&pages, "<p>one</p>\n");
    let mark = l7r_text::layout::own_git_dir(&pages).join("page-queue.running");
    let gone = pages.join(".git-no-such-run.log");
    std::fs::write(
        &mark,
        format!("{} {}\n", std::process::id(), gone.display()),
    )
    .unwrap();
    let said = file_pages(&pages);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(w.rev(STAGING), made);
}

// The pages role's tree of the fixture's layout: `<main checkout>/.worktrees/pages`, a linked tree detached at `staging`.
pub(super) fn pages_tree(w: &World) -> PathBuf {
    pages_named(w, "pages")
}

fn pages_named(w: &World, role: &str) -> PathBuf {
    put(&w.root, ".git/info/exclude", ".worktrees/\n");
    let pages = w.root.join(".worktrees").join(role);
    git(
        &w.root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &pages.to_string_lossy(),
            STAGING,
        ],
    );
    pages
}

fn page_commit(pages: &std::path::Path, text: &str) -> String {
    put(pages, PAGE, text);
    git(pages, &["add", "-A"]);
    git(pages, &["commit", "-qm", "a page session's commit"]);
    git(pages, &["rev-parse", "HEAD"])
}

// Asserts FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout.
// Asserts PAGES_TREE_FILED_AT_QUEUE_END.queue_files_at_end.
#[test]
fn the_pages_tree_s_commits_are_filed_onto_staging_and_the_tree_stands_at_its_tip() {
    let w = World::new("file-pages", UNSET);
    let pages = pages_tree(&w);
    let made = page_commit(&pages, "<p>one</p>\n");
    // the binary's arm, run by the page-session runner in the tree
    let said = super::super::cli("--file-pages", &pages);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(w.rev(STAGING), made);
    assert!(
        said.stdout.contains(&format!(
            "1 commit(s) of the pages tree filed onto {STAGING}"
        )),
        "{}",
        said.stdout
    );
    assert!(!said.stdout.contains("the clone"), "{}", said.stdout);
    // a hand-in moves staging; the next page commit is replayed onto it, the tree at the tip
    w.hand_in(&[("docs/a.md", "a hand-in\n")]);
    page_commit(&pages, "<p>two</p>\n");
    let said = file_pages(&pages);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("(replayed, 1 commit(s))"),
        "{}",
        said.stdout
    );
    assert_eq!(git(&pages, &["rev-parse", "HEAD"]), w.rev(STAGING));
    assert!(pages.join("docs/a.md").is_file());
}

// Two queues at once, each in a tree of its own: each one's end files its own onto `staging`, the second onto the first's.
// Asserts PAGES_TREE_FILED_AT_QUEUE_END.queue_files_at_end.
#[test]
fn two_queues_trees_are_each_filed_by_their_own_end() {
    let w = World::new("file-pages-two", UNSET);
    let (one, two) = (pages_tree(&w), pages_named(&w, "pages11"));
    page_commit(&one, "<p>one</p>\n");
    put(&two, "research/questions/0002-y.html", "<p>two</p>\n");
    git(&two, &["add", "-A"]);
    git(&two, &["commit", "-qm", "the second queue's page"]);
    for tree in [&one, &two] {
        let said = file_pages(tree);
        assert_eq!(said.code, 0, "{}", said.stderr);
    }
    assert_eq!(git(&two, &["rev-parse", "HEAD"]), w.rev(STAGING));
    assert!(two.join(PAGE).is_file());
}

// Asserts PAGES_TREE_FILED_AT_QUEUE_END.synced_for_next_queue.
#[test]
fn a_queue_that_committed_nothing_still_syncs_the_tree_to_staging_s_tip() {
    let w = World::new("file-pages-sync", UNSET);
    let pages = pages_tree(&w);
    let tip = w.hand_in(&[("docs/a.md", "a hand-in\n")]);
    // a session's uncommitted edit of a file the tip did not change rides along
    put(&pages, "docs/b.md", "tracked\n");
    git(&pages, &["add", "-A"]);
    git(&pages, &["commit", "-qm", "b"]);
    git(
        &w.root,
        &["update-ref", STAGING, &git(&pages, &["rev-parse", "HEAD"])],
    );
    let tip = {
        let _ = tip;
        w.hand_in(&[("docs/a.md", "a second hand-in\n")])
    };
    put(&pages, "docs/b.md", "edited\n");
    let said = file_pages(&pages);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("nothing to file"), "{}", said.stdout);
    assert!(
        said.stdout
            .contains(&format!("the pages tree synced to {STAGING}'s tip")),
        "{}",
        said.stdout
    );
    assert_eq!(git(&pages, &["rev-parse", "HEAD"]), tip);
    assert_eq!(
        std::fs::read_to_string(pages.join("docs/b.md")).unwrap(),
        "edited\n"
    );
    // at the tip already: nothing to file, nothing moved, no sync said
    let again = file_pages(&pages);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert!(!again.stdout.contains("synced"), "{}", again.stdout);
}

// Asserts PAGES_TREE_FILED_AT_QUEUE_END.own_door.
// Asserts FILING_REPLAYED_NEVER_MERGED.filed_by_own_door.
#[test]
fn only_the_pages_tree_files_by_its_door_and_the_hand_door_refuses_it() {
    let w = World::new("file-pages-doors", UNSET);
    let pages = pages_tree(&w);
    page_commit(&pages, "<p>one</p>\n");
    let before = w.rev(STAGING);
    // a builder's tree, or the coordinator's, is not the pages tree: its refusal names the clone, the door it files by, whole - the pages
    // tree's rewrite of the filing's words never reaches it
    for tree in [&w.tool, &w.root] {
        let said = file_pages(tree);
        assert_eq!(said.code, 2, "{}", said.stdout);
        assert_eq!(
            said.stderr,
            format!(
                "file-staged: refused - nothing done: {} is not the pages tree - its queue's end files that tree alone; file the clone by make file-staged\n",
                tree.display()
            )
        );
    }
    // make file-staged in the pages tree names the queue's end, which files it; a running queue's tree is never moved by hand
    for said in [
        super::super::file(&pages, "file it", &[], None),
        super::super::file_committed(&pages, None),
    ] {
        assert_eq!(said.code, 2, "{}", said.stdout);
        assert!(
            said.stderr.contains("is the pages tree: its page-session queue's end files its commits onto staging (477 T88)"),
            "{}",
            said.stderr
        );
    }
    assert_eq!(w.rev(STAGING), before);
    assert_eq!(file_pages(&w.dir.join("nowhere")).code, 1);
}

#[test]
fn a_sync_stopped_by_a_session_s_untracked_file_says_so_and_leaves_the_tree() {
    let w = World::new("file-pages-stopped", UNSET);
    let pages = pages_tree(&w);
    let head = git(&pages, &["rev-parse", "HEAD"]);
    w.hand_in(&[("docs/a.md", "a hand-in\n")]);
    // a session's untracked file where the tip adds one: the checkout stops, and no edit of a tracked file is there to carry
    put(&pages, "docs/a.md", "a session's own\n");
    let said = file_pages(&pages);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains(&format!(
            "the pages tree left at its commit {}, which {STAGING} holds",
            &head[..10]
        )),
        "{}",
        said.stdout
    );
    assert_eq!(git(&pages, &["rev-parse", "HEAD"]), head);
    assert_eq!(
        std::fs::read_to_string(pages.join("docs/a.md")).unwrap(),
        "a session's own\n"
    );
}

#[test]
fn a_tree_with_no_staging_branch_is_not_synced() {
    let w = World::new("file-pages-no-staging", UNSET);
    let pages = pages_tree(&w);
    git(&w.root, &["update-ref", "-d", STAGING]);
    assert_eq!(synced(&pages), Ok(String::new()));
}

// Asserts PAGES_TREE_FILED_AT_QUEUE_END.synced_for_next_queue.
#[test]
fn a_filing_its_merge_stops_is_not_synced() {
    let w = World::new("file-pages-merge-stops", UNSET);
    let pages = pages_tree(&w);
    put(&pages, "docs/c.md", "the page session's line\n");
    git(&pages, &["add", "-A"]);
    git(&pages, &["commit", "-qm", "a page session's commit"]);
    let head = git(&pages, &["rev-parse", "HEAD"]);
    let tip = w.hand_in(&[("docs/c.md", "a hand-in's line\n")]);
    let said = file_pages(&pages);
    assert_ne!(said.code, 0, "{}", said.stdout);
    assert!(!said.stdout.contains("synced"), "{}", said.stdout);
    assert_eq!(w.rev(STAGING), tip);
    assert_eq!(git(&pages, &["rev-parse", "HEAD"]), head);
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

// A queue's end after a criss-cross, each side having merged the same two commits: the replay leaves the pages tree's merge out, so
// tasks.md stays as `staging` has it. A checks brief that `staging` holds as a stub and the session appended to takes the session's text.
// Asserts FILING_REPLAYED_NEVER_MERGED.own_commits_replayed.
#[test]
fn a_criss_cross_merge_and_a_checks_brief_the_session_appended_to_file_by_the_rules() {
    let w = World::new("file-pages-crossed", UNSET);
    let at = |extra: &str| TASKS.replace("- [ ] T9 nine\n", &format!("- [ ] T9 nine\n{extra}"));
    let r = w.hand_in(&[(TASKS_MD, &at("- [ ] T19 r\n"))]);
    let pages = pages_tree(&w);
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
        &pages,
        &c,
        &e,
        &[(TASKS_MD, &settled)],
        "the pages tree's merge",
    );
    let appended = format!("{STUB}- translation-check:0018 - FAITHFUL 1\nSTILL OWED: none\n");
    commit_on(&pages, &own, &[(BRIEF, &appended)], "C8's checks");
    let said = file_pages(&pages);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert_eq!(git(&pages, &["rev-parse", "HEAD"]), w.rev(STAGING));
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

// A filing the rules cannot finish names the pages tree's own door to run again once it is merged by hand: `make file-staged` refuses that
// tree.
// Asserts PAGES_TREE_FILED_AT_QUEUE_END.own_door.
// Asserts FILING_REPLAYED_NEVER_MERGED.filed_by_own_door.
#[test]
fn a_stopped_filing_names_make_file_pages() {
    let w = World::new("file-pages-stop-door", UNSET);
    let pages = pages_tree(&w);
    commit_on(
        &pages,
        "HEAD",
        &[("a.rs", "fn one() {}\n")],
        "a page session's code",
    );
    w.hand_in(&[("a.rs", "fn two() {}\n")]);
    let said = file_pages(&pages);
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(
        said.stderr.contains("merge it by hand in the pages tree"),
        "{}",
        said.stderr
    );
    assert!(
        said.stderr.contains(
            "then make file-pages (staging takes that merge with its own tip first, 477 T433)"
        ),
        "{}",
        said.stderr
    );
    assert!(!said.stderr.contains("make file-staged"), "{}", said.stderr);
}

// Every other reply `filing` can give from the pages door names `make file-pages` too, never `make file-staged`, which refuses that tree: a
// directory held back, a swap lost past the bound and a commit made in the tree under the filing.
// Asserts PAGES_TREE_FILED_AT_QUEUE_END.own_door.
// Asserts FILING_REPLAYED_NEVER_MERGED.filed_by_own_door.
#[test]
fn no_pages_tree_reply_names_make_file_staged() {
    let proc = std::path::Path::new("/proc");
    let names_its_own_door = |said: &l7r_gate_core::Reply, what: &str| {
        let text = format!("{}{}", said.stdout, said.stderr);
        assert!(text.contains(what), "{text}");
        assert!(text.contains("make file-pages"), "{text}");
        assert!(!text.contains("make file-staged"), "{text}");
    };
    // a draft spec a page session committed: held back, the tree keeping it
    let w = World::new("file-pages-held-door", UNSET);
    let pages = pages_tree(&w);
    commit_on(
        &pages,
        "HEAD",
        &[(
            "specs/open/features/467-a/spec.md",
            "# Feature\n\n**Status**: Draft\n**Affects**: tooling\n",
        )],
        "a page session's draft",
    );
    let said = file_pages(&pages);
    assert_eq!(said.code, 0, "{}", said.stderr);
    names_its_own_door(&said, "held back");
    // every swap lost to a hand-in: the tree's commit left unfiled
    let w = World::new("file-pages-lost-door", UNSET);
    let pages = pages_tree(&w);
    page_commit(&pages, "<p>one</p>\n");
    let (tool, k) = (w.tool.clone(), std::cell::Cell::new(0));
    let always = || {
        k.set(k.get() + 1);
        super::hand_in_at(&tool, &[(&format!("rust/n{}.rs", k.get()), "fn n() {}\n")]);
    };
    let said = super::super::pages::file_pages_at(&pages, proc, None, Some(&always));
    assert_eq!(said.code, 1, "{}", said.stdout);
    names_its_own_door(&said, "times running");
    // a commit made in the tree while the filing ran: left there
    let w = World::new("file-pages-under-door", UNSET);
    let pages = pages_tree(&w);
    page_commit(&pages, "<p>one</p>\n");
    let tree = pages.clone();
    let writer = move || {
        put(&tree, "docs/late.md", "a late session's line\n");
        git(&tree, &["add", "-A"]);
        git(&tree, &["commit", "-qm", "a commit under the filing"]);
    };
    let said = super::super::pages::file_pages_at(&pages, proc, None, Some(&writer));
    assert_eq!(said.code, 0, "{}", said.stderr);
    names_its_own_door(&said, "moved under the filing");
}

// A filing from the pages door whose tree's move to the tip stops on a session's untracked file the tip adds: the tree left at its own
// commit and the move named - to `staging` where nothing was held, to its own merge with the tip where a page session's draft spec was held
// back.
// Asserts FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout.
#[test]
fn a_pages_filing_whose_move_stops_leaves_the_tree_and_names_where_to_go() {
    for (tag, held) in [
        ("file-pages-move-stops", false),
        ("file-pages-held-move-stops", true),
    ] {
        let w = World::new(tag, UNSET);
        let pages = pages_tree(&w);
        let mut files = vec![(PAGE, "<p>one</p>\n")];
        if held {
            files.push((
                "specs/open/features/467-a/spec.md",
                "# Feature\n\n**Status**: Draft\n**Affects**: tooling\n",
            ));
        }
        let head = commit_on(&pages, "HEAD", &files, "a page session's commit");
        w.hand_in(&[("docs/a.md", "a hand-in\n")]);
        put(&pages, "docs/a.md", "a session's own\n");
        let said = file_pages(&pages);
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
        assert_eq!(git(&pages, &["rev-parse", "HEAD"]), head);
    }
}
