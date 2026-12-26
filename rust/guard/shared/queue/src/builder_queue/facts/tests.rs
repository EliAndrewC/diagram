// `facts`' own tests: its batched reads, held to what one read at a time answers.

use std::collections::BTreeSet;
use std::path::Path;

use super::{held_by_each, spec_text, spec_texts, Reads};
use l7r_os::tempdir::TempDir;

fn set(ids: &[&str]) -> BTreeSet<String> {
    ids.iter().map(|t| (*t).to_owned()).collect()
}

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

use crate::testkit::git;

// `held_by` answers as `git merge-base --is-ancestor` answers each commit - an ancestor and the rev itself held, a commit past the
// rev, an unknown name and an empty one not, a rev git cannot read holding none - each as it was asked, an abbreviated name too; and
// `spec_texts` reads each spec as `spec_text` does, at `staged` and otherwise, in the dirs' order.
#[test]
fn held_by_answers_each_commit_as_is_ancestor_does_and_spec_texts_as_spec_text_does() {
    let tmp = TempDir::new("queue-held-by");
    let clone = tmp.join("clone");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    let head = || crate::testkit::git(&clone, &["rev-parse", "HEAD"]);
    let (a, b) = ("specs/open/features/1-a", "specs/open/features/2-b");
    put(&clone.join(a).join("spec.md"), "one\n");
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "one"]);
    let one = head();
    put(&clone.join(b).join("spec.md"), "two\n");
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "two"]);
    let two = head();
    git(&clone, &["update-ref", "refs/heads/develop", &two]);
    git(&clone, &["commit", "-q", "--allow-empty", "-m", "three"]);
    let three = head();
    let unknown = "0123456789abcdef0123456789abcdef01234567";
    let asked = [
        one.as_str(),
        &two[..10],
        three.as_str(),
        unknown,
        "no-such",
        "",
    ];
    let held_by =
        |asked: &[&str], rev: &str| held_by_each(&clone, &[(rev, asked.to_vec())]).remove(0);
    let holding = held_by(&asked, "refs/heads/develop");
    assert_eq!(holding, set(&[&one, &two[..10]]));
    for c in asked {
        let is = !c.is_empty()
            && l7r_os::spawn::output(
                std::process::Command::new("git")
                    .arg("-C")
                    .arg(&clone)
                    .args(["merge-base", "--is-ancestor", c, "refs/heads/develop"]),
            )
            .unwrap()
            .status
            .success();
        assert_eq!(holding.contains(c), is, "{c}");
    }
    assert!(held_by(&asked, "refs/heads/nothing").is_empty());
    assert!(held_by(&[unknown], "refs/heads/develop").is_empty());
    assert!(held_by(&[], "refs/heads/develop").is_empty());
    // spec_texts: the clone's files, then staging's at staged, each as spec_text reads it
    let dirs = vec![
        clone.join(b),
        clone.join(a),
        clone.join("specs/open/features/3-none"),
    ];
    git(&clone, &["update-ref", "refs/heads/staging", &one]);
    put(&clone.join(a).join("spec.md"), "one, edited\n");
    let each = || -> Vec<String> { dirs.iter().map(|d| spec_text(d, "spec.md")).collect() };
    assert_eq!(
        spec_texts(&dirs, "spec.md"),
        vec!["two\n", "one, edited\n", ""]
    );
    assert_eq!(spec_texts(&dirs, "spec.md"), each());
    put(
        &clone.join("docs/settings/switches.json"),
        "{\"hand-in-base\": {\"state\": \"staged\"}}\n",
    );
    assert_eq!(spec_texts(&dirs, "spec.md"), vec!["", "one\n", ""]);
    assert_eq!(spec_texts(&dirs, "spec.md"), each());
    assert!(spec_texts(&[], "spec.md").is_empty());
}

