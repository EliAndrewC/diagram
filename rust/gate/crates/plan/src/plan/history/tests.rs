// A plan's earlier text, from what a verdict kept or from git.

use super::super::sections::{block_digest, digest};
use super::super::tests::{git, repo};
use super::{answered, counted, git_dirs, keep, recall, History, CHUNK};
use crate::checks::scratch;
use karo_os::testkit::git::sharing;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

mod e2e;

#[test]
fn a_kept_text_is_found_by_its_digest_before_it_is_ever_committed() {
    let root = repo();
    let plan = root.join("plan.md");
    std::fs::write(&plan, "x").unwrap();
    let body = "## A\n\nthe rule\n";
    keep(&plan, &[(block_digest(body), body.to_owned())]);
    let history = History::new(&plan, "HEAD");
    assert_eq!(
        history.block("## A", &block_digest(body)).as_deref(),
        Some(body)
    );
    assert_eq!(history.block("## A", "bad/sha"), None);
    assert_eq!(recall(None, ""), None);
    assert_eq!(history.path(), plan);
}

// Each of `versions` a commit of `rel` on main, the working copy the last.
fn committed(root: &Path, rel: &str, versions: &[String]) {
    for text in versions {
        std::fs::write(root.join(rel), text).unwrap();
        git(root, &["add", "-A"]);
        git(root, &["commit", "-qm", "a version"]);
    }
}

// `work` on a thread of its own, its thread-local stores fresh as another process's are, given this thread's git in memory.
fn on_another<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    let share = sharing();
    let run = move || {
        share();
        work()
    };
    std::thread::spawn(run).join().unwrap()
}

#[test]
fn a_block_and_a_section_are_found_however_far_back() {
    let root = repo();
    let dir = root.join("specs/open/features/1-x");
    std::fs::create_dir_all(&dir).unwrap();
    let plan = dir.join("plan.md");
    let first = "## T01 a\n\nthe first\n";
    // the first version and CHUNK + 3 after it, more than one chunk back, each a commit of plan.md on main, the working copy the last
    let mut versions = vec![first.to_owned()];
    versions.extend((0..=CHUNK + 2).map(|i| format!("## T01 a\n\nversion {i}\n")));
    committed(&root, "specs/open/features/1-x/plan.md", &versions);
    assert_eq!(
        git(&root, &["rev-list", "--count", "HEAD"]),
        (CHUNK + 4).to_string()
    );
    let history = History::new(&plan, "HEAD");
    assert_eq!(
        history.block("## T01 a", &block_digest(first)).as_deref(),
        Some(first)
    );
    assert_eq!(
        history.section("T01", &digest(first.as_bytes())).as_deref(),
        Some(first)
    );
    assert_eq!(history.block("## T01 a", "0"), None);
}

