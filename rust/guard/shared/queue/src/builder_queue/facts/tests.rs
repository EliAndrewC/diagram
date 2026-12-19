// `facts`' own tests (472 T12): its batched reads, held to what the reads they replaced answered.

use std::collections::BTreeSet;
use std::path::Path;

use super::{held_by, spec_text, spec_texts};
use l7r_base::tempdir::TempDir;

fn set(ids: &[&str]) -> BTreeSet<String> {
    ids.iter().map(|t| (*t).to_owned()).collect()
}

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn git(root: &Path, args: &[&str]) {
    let ran = l7r_base::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args),
    )
    .unwrap();
    assert!(ran.status.success(), "{args:?}");
}

// 472 T12: `held_by` answers as `git merge-base --is-ancestor` answers each commit - an ancestor and the rev itself held, a
// commit past the rev, an unknown name and an empty one not, a rev git cannot read holding none - each as it was asked, an
// abbreviated name too; and `spec_texts` reads each spec as `spec_text` does, at `staged` and otherwise, in the dirs' order.
#[test]
fn held_by_answers_each_commit_as_is_ancestor_does_and_spec_texts_as_spec_text_does() {
    let tmp = TempDir::new("queue-held-by");
    let clone = tmp.join("clone");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    let head = || {
        let o = l7r_base::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(&clone)
                .args(["rev-parse", "HEAD"]),
        )
        .unwrap();
        String::from_utf8(o.stdout).unwrap().trim().to_owned()
    };
    let (a, b) = ("specs/1-a", "specs/2-b");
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
    let holding = held_by(&clone, &asked, "refs/heads/develop");
    assert_eq!(holding, set(&[&one, &two[..10]]));
    for c in asked {
        let is = !c.is_empty()
            && l7r_base::spawn::output(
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
    assert!(held_by(&clone, &asked, "refs/heads/nothing").is_empty());
    assert!(held_by(&clone, &[unknown], "refs/heads/develop").is_empty());
    assert!(held_by(&clone, &[], "refs/heads/develop").is_empty());
    // spec_texts: the clone's files, then staging's at staged, each as spec_text reads it
    let dirs = vec![clone.join(b), clone.join(a), clone.join("specs/3-none")];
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

// 472 T13: a ranking's `Reads::spec` answers as `spec_text` does - at `staged` from `staging` and elsewhere the clone's file - and,
// once read or preloaded, from its first read: a later move of `staging` is not seen within the ranking.
#[test]
fn reads_spec_answers_as_spec_text_and_once_a_ranking() {
    let tmp = TempDir::new("queue-reads-spec");
    let clone = tmp.join("clone");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    let (a, b) = (clone.join("specs/1-a"), clone.join("specs/2-b"));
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
    reads.preload(&[a.clone(), b.clone(), clone.join("specs/3-none")]);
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
    assert_eq!(reads.spec(&clone.join("specs/3-none"), "tasks.md"), "");
    // read once: staging moved under a ranking still answers its first read; a fresh ranking reads the move
    put(&a.join("tasks.md"), "- [ ] T1 moved\n");
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "two"]);
    git(&clone, &["branch", "-f", "staging"]);
    assert_eq!(reads.spec(&a, "tasks.md"), "- [ ] T1 one\n");
    let fresh = super::Reads::of(&clone, &clone.join(".git"));
    assert_eq!(fresh.spec(&a, "tasks.md"), "- [ ] T1 moved\n");
}

// 477 T257: a ranking's preload reads each feature's archived tasks at `staged` with its tasks.md and plan.md - the flat file and
// the archive's index in the same `git cat-file --batch`, the parts the indexes name in one more - so `Reads::done` starts no git
// after it and answers as `done_text` does. WHY: each board's `Reads::done` asked `done_text_at`, two `git cat-file` starts a
// feature, 28 of the pool-idle Stop's 58 git starts on 2026-12-09 (a git shim on PATH logging every call).
#[test]
fn preload_reads_the_archived_tasks_so_done_starts_no_git() {
    let tmp = TempDir::new("queue-reads-done");
    let clone = tmp.join("clone");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    let (a, b, c) = (
        clone.join("specs/1-a"),
        clone.join("specs/2-b"),
        clone.join("specs/3-c"),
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
    let spawned = || l7r_base::spawn::SPAWNED.with(std::cell::Cell::get);
    let before = spawned();
    reads.preload(&dirs);
    let preloaded = spawned();
    assert!(preloaded - before <= 2, "{}", preloaded - before);
    let got: Vec<String> = dirs.iter().map(|d| reads.done(d)).collect();
    assert_eq!(got, want);
    // Reads::done started no git after the preload
    assert_eq!(spawned(), preloaded);
}

// 477 T330: `spec_texts` reads a rolled-over tasks.md whole - the clone's parts, and at `staged` staging's, read in one more call -
// and any other file as it stands.
#[test]
fn spec_texts_reads_a_rolled_over_tasks_md_whole() {
    use l7r_records::features::archive::tasks_parts::{END, MARK};
    let tmp = TempDir::new("queue-tasks-parts");
    let clone = tmp.join("clone");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    let d = clone.join("specs/1-a");
    put(
        &d.join("tasks.md"),
        &format!("# t\n\n{MARK}\n- `tasks/01-t1.md`\n{END}\n\n- [ ] T2 two\n"),
    );
    put(
        &d.join("tasks/01-t1.md"),
        "<!-- Part 1 -->\n\n- [ ] T1 one\n",
    );
    put(&clone.join("specs/2-b/tasks.md"), "- [ ] T1 plain\n");
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "one"]);
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    let dirs = vec![d.clone(), clone.join("specs/2-b")];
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