// A ranking's `Reads::spec` answers as `spec_text` does - at `staged` from `staging` and elsewhere the clone's file - and, once read
// or preloaded, from its first read: a later move of `staging` is not seen within the ranking.
#[test]
fn reads_spec_answers_as_spec_text_and_once_a_ranking() {
    let tmp = TempDir::new("queue-reads-spec");
    let clone = tmp.join("clone");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    let (a, b) = (
        clone.join("specs/open/features/1-a"),
        clone.join("specs/open/features/2-b"),
    );
    put(&a.join("tasks.md"), "- [ ] T1 one\n");
    put(&a.join("plan.md"), "### T1\n");
    put(&b.join("tasks.md"), "- [ ] T2 two\n");
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "one"]);
    git(&clone, &["branch", "staging"]);
    put(&a.join("tasks.md"), "- [ ] T1 one, in the clone\n");
    // not staged: the clone's own files, preload reading nothing
    let reads = super::Reads::of(&clone, &clone.join(".git"));
    reads.preload(&[a.clone(), b.clone()]);
    assert_eq!(reads.spec(&a, "tasks.md"), spec_text(&a, "tasks.md"));
    assert_eq!(reads.spec(&a, "tasks.md"), "- [ ] T1 one, in the clone\n");
    put(
        &clone.join("docs/settings/switches.json"),
        "{\"hand-in-base\": {\"state\": \"staged\"}}\n",
    );
    let reads = super::Reads::of(&clone, &clone.join(".git"));
    reads.preload(&[
        a.clone(),
        b.clone(),
        clone.join("specs/open/features/3-none"),
    ]);
    reads.preload(&[]);
    for (d, n) in [
        (&a, "tasks.md"),
        (&a, "plan.md"),
        (&b, "tasks.md"),
        (&b, "plan.md"),
    ] {
        assert_eq!(reads.spec(d, n), spec_text(d, n), "{n}");
    }
    assert_eq!(reads.spec(&a, "tasks.md"), "- [ ] T1 one\n");
    assert_eq!(
        reads.spec(&clone.join("specs/open/features/3-none"), "tasks.md"),
        ""
    );
    // read once: staging moved under a ranking still answers its first read; a fresh ranking reads the move
    put(&a.join("tasks.md"), "- [ ] T1 moved\n");
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "two"]);
    git(&clone, &["branch", "-f", "staging"]);
    assert_eq!(reads.spec(&a, "tasks.md"), "- [ ] T1 one\n");
    let fresh = super::Reads::of(&clone, &clone.join(".git"));
    assert_eq!(fresh.spec(&a, "tasks.md"), "- [ ] T1 moved\n");
}

// A ranking's preload reads each feature's archived tasks at `staged` with its tasks.md and plan.md - the flat file and the archive's
// index in the same `git cat-file --batch`, the parts the indexes name in one more - so `Reads::done` starts no git after it and
// answers as `done_text` does. WHY: `done_text_at` starts git twice a feature, which was half of the pool-idle Stop's git starts.
#[test]
fn preload_reads_the_archived_tasks_so_done_starts_no_git() {
    let tmp = TempDir::new("queue-reads-done");
    let clone = tmp.join("clone");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    let (a, b, c) = (
        clone.join("specs/open/features/1-a"),
        clone.join("specs/open/features/2-b"),
        clone.join("specs/open/features/3-c"),
    );
    put(&a.join("tasks.md"), "- [ ] T2 two\n");
    put(&a.join("tasks-done.md"), "- [x] T1 one\n");
    put(&b.join("tasks.md"), "- [ ] T9 nine\n");
    put(
        &b.join("archive/index.json"),
        "{\"parts\": {\"tasks-done.md\": [\"tasks-done-01.md\"]}}\n",
    );
    put(&b.join("archive/tasks-done-01.md"), "- [x] T7 seven\n");
    put(&b.join("tasks-done.md"), "- [x] T8 eight\n");
    put(&c.join("tasks.md"), "- [ ] T1 none archived\n");
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "one"]);
    git(&clone, &["branch", "staging"]);
    put(
        &clone.join("docs/settings/switches.json"),
        "{\"hand-in-base\": {\"state\": \"staged\"}}\n",
    );
    let dirs = [a.clone(), b.clone(), c.clone()];
    let want: Vec<String> = dirs.iter().map(|d| super::done_text(d)).collect();
    assert!(want[1].contains("T7") && want[1].contains("T8"), "{want:?}");
    let reads = super::Reads::of(&clone, &clone.join(".git"));
    let asked = l7r_os::testkit::git::asked;
    let before = asked();
    reads.preload(&dirs);
    let preloaded = asked();
    // the lists and the plans, the archives, and one listing of every feature's task files (498 T07)
    let calls = preloaded - before;
    assert!((1..=3).contains(&calls), "{calls}");
    let got: Vec<String> = dirs.iter().map(|d| reads.done(d)).collect();
    assert_eq!(got, want);
    // Reads::done started no git after the preload
    assert_eq!(asked(), preloaded);
}

