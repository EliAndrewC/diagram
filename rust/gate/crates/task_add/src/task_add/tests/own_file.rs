// `make task-add` - a task of one file, a feature's or a standalone one: what the file holds, that nothing else tracked
// changes, ids no two filings share, and each way it is refused with nothing left behind.

use karo_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::put;
use karo_records::features::task_file;

use super::super::own_file::{form, Form};
use super::super::wrote::Wrote;
use super::env_of;
use super::{landed, quick_repo, words};
use crate::held::{cites, one_check};

pub(super) const STANDALONE: &str = "specs/open/standalone-tasks";

// A `make quick` over the specs alone: red where a file cites `FR-4..`, as [`crate::held::lint`] is over tasks.md.
fn over_specs(at: &Path) -> (i32, String) {
    let mut said = String::new();
    let mut dirs = vec![at.join("specs")];
    while let Some(dir) = dirs.pop() {
        for path in std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()) {
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            for line in text.lines().filter(|l| cites(l).is_some()) {
                said += &format!("{}:{line}\n", path.display());
            }
        }
    }
    (i32::from(!said.is_empty()), said)
}

// [`quick_repo`] with feature 9001's list, landed.
pub(super) fn world(tag: &str) -> (karo_gate_task_tree::told::Told, PathBuf) {
    let (dir, root) = quick_repo(tag);
    one_check("specs", over_specs);
    put(
        &root,
        "specs/open/features/9001-x/spec.md",
        "# X\n\n**Status**: Open\n",
    );
    task_files(&root.join("specs/open/features/9001-x"), "- [ ] T01 one\n");
    landed(&root);
    (dir, root)
}

// The filing of `title` with `args` after `--form file` and the environment `env`, its kind asked as `make task-add`'s own is
// and `PRIORITY=no` given.
pub(super) fn file(
    root: &Path,
    args: &[&str],
    title: &str,
    env: &[(&str, &str)],
) -> (crate::Reply, Wrote) {
    let mut wrote = Wrote::default();
    let args = words(&[&["--form", "file"], args].concat());
    let env = env_of(env);
    let answered = super::answered(title, &env);
    let said = super::super::cli_into(&args, root, title, &answered, &mut wrote, true);
    (said, wrote)
}

pub(super) fn read(root: &Path, rel: &str) -> task_file::TaskFile {
    let text = std::fs::read_to_string(root.join(rel)).unwrap();
    task_file::read(rel.rsplit('/').next().unwrap(), &text).unwrap()
}

// What git sees changed under specs/, each new file by its path.
pub(super) fn changed(root: &Path) -> String {
    let args = ["status", "--porcelain", "-uall", "--", "specs"];
    String::from_utf8_lossy(&crate::git(root, &args).1).into_owned()
}

