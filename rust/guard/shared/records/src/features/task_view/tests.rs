// A feature's task files read as lines and plan sections, in the tree and at a revision, beside a feature's list lines.

use super::super::archive::plan_parts;
use super::super::tasks::{all_text, all_text_at, done_text, done_text_at, open_text};
use super::super::waits::landing;
use super::*;
use karo_os::tempdir::TempDir;
use karo_os::tool::ask;

const OPEN: &str = "---\nid: F498.T06\ntitle: the parser\ntype: Task handling\nwaits-on: F498.T04, F498.T05, S118\ntouches: rust/a, rust/b\nkind: speed/tooling\nbugfix: yes\nresearch: rendering\n---\n\nWhy it is.\n";
const LINE: &str = "- [ ] T06 [kind: speed/tooling] [bugfix] [touches: rust/a, rust/b] [waits-on: S118] (waits: T04, T05 land) the parser\n      research: rendering\n";
const CLOSED: &str =
    "---\nid: F498.T03\ntitle: done\ntype: Lane\nwaits-on: F498.T02\n---\n\n### T03 (its own heading)\n\nBuilt.\n";
const CLOSED_LINE: &str = "- [x] T03 [touches: none] (waits: T02 lands) done\n";

fn tree(home: &str) -> TempDir {
    let t = TempDir::new("task-view");
    let put = |rel: &str, text: &str| {
        let p = t.path().join(home).join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    };
    put("tasks.md", "# Tasks\n- [ ] T01 a line\n");
    put("tasks-done.md", "- [x] T02 a done line\n");
    put("plan.md", "# Plan\n\n### T01 (a line)\n\nBy hand.\n");
    put("tasks/F498.T06.md", OPEN);
    put("tasks/closed/F498.T03.md", CLOSED);
    put("tasks/F498.T09.md", "no header\n");
    put(
        "tasks/F498.T10.md",
        "---\nid: F498.T10\ntitle: bare\ntype: Map\n---\n",
    );
    // neither is a task's file of the feature: a picture, and a file deeper than `closed/`
    put("tasks/a.png", "x");
    put("tasks/closed/old/F498.T11.md", CLOSED);
    t
}

#[test]
fn a_feature_s_files_join_its_lines_and_its_plan_in_the_tree_and_at_a_revision() {
    // Asserts TASK_IS_ITS_OWN_FILE.line_not_read.
    for home in ["specs/open/features/498-x", "specs/open/features/498-x"] {
        let t = tree(home);
        let d = t.path().join(home);
        let malformed = format!(
            "- [ ] T09 [malformed] {home}/tasks/F498.T09.md is no task's file: its first line is not `---`\n"
        );
        let open = format!("# Tasks\n{LINE}{malformed}- [ ] T10 [touches: none] bare\n");
        let done = format!("- [x] T02 a done line\n{CLOSED_LINE}");
        assert_eq!(open_text(&d).unwrap(), open);
        assert_eq!(done_text(&d).unwrap(), done);
        assert_eq!(all_text(&d).unwrap(), format!("{open}{done}"));
        let plan = "# Plan\n\n### T01 (a line)\n\nBy hand.\n\n### T06 (the parser)\n\nWhy it is.\n";
        assert_eq!(plan_parts::full(&d), plan);

        let git = |words: &[&str]| {
            assert!(karo_os::testkit::git::run(&t.path().to_string_lossy(), words).ok())
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["add", "."]);
        git(&[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "x",
        ]);
        assert_eq!(
            all_text_at(t.path(), "HEAD", "498"),
            format!("{open}{done}")
        );
        assert_eq!(done_text_at(t.path(), "HEAD", "498-x"), done);
        let read = super::super::archive::files(&d);
        for named in [home.to_owned(), format!("{home}/")] {
            assert_eq!(plan_parts::full_at(&read, t.path(), "HEAD", &named), plan);
        }
        assert!(of_revision(t.path(), "nothing", &["498-x"])[0].is_empty());
    }
}