// `spec_texts` reads a rolled-over tasks.md whole - the clone's parts, and at `staged` staging's, read in one more call - and any
// other file as it stands.
#[test]
fn spec_texts_reads_a_rolled_over_tasks_md_whole() {
    use l7r_records::features::archive::tasks_parts::{END, MARK};
    let tmp = TempDir::new("queue-tasks-parts");
    let clone = tmp.join("clone");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    let d = clone.join("specs/open/features/1-a");
    put(
        &d.join("tasks.md"),
        &format!("# t\n\n{MARK}\n- `tasks/01-t1.md`\n{END}\n\n- [ ] T2 two\n"),
    );
    put(
        &d.join("tasks/01-t1.md"),
        "<!-- Part 1 -->\n\n- [ ] T1 one\n",
    );
    put(
        &clone.join("specs/open/features/2-b/tasks.md"),
        "- [ ] T1 plain\n",
    );
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "one"]);
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    let dirs = vec![d.clone(), clone.join("specs/open/features/2-b")];
    let whole = vec![
        "# t\n\n- [ ] T1 one\n- [ ] T2 two\n".to_owned(),
        "- [ ] T1 plain\n".to_owned(),
    ];
    assert_eq!(spec_texts(&dirs, "tasks.md"), whole);
    put(
        &clone.join("docs/settings/switches.json"),
        "{\"hand-in-base\": {\"state\": \"staged\"}}\n",
    );
    assert_eq!(spec_texts(&dirs, "tasks.md"), whole);
    assert_eq!(spec_texts(&dirs[..1], "spec.md"), vec![String::new()]);
}

// 498 T07: the run list reads a feature's task files as lines of its tasks.md and sections of its plan.md - the clone's, and at `staged`
// `staging`'s - one asked alone, many at once or preloaded; and a finished file on `develop` meets a wait on its task. Catches a task
// filed as a file that no queue offers.
#[test]
fn a_task_that_is_a_file_is_read_with_its_feature_s_lists() {
    let tmp = TempDir::new("queue-task-files");
    let clone = tmp.join("clone");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    let (a, b) = (
        clone.join("specs/open/features/1-a"),
        clone.join("specs/open/features/2-b"),
    );
    let own = |id: &str| format!("---\nid: {id}\ntitle: own\ntype: Lane\n---\n\nWhy.\n");
    put(&a.join("tasks.md"), "- [ ] T1 one\n");
    put(&a.join("plan.md"), "# P\n");
    put(&a.join("tasks/F1.T2.md"), &own("F1.T2"));
    put(&a.join("tasks/closed/F1.T3.md"), &own("F1.T3"));
    put(&b.join("tasks.md"), "- [ ] T1 plain\n");
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "one"]);
    for r in ["staging", "develop"] {
        git(&clone, &["branch", r]);
    }
    let tasks = "- [ ] T1 one\n- [ ] T2 [touches: none] own\n";
    let plan = "# P\n\n### T2 (own)\n\nWhy.\n";
    let both = [tasks, "- [ ] T1 plain\n"];
    for staged in [false, true] {
        if staged {
            put(
                &clone.join("docs/settings/switches.json"),
                "{\"hand-in-base\": {\"state\": \"staged\"}}\n",
            );
            // the clone's own files gone: `staging`'s are read
            std::fs::remove_dir_all(a.join("tasks")).unwrap();
        }
        assert_eq!(spec_text(&a, "tasks.md"), tasks, "{staged}");
        assert_eq!(spec_text(&a, "plan.md"), plan, "{staged}");
        assert_eq!(spec_text(&a, "spec.md"), "");
        assert_eq!(spec_texts(&[a.clone(), b.clone()], "tasks.md"), both);
        let reads = super::Reads::of(&clone, &clone.join(".git"));
        reads.preload(&[a.clone(), b.clone()]);
        assert_eq!(reads.spec(&a, "tasks.md"), tasks, "{staged}");
        assert_eq!(reads.spec(&a, "plan.md"), plan, "{staged}");
        assert_eq!(reads.spec(&b, "tasks.md"), both[1], "{staged}");
        // the closed file is read as ticked, the lists read before it or with it (S1612)
        let done = "- [x] T3 [touches: none] own\n";
        assert_eq!(reads.done(&a), done, "{staged}");
        assert_eq!(reads.done(&b), "", "{staged}");
        let late = super::Reads::of(&clone, &clone.join(".git"));
        let _ = (late.spec(&a, "tasks.md"), late.spec(&a, "plan.md"));
        late.preload(std::slice::from_ref(&a));
        assert_eq!(late.done(&a), done, "{staged}");
    }
}

// Would catch: a reader of one feature in a command, beside the ranking, parsing both logs again.
#[test]
fn a_feature_read_alone_shares_the_commands_reading() {
    use crate::builder_queue::memo;
    let dir = l7r_os::tempdir::TempDir::new("memo-board");
    let common = dir.path();
    let _command = memo::Scope::begin();
    let shared = memo::reading(common).logs();
    let reads = Reads::of(common, common);
    assert!(std::sync::Arc::ptr_eq(&reads.lane, &shared.0));
    assert!(std::sync::Arc::ptr_eq(&reads.pool, &shared.1));
}