#[test]
fn a_path_not_in_a_repository_knows_nothing_and_a_missing_version_reads_empty() {
    let dir = scratch("no-git");
    std::fs::write(dir.join("plan.md"), "x").unwrap();
    let history = History::new(&dir.join("plan.md"), "HEAD");
    assert_eq!(history.section("T01", "x"), None);
    keep(&dir.join("plan.md"), &[("a".to_owned(), "b".to_owned())]);
    let root = repo();
    std::fs::create_dir_all(root.join("sub")).unwrap();
    std::fs::write(root.join("sub/plan.md"), "## A\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "c"]);
    git(&root, &["rm", "-q", "sub/plan.md"]);
    git(&root, &["commit", "-qm", "gone"]);
    std::fs::create_dir_all(root.join("sub")).unwrap();
    std::fs::write(root.join("sub/plan.md"), "## A\n").unwrap();
    let gone = History::new(&root.join("sub/plan.md"), "HEAD");
    assert_eq!(
        gone.block("## A", &block_digest("## A\n")).as_deref(),
        Some("## A\n")
    );
}

// Every version is fetched and parsed once a thread, however many questions and Histories ask - a landing asks many of each - and each
// answer is the one the newest-first walk gives.
#[test]
fn every_version_is_read_and_parsed_once_however_many_questions_ask() {
    let root = repo();
    let dir = root.join("specs/open/features/1-x");
    std::fs::create_dir_all(&dir).unwrap();
    let plan = dir.join("plan.md");
    let versions: Vec<String> = (0..=CHUNK + 4)
        .map(|i| format!("## T01 a\n\nversion {i}\n\n## T01 a\n\nthe same key again {i}\n"))
        .collect();
    committed(&root, "specs/open/features/1-x/plan.md", &versions);
    let (fetched, parsed) = (counted().0, counted().1);
    let one = History::new(&plan, "HEAD");
    for sha in ["1", "2", "3"] {
        assert_eq!(one.block("## T01 a", sha), None);
    }
    assert_eq!(one.section("T01", "4"), None);
    let two = History::new(&plan, "HEAD");
    assert_eq!(two.block("## T01 a", "5"), None);
    assert_eq!(two.section("T01", "6"), None);
    let v = versions.len();
    assert_eq!((counted().0 - fetched, counted().1 - parsed), (v, v));
    // the first block of a key in its version, the newest version holding it
    let first = "## T01 a\n\nversion 0\n\n";
    assert_eq!(
        two.block("## T01 a", &block_digest(first)).as_deref(),
        Some(first)
    );
    let again = "## T01 a\n\nthe same key again 0\n";
    assert_eq!(two.block("## T01 a", &block_digest(again)), None);
    assert_eq!(
        two.block("## T01 a#2", &block_digest(again)).as_deref(),
        Some(again)
    );
    let newest = &versions[v - 1];
    assert_eq!(
        one.section("T01", &digest(newest.as_bytes())).as_deref(),
        Some(newest.as_str())
    );
    // a commit made after a History read its versions is seen by the next History, never by that one
    let later = "## T01 a\n\nlater\n".to_owned();
    std::fs::write(&plan, &later).unwrap();
    git(&root, &["commit", "-qam", "later"]);
    assert_eq!(one.block("## T01 a", &block_digest(&later)), None);
    let three = History::new(&plan, "HEAD");
    assert_eq!(
        three.block("## T01 a", &block_digest(&later)).as_deref(),
        Some(later.as_str())
    );
    assert_eq!(
        (counted().0 - fetched, counted().1 - parsed),
        (v + 1, v + 1)
    );
}

// Two bodies of one block digest - one with an archive line - answer with the newer version's.
#[test]
fn a_digest_two_versions_share_answers_with_the_newer_text() {
    let root = repo();
    let plan = root.join("plan.md");
    let old = "## A\n\nthe rule\n".to_owned();
    let archived = "## A\n\nthe rule\n<!-- plan-archive: plan-done.md -->\n".to_owned();
    committed(
        &root,
        "plan.md",
        &[old.clone(), archived.clone(), "## B\n".to_owned()],
    );
    let sha = block_digest(&old);
    assert_eq!(
        History::new(&plan, "HEAD").block("## A", &sha).as_deref(),
        Some(archived.as_str())
    );
    assert_eq!(
        History::new(&plan, "HEAD~1").block("## A", &sha).as_deref(),
        Some(archived.as_str())
    );
    assert_eq!(
        History::new(&plan, "HEAD~2").block("## A", &sha).as_deref(),
        Some(old.as_str())
    );
}

// The versions' digests are kept on disk in the clone's git directory: a second process (a thread of its own, its thread-local stores
// fresh) answers from them, fetching only its canary, and the version whose text it returns only where that text is not kept.
#[test]
fn a_second_process_reads_the_versions_from_the_index_not_git() {
    let root = repo();
    let dir = root.join("specs/open/features/1-x");
    std::fs::create_dir_all(&dir).unwrap();
    let plan = dir.join("plan.md");
    let versions: Vec<String> = (0..=CHUNK + 4)
        .map(|i| format!("## T01 a\n\nversion {i}\n\n## T01 a\n\nthe same key again {i}\n"))
        .collect();
    committed(&root, "specs/open/features/1-x/plan.md", &versions);
    let ask = |plan: PathBuf| {
        on_another(move || {
            let history = History::new(&plan, "HEAD");
            let missing = (history.block("## T01 a", "1"), history.section("T01", "2"));
            let after_missing = counted();
            let first = "## T01 a\n\nversion 0\n\n";
            let found = history.block("## T01 a", &block_digest(first));
            (missing, after_missing, found, counted())
        })
    };
    let v = versions.len();
    let first = Some("## T01 a\n\nversion 0\n\n".to_owned());
    // the first process reads every version from git; the second only its canary (the newest version, parsed to check the
    // index's digests) to say a block is missing, and the text it returns from where the first kept it
    assert_eq!(
        ask(plan.clone()),
        ((None, None), (v, v), first.clone(), (v, v))
    );
    assert_eq!(
        ask(plan.clone()),
        ((None, None), (1, 1), first.clone(), (1, 1))
    );
    // a commit made since: only the new version is read beside the canary
    let later = "## T01 a\n\nlater\n".to_owned();
    std::fs::write(&plan, &later).unwrap();
    git(&root, &["commit", "-qam", "later"]);
    assert_eq!(
        ask(plan.clone()),
        ((None, None), (2, 2), first.clone(), (2, 2))
    );
    assert_eq!(
        ask(plan.clone()),
        ((None, None), (1, 1), first.clone(), (1, 1))
    );
    // a kept text whose digest is not the question's is not taken: its version is read again
    let texts = root.join(".git/plan-index/texts");
    for kept in std::fs::read_dir(&texts).unwrap().flatten() {
        std::fs::write(kept.path(), "changed").unwrap();
    }
    assert_eq!(
        ask(plan.clone()),
        ((None, None), (1, 1), first.clone(), (2, 2))
    );
    // and kept again
    assert_eq!(ask(plan), ((None, None), (1, 1), first, (1, 1)));
}

// An index whose digests the parser no longer gives (a later `blocks` or archive rule) is dropped by its canary and written anew,
// and a commit another process indexed since this thread read the file is taken from the file, not git.
#[test]
fn a_changed_parser_drops_the_index_and_another_process_s_commits_are_read_from_it() {
    let root = repo();
    let dir = root.join("specs/open/features/1-x");
    std::fs::create_dir_all(&dir).unwrap();
    let plan = dir.join("plan.md");
    let versions: Vec<String> = (0..5)
        .map(|i| format!("## T01 a\n\nversion {i}\n"))
        .collect();
    committed(&root, "specs/open/features/1-x/plan.md", &versions);
    let newest = versions[4].clone();
    let on_thread = |plan: &Path, work: fn(&History) -> Option<String>| {
        let plan = plan.to_owned();
        on_another(move || (work(&History::new(&plan, "HEAD")), counted()))
    };
    let missing: fn(&History) -> Option<String> = |h| h.block("## T01 a", "1");
    assert_eq!(on_thread(&plan, missing), (None, (5, 5)));
    let file = super::index::own(&root.join(".git/plan-index/specs%2F1-x%2Fplan.md.idx"));
    let text = std::fs::read_to_string(&file).unwrap();
    let sha = digest(newest.as_bytes());
    std::fs::write(&file, text.replace(&sha, &"0".repeat(64))).unwrap();
    // the canary's version and the four others: all five read again, and the index written anew
    assert_eq!(on_thread(&plan, missing), (None, (5, 5)));
    let newest_section: fn(&History) -> Option<String> =
        |h| h.section("T01", &digest("## T01 a\n\nversion 4\n".as_bytes()));
    assert_eq!(on_thread(&plan, newest_section), (Some(newest), (1, 1)));
    assert_eq!(on_thread(&plan, missing), (None, (1, 1)));
    // this thread reads the file; another thread commits three versions and indexes them; a new History here meets them uncovered,
    // reads the file again and takes them from it: the canary's one version read, where the walk would read three
    let here = History::new(&plan, "HEAD");
    assert_eq!(here.block("## T01 a", "1"), None);
    let before = counted();
    let more = on_thread(&plan, |h| {
        let root = h
            .path()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_owned();
        for i in 5..8 {
            std::fs::write(h.path(), format!("## T01 a\n\nversion {i}\n")).unwrap();
            git(&root, &["commit", "-qam", "more"]);
        }
        History::new(h.path(), "HEAD").block("## T01 a", "1")
    });
    assert_eq!(more, (None, (4, 4)));
    assert_eq!(History::new(&plan, "HEAD").block("## T01 a", "1"), None);
    assert_eq!((counted().0 - before.0, counted().1 - before.1), (1, 1));
}

// A version that could not be read - here the commit that removed the path - is read as empty and never kept on disk, so a
// passing failure is not kept either: every process reads it again.
#[test]
fn a_version_that_cannot_be_read_is_never_kept() {
    let root = repo();
    std::fs::create_dir_all(root.join("sub")).unwrap();
    std::fs::write(root.join("sub/plan.md"), "## A\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "c"]);
    git(&root, &["rm", "-q", "sub/plan.md"]);
    git(&root, &["commit", "-qm", "gone"]);
    std::fs::create_dir_all(root.join("sub")).unwrap();
    std::fs::write(root.join("sub/plan.md"), "## A\n").unwrap();
    let plan = root.join("sub/plan.md");
    let ask = |plan: PathBuf| {
        on_another(move || {
            let found = History::new(&plan, "HEAD").block("## A", &block_digest("## A\n"));
            (found, counted())
        })
    };
    let found = Some("## A\n".to_owned());
    assert_eq!(ask(plan.clone()), (found.clone(), (2, 2)));
    // the canary (the one readable version) and the removal again
    assert_eq!(ask(plan), (found, (2, 2)));
}

// An index another digest code wrote - its header's stamp another, though every digest in it is what this parser gives - is read as
// nothing: every version is read from git again, and the index written anew under this code's stamp.
#[test]
fn an_index_stamped_by_other_digest_code_is_read_again_from_git() {
    let root = repo();
    std::fs::create_dir_all(root.join("specs/open/features/1-x")).unwrap();
    let plan = root.join("specs/open/features/1-x/plan.md");
    let versions: Vec<String> = (0..4).map(|i| format!("## A\n\nversion {i}\n")).collect();
    committed(&root, "specs/open/features/1-x/plan.md", &versions);
    let missing = |plan: PathBuf| {
        on_another(move || (History::new(&plan, "HEAD").block("## A", "1"), counted()))
    };
    assert_eq!(missing(plan.clone()), (None, (4, 4)));
    assert_eq!(missing(plan.clone()), (None, (1, 1)));
    let file = super::index::own(&root.join(".git/plan-index/specs%2F1-x%2Fplan.md.idx"));
    let text = std::fs::read_to_string(&file).unwrap();
    let stamp = super::super::sections::digests::stamp();
    std::fs::write(&file, text.replacen(&stamp, &"0".repeat(64), 1)).unwrap();
    assert_eq!(missing(plan.clone()), (None, (4, 4)));
    assert!(std::fs::read_to_string(&file)
        .unwrap()
        .starts_with(&format!("karo plan-index 2 {stamp}\n")));
    assert_eq!(missing(plan.clone()), (None, (1, 1)));
    // a build of another digest code writes its index in a file of its own: this one's still answers, and leaves the other's be
    let theirs = root.join(".git/plan-index/specs%2F1-x%2Fplan.md.000000000000.idx");
    std::fs::write(&theirs, "theirs").unwrap();
    committed(
        &root,
        "specs/open/features/1-x/plan.md",
        &["## A\n\nversion 4\n".to_owned()],
    );
    assert_eq!(missing(plan), (None, (2, 2)));
    assert_eq!(std::fs::read_to_string(&theirs).unwrap(), "theirs");
}

// A section's kept text is judged by the section digest, a block's by the block digest (`kept_text`).
#[test]
fn a_kept_section_text_is_found_by_its_section_digest() {
    let root = repo();
    let file = root.join("plan.idx");
    let body = "### T1 a task\n\nits text\n";
    let at = super::index::text_file(&file, "c0", false, "T1");
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(&at, body).unwrap();
    assert_eq!(
        super::kept_text(&file, "c0", false, "T1", &digest(body.as_bytes())).as_deref(),
        Some(body)
    );
    assert_eq!(super::kept_text(&file, "c0", false, "T1", "other"), None);
    // a hit is a read, which touches the text so the prune keeps it; a miss touches nothing
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(9 * 86_400);
    let file_at = std::fs::File::options().write(true).open(&at).unwrap();
    file_at.set_modified(old).unwrap();
    let mtime = || std::fs::metadata(&at).unwrap().modified().unwrap();
    assert_eq!(super::kept_text(&file, "c0", false, "T1", "other"), None);
    assert_eq!(mtime(), old);
    assert!(super::kept_text(&file, "c0", false, "T1", &digest(body.as_bytes())).is_some());
    assert!(mtime() > old);
}

// A History looks its git directory up once, however many blocks it is asked for: a `git rev-parse` for each kept text it seeks would
// be hundreds of processes a call on a long plan.
#[test]
fn a_history_looks_its_git_directory_up_once() {
    let root = repo();
    let plan = root.join("plan.md");
    std::fs::write(&plan, "## A\n\nthe rule\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "plan"]);
    let history = History::new(&plan, "HEAD");
    let before = git_dirs();
    for sha in ["a1", "b2", "c3", "d4", "e5"] {
        assert_eq!(history.block("## A", sha), None);
    }
    assert_eq!(git_dirs() - before, 1);
}

// A plan rolled over into `plan/` parts is read whole at each commit, its parts at that commit too, and a commit that changed only a
// part is a version - so a section edited in its part has its earlier texts, as one in plan.md has.
#[test]
fn a_section_edited_in_a_rolled_over_part_has_its_earlier_texts() {
    use karo_records::features::archive::plan_parts::{END, MARK};
    let root = repo();
    let dir = root.join("specs/open/features/1-x");
    std::fs::create_dir_all(dir.join("plan")).unwrap();
    let plan = dir.join("plan.md");
    let t01 = |words: &str| format!("## T01 a\n\n{words}\n");
    let commit = |message: &str| {
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-q", "-m", message]);
    };
    std::fs::write(
        &plan,
        format!("# Plan\n\n{}## T02 b\n\nkept\n", t01("the first")),
    )
    .unwrap();
    commit("whole");
    std::fs::write(
        &plan,
        format!("# Plan\n\n{MARK}\n- `plan/01-t01.md`\n{END}\n\n## T02 b\n\nkept\n"),
    )
    .unwrap();
    let part = |words: &str| {
        std::fs::write(
            dir.join("plan/01-t01.md"),
            format!("<!-- Part 1 of the plan -->\n\n{}", t01(words)),
        )
        .unwrap();
    };
    part("the first");
    commit("rolled over");
    for words in ["the second", "the third"] {
        part(words);
        commit(words);
    }
    let history = History::new(&plan, "HEAD");
    let second = t01("the second");
    assert_eq!(
        history
            .section("T01", &digest(second.as_bytes()))
            .as_deref(),
        Some(second.as_str())
    );
    assert_eq!(
        history.block("## T01 a", &block_digest(&second)).as_deref(),
        Some(second.as_str())
    );
    let first = t01("the first");
    assert_eq!(
        history.section("T01", &digest(first.as_bytes())).as_deref(),
        Some(first.as_str())
    );
    // a fresh process's History reads the same answers from the index the walk kept
    let again = History::new(&plan, "HEAD");
    assert_eq!(
        again.section("T01", &digest(second.as_bytes())).as_deref(),
        Some(second.as_str())
    );
}

// A batch whose answers outgrow the pipe while its questions are still being written is read as it is written. Written whole first, it
// would deadlock, the gate and its `git cat-file --batch` both blocked writing.
#[test]
fn a_batch_larger_than_the_pipe_is_read_whole() {
    // four times the pipe's 64 KB each way, which `cat` answers as it reads, as `git cat-file --batch` does
    let input = "HEAD:big.txt\n".repeat(20_000);
    let mut cat = Command::new("cat");
    cat.arg("-");
    let got = answered(cat, &input, Duration::from_secs(20)).unwrap_or_default();
    assert_eq!(got.len(), input.len());
}

// A batch still running at its limit is killed and fails the gate red naming the stuck command, never hangs it.
#[test]
fn a_batch_past_its_limit_is_killed_and_named() {
    let mut stuck = Command::new("sleep");
    stuck.arg("60");
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            answered(stuck, "", Duration::from_millis(5))
        }));
        tx.send(got.map_err(|e| e.downcast::<String>().map(|s| *s).unwrap_or_default()))
            .unwrap();
    });
    // not refused within 20 s, it said nothing
    let said = rx
        .recv_timeout(Duration::from_secs(20))
        .ok()
        .and_then(Result::err)
        .unwrap_or_default();
    let named = said.contains("`sleep 60`") && said.contains("killed");
    assert!(named, "{said:?}");
}