#[test]
fn a_standalone_task_and_a_feature_s_are_each_one_new_file() {
    // Asserts TASK_IS_ITS_OWN_FILE.one_file_a_task and TASK_IS_ITS_OWN_FILE.standalone_task.
    let (_dir, root) = world("own-file");
    put_lists(&root);
    let kind = ("TASK_KIND", "mechanism/tooling");
    let (said, wrote) = file(
        &root,
        &["--detection"],
        "a general improvement",
        &[
            kind,
            ("TASK_WAITS", "S4 F9001.T01"),
            ("TASK_FILES", "rust/a rust/b"),
        ],
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    let rel = format!("{STANDALONE}/S1.md");
    assert_eq!(
        said.stdout,
        format!(
            "task-add: S1 filed in {rel}\ntask-add: make quick's checks over it: clean (1 run)\ndetection: standalone S1 is held by no filing hold - the scheduling policy ranks it first after an owed repair and make prioritize's names (477 T626)\ntask-add: given no place on the priority's list (PRIORITY=no)\n"
        )
    );
    let task = read(&root, &rel);
    assert_eq!(task.title, "a general improvement");
    // Asserts TASK_APPROACH_ANSWERED.checklist_by_domain: its section asks tooling work's own items
    let asked = ["**Done, measured.**", "**The search smell.**"].map(|q| task.text.contains(q));
    assert_eq!(asked, [true, false]);
    assert_eq!(task.work_type.as_deref(), Some("Lane"));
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
            "questions=Aim, Lane",
            "rule=none: a test's own task",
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

    super::research::judged(&root);
    // a feature's (its plan.md holds T09), its physical research boxes and its performance questions under the header
    let env = [
        kind,
        ("TASK_BENEFIT", "3 min/day, GUESS"),
        ("TASK_RESEARCH", "physical"),
    ];
    let words = ["9001", "--physical", "--performance"];
    let (said, _) = file(&root, &words, "[perf] the feature's own", &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let rel = "specs/open/features/9001-x/tasks/F9001.T10.md";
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
    // its headings open with the bare id, so its section is the whole of it, not the title alone (T34)
    assert!(!task.text.contains("### F9001"), "{}", task.text);
    let plan =
        karo_records::features::archive::plan_parts::full(&root.join("specs/open/features/9001-x"));
    let section = karo_os::plan_text::task_sections(&plan)["T10"].clone();
    for part in [
        "(<why:",
        "Approach (checklist part A)",
        "Questions: Speed-up, other work (",
    ] {
        assert!(
            section.contains(&format!("### T10 {part}")),
            "{part}: {section}"
        );
    }
    assert!(
        changed(&root).lines().all(|l| l.starts_with("?? ")),
        "{}",
        changed(&root)
    );
    // one filed after it without `FORM=` is a file as well, under the next id, and one after that the id past it
    let line = super::cli(&super::words(&["9001"]), &root, "a second");
    assert!(
        line.stdout
            .contains("T11 filed in specs/open/features/9001-x/tasks/F9001.T11.md"),
        "{}",
        line.stdout
    );
    let (said, _) = file(&root, &["9001"], "and a file's", &[kind]);
    let named = "task-add: T12 filed in specs/open/features/9001-x/tasks/F9001.T12.md\n";
    assert!(said.stdout.contains(named), "{}", said.stderr);
}

// A draft's own header is taken, a field like a known one is warned of, and an unknown one is filed without a word.
#[test]
fn a_draft_s_header_is_taken_and_a_likely_misspelling_warned_of() {
    // Asserts TASK_IS_ITS_OWN_FILE.header_fields_read.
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
    // in a feature `{T}` is the whole id in the header, as `moved-from` or a wait has one, and the bare id in the text
    let draft = "---\nmoved-from: {T}\n---\n\n### {T} Approach\n\n- {T} does it.\n";
    put(&root, "own.md", draft);
    let (said, _) = file(&root, &["9001", "--section", "own.md"], "drafted", &kind);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let task = read(&root, "specs/open/features/9001-x/tasks/F9001.T10.md");
    assert!(task
        .others
        .contains(&("moved-from".to_owned(), "F9001.T10".to_owned())));
    let text = "### T10 Approach\n\n- T10 does it.\n";
    assert!(task.text.starts_with(text), "{}", task.text);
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
pub(super) fn refused(root: &Path, args: &[&str], title: &str, env: &[(&str, &str)], why: &str) {
    let (said, wrote) = file(root, args, title, env);
    assert_eq!(said.code, 2, "{why}: {}{}", said.stdout, said.stderr);
    assert!(said.stderr.contains(why), "{why}: {}", said.stderr);
    assert_eq!(wrote, Wrote::default());
}

pub(super) const KIND: (&str, &str) = ("TASK_KIND", "mechanism/tooling");
// A filing that gives no type, which [`env_of`] would give it.
pub(super) const UNTYPED: (&str, &str) = ("TASK_TYPE", "");

#[test]
fn a_filing_whose_words_cannot_stand_is_refused_with_nothing_written() {
    // Asserts TASK_IS_ITS_OWN_FILE.malformed_reported.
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
    let unknown = "(waits: T09 lands) t";
    refused(&root, &["9001"], unknown, &[KIND], "give WAITS=");
    let fold = [KIND, ("TASK_FOLD_INTO", "T01")];
    refused(&root, &[], "t", &fold, "FOLD_INTO= writes a note");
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
        (&["9001", "--form", "line"][..], "FORM=line is no form"),
        (&["--form"], "FORM= is no form"),
    ] {
        let said = super::cli(&super::words(words), &root, "t");
        assert!(said.stderr.contains(why), "{}", said.stderr);
        assert_eq!(changed(&root), before);
    }
}

// With no `FORM=` a feature's task is a file, whichever caller files it; a filing that names no feature is refused with the usage, no
// standalone task made of it; and a note under a task that is still a line is refused, the list unchanged.
#[test]
fn a_feature_s_task_is_a_file_and_nothing_writes_a_line() {
    // Asserts TASK_IS_ITS_OWN_FILE.one_file_a_task and TASK_IS_ITS_OWN_FILE.standalone_task.
    let (_dir, root) = world("own-file-default");
    let none = env_of(&[]);
    let nine = super::words(&["9001"]);
    let asked = |w: &[&str], env| form(&super::words(w), env).unwrap();
    assert_eq!(asked(&["9001"], &none), Form::File(nine.clone()));
    assert_eq!(asked(&["--performance"], &none), Form::Homeless);
    let fold = env_of(&[("TASK_FOLD_INTO", "T77")]);
    assert_eq!(asked(&["9001"], &fold), Form::Note(nine.clone()));
    let (said, wrote) = super::super::cli_wrote_with(&nine, &root, "a carried find", &none);
    let named = "task-add: T10 filed in specs/open/features/9001-x/tasks/F9001.T10.md\n";
    assert!(said.stdout.contains(named), "{}", said.stderr);
    assert_eq!(wrote.moved.len(), 1);
    let before = changed(&root);
    assert_eq!(before, "?? specs/open/features/9001-x/tasks/F9001.T10.md\n");
    let bare = super::words(&["--performance"]);
    let (usage, _) = super::super::cli_wrote_with(&bare, &root, "no feature named", &none);
    assert!(usage.stderr.starts_with("usage: "), "{}", usage.stderr);
    let (said, _) = super::super::cli_wrote_with(&nine, &root, "a note", &fold);
    let why = "FOLD_INTO=T77 is no open task of 9001-x";
    assert!(
        said.code == 2 && said.stderr.contains(why),
        "{}",
        said.stderr
    );
    assert_eq!(changed(&root), before);
}

#[test]
fn a_filing_with_no_feature_for_it_or_red_in_quick_leaves_nothing() {
    let (_dir, root) = world("own-file-refused");
    put(
        &root,
        "specs/open/features/9002-y/spec.md",
        "# Y\n\n**Status**: Withdrawn\n",
    );
    task_files(&root.join("specs/open/features/9002-y"), "- [x] T01 one\n");
    let before = changed(&root);
    let two = ["9001", "9002"];
    refused(&root, &two, "t", &[KIND], "usage: make task-add");
    refused(&root, &["9003"], "t", &[KIND], "no single feature 9003");
    let closed = "a Closed feature takes no task";
    refused(&root, &["9002"], "t", &[KIND], closed);
    let red = "t cites FR-444";
    let gone = "S1 withdrawn, its file removed: make quick's checks fail";
    refused(&root, &[], red, &[KIND], gone);
    let again = "file it again: make task-add F=9001 KIND=<kind>/<domain> TITLE=";
    refused(&root, &["9001"], red, &[KIND], again);
    assert_eq!(changed(&root), before);
    // no folder left for a file withdrawn, and its id the next one's
    assert!(!root.join(STANDALONE).exists());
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
    let edited: fn(&Path) = |at| std::fs::write(at.join("S1.md"), "more\n").unwrap();
    let removed: fn(&Path) = |at| std::fs::remove_file(at.join("S2.md")).unwrap();
    for (meanwhile, why) in [
        (edited, "S1.md: something else edited S1 while"),
        (removed, "S2.md: No such file"),
    ] {
        one_check("edit", move |at| {
            meanwhile(&at.join(STANDALONE));
            (1, String::new())
        });
        let (said, _) = file(&root, &[], "t", &kind);
        assert_ne!(said.code, 0);
        assert!(said.stderr.contains(why), "{}", said.stderr);
    }
}

// A filing's end: the task's waits read from the title, the hint of a task over the same files, and the hold of a paused
// pool or of a close-out's fix round.
#[test]
fn a_filing_gets_its_waits_the_hint_and_the_hold() {
    let (_dir, root) = world("own-file-ends");
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T01 [touches: rust/a/b.rs] mend it\n",
    );
    let common = karo_text::layout::common_dir(&root).unwrap();
    let env = [
        KIND,
        ("TASK_WAITS", "S4"),
        ("TASK_FILES", "rust/a/b.rs"),
        ("TASK_CLOSE_OUT", "T01"),
        ("TASK_PRIORITY", ""),
    ];
    let title = "(waits: T01 lands) mend it";
    let (said, _) = file(&root, &["9001"], title, &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    // its plan.md holds T09
    let task = read(&root, "specs/open/features/9001-x/tasks/F9001.T10.md");
    assert_eq!(task.title, "mend it");
    assert_eq!(task.waits_on, ["F9001.T01", "S4"]);
    for told in [
        "task-add: T10 and open T01 both name rust/a/b.rs",
        "task-add: 9001 T10 is held from the run list for T01's close-out",
    ] {
        assert!(said.stdout.contains(told), "{told}: {}", said.stdout);
    }
    let held = std::fs::read_to_string(common.join(karo_lane::pool_hold::FILE)).unwrap();
    assert!(held.contains("9001 T10"), "{held}");
}

// The sorts of a hook's work, as a refusal lists them.
pub(super) const HOOK_SORTS: &str = "Hook: new | changed | standing | small change <the numbers of the questions it touches> (docs/process/question-lists/hooks.md)";

// A page of one question, asked of two sorts of work.
const SMALL_LIST: &str = "# A list\n\n| # | The question | A finding | A claim alone |\n|---|---|---|---|\n| 1 | Is it so? | yes | yes |\n\n# The questions\n\n## 1. Is it so?\n\n- **SETTLED BY**: one look.\n- **DEEPER WHEN**: it is not.\n";

// The pages a filing attaches questions from, as this tree holds them; for the two lists of a project's own work, whose pages the tools'
// repository has not, a small one.
pub(super) fn put_lists(root: &Path) {
    let tree = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .unwrap();
    for list in karo_gate_plan::plan::questions::every(tree) {
        let rel = list.page().to_owned();
        put(
            root,
            &rel,
            &std::fs::read_to_string(tree.join(&rel)).unwrap(),
        );
    }
    let own = karo_gate_plan::plan::questions::LISTS.iter();
    for list in own.filter(|l| ["Map", "Research"].contains(&l.of)) {
        put(root, list.page(), SMALL_LIST);
    }
}

// Would catch: a filing that leaves its task without a type or with one of no list, one refused that gives it in its
// SECTION= file, and a tier review's finding filed untyped where no sign shows a type.
#[test]
fn a_filing_gives_its_type() {
    // Asserts TASK_IS_ITS_OWN_FILE.type_owed.
    let (_dir, root) = world("own-file-type");
    put(
        &root,
        "specs/open/features/9002-y/spec.md",
        "# Y\n\n**Status**: Open\n",
    );
    task_files(&root.join("specs/open/features/9002-y"), "- [ ] T01 one\n");
    put(&root, "typed.md", "---\ntype: map\n---\n\nWhy.\n");
    put(&root, "odd.md", "---\ntype: Other\n---\n");
    put(&root, "open.md", "---\ncolor: red\n");
    put_lists(&root);
    landed(&root);
    let before = changed(&root);
    let all = karo_records::features::work_type::all();
    use super::super::subject::BESIDE;
    let ask = format!("a task's file says what its work is on (498 FR-002): give TYPE=, {all}");
    for args in [&[][..], &["9002"]] {
        refused(
            &root,
            args,
            "t",
            &[KIND, UNTYPED],
            &format!("{ask}{BESIDE}, and SORT=, one for each type given that is listed here, as "),
        );
        let shown = format!(
            "{ask}; its line shows TYPE=\"Hook\"{BESIDE}, and SORT=, one for each type given that is listed here, as "
        );
        refused(&root, args, "mend a hook", &[KIND, UNTYPED], &shown);
        let other = [KIND, ("TASK_TYPE", "Hook, Other")];
        refused(
            &root,
            args,
            "t",
            &other,
            "TYPE=: `Other` is no type of work: ",
        );
    }
    let odd = "TYPE=: `Other` is no type of work: ";
    refused(&root, &["--section", "odd.md"], "t", &[KIND, UNTYPED], odd);
    refused(
        &root,
        &["--section", "open.md"],
        "t",
        &[KIND, UNTYPED],
        "give TYPE=, ",
    );
    let none = env_of(&[UNTYPED]);
    let nine = super::words(&["9002"]);
    let (carried, _) = super::super::cli_wrote_with(&nine, &root, "a find", &none);
    assert!(carried.stderr.contains(&ask), "{}", carried.stderr);
    assert_eq!(changed(&root), before);

    let kind_of = |rel: &str| read(&root, rel).work_type.unwrap();
    let typed = [
        KIND,
        ("TASK_TYPE", "speed-up,hook"),
        ("TASK_SORT", "changed"),
    ];
    let (said, _) = file(&root, &[], "t", &typed);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(kind_of(&format!("{STANDALONE}/S1.md")), "Speed-up, Hook");
    let claim = [KIND, UNTYPED, ("TASK_SORT", "a claim alone")];
    let (said, _) = file(&root, &["--section", "typed.md"], "t", &claim);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(kind_of(&format!("{STANDALONE}/S2.md")), "map");
    let (said, _) = super::super::cli_wrote_with(&nine, &root, "a slow hook", &none);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let own = "specs/open/features/9002-y/tasks/F9002.T02.md";
    assert_eq!(kind_of(own), "Hook");
}

// A conversion's file touches its ident's directory.
#[test]
fn a_conversion_s_file_names_its_ident_s_directory() {
    use super::super::procedure::touched;
    let line = "[procedure: process-decision-conversion] convert `SOME_RULE`";
    assert_eq!(touched(line).unwrap(), "docs/process/SOME_RULE");
    assert_eq!(touched("convert `SOME_RULE`"), None);
    let twice = "[procedure: process-decision-conversion] `A_RULE` and `B_RULE`";
    assert_eq!(touched(twice), None);
}

// Catches `make task-add F=standalone`, which a builder's brief and the close-out workflow give, refused as no feature.
// Asserts TASK_IS_ITS_OWN_FILE.standalone_task.
#[test]
fn a_filing_that_names_the_standalone_tasks_home_is_a_standalone_task() {
    let (_dir, root) = world("own-file-home");
    let env = [("TASK_KIND", "mechanism/tooling")];
    let (said, _) = file(&root, &["standalone"], "a general improvement", &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let rel = format!("{STANDALONE}/S1.md");
    assert!(
        said.stdout
            .contains(&format!("task-add: S1 filed in {rel}")),
        "{}",
        said.stdout
    );
    assert_eq!(read(&root, &rel).title, "a general improvement");
}

// Catches a standalone conversion's close-out refused by a feature's cap, or given a feature's id (S1010's hand-in, 2026-12-25: 1503
// standalone tasks against the cap of 100).
// Asserts TASK_IS_ITS_OWN_FILE.standalone_task.
#[test]
fn a_standalone_conversion_s_close_out_is_a_standalone_task_past_any_cap() {
    let (_dir, root) = world("close-out-standalone");
    let home = root.join("specs/open/standalone-tasks");
    let file = |id: &str, dir: &str| {
        let text = format!("---\nid: {id}\ntitle: one\ntype: Lane\n---\n");
        put(
            &root,
            &format!("specs/{dir}/standalone-tasks/{id}.md"),
            &text,
        );
    };
    file("S1", "open");
    for n in 2..150 {
        file(&format!("S{n}"), "closed");
    }
    let filed = || {
        let of = ("standalone", "S1", "X_Y");
        let utc = "2026-12-25T06:00:00Z";
        super::super::close_out::filed((&root, &home), of, utc, &env_of(&[])).unwrap()
    };
    let (own, said) = filed();
    assert_eq!(own, ("standalone".to_owned(), "S150".to_owned()));
    assert!(
        said.contains("standalone S150 filed, the close-out of standalone S1"),
        "{said}"
    );
    let task = std::fs::read_to_string(home.join("S150.md")).unwrap();
    assert!(
        task.contains("title: the close-out of standalone S1, "),
        "{task}"
    );
    // a second hand-in files no second
    assert_eq!(filed(), (own, String::new()));
}

// Asserts RESEARCH_WAITS_ON_SWITCH.asked_at_filing.
#[test]
fn a_filing_s_research_words_are_its_field_as_a_file_and_as_a_line() {
    let (_dir, root) = world("own-file-research");
    super::research::judged(&root);
    let env = [KIND, ("TASK_RESEARCH", "physical")];
    let (said, _) = file(&root, &[], "t", &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let text = std::fs::read_to_string(root.join(STANDALONE).join("S1.md")).unwrap();
    assert!(text.contains("\nresearch: physical\n"), "{text}");
    assert!(text.contains("- [ ] research pass"), "{text}");
    let env = env_of(&[("TASK_RESEARCH", "rendering")]);
    let said = super::super::cli_with(&super::words(&["9001"]), &root, "a search", &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let tasks = super::listed(&root);
    assert!(
        tasks.contains("a search\n      research: rendering\n"),
        "{tasks}"
    );
}

// Asserts GATE_TIME_ATTRIBUTED.parts_with_total.
// Would catch a step of `make task-add` that names none of its time.
#[test]
fn a_filing_names_each_of_its_steps() {
    let (_dir, root) = world("own-file-steps");
    let told = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let to = std::sync::Arc::clone(&told);
    let write = move |e: &karo_os::steps::Ended| to.lock().unwrap().push(e.step.clone());
    let first = ("first", std::time::SystemTime::now());
    let go = || {
        file(
            &root,
            &[],
            "an improvement",
            &[("TASK_KIND", "mechanism/tooling")],
        )
        .0
    };
    let said = karo_os::steps::walk(first, std::sync::Arc::new(write), go, |r| r.code);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let own = [
        "asks", "lists", "rule", "lock", "id", "checks", "commit", "holds",
    ];
    let own = own.map(|s| format!("task-add:{s}"));
    let told = told.lock().unwrap();
    assert_eq!((told[0].as_str(), &told[1..]), ("first", &own[..]));
}