#[test]
fn a_line_s_waits_are_the_form_the_scheduler_reads() {
    let title = LINE.split_once("T06 ").unwrap().1.lines().next().unwrap();
    let (day, named) = landing(title).unwrap();
    assert!(!day && named("T04") && named("T05") && !named("T06"));
}

#[test]
fn a_file_is_found_by_its_task_and_its_text_headed_once() {
    let t = tree("specs/open/features/498-x");
    let files = of_dir(&t.path().join("specs/open/features/498-x"));
    assert_eq!(own_id(holding(&files, "T6").unwrap()), "T06");
    assert!(holding(&files, "T01").is_none());
    // its own heading stands; a malformed file and an empty text give no section
    let said = |id: &str| section(holding(&files, id).unwrap());
    assert_eq!(said("T03"), "### T03 (its own heading)\n\nBuilt.\n");
    assert_eq!((said("T09"), said("T10")), (String::new(), String::new()));
    assert_eq!(with_sections(String::new(), &files, false), said("T03"));
    assert_eq!(
        with_sections("x".to_owned(), &files, false),
        format!("x\n\n{}", said("T03"))
    );
    assert!(of_dir(t.path()).is_empty());
    // a name that is no task's id is its own
    let odd = Listed {
        path: "specs/open/features/498-x/tasks/notes.md".to_owned(),
        open: true,
        task: Err(vec!["odd".to_owned()]),
    };
    assert_eq!(own_id(&odd), "notes");
}

#[test]
fn a_closed_file_s_line_says_what_closed_it() {
    let t = tree("specs/open/features/498-x");
    let d = t.path().join("specs/open/features/498-x");
    let files = of_dir(&d);
    let fields = [
        (VERIFY, "DONE. seen"),
        (BUILT_INSIDE, "T01"),
        (WITHDRAWN, "2026-12-23: a copy"),
        ("title", "bare, renamed"),
    ];
    close(&d, holding(&files, "T10").unwrap(), &fields).unwrap();
    let line = "- [x] T10 [touches: none] bare, renamed built inside T01 Withdrawn 2026-12-23: a copy\n      verify: DONE. seen\n";
    assert!(done_text(&d).unwrap().ends_with(line));
    // opened again it is as it was but for the other fields, its withdrawal gone
    let files = of_dir(&d);
    reopen_withdrawn(&d, holding(&files, "T10").unwrap()).unwrap();
    let files = of_dir(&d);
    let again = holding(&files, "T10").unwrap();
    assert!(again.open && !super::line(again).contains("Withdrawn"));
    close(&d, again, &fields).unwrap();
    // a file whose header cannot be read, and one that is gone, are not moved
    let why = close(&d, holding(&files, "T09").unwrap(), &fields).unwrap_err();
    assert_eq!(why, "its first line is not `---`");
    assert!(close(&d, holding(&files, "T10").unwrap(), &[]).is_err());
}

#[test]
fn a_line_s_tags_are_read_and_a_quoted_one_is_not() {
    assert_eq!(touches_of(LINE), Some("rust/a, rust/b"));
    assert_eq!(waits_outside(LINE), ["S118"]);
    let title = LINE.split_once("T06 ").unwrap().1;
    assert_eq!(touches_of(title), Some("rust/a, rust/b"));
    for none in ["- [ ] T01 a line [touches: rust/a]", "- [ ] T01", "[open"] {
        assert_eq!(touches_of(none), None);
        assert!(waits_outside(none).is_empty());
    }
}