// A batch that ends within its limit answers what it wrote; one that cannot start answers nothing.
#[test]
fn a_batch_within_its_limit_answers_and_one_that_cannot_start_is_none() {
    let mut cat = Command::new("cat");
    cat.arg("-");
    assert_eq!(
        answered(cat, "a\n", Duration::from_secs(20)),
        Some(b"a\n".to_vec())
    );
    let missing = Command::new("/nonexistent/477-t530");
    assert_eq!(answered(missing, "", Duration::from_secs(1)), None);
}

// The text of a task that is a file of its own has its earlier versions: each commit of the file is a version of the plan, read whole where
// the feature has a plan.md and from the file alone where it has none.
#[test]
fn a_task_s_own_file_has_its_earlier_texts() {
    for plan in [Some("# Plan\n\n## T02 b\n\nkept\n"), None] {
        let root = repo();
        let dir = root.join("specs/open/features/1-x");
        std::fs::create_dir_all(dir.join("tasks")).unwrap();
        if let Some(plan) = plan {
            std::fs::write(dir.join("plan.md"), plan).unwrap();
        }
        let own = |words: &str| {
            format!("---\nid: F1.T01\ntitle: a\ntype: Lane\n---\n\n## T01 a\n\n{words}\n")
        };
        let versions = ["the first", "the second", "the third"].map(own);
        committed(&root, "specs/open/features/1-x/tasks/F1.T01.md", &versions);
        let history = History::new(&dir.join("plan.md"), "HEAD");
        for words in ["the first", "the second"] {
            let text = format!("## T01 a\n\n{words}\n");
            let found = history.section("T01", &digest(text.as_bytes()));
            assert_eq!(found.as_deref(), Some(text.as_str()), "{plan:?}");
        }
    }
}

