// `make task-add FORM=file` - a task of one file, a feature's or a standalone one: what the file holds, that nothing else tracked
// changes, ids no two filings share, and each way it is refused with nothing left behind.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::put;
use l7r_records::features::task_file;

use super::super::own_file::form;
use super::super::wrote::Wrote;
use super::{common_of, landed, quick_repo, tree, words};
use crate::tests::env_of;

const STANDALONE: &str = "specs/open/standalone-tasks";

// `make quick` over the specs alone: red where a file cites `FR-4..`, as [`super::QUICK_MAKEFILE`]'s lint is over tasks.md.
const OVER_SPECS: &str = "quick:\n\t@! grep -rn 'FR-4[0-9][0-9]' specs\n";

// [`quick_repo`] with feature 9001's list, landed.
fn world(tag: &str) -> (l7r_base::tempdir::TempDir, PathBuf) {
    let (dir, root) = quick_repo(tag);
    put(&root, "Makefile", OVER_SPECS);
    put(&root, "specs/9001-x/spec.md", "# X\n\n**Status**: Open\n");
    put(&root, "specs/9001-x/tasks.md", "- [ ] T01 one\n");
    landed(&root);
    (dir, root)
}

// The filing of `title` with `args` after `--form file` and the environment `env`, its kind asked as `make task-add`'s own is
// and `PRIORITY=no` given.
fn file(root: &Path, args: &[&str], title: &str, env: &[(&str, &str)]) -> (crate::Reply, Wrote) {
    let mut wrote = Wrote::default();
    let args = words(&[&["--form", "file"], args].concat());
    let env = [&[("TASK_PRIORITY", "no")], env].concat();
    let said = super::super::cli_into(&args, root, title, &env_of(&env), &mut wrote, true);
    (said, wrote)
}

fn read(root: &Path, rel: &str) -> task_file::TaskFile {
    let text = std::fs::read_to_string(root.join(rel)).unwrap();
    task_file::read(rel.rsplit('/').next().unwrap(), &text).unwrap()
}

// What git sees changed under specs/, each new file by its path.
fn changed(root: &Path) -> String {
    let args = ["status", "--porcelain", "-uall", "--", "specs"];
    String::from_utf8_lossy(&crate::git(root, &args).1).into_owned()
}