// The standalone tasks read from their home as a feature's tasks are, in the tree and at a revision beside a feature's; one closed moves to
// the finished ones' folder.
#[test]
fn the_standalone_tasks_are_read_from_their_home_and_closed_out_of_it() {
    // Asserts TASK_IS_ITS_OWN_FILE.standalone_task.
    const HOME: &str = "specs/open/standalone-tasks";
    let t = tree("specs/open/features/498-x");
    let own = |id: &str| {
        format!("---\nid: {id}\ntitle: own\ntype: Lane\ntouches: rust/a\nwaits-on: F498.T06\n---\n\nWhy.\n")
    };
    for (at, id) in [
        ("open", "S2"),
        ("open", "S2a"),
        ("open", "S10"),
        ("closed", "S1"),
    ] {
        let p = t
            .path()
            .join(format!("specs/{at}/standalone-tasks/{id}.md"));
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, own(id)).unwrap();
    }
    let git = |words: &[&str]| {
        assert!(karo_os::testkit::git::run(&t.path().to_string_lossy(), words).ok())
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["add", "."]);
    let as_t = ["-c", "user.name=t", "-c", "user.email=t@t"];
    git(&[&as_t[..], &["commit", "-qm", "a"]].concat());
    let d = t.path().join(HOME);
    let ids = |files: &[Listed], open: bool| -> Vec<String> {
        let lines = lines(files, open);
        let id = |l: &str| super::super::tasks::line_id(l).map(str::to_owned);
        lines.lines().filter_map(id).collect()
    };
    let files = of_dir(&d);
    assert_eq!(ids(&files, true), ["S2", "S2a", "S10"]);
    assert_eq!(ids(&files, false), ["S1"]);
    let line = lines(&files, true);
    let want = "- [ ] S2 [touches: rust/a] [waits-on: F498.T06] own";
    assert!(line.starts_with(want), "{line}");
    let homes = ["open/features/498-x", "open/standalone-tasks"];
    let at = of_revision(t.path(), "HEAD", &homes);
    assert_eq!(ids(&at[0], true), ["T06", "T09", "T10"]);
    assert_eq!(ids(&at[1], true), ["S2", "S2a", "S10"]);

    let file = holding(&files, "S2").unwrap();
    close(&d, file, &[(VERIFY, "DONE. seen")]).unwrap();
    assert!(!d.join("S2.md").exists());
    let closed = t.path().join("specs/closed/standalone-tasks/S2.md");
    assert!(std::fs::read_to_string(closed)
        .unwrap()
        .contains("\nverify: DONE. seen\n"));
    assert_eq!(ids(&of_dir(&d), false), ["S1", "S2"]);
    // and back, from the other folder
    reopen_withdrawn(&d, holding(&of_dir(&d), "S2").unwrap()).unwrap();
    assert_eq!(ids(&of_dir(&d), false), ["S1"]);
    close(&d, holding(&of_dir(&d), "S2").unwrap(), &[]).unwrap();
    assert_eq!(
        super::super::archive::fold(&d, true).unwrap(),
        Vec::<String>::new()
    );
}

const NOTES: &str = "      folded in: mend one\n      folded in: mend two\n";

// Catches a note lost from its task's line, one put after a verify line, one that changes the section a plan review judged, and a
// file's text changed by the notes put into it or taken out.
#[test]
fn folded_notes_stand_under_the_line_and_outside_the_section() {
    let noted = with_notes(OPEN, NOTES).unwrap();
    assert!(noted.ends_with(&format!("---\n\n{NOTES}\nWhy it is.\n")));
    assert_eq!(with_notes(&noted, "").unwrap(), OPEN);
    let bare = "---\nid: F498.T10\ntitle: bare\ntype: Lane\nverify: DONE. x\n---\n";
    let only = with_notes(bare, NOTES).unwrap();
    assert_eq!(notes_of(only.split_once("---\n\n").unwrap().1), (NOTES, ""));
    assert!(with_notes("no header\n", NOTES).is_err());

    let t = tree("specs/open/features/498-x");
    let d = t.path().join("specs/open/features/498-x");
    let write = |name: &str, text: &str| std::fs::write(d.join(name), text).unwrap();
    write("tasks/F498.T06.md", &noted);
    write("tasks/F498.T10.md", &only);
    let files = of_dir(&d);
    let of = |task: &str| holding(&files, task).unwrap();
    assert_eq!(line(of("T6")), format!("{LINE}{NOTES}"));
    assert_eq!(section(of("T06")), "### T06 (the parser)\n\nWhy it is.\n");
    assert_eq!(
        line(of("T10")),
        format!("- [ ] T10 [touches: none] bare\n{NOTES}      verify: DONE. x\n")
    );
    assert_eq!(section(of("T10")), "");
}

