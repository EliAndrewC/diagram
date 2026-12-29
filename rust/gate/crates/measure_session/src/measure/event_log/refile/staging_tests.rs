// A task the tree's tasks.md lacks but `staging`'s holds is the feature's own: a pool tree's tasks.md can be older than the task's filing
// on `staging`, and the fallback rule would then move the feature's own lines to another that has a task of the same id.

use karo_gate_core::ci::fixtures::task_files;
use std::path::Path;
use std::process::Command;

use karo_text::env::Rooted;

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn git(d: &Path, args: &[&str]) {
    let ok = karo_os::spawn::output(
        Command::new("git")
            .arg("-C")
            .arg(d)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args),
    )
    .unwrap()
    .status
    .success();
    assert!(ok, "git {args:?}");
}

#[test]
fn a_task_staging_holds_is_its_feature_s_though_the_tree_lacks_it() {
    let d = crate::checks::scratch("measure-refile-staging");
    karo_gate_core::ci::fixtures::held(&d, &["-b", "main"]);
    task_files(&d.join("specs/open/features/471-a"), "- [ ] T21 x\n");
    task_files(&d.join("specs/open/features/461-b"), "- [ ] T22 y\n");
    git(&d, &["add", "specs"]);
    git(&d, &["commit", "-qm", "base"]);
    git(&d, &["checkout", "-q", "-b", "staging"]);
    task_files(
        &d.join("specs/open/features/471-a"),
        "- [ ] T21 x\n- [ ] T22 z\n",
    );
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-qm", "471 T22 filed"]);
    git(&d, &["checkout", "-q", "main"]);
    // 461 started last before the line: the fallback's feature, which has a T22 of its own
    put(
        &d.join(".git/task-starts.jsonl"),
        "{\"feature\": \"461-b\", \"task\": \"T22\", \"utc\": \"2026-11-10T00:00:00Z\"}\n",
    );
    let ev = d.join("events");
    put(
        &ev.join("471-a.jsonl"),
        "{\"id\":\"x\",\"ev\":\"PreToolUse\",\"t\":\"2026-11-20T00:00:00Z\",\"task\":\"T22\"}\n",
    );
    let a: Vec<String> = [
        "--root",
        &d.display().to_string(),
        "--dir",
        &ev.display().to_string(),
        "--projects",
        &d.join("projects").display().to_string(),
        "--dry-run",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    let r = super::cli_in(&a, Rooted::with(".", &[]).reader());
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.contains("refile: 0 lines moved"), "{}", r.stdout);
    assert!(
        r.stdout.contains("refile: 0 lines left whose task"),
        "{}",
        r.stdout
    );
}

// Catches a standalone task's lines left in the log of the feature that was active, or its own lines moved out of its home's log.
#[test]
fn a_standalone_task_s_lines_go_to_its_home_s_log() {
    let d = crate::checks::scratch("measure-refile-standalone");
    karo_gate_core::ci::fixtures::held(&d, &["-b", "main"]);
    task_files(&d.join("specs/open/features/471-a"), "- [ ] T21 x\n");
    let own = "---\nid: S2\ntitle: two\ntype: Lane\n---\n\nWhy.\n";
    put(&d.join("specs/open/standalone-tasks/S2.md"), own);
    let mut facts = super::Facts::new(&d, &d.join("projects"));
    let home = "standalone-tasks";
    assert_eq!(facts.named("standalone").as_deref(), Some(home));
    assert!(facts.has(home, "S2") && !facts.has(home, "S3") && !facts.has("471-a", "S2"));
    let brief = "BUILDER-BRIEF standalone S2 KIND=fix";
    let to = super::briefed(&mut facts, brief, "471-a", "S2");
    assert_eq!(to.as_deref(), Some(home));
    for (text, id) in [
        (brief, Some("S2")),
        ("work task S2", Some("S2")),
        ("rubric S6, 471 T21", Some("T21")),
        ("rubric S6", None),
    ] {
        let got = super::first(&facts.task_named, text);
        assert_eq!(got.as_deref(), id, "{text}");
    }
}
