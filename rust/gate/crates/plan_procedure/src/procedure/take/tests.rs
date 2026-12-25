// `make procedure-take` brings `staging`'s tip into the close-out's tree where it lacks the task's hand-in, the tree's uncommitted
// edit kept, and names a commit carrying the task that `staging` lacks.

use std::path::Path;

use super::super::tests::{ended, feature_at, git, repo, run, told};

// `scripts/take-tip.sh <tip>` as the coordinator's tree runs it, its take made in the git in memory: HEAD moved to the tip, the tip's new
// file written, the tree's uncommitted edit left as it is. The script's own tests are the land_run crate's (`take_tip`); that the tree
// holds it where the take asks for it is asserted here.
fn with_take_tip(root: &Path) {
    let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../scripts/take-tip.sh");
    assert!(real.is_file());
    let root = root.to_path_buf();
    told(move |cmd| {
        let at = cmd.get_program() == root.join("scripts/take-tip.sh");
        let here = cmd.get_current_dir() == Some(&*root);
        let tip = cmd.get_args().next()?.to_str()?.to_owned();
        (at && here).then(|| {
            git(&root, &["reset", "-q", "--soft", &tip]);
            git(&root, &["checkout", "-q", "HEAD", "--", "work.md"]);
            ended(0, "take-tip: taken\n", "")
        })
    });
}

// A commit `subject` changing `file` on branch `on`, HEAD left where it stood.
fn commit_on(root: &Path, on: &str, file: &str, subject: &str) -> String {
    git(root, &["checkout", "-q", on]);
    std::fs::write(root.join(file), format!("{subject}\n")).unwrap();
    git(root, &["add", file]);
    git(root, &["commit", "-q", "-m", subject]);
    let c = git(root, &["rev-parse", "HEAD"]).trim().to_owned();
    git(root, &["checkout", "-q", "main"]);
    c
}

#[test]
fn procedure_take_brings_staging_in_where_the_tree_lacks_the_task_and_keeps_its_edits() {
    let root = repo();
    let dir = feature_at(&root, None, "375-x");
    with_take_tip(&root);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "base"]);
    git(&root, &["branch", "staging"]);
    git(&root, &["branch", "parked"]);
    let handed = commit_on(&root, "staging", "work.md", "375 T06: the conversion");
    let parked = commit_on(&root, "parked", "parked.md", "375 T06's parked work");
    let _ = commit_on(&root, "parked", "other.md", "375 T06: kept by a handout");
    // the session's own uncommitted edit, which the take keeps
    std::fs::write(dir.join("request.md"), "# the request\n\nedited\n").unwrap();
    let take = || run(&root, &["procedure-take", "375", "T06"]);
    let said = take();
    assert_eq!(said.code, 0, "{}", said.stdout);
    assert!(said.stdout.contains("staging's tip"), "{}", said.stdout);
    assert!(
        said.stdout.contains("off staging - left on its ref"),
        "{}",
        said.stdout
    );
    // an exit-0 line reads as success, never as a refusal the close-out's runner would stop on
    assert!(!said.stdout.contains("not taken"), "{}", said.stdout);
    let head = git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
    assert_eq!(head, handed);
    assert!(!git(&root, &["log", "--format=%H"]).contains(&parked));
    let kept = std::fs::read_to_string(dir.join("request.md")).unwrap();
    assert!(kept.contains("edited"), "{kept}");
    // again: taken already, said as success
    let said = take();
    assert!(
        said.code == 0
            && said.stdout.starts_with(
                "procedure-take: taken already - the tree holds 375-T06's 1 commit(s)"
            ),
        "{}",
        said.stdout
    );
    assert!(!said.stdout.contains("nothing taken"), "{}", said.stdout);
    // no commit carries another task
    let said = run(&root, &["procedure-take", "375", "T05"]);
    assert!(
        said.code == 1 && said.stdout.contains("no commit carries 375-T05"),
        "{}",
        said.stdout
    );
    // the wrong count of words
    assert_eq!(run(&root, &["procedure-take", "375"]).code, 2);
}

