// The audit over one small tree holding a case of every section and every rule: a citer live, history, an open and a closed task's
// line, the excluded file itself, a sibling's link, a binary record and a symbolic link naming a page, a tracked file gone from disk.

use std::path::Path;

use super::{cli, glob};

fn git(dir: &Path, args: &[&str]) {
    let done = l7r_os::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args),
    )
    .unwrap();
    let (ok, said) = (
        done.status.success(),
        String::from_utf8_lossy(&done.stderr).into_owned(),
    );
    assert!(ok, "{said}");
}

fn put(root: &Path, rel: &str, text: &[u8]) {
    let at = root.join(rel);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

const TASKS: &str = "# Tasks\n- [x] T1 closed, naming old.md\n- [ ] T2 open, naming guide.md\n  and under it stage.json\n## Done\nafter a heading, old.md\n- [X] T3 gen.html\n";

#[test]
fn every_section_reads_its_paths_by_their_live_citations() {
    let dir = crate::checks::scratch("docs-audit");
    let root: &Path = &dir;
    l7r_gate_core::ci::fixtures::held(root, &[]);
    for (path, text) in [
        ("docs/records/session-records/s1/a.md", "x"),
        ("docs/records/session-records/s1/b.md", "x"),
        ("docs/records/session-records/s1/briefs/INDEX.md", "x"),
        ("docs/generated/placement-stages-frozen/p.png", "x"),
        ("docs/generated/placement-stages-frozen/stage.json", "x"),
        ("docs/generated/gen.html", "x"),
        (
            "docs/process/audits/e.md",
            "title\nkind: tool\nkind: other\n",
        ),
        ("docs/process/audits/f.md", "no kind\n"),
        (
            "docs/process/audits/g.md",
            "kind: head\n- [part-1.md](g/part-1.md)\n",
        ),
        ("docs/process/audits/g/part-1.md", "x"),
        ("docs/process/audits/g/part-2.md", "x"),
        ("docs/records/measurements/2026-01-01/run/r.md", "x"),
        ("docs/records/measurements/2026-01-01/run/deep/r2.md", "x"),
        ("docs/records/measurements/2026-01-01/loose.md", "x"),
        ("docs/records/measurements/top.md", "x"),
        ("docs/records/work-budget/w.json", "{}"),
        ("docs/process/ABC/ident.json", "{\"retired\": true}"),
        ("docs/process/DEF/ident.json", "{\"retired\": false}"),
        ("docs/process/Low/page.md", "x"),
        ("docs/records/phase-1-close.md", "x"),
        ("docs/records/run-log.md", "x"),
        ("docs/records/bypass-log.md", "see [the runs](run-log.md)\n"),
        ("docs/guide.md", "guide.md names itself\n"),
        ("docs/old.md", "x"),
        ("docs/linked.md", "x"),
        ("docs/gone.md", "x"),
        (
            "src/code.rs",
            "// a.md and docs/process/audits/e.md, part-2.md\nlet m = \"measurements/2026-01-01/run/\";\n",
        ),
        ("specs/001-x/tasks.md", TASKS),
        ("specs/001-x/plan-done.md", "linked.md old.md\n"),
        ("specs/001-x/archive/x.md", "old.md\n"),
    ] {
        put(root, path, text.as_bytes());
    }
    put(root, "docs/records/m.pkl", b"\0guide.md old.md");
    std::os::unix::fs::symlink("docs/linked.md", root.join("cite-link")).unwrap();
    git(root, &["add", "-A"]);
    std::fs::remove_file(root.join("docs/gone.md")).unwrap();
    let got = cli(&[], root);
    assert_eq!(got.code, 0, "{got:?}");
    let want = "path\tfiles\tverdict\tevidence
docs/records/session-records/s1/a.md\t1\tkeep\tnamed by src/code.rs
docs/records/session-records/s1/b.md\t1\tdelete\tsession c6fd72d1 2026-11-25; cited only by closed tasks, old measurements or the review ledger
docs/records/session-records/s1/briefs/INDEX.md\t1\tdelete\tsession c6fd72d1 2026-11-25; cited only by closed tasks, old measurements or the review ledger
docs/generated/gen.html\t1\tkeep\tnamed by\x20
docs/generated/placement-stages-frozen/p.png\t1\tkeep\tloaded by hamlet-placement.html
docs/generated/placement-stages-frozen/stage.json\t1\tkeep\tnamed by\x20
docs/process/audits/e.md\t1\tkeep\ttool entry, read by l7r-gate check audit-register and make audits
docs/process/audits/f.md\t1\tkeep\t entry, read by l7r-gate check audit-register and make audits
docs/process/audits/g.md\t1\tkeep\thead entry, read by l7r-gate check audit-register and make audits
docs/records/measurements/2026-01-01/loose.md\t1\tdelete\tnamed by no live file
docs/records/measurements/2026-01-01/run/\t2\tkeep\tnamed by src/code.rs
docs/records/measurements/top.md/\t1\tdelete\tnamed by no live file
docs/records/work-budget/\t1\tkeep\tread by rust/gate/crates/cohort/src/open_features/work_budget_view.rs
docs/process/ABC/\t1\tkeep\tretired ident, read by l7r-gate check process-idents
docs/process/DEF/\t1\tkeep\tident, read by l7r-gate check process-idents
docs/gone.md\t1\tdelete\tnamed by no live file
docs/guide.md\t1\tkeep\tnamed by specs/001-x/tasks.md(open)
docs/linked.md\t1\tkeep\tnamed by cite-link
docs/old.md\t1\tdelete\tnamed by no live file
docs/process/Low/page.md\t1\tdelete\tnamed by no live file
docs/process/audits/g/part-1.md\t1\tkeep\tnamed by docs/process/audits/g.md
docs/process/audits/g/part-2.md\t1\tdelete\tnamed by no live file
docs/records/bypass-log.md\t1\tdelete\tnamed by no live file
docs/records/m.pkl\t1\tdelete\tnamed by no live file
docs/records/phase-1-close.md\t1\tkeep\tnamed by F449/spec.md FR-010 (449 GM review open)
docs/records/run-log.md\t1\tkeep\tnamed by docs/records/bypass-log.md
";
    assert_eq!(got.stdout, want);
}

#[test]
fn it_takes_no_arguments_and_needs_a_work_tree() {
    let dir = l7r_gate_core::ci::fixtures::no_repo("docs-audit-door");
    assert_eq!(cli(&["--x".to_owned()], &dir).code, 2);
    let got = cli(&[], &dir.join("none"));
    let said = (got.code, got.stderr.contains("is no git work tree"));
    assert_eq!(said, (1, true), "{got:?}");
}

#[test]
fn a_case_pattern_reads_its_star_across_slashes() {
    assert!(glob("specs/*/archive/*", "specs/a/b/archive/c"));
    assert!(glob("specs/*/x.md", "specs/\u{e9}/x.md"));
    assert!(!glob("specs/*/x.md", "specs/a/y.md"));
    assert!(!glob("docs/a", "docs/b"));
}

// Catches a finished task's own file kept as a live citation, or an open one's not marked open.
#[test]
fn a_task_s_own_file_cites_a_page_only_while_it_is_open() {
    let dir = crate::checks::scratch("docs-audit-own");
    let root: &Path = &dir;
    l7r_gate_core::ci::fixtures::held(root, &[]);
    for (path, text) in [
        ("docs/one.md", "x"),
        ("docs/two.md", "x"),
        ("docs/three.md", "x"),
        ("docs/four.md", "x"),
        ("docs/five.md", "x"),
        ("specs/open/standalone-tasks/S1.md", "one.md\n"),
        ("specs/closed/standalone-tasks/S2.md", "two.md\n"),
        ("specs/open/features/001-x/tasks/F001.T3.md", "three.md\n"),
        (
            "specs/open/features/001-x/tasks/closed/F001.T4.md",
            "four.md\n",
        ),
        ("specs/open/features/001-x/spec.md", "five.md\n"),
    ] {
        put(root, path, text.as_bytes());
    }
    git(root, &["add", "-A"]);
    let said = cli(&[], root).stdout;
    for line in [
        "docs/one.md\t1\tkeep\tnamed by specs/open/standalone-tasks/S1.md(open)\n",
        "docs/two.md\t1\tdelete\tnamed by no live file\n",
        "docs/three.md\t1\tkeep\tnamed by specs/open/features/001-x/tasks/F001.T3.md(open)\n",
        "docs/four.md\t1\tdelete\tnamed by no live file\n",
        "docs/five.md\t1\tkeep\tnamed by specs/open/features/001-x/spec.md\n",
    ] {
        assert!(said.contains(line), "{line} not in:\n{said}");
    }
}