// A feature's directory moves between the spec root's folders with its state: its versions from before the move are read where each
// commit has it, a plan's part and a task's own file with it, whatever place it stands at now, and the index kept before it answers after.
#[test]
fn a_moved_feature_keeps_its_versions_from_before_the_move() {
    use karo_records::features::archive::plan_parts::{END, MARK};
    let root = repo();
    let places = [
        "specs/1-x",
        "specs/open/features/1-x",
        "specs/closed/features/1-x",
    ];
    let section = |id: &str, words: &str| format!("## {id} a\n\n{words}\n");
    let own = |words: &str| {
        let text = section("T03", words);
        format!("---\nid: F1.T03\ntitle: a\ntype: Lane\n---\n\n{text}")
    };
    let mut before: Option<&str> = None;
    for at in places {
        let dir = root.join(at);
        if let Some(old) = before.replace(at) {
            std::fs::create_dir_all(dir.parent().unwrap()).unwrap();
            std::fs::rename(root.join(old), &dir).unwrap();
            git(&root, &["add", "-A"]);
            git(&root, &["commit", "-qm", "moved"]);
        }
        std::fs::create_dir_all(dir.join("plan")).unwrap();
        std::fs::create_dir_all(dir.join("tasks")).unwrap();
        let plan = format!(
            "# Plan\n\n{MARK}\n- `plan/01.md`\n{END}\n\n{}## T09 z\n\nkept\n",
            section("T01", at)
        );
        let part = format!("<!-- Part 1 of the plan -->\n\n{}", section("T02", at));
        std::fs::write(dir.join("plan/01.md"), part).unwrap();
        std::fs::write(dir.join("tasks/F1.T03.md"), own(at)).unwrap();
        committed(&root, &format!("{at}/plan.md"), &[plan]);
        let history = History::new(&dir.join("plan.md"), "HEAD");
        // an answer found nowhere walks every version, so that the index covers them all
        assert_eq!(history.section("T01", "none"), None);
        for was in places.iter().take_while(|p| **p != at).chain([&at]) {
            for id in ["T01", "T02", "T03"] {
                let text = section(id, was);
                let found = history.section(id, &digest(text.as_bytes()));
                assert_eq!(found.as_deref(), Some(text.as_str()), "{id}: {was} at {at}");
            }
        }
    }
    // another process reads the versions of every place from the one index
    let plan = root.join(places[2]).join("plan.md");
    let read = on_another(move || {
        let history = History::new(&plan, "HEAD");
        assert_eq!(history.section("T01", "none"), None);
        counted().0
    });
    assert_eq!(read, 1);
}