#[test]
fn a_task_s_file_is_found_on_the_disk_and_given_a_field() {
    let t = tree("specs/open/features/498-x");
    let d = t.path().join("specs/open/features/498-x");
    let open = d.join("tasks/F498.T06.md");
    assert_eq!(file_of(&d, "T6"), Some((open.clone(), true)));
    let closed = d.join("tasks/closed/F498.T03.md");
    assert_eq!(file_of(&d, "T03"), Some((closed, false)));
    assert_eq!(file_of(&d, "T01"), None);
    set_field(&open, "bugfix", "yes").unwrap();
    set_field(&open, "blocking", "yes").unwrap();
    let text = std::fs::read_to_string(&open).unwrap();
    assert!(text.contains("bugfix: yes\nresearch: rendering\nblocking: yes\n---\n"));
    let headless = set_field(&d.join("tasks/F498.T09.md"), "a", "b").unwrap_err();
    assert!(headless.ends_with("F498.T09.md: its first line is not `---`"));
    assert!(set_field(&d.join("none.md"), "a", "b").is_err());
    assert!(set_field(&d, "a", "b").is_err());
}

// Catches a finding in a file's section placed at a line of plan.md, or at a wrong line of the file.
#[test]
fn a_place_in_a_file_s_section_is_its_line_there() {
    let t = tree("specs/open/features/498-x");
    let d = t.path().join("specs/open/features/498-x");
    std::fs::write(
        d.join("tasks/F498.T06.md"),
        with_notes(OPEN, NOTES).unwrap(),
    )
    .unwrap();
    std::fs::write(
        d.join("tasks/F498.T10.md"),
        "---\nid: F498.T10\ntitle: bare\ntype: Lane\n---\n\n### T10 (own)\n\nBy it.\n",
    )
    .unwrap();
    let files = of_dir(&d);
    let plan = plan_parts::SERIES.full(&d);
    let whole = plan_parts::full(&d);
    let read = |rel: &str| std::fs::read_to_string(t.path().join(rel)).unwrap();
    let at = |words: &str| place_in(&plan, &files, whole.find(words).unwrap(), read);
    assert_eq!(at("By hand."), None);
    let t06 = |line| Some(("tasks/F498.T06.md".to_owned(), line));
    // a heading the file does not have is its title's line
    assert_eq!(at("### T06"), t06(3));
    assert_eq!(at("Why it is."), t06(15));
    assert_eq!(at("By it."), Some(("tasks/F498.T10.md".to_owned(), 9)));
    assert_eq!(place_in(&plan, &files, whole.len(), read), None);

    // the standalone tasks' home has no `tasks/`: its file is named alone
    let home = "specs/open/standalone-tasks";
    let s2 = "---\nid: S2\ntitle: alone\ntype: Lane\n---\n\nWhy.\n";
    std::fs::create_dir_all(t.path().join(home)).unwrap();
    std::fs::write(t.path().join(home).join("S2.md"), s2).unwrap();
    let files = of_dir(&t.path().join(home));
    let end = with_sections(String::new(), &files, true).len() - 2;
    assert_eq!(
        place_in("", &files, end, read),
        Some(("S2.md".to_owned(), 7))
    );
}