// A take that refuses is said with its words, the tree unmoved; a tree with no take-tip.sh is said as not run.
#[test]
fn procedure_take_says_a_refused_take_and_moves_nothing() {
    let root = repo();
    feature_at(&root, None, "375-x");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "base"]);
    git(&root, &["branch", "staging"]);
    let _ = commit_on(&root, "staging", "work.md", "375 T06: the conversion");
    let base = git(&root, &["rev-parse", "HEAD"]);
    let said = run(&root, &["procedure-take", "375", "T06"]);
    assert!(
        said.code == 1 && said.stdout.contains("did not run"),
        "{}",
        said.stdout
    );
    told(|cmd| {
        let take = cmd.get_program() != "git";
        take.then(|| ended(1, "", "take-tip: nothing moved: x.md\n"))
    });
    let said = run(&root, &["procedure-take", "375", "T06"]);
    assert!(
        said.code == 1 && said.stdout.contains("nothing moved: x.md"),
        "{}",
        said.stdout
    );
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), base);
}

// A feature no spec directory names is read as its own number, and a tree whose git cannot be read is a failed read, exit 2.
#[test]
fn procedure_take_says_a_tree_it_cannot_read() {
    let root = repo();
    told(|cmd| (cmd.get_program() == "git").then(|| ended(128, "", "fatal: not a git repository")));
    let said = run(&root, &["procedure-take", "999", "T01"]);
    assert!(
        said.code == 2
            && said
                .stdout
                .contains("procedure-take: the task's diff could not be read"),
        "{}",
        said.stdout
    );
}

// A builder's tree closes out only the conversion its own close-out task names, nothing merged into it; while one is held for that
// task, no other tree starts the same close-out.
#[test]
fn procedure_take_passes_the_tree_held_for_the_close_out_task_alone() {
    let root = repo();
    let dir = feature_at(&root, None, "375-x");
    let own = l7r_records::procedure::close_out::title("375", "T06", "SOME_RULE");
    std::fs::write(
        dir.join("tasks.md"),
        format!("- [ ] T06 a conversion\n- [ ] T07 {own}\n"),
    )
    .unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "base"]);
    git(&root, &["branch", "staging"]);
    let _ = commit_on(&root, "staging", "work.md", "375 T06: the conversion");
    let base = git(&root, &["rev-parse", "HEAD"]);
    let other = root.join("b3");
    std::fs::create_dir_all(&other).unwrap();
    let said = |at: &Path, tasks: &[&str]| {
        let tree = l7r_base::builder_pool::Tree {
            tree: at.to_path_buf(),
            feature: "375".to_owned(),
            tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
            since: "2026-12-21T06:00:00Z".to_owned(),
        };
        l7r_base::builder_pool::write(&root.join(".git"), &[tree]).unwrap();
        run(&root, &["procedure-take", "375", "T06"])
    };
    for (at, tasks, want) in [
        (&*root, &[][..], "make paperwork-tree FOR=close-out-375-T06"),
        (
            &*root,
            &["T06"][..],
            "not held for 375-T06's close-out task",
        ),
        (
            &*root,
            &["T07"][..],
            "make builder-done T=T07 F=375 ONTO_STAGING=1",
        ),
        (
            &*other,
            &["T07"][..],
            "is being closed out by its own task 375 T07 in",
        ),
    ] {
        let said = said(at, tasks);
        assert!(
            said.code == 1 && said.stdout.contains(want),
            "{}",
            said.stdout
        );
        assert_eq!(git(&root, &["rev-parse", "HEAD"]), base);
    }
    git(&root, &["merge", "-q", "staging"]);
    let said = said(&root, &["T07"]);
    assert!(
        said.code == 0 && said.stdout.contains("taken already"),
        "{}",
        said.stdout
    );
}