// The list of a plan's versions is kept with the commit it was read at: another process takes it as it stands, asks git only for what
// came since, less what the reference does not hold, and reads it whole again where the kept file is torn.
#[test]
fn the_list_of_versions_is_kept_and_grown_by_what_came_since() {
    let root = repo();
    std::fs::create_dir_all(root.join("specs/open/features/1-x")).unwrap();
    let plan = root.join("specs/open/features/1-x/plan.md");
    let text = |i: usize| format!("## T01 a\n\nversion {i}\n");
    committed(
        &root,
        "specs/open/features/1-x/plan.md",
        &[text(0), text(1)],
    );
    let listed = || {
        let plan = plan.clone();
        on_another(move || {
            let history = History::new(&plan, "HEAD");
            history.load_revisions();
            let store = history.revisions.borrow().clone().unwrap();
            store.0.clone()
        })
    };
    let two = listed();
    let own = |back: &str| git(&root, &["rev-parse", back]);
    assert_eq!(two, [own("HEAD"), own("HEAD~1")]);
    let dir = root.join(".git/plan-index");
    let revs = || {
        let all = std::fs::read_dir(&dir).unwrap().flatten();
        let mut all = all.map(|f| f.path());
        all.find(|p| p.extension().is_some_and(|x| x == "revs"))
            .unwrap()
    };
    // a mark in the kept list is read back, and what came since is put in front of it
    let kept = std::fs::read_to_string(revs()).unwrap();
    std::fs::write(revs(), format!("{kept}mark\n")).unwrap();
    assert_eq!(listed().last().unwrap(), "mark");
    committed(&root, "specs/open/features/1-x/plan.md", &[text(2)]);
    let three = listed();
    assert_eq!((three.len(), &three[0]), (4, &own("HEAD")));
    assert_eq!(three[1..3], two);
    // the last commit made again: the one the list was read at is held no more, the rest of the list kept
    git(&root, &["commit", "-q", "--amend", "-m", "another"]);
    let mark = "mark".to_owned();
    let again = [own("HEAD"), two[0].clone(), two[1].clone(), mark.clone()];
    assert_eq!(listed(), again);
    // asked at an earlier commit and then at the later one, as a filing asks its two ends: neither walks the whole history again
    git(&root, &["checkout", "-q", "--detach", "HEAD~1"]);
    assert_eq!(listed(), [two[0].clone(), two[1].clone(), mark]);
    git(&root, &["checkout", "-q", "--detach", &again[0]]);
    assert_eq!(listed(), again);
    std::fs::write(revs(), "torn").unwrap();
    assert_eq!(listed().len(), 3);
}

// A decision edited in its `plan/decisions-` part has its earlier text: the part is read at each commit with the plan. Asked for the task
// sections' parts alone, every version since the roll-over read as one that could not be read, and none was kept.
#[test]
fn a_decision_edited_in_its_part_has_its_earlier_text() {
    use karo_records::features::archive::plan_parts::{HEAD_END, HEAD_MARK};
    let root = repo();
    let dir = root.join("specs/open/features/1-x");
    std::fs::create_dir_all(dir.join("plan")).unwrap();
    let plan = dir.join("plan.md");
    let link = "plan/decisions-01-d1.md";
    let head = format!("# Plan\n\n## Decisions\n\n{HEAD_MARK}\n- `{link}`\n{HEAD_END}\n\n");
    std::fs::write(&plan, head).unwrap();
    let d1 = |words: &str| format!("### D1 a\n\n{words}\n\n");
    for words in ["the first", "the second"] {
        std::fs::write(dir.join(link), format!("<!-- Part 1 -->\n\n{}", d1(words))).unwrap();
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-q", "-m", words]);
    }
    let first = d1("the first");
    let had = History::new(&plan, "HEAD").block("### D1 a", &block_digest(&first));
    assert_eq!(had.as_deref().map(str::trim), Some(first.trim()));
}