// Catches a new task written under another's id or over its file, a tag left in the title, and a malformed file kept.
#[test]
fn a_new_task_is_a_file_that_reads_back_and_writes_over_none() {
    // Asserts TASK_IS_ITS_OWN_FILE.one_file_a_task.
    let t = tree("specs/open/features/498-x");
    let d = t.path().join("specs/open/features/498-x");
    let path = open_new(
        &d,
        "T21",
        "[kind: docs/tooling] [bugfix] mend it [lands-open]",
        "Map",
    )
    .unwrap();
    assert_eq!(path, d.join("tasks/F498.T21.md"));
    let want = "---\nid: F498.T21\ntitle: mend it [lands-open]\ntype: Rule text\nkind: docs/tooling\nbugfix: yes\nresearch: rendering\n---\n\n";
    assert_eq!(std::fs::read_to_string(&path).unwrap(), want);
    assert_eq!(file_of(&d, "T21"), Some((path, true)));
    let twice = open_new(&d, "T21", "another", "Map").unwrap_err();
    assert!(twice.contains("F498.T21.md: "), "{twice}");
    assert!(open_new(&d, "21", "no id", "Map").is_err());
    assert!(!d.join("tasks/F498.21.md").exists());
    // a standalone task stands in its home itself, made with it
    let home = t.path().join("specs/open/standalone-tasks");
    let path = open_new(&home, "S4", "alone", "Map").unwrap();
    assert_eq!(path, home.join("S4.md"));
    // in the new layout with the type its title shows, else the one its writer gives
    let moved = t.path().join("specs/open/features/499-y");
    std::fs::create_dir_all(&moved).unwrap();
    for (dir, id, title, want) in [
        (
            &moved,
            "T01",
            "[kind: docs/tooling] mend a hook",
            "Hook, Rule text",
        ),
        (&moved, "T02", "mend it", "Map"),
        (&home, "S5", "mend it", "Map"),
    ] {
        let path = open_new(dir, id, title, "Map").unwrap();
        let text = std::fs::read_to_string(path).unwrap();
        assert!(text.contains(&format!("\ntype: {want}\n")), "{text}");
    }
}

// Catches a file's research boxes lost, a checkbox below its first heading taken for one, or a line written otherwise than its ticker says.
#[test]
fn a_file_s_research_boxes_are_those_above_its_first_heading() {
    let t = TempDir::new("task-view-boxes");
    let text = "---\nid: S1\ntitle: a\ntype: Lane\n---\n\n      - [ ] one  - [ ] two\n      - [ ] three  put off\nprose\n- [ ] at the margin\n## Next\n      - [ ] below\n";
    let home = t.path().join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(home.join("S1.md"), text).unwrap();
    std::fs::write(home.join("S2.md"), "no header\n").unwrap();
    let held: Vec<String> = of_dir(&home).iter().map(boxes).collect();
    let own = "      - [ ] one  - [ ] two\n      - [ ] three  put off\n";
    assert_eq!(held, [own, ""]);
    let ticked = text.replace("[ ] one  - [ ] two", "[x] one  - [x] two");
    let first = |l: &str| l.replace("[ ] one  - [ ] two", "[x] one  - [x] two");
    assert_eq!(boxes_ticked(text, first), ticked);
    let all = |l: &str| l.replace("[ ]", "[x]");
    let above = ticked.replace("[ ] three", "[x] three");
    assert_eq!(boxes_ticked(text, all), above);
}

// Catches the open tasks and the archived ones each listing the task files for itself.
#[test]
fn every_task_s_text_lists_the_task_files_once() {
    let t = tree("specs/open/features/498-x");
    let d = t.path().join("specs/open/features/498-x");
    let _ = karo_os::held::makes();
    let text = all_text(&d).unwrap();
    assert!(text.contains(LINE) && text.contains(CLOSED_LINE), "{text}");
    assert_eq!(karo_os::held::makes()["task files"], 1);
}