#[test]
fn a_standalone_task_and_a_feature_s_are_each_one_new_file() {
    let (_dir, root) = world("own-file");
    let kind = ("TASK_KIND", "mechanism/tooling");
    let (said, wrote) = file(
        &root,
        &["--detection"],
        "a general improvement",
        &[
            kind,
            ("TASK_TYPE", "mechanism"),
            ("TASK_WAITS", "S4 F9001.T01"),
            ("TASK_FILES", "rust/a rust/b"),
        ],
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    let rel = format!("{STANDALONE}/S1.md");
    assert_eq!(
        said.stdout,
        format!(
            "task-add: S1 filed in {rel}\ntask-add: make quick's checks over it: clean (1 run)\n"
        )
    );
    let task = read(&root, &rel);
    assert_eq!(task.title, "a general improvement");
    assert_eq!(task.work_type.as_deref(), Some("mechanism"));
    assert_eq!(task.waits_on, ["S4", "F9001.T01"]);
    assert_eq!(task.touches, ["rust/a", "rust/b"]);
    let others: Vec<String> = task
        .others
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect();
    assert_eq!(
        others,
        [
            "detection=yes",
            "kind=mechanism/tooling",
            "research=rendering"
        ]
    );
    // the fixture's review tier is `builder`: the plan stub is the text under the header
    assert!(task.text.starts_with("### S1 (<why:"), "{}", task.text);
    assert_eq!(wrote.moved.len(), 1);
    assert_eq!(wrote.moved[0].path, root.join(&rel));
    assert_eq!(changed(&root), format!("?? {rel}\n"));
    // the next id is past it, and past one in the closed folder
    put(&root, "specs/closed/standalone-tasks/S6.md", "x");
    let (next, _) = file(&root, &[], "[odd] another", &[kind]);
    assert!(next.stdout.contains("S7 filed in"), "{}", next.stderr);
    // a bracket that is no tag's form stays the title's
    assert_eq!(
        read(&root, &format!("{STANDALONE}/S7.md")).title,
        "[odd] another"
    );

    // a feature's (its plan.md holds T09), its physical research boxes and its performance questions under the header
    let env = [kind, ("TASK_BENEFIT", "3 min/day, GUESS")];
    let words = ["9001", "--physical", "--performance"];
    let (said, _) = file(&root, &words, "[perf] the feature's own", &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let rel = "specs/9001-x/tasks/F9001.T10.md";
    let task = read(&root, rel);
    let field = |k: &str, v: &str| task.others.contains(&(k.to_owned(), v.to_owned()));
    assert!(
        field("perf", "yes")
            && field("benefit", "3 min/day, GUESS")
            && field("research", "physical")
    );
    assert!(
        task.text.starts_with("      - [ ] research pass"),
        "{}",
        task.text
    );
    assert!(task.text.contains("### F9001.T10 Performance checklist"));
    assert!(
        changed(&root).lines().all(|l| l.starts_with("?? ")),
        "{}",
        changed(&root)
    );
    // a line filed after it takes the next id, and a file after the line the one past that
    let line = super::cli(&super::words(&["9001"]), &root, "a line's");
    assert!(
        line.stdout.contains("T11 filed in specs/9001-x/tasks.md"),
        "{}",
        line.stdout
    );
    let (said, _) = file(&root, &["9001"], "and a file's", &[kind]);
    assert!(said.stdout.contains("F9001.T12 filed"), "{}", said.stderr);
}

// A draft's own header is taken, a field like a known one is warned of, and an unknown one is filed without a word.
#[test]
fn a_draft_s_header_is_taken_and_a_likely_misspelling_warned_of() {
    let (_dir, root) = world("own-file-draft");
    let kind = [("TASK_KIND", "mechanism/tooling")];
    let draft = "---\ntouchs: rust/a\nwaits-on: S3\ncolor: red\nresearch: none\n---\n\n### {T} Approach\n\n6. **The exits.** Green: done.\n";
    put(&root, "draft.md", draft);
    let (said, _) = file(&root, &["--section", "draft.md"], "drafted", &kind);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stderr.starts_with("task-add: no tool reads the field `touchs` of SECTION=draft.md: `touches` misspelled? Filed as written, and ignored\n"), "{}", said.stderr);
    assert!(said.stderr.contains("checklist item 6 routes no red exit"));
    assert!(!said.stderr.contains("color"), "{}", said.stderr);
    let task = read(&root, &format!("{STANDALONE}/S1.md"));
    assert_eq!(task.waits_on, ["S3"]);
    assert!(task.touches.is_empty());
    assert!(task
        .others
        .contains(&("research".to_owned(), "none".to_owned())));
    assert!(task.text.starts_with("### S1 Approach\n"), "{}", task.text);
    // a mistyped tag of the title's is warned of too, and kept in it; any other bracket is the title's without a word
    let (said, _) = file(&root, &[], "[bugifx] [odd] a slip", &kind);
    assert!(
        said.stderr.contains(
            "no tool reads the tag `[bugifx]`: `bugfix` misspelled? Left in the title as written\n"
        ),
        "{}",
        said.stderr
    );
    assert!(!said.stderr.contains("odd"), "{}", said.stderr);
    let task = read(&root, &format!("{STANDALONE}/S2.md"));
    assert_eq!(task.title, "[bugifx] [odd] a slip");
}

// [`file`] refused for `why`, and nothing named as written.
fn refused(root: &Path, args: &[&str], title: &str, env: &[(&str, &str)], why: &str) {
    let (said, wrote) = file(root, args, title, env);
    assert_eq!(said.code, 2, "{why}: {}{}", said.stdout, said.stderr);
    assert!(said.stderr.contains(why), "{why}: {}", said.stderr);
    assert_eq!(wrote, Wrote::default());
}

const KIND: (&str, &str) = ("TASK_KIND", "mechanism/tooling");

#[test]
fn a_filing_whose_words_cannot_stand_is_refused_with_nothing_written() {
    let (_dir, root) = world("own-file-words");
    put(&root, "twice.md", "---\ntitle: another\n---\n");
    put(&root, "open.md", "---\ncolor: red\n");
    let before = changed(&root);
    let kindless = "a task carries the kind of change it makes";
    refused(&root, &[], "t", &[], kindless);
    refused(&root, &[], "", &[KIND], "usage: make task-add");
    let lone = [KIND, ("TASK_WAITS", "T118")];
    let malformed = "the task's file would be malformed: `waits-on` names `T118`";
    refused(&root, &[], "t", &lone, malformed);
    refused(&root, &[], "(waits: T01 lands) t", &[KIND], "give WAITS=");
    for (name, why) in [
        ("TASK_FOLD_INTO", "FOLD_INTO= is a line's"),
        ("TASK_CLOSE_OUT", "CLOSE_OUT= is a line's"),
    ] {
        refused(&root, &[], "t", &[KIND, (name, "T01")], why);
    }
    for (draft, why) in [
        ("none.md", "SECTION=none.md is not a file"),
        ("twice.md", "the field `title` is given twice"),
        ("open.md", "no line `---` ends its header"),
    ] {
        refused(&root, &["--section", draft], "t", &[KIND], why);
    }
    let vague = [KIND, ("QUICK_OK", "x")];
    refused(&root, &[], "t", &vague, "QUICK_OK needs a REASON");
    let docs = [("TASK_KIND", "docs/tooling")];
    refused(&root, &[], "t", &docs, "with its filing checklist");
    assert_eq!(changed(&root), before);
    for (words, why) in [
        (&["--form", "line"][..], "FORM=line is no form"),
        (&["--form"], "FORM= is no form"),
    ] {
        let said = super::cli(&super::words(words), &root, "t");
        assert!(said.stderr.contains(why), "{}", said.stderr);
    }
    assert_eq!(form(&super::words(&["9001"])).unwrap(), None);
}

#[test]
fn a_filing_with_no_feature_for_it_or_red_in_quick_leaves_nothing() {
    let (_dir, root) = world("own-file-refused");
    put(
        &root,
        "specs/9002-y/spec.md",
        "# Y\n\n**Status**: Withdrawn\n",
    );
    put(&root, "specs/9002-y/tasks.md", "- [x] T01 one\n");
    let before = changed(&root);
    let two = ["9001", "9002"];
    refused(&root, &two, "t", &[KIND], "usage: make task-add");
    refused(&root, &["9003"], "t", &[KIND], "no single feature 9003");
    let closed = "a Closed feature takes no task";
    refused(&root, &["9002"], "t", &[KIND], closed);
    let red = "t cites FR-444";
    let gone = "S1 withdrawn, its file removed: make quick's checks fail";
    refused(&root, &[], red, &[KIND], gone);
    let again = "file it again: make task-add F=9001 FORM=file TITLE=";
    refused(&root, &["9001"], red, &[KIND], again);
    assert_eq!(changed(&root), before);
    // no folder left for a file withdrawn, and its id the next one's
    assert!(!root.join("specs/open").exists());
    assert!(!root.join("specs/9001-x/tasks").exists());
    let env = [KIND, ("QUICK_OK", "the cite is another feature's")];
    let (said, _) = file(&root, &[], red, &env);
    let kept = said.stdout.contains("S1 filed") && said.stderr.contains("S1 kept");
    assert!(kept, "{}", said.stderr);
}

// Quick is red and something edits the file meanwhile: it is not taken out, and the filing says so.
#[test]
fn a_file_another_writer_edited_while_quick_ran_is_left() {
    let (_dir, root) = world("own-file-edited");
    let kind = [("TASK_KIND", "mechanism/tooling")];
    for (recipe, why) in [
        (
            "echo more >> specs/open/standalone-tasks/S1.md; false",
            "S1.md: something else edited S1 while",
        ),
        (
            "rm specs/open/standalone-tasks/S2.md; false",
            "S2.md: No such file",
        ),
    ] {
        put(&root, "Makefile", &format!("quick:\n\t@{recipe}\n"));
        let (said, _) = file(&root, &[], "t", &kind);
        assert_ne!(said.code, 0);
        assert!(said.stderr.contains(why), "{}", said.stderr);
    }
}

// Two trees filing at once, tasks of each kind, and an id that stands only on `staging`.
#[test]
fn two_trees_filing_at_once_never_get_one_id() {
    let (_dir, root) = world("own-file-two");
    let other = tree(&root, "b1");
    for args in [&[][..], &["9001"]] {
        let kind = [("TASK_KIND", "mechanism/tooling")];
        let ids: Vec<String> = std::thread::scope(|s| {
            let filings = [&root, &other].map(|at| s.spawn(move || file(at, args, "t", &kind).0));
            let said = filings.map(|f| f.join().unwrap());
            said.map(|r| r.stdout.split(' ').nth(1).unwrap_or(&r.stderr).to_owned())
                .to_vec()
        });
        assert_ne!(ids[0], ids[1]);
        let mut ids = ids;
        ids.sort();
        let want = if args.is_empty() {
            ["S1", "S2"]
        } else {
            ["F9001.T10", "F9001.T11"]
        };
        assert_eq!(ids, want);
    }
    // on a branch alone: another tree's landed file, its reservation gone
    put(&other, &format!("{STANDALONE}/S8.md"), "x");
    put(&other, "specs/9001-x/tasks/closed/F9001.T18.md", "x");
    crate::git(&other, &["add", "-A"]);
    crate::git(&other, &["commit", "-qm", "filed"]);
    crate::git(&other, &["branch", "-f", "staging", "HEAD"]);
    let _ = std::fs::remove_file(common_of(&root).join("task-ids.txt"));
    let kind = [("TASK_KIND", "mechanism/tooling")];
    assert!(file(&root, &[], "t", &kind).0.stdout.contains("S9 filed"));
    assert!(file(&root, &["9001"], "t", &kind)
        .0
        .stdout
        .contains("F9001.T19 filed"));
    // ...and an id that stands is refused wherever it does
    let free = |id: &str| super::super::id::free(&root, id);
    assert_eq!(free("S10"), Ok(()));
    assert_eq!(free("S8").unwrap_err(), format!("S8 is taken at refs/heads/staging ({STANDALONE}/S8.md): an id is never given twice (498 D2)"));
    assert!(free("F9001.T01")
        .unwrap_err()
        .contains("is taken in this tree (specs/9001-x/tasks.md)"));
    put(&root, "specs/closed/standalone-tasks/S9.md", "x");
    assert!(free("S9").unwrap_err().contains("found twice"));
}