// Catches a task that a held one names by a deferral read as gone, or a call that asks of one task reading every one there is.
#[test]
fn a_call_that_asks_of_a_few_standalone_tasks_holds_those_and_the_ones_they_name() {
    let t = TempDir::new("task-view-named");
    let put = |folder: &str, id: &str, words: &str| {
        let dir = t.path().join("specs").join(folder).join("standalone-tasks");
        std::fs::create_dir_all(&dir).unwrap();
        let text = format!("---\nid: {id}\ntitle: t\ntype: Tool\n---\n\n{words}\n");
        std::fs::write(dir.join(format!("{id}.md")), text).unwrap();
    };
    put("open", "S1", "Filed as S10; lands before S2, S404.");
    put("open", "S10", "after S3");
    put("closed", "S2", "none");
    put("closed", "S3", "after S4");
    put("open", "S4", "too far");
    put("open", "S5", "unnamed");
    let home = t.path().join("specs/open/standalone-tasks");
    let ids = || -> Vec<(String, bool)> {
        let files = of_dir(&home);
        files.iter().map(|f| (f.id().to_owned(), f.open)).collect()
    };
    let held = karo_os::held::held(|| {
        hold_named(&home, &["S1"]);
        ids()
    });
    let want = [("S1", true), ("S2", false), ("S3", false), ("S10", true)];
    assert_eq!(held, want.map(|(id, open)| (id.to_owned(), open)));
    assert_eq!(ids().len(), 6);
    // a call that wants the texts of those alone, finished ones too, holds no task they name; one with no file has every file read
    let own = |asked: &[&str]| {
        karo_os::held::held(|| {
            hold_own(&home, asked);
            ids()
        })
    };
    let want = [("S1", true), ("S2", false)];
    assert_eq!(
        own(&["S2", "S1"]),
        want.map(|(id, open)| (id.to_owned(), open))
    );
    assert_eq!(own(&["S1", "S404"]).len(), 6);
    // and where one task's file stands is asked of no other
    let _ = karo_os::held::makes();
    let at = |id: &str| file_of(&home, id).map(|(p, open)| (p.ends_with(format!("{id}.md")), open));
    assert_eq!(
        (at("S1"), at("S2")),
        (Some((true, true)), Some((true, false)))
    );
    assert_eq!(karo_os::held::makes().get("task files"), None);
    assert_eq!(at("S404"), None);
}

// The lines and the open tasks of standalone tasks asked by name are theirs, and no other file is read; a feature's task, a feature's
// directory and an id with no file are answered as none, so that their reader reads the whole.
#[test]
fn a_standalone_task_s_own_lines_are_read_from_its_file_alone() {
    let t = TempDir::new("own-lines");
    let put = |folder: &str, id: &str| {
        let dir = t.path().join(format!("specs/{folder}/standalone-tasks"));
        std::fs::create_dir_all(&dir).unwrap();
        let text =
            format!("---\nid: {id}\ntitle: the {id}\ntype: Lane\n---\n\n      folded in: a note\n");
        std::fs::write(dir.join(format!("{id}.md")), text).unwrap();
    };
    put("open", "S1");
    put("closed", "S2");
    put("open", "S3");
    let home = t.path().join("specs/open/standalone-tasks");
    let _ = karo_os::held::makes();
    let own = |id: &str| own_lines(&home, id);
    assert!(own("S1").unwrap().starts_with("- [ ] S1 "));
    assert!(own("S2").unwrap().starts_with("- [x] S2 "));
    assert_eq!((own("S404"), own("T1")), (None, None));
    let feature = t.path().join("specs/open/features/9001-x");
    assert_eq!(own_lines(&feature, "S1"), None);
    let asked = std::cell::RefCell::new(Vec::new());
    let read = |name: &str| {
        asked.borrow_mut().push(name.to_owned());
        std::fs::read_to_string(home.join(name)).ok()
    };
    let ids = |ids: &[&str]| -> Vec<String> { ids.iter().map(|i| (*i).to_owned()).collect() };
    let held = open_own_at(&read, &ids(&["S1", "S404"])).unwrap();
    let whole = held.contains("- [ ] S1 ") && held.contains("folded in: a note");
    assert!(whole, "{held}");
    assert!(!held.contains("S3"), "{held}");
    assert_eq!(asked.take(), ["S1.md", "S404.md"]);
    assert_eq!(open_own_at(&read, &ids(&["S1", "T1"])), None);
    assert_eq!(karo_os::held::makes().get("task files"), None);
}
