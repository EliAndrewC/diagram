// The tasks archive over scratch texts and directories.

use std::path::Path;

use super::*;
use l7r_os::tempdir::TempDir;

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

const OPEN_TEXT: &str = "# Tasks - feature 9\n\nA paragraph.\n\n## Phase 1\n\n- [x] T2 second\n      research: rendering\n      verify: DONE. two\n- [ ] T3 open\n      research: rendering\n- [x] T1 first\n      research: physical\n      - [x] research pass  - [x] recorded and cited\n\n      a note in a second paragraph\n\n## Phase 2\n\n- [x] T4 its box open\n      research: physical\n      - [x] research pass  - [ ] recorded and cited\n- [ ] GM review (make gm-reviewed F=9) [lands-open]\n      research: rendering\n";

#[test]
fn joined_puts_a_newline_between_and_none_where_there_is_no_archive() {
    assert_eq!(joined("a\n", ""), "a\n");
    assert_eq!(joined("a", "b\n"), "a\nb\n");
    assert_eq!(joined("a\n", "b\n"), "a\nb\n");
    assert_eq!(joined("", "b\n"), "b\n");
}

#[test]
fn archived_reads_a_ticked_id_alone() {
    let done = "# h\n\n- [x] T10 x\n- [x] T1a y\n";
    assert!(archived(done, "T10"));
    assert!(archived(done, "T1a"));
    assert!(!archived(done, "T1"));
    assert!(!archived("- [ ] T5 open\n", "T5"));
    // the literal prefilter: an upper-case tick, a line too short, a box not at column 0
    assert!(archived("- [X] T7\n", "T7"));
    assert!(!archived("- [x] \n- [x]\n", "T7"));
    assert!(!archived(" - [x] T7 indented\n", "T7"));
}

#[test]
fn the_ticked_tasks_move_in_task_order_and_the_rest_stays() {
    let (open, done, ids) = archive_text(OPEN_TEXT, "", "9-x").unwrap();
    assert_eq!(ids, vec!["T1", "T2"]);
    // the open task, the ticked one with a box open, the GM's box, the headings and the prose stay, under the pointer
    assert_eq!(open, format!("# Tasks - feature 9\n\n{POINTER}\n\nA paragraph.\n\n## Phase 1\n\n- [ ] T3 open\n      research: rendering\n\n## Phase 2\n\n- [x] T4 its box open\n      research: physical\n      - [x] research pass  - [ ] recorded and cited\n- [ ] GM review (make gm-reviewed F=9) [lands-open]\n      research: rendering\n"));
    assert_eq!(done, "# 9-x - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)\n\n- [x] T1 first\n      research: physical\n      - [x] research pass  - [x] recorded and cited\n\n      a note in a second paragraph\n- [x] T2 second\n      research: rendering\n      verify: DONE. two\n");
    // what the readers count is unchanged: every box, every ticked one
    let count = |t: &str, pat: &str| t.lines().filter(|l| l.starts_with(pat)).count();
    let all = joined(&open, &done);
    assert_eq!(count(&all, "- ["), count(OPEN_TEXT, "- ["));
    assert_eq!(count(&all, "- [x]"), count(OPEN_TEXT, "- [x]"));
    // ...and a second run moves nothing
    assert_eq!(archive_text(&open, &done, "9-x"), None);
}

#[test]
fn a_later_archive_merges_by_id_and_keeps_its_header_and_a_duplicate() {
    let done = "# kept header\n\n- [x] T1 one\n- [x] T5 five\n      verify: DONE. five\n\n\n";
    let open = "- [x] T3 three\n- [x] T10 ten\n- [x] T5 again\n- [ ] T11 open\n";
    let (open, done, ids) = archive_text(open, done, "9-x").unwrap();
    assert_eq!(ids, vec!["T3", "T5", "T10"]);
    assert_eq!(done, "# kept header\n\n- [x] T1 one\n- [x] T3 three\n- [x] T5 five\n      verify: DONE. five\n- [x] T5 again\n- [x] T10 ten\n");
    // no title: the pointer goes on top
    assert_eq!(open, format!("{POINTER}\n\n- [ ] T11 open\n"));
}

#[test]
fn a_box_with_no_id_in_an_archive_sorts_last_and_the_pointer_is_written_once() {
    let done = "- [ ] stray box\n- [x] T2 two\n";
    let (_, done, _) = archive_text("# T\n- [x] T1 one", done, "9-x").unwrap();
    assert!(done.starts_with("# 9-x - the ticked tasks"));
    assert!(done.ends_with("- [x] T1 one\n- [x] T2 two\n- [ ] stray box\n"));
    // a title with no blank line under it gets one, and a file that has the pointer is not given another
    assert_eq!(
        with_pointer("# T\nbody\n"),
        format!("# T\n\n{POINTER}\n\nbody\n")
    );
    let once = with_pointer("# T\n\nbody\n");
    assert_eq!(with_pointer(&once), once);
}

#[test]
fn a_blank_line_ends_a_block_where_no_indented_line_follows() {
    let open = "- [x] T1 one\n\nprose\n";
    let (kept, done, _) = archive_text(open, "", "9-x").unwrap();
    assert!(done.ends_with("- [x] T1 one\n"));
    assert_eq!(kept, format!("{POINTER}\n\nprose\n"));
    let open = "text\n- [x] T1 one\n      v\n\n## H\n";
    assert_eq!(
        archive_text(open, "", "9-x").unwrap().0,
        format!("{POINTER}\n\ntext\n\n## H\n")
    );
}

#[test]
fn the_directory_forms_read_and_write_both_files() {
    let tmp = TempDir::new("guard-features-tasks");
    let d = tmp.join("specs/open/features/9-x");
    // no tasks.md: nothing is read, nothing moves
    assert_eq!(archive(&d).unwrap(), Vec::<String>::new());
    assert_eq!(all_text(&d).unwrap(), "");
    put(&tmp, "specs/open/features/9-x/tasks.md", "- [ ] T1 open\n");
    assert_eq!(archive(&d).unwrap(), Vec::<String>::new());
    assert!(!d.join(DONE).exists());
    put(
        &tmp,
        "specs/open/features/9-x/tasks.md",
        "- [ ] T1 open\n- [x] T2 done\n",
    );
    assert_eq!(archive(&d).unwrap(), vec!["T2"]);
    assert_eq!(done_text(&d).unwrap(), "# 9-x - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)\n\n- [x] T2 done\n");
    assert_eq!(
        all_text(&d).unwrap(),
        format!("{POINTER}\n\n- [ ] T1 open\n{}", done_text(&d).unwrap())
    );
    // an archive that cannot be written: the error, and tasks.md as it was
    put(&tmp, "specs/open/features/9-x/tasks.md", "- [x] T3 done\n");
    std::fs::remove_file(d.join(DONE)).unwrap();
    std::fs::create_dir(d.join(DONE)).unwrap();
    assert!(archive(&d).is_err());
    assert_eq!(
        std::fs::read_to_string(d.join(OPEN)).unwrap(),
        "- [x] T3 done\n"
    );
    std::fs::remove_dir(d.join(DONE)).unwrap();
    put(
        &tmp,
        "specs/open/features/9-x/tasks-done.md",
        "- [x] T2 done\n",
    );
    assert_eq!(archive(&d).unwrap(), vec!["T3"]);
}

// The ids on two task lines, once each; an indented box and a box with no id read as none.
#[test]
fn taken_names_each_id_on_two_task_lines_once() {
    let text = "- [ ] T126 a\n      research: rendering\n- [x] T2 b\n      - [ ] T126 indented\n- [ ] T126 a\n- [ ] GM review\n- [x] T2 again\n- [ ] T126 third\n- [ ] T12 not T126\n";
    assert_eq!(taken(text), ["T126", "T2"]);
    assert_eq!(line_id("- [X] T7a x"), Some("T7a"));
    assert_eq!(line_id("  - [ ] T7 x"), None);
    assert!(taken("- [ ] T1 a\n- [ ] T2 b\n").is_empty());
}

// Ids of two widths are one id, `T076` and `T76`, named as the later line writes it; a suffix keeps its own.
#[test]
fn ids_of_two_widths_are_one() {
    assert_eq!(
        taken("- [x] T076 a unit\n- [x] T76 a follow-up\n- [ ] T0 x\n- [ ] T00 y\n"),
        ["T76", "T00"]
    );
    assert!(taken("- [ ] T076 a\n- [ ] T076a its half\n- [ ] T760 c\n").is_empty());
    assert_eq!(id_key("T076a"), "T76a");
    assert_eq!(id_key("T0"), "T0");
}

fn git_at(at: &Path, args: &[&str]) {
    let said = l7r_os::testkit::git::run(&at.to_string_lossy(), args);
    assert!(said.ok(), "git {args:?}");
}

// A rev's tasks read whole - its archive's parts in the index's order (a part's header line dropped), then the flat tail, then
// nothing for a part the index names that the rev lacks - and "" for a missing rev, key or a key two directories match.
#[test]
fn all_text_at_reads_the_revs_parts_in_order_then_its_tails() {
    let tmp = TempDir::new("guard-features-all-text-at");
    let root = tmp.path().to_path_buf();
    git_at(&root, &["init", "-q", "-b", "main"]);
    let spec = "specs/open/features/9-scratch";
    put(
        &root,
        &format!("{spec}/tasks.md"),
        "# Tasks\n\n- [ ] T5 open\n",
    );
    put(
        &root,
        &format!("{spec}/tasks-done.md"),
        "- [x] T4 the tail\n",
    );
    put(
        &root,
        &format!("{spec}/archive/index.json"),
        r#"{"parts": {"tasks-done.md": ["2-T3-T3.md", "1-T1-T2.md", "9-gone.md"]}}"#,
    );
    put(
        &root,
        &format!("{spec}/archive/2-T3-T3.md"),
        "# part 2\n\n- [x] T3 third",
    );
    put(
        &root,
        &format!("{spec}/archive/1-T1-T2.md"),
        "# part 1\n\n- [x] T1 first\n- [x] T2 second\n",
    );
    put(&root, "specs/open/features/10-a/tasks.md", "- [ ] T1 a\n");
    put(&root, "specs/open/features/10-b/tasks.md", "- [ ] T1 b\n");
    for args in [
        &["add", "-A"][..],
        &[
            "-c",
            "user.email=t@t",
            "-c",
            "user.name=t",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "-m",
            "base",
        ],
    ] {
        git_at(&root, args);
    }
    // the working tree moves on: the rev's text is read, never the tree's
    put(
        &root,
        &format!("{spec}/tasks.md"),
        "# Tasks\n\n- [ ] T6 later\n",
    );
    assert_eq!(
        all_text_at(&root, "HEAD", "9"),
        "# Tasks\n\n- [ ] T5 open\n- [x] T3 third\n- [x] T1 first\n- [x] T2 second\n- [x] T4 the tail\n"
    );
    assert_eq!(all_text_at(&root, "no-such-rev", "9"), "");
    assert_eq!(all_text_at(&root, "HEAD", "11"), "");
    assert_eq!(all_text_at(&root, "HEAD", "10"), "");
    // the reader of the archive alone at a rev, which the queue asks of `staging`: its parts in the index's order, then its tail;
    // "" for a directory the rev lacks
    assert_eq!(
        done_text_at(&root, "HEAD", "9-scratch"),
        "- [x] T3 third\n- [x] T1 first\n- [x] T2 second\n- [x] T4 the tail\n"
    );
    assert_eq!(done_text_at(&root, "HEAD", "11-none"), "");
    // the features read together answer as each read alone does, a second feature with parts of its own beside the first
    put(
        &root,
        "specs/open/features/12-more/tasks.md",
        "- [ ] T9 more\n",
    );
    put(
        &root,
        "specs/open/features/12-more/archive/index.json",
        r#"{"parts": {"tasks-done.md": ["1-T8.md"]}}"#,
    );
    put(
        &root,
        "specs/open/features/12-more/archive/1-T8.md",
        "# part 1\n\n- [x] T8 eighth\n",
    );
    git_at(&root, &["add", "-A"]);
    git_at(
        &root,
        &[
            "-c",
            "user.email=t@t",
            "-c",
            "user.name=t",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "-m",
            "more",
        ],
    );
    let keys = ["9", "12", "10", "11", "9"];
    let mut texts = super::TextsAt::new(&root, "HEAD");
    texts.prefetch(&keys);
    for k in keys {
        assert_eq!(texts.get(k), all_text_at(&root, "HEAD", k), "{k}");
    }
    assert_eq!(texts.get("12"), "- [ ] T9 more\n- [x] T8 eighth\n");
    assert_eq!(super::TextsAt::new(&root, "no-such-rev").get("12"), "");
}

// Would catch: every feature's texts asked of one git, whose whole reply then stands in memory beside the bodies read of it.
#[test]
fn a_long_batch_is_asked_a_part_at_a_time_and_reads_every_name() {
    use std::os::unix::process::ExitStatusExt as _;
    let asked = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let seen = std::rc::Rc::clone(&asked);
    let was = l7r_os::spawn::answering(Some(std::rc::Rc::new(
        move |_: &std::process::Command, ask: &str| {
            seen.borrow_mut().push(ask.lines().count());
            let reply = ask.lines().map(|n| format!("1111 blob {}\n{n}\n", n.len()));
            Some(std::process::Output {
                status: std::process::ExitStatus::from_raw(0),
                stdout: reply.collect::<String>().into_bytes(),
                stderr: Vec::new(),
            })
        },
    )));
    let rels: Vec<String> = (0..=2 * ASKED_AT_ONCE).map(|n| format!("f{n}")).collect();
    let rels: Vec<&str> = rels.iter().map(String::as_str).collect();
    let mut out = std::collections::HashMap::new();
    batch(Path::new("/"), &mut out, &rels, &|r| format!("r:{r}"));
    batch(Path::new("/"), &mut out, &[], &str::to_owned);
    l7r_os::spawn::answering(was);
    assert_eq!(*asked.borrow(), [ASKED_AT_ONCE, ASKED_AT_ONCE, 1]);
    assert!(rels
        .iter()
        .all(|r| out[*r].as_deref() == Some(&*format!("r:{r}"))));
}

// Would catch: a part git failed on read as files that stand empty.
#[test]
fn a_part_git_fails_on_reads_as_files_that_are_not_there() {
    use std::os::unix::process::ExitStatusExt as _;
    let was = l7r_os::spawn::answering(Some(std::rc::Rc::new(
        |_: &std::process::Command, _: &str| {
            Some(std::process::Output {
                status: std::process::ExitStatus::from_raw(128 << 8),
                stdout: Vec::new(),
                stderr: Vec::new(),
            })
        },
    )));
    let got = blobs(Path::new("/"), "main", "elsewhere", &["a.md"]);
    l7r_os::spawn::answering(was);
    assert_eq!(got["a.md"], None);
}

#[test]
fn parse_batch_keeps_blobs_skips_missing_and_stops_where_the_reply_is_cut_short() {
    let rels = ["a.md", "gone.md", "tree", "b.md", "c.md"];
    let mut out: std::collections::HashMap<String, Option<String>> =
        rels.iter().map(|r| ((*r).to_owned(), None)).collect();
    let reply = b"1111 blob 2\nhi\nr:s/gone.md missing\n2222 tree 1\nx\n3333 blob 9\nshort";
    parse_batch(&mut out, &rels, reply);
    assert_eq!(out["a.md"].as_deref(), Some("hi"));
    assert_eq!(out["gone.md"], None);
    assert_eq!(out["tree"], None);
    assert_eq!(out["b.md"], None);
    assert_eq!(out["c.md"], None);
    let mut none: std::collections::HashMap<String, Option<String>> =
        std::collections::HashMap::new();
    parse_batch(&mut none, &rels, b"");
    assert!(none.is_empty());
}

// The archived tasks at a rev - its archive's parts in the index's order (a part's header line dropped), then the flat tail - read
// from the rev, never the working tree; "" where the rev holds none.
#[test]
fn done_text_at_reads_the_revs_parts_then_its_tail() {
    let tmp = TempDir::new("guard-features-done-text-at");
    let root = tmp.path().to_path_buf();
    git_at(&root, &["init", "-q", "-b", "main"]);
    let spec = "specs/open/features/9-scratch";
    put(
        &root,
        &format!("{spec}/tasks-done.md"),
        "- [x] T4 the tail\n",
    );
    put(
        &root,
        &format!("{spec}/archive/index.json"),
        r#"{"parts": {"tasks-done.md": ["1-T1-T2.md"]}}"#,
    );
    put(
        &root,
        &format!("{spec}/archive/1-T1-T2.md"),
        "# part 1\n\n- [x] T1 first\n",
    );
    for args in [
        &["add", "-A"][..],
        &[
            "-c",
            "user.email=t@t",
            "-c",
            "user.name=t",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "-m",
            "base",
        ],
    ] {
        git_at(&root, args);
    }
    put(&root, &format!("{spec}/tasks-done.md"), "- [x] T9 later\n");
    assert_eq!(
        done_text_at(&root, "HEAD", "9-scratch"),
        "- [x] T1 first\n- [x] T4 the tail\n"
    );
    assert_eq!(done_text_at(&root, "HEAD", "10-none"), "");
}

// A tasks.md rolled over into one part, its text literal: T1 ticked and T2 open in the part, T3 open in tasks.md.
const ROLLED: &str = "# Tasks - feature 9\n\n## Tasks\n\n<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->\n- `tasks/01-t1-to-t2.md`\n<!-- the open tasks' parts end here: a task below it was filed since the last split -->\n\n- [ ] T3 third\n      research: rendering\n- [ ] GM review (make gm-reviewed F=9) [lands-open]\n";
const PART: &str = "<!-- Part 1 of specs/open/features/9-scratch/tasks.md, its open tasks, whole and in order (477 T330); tasks.md lists every part -->\n\n- [x] T1 first\n      research: rendering\n- [ ] T2 second\n      research: rendering\n";
const WHOLE: &str = "# Tasks - feature 9\n\n## Tasks\n\n- [x] T1 first\n      research: rendering\n- [ ] T2 second\n      research: rendering\n- [ ] T3 third\n      research: rendering\n- [ ] GM review (make gm-reviewed F=9) [lands-open]\n";

// The open tasks of a feature whose tasks.md rolled over are read whole, its part in its place - by the working tree's reader and
// at a revision - and the tick's archive takes a ticked task out of the part, dropping it once emptied. A reader of tasks.md alone
// would see neither T1 nor T2, and T1 would never be archived.
#[test]
fn a_rolled_over_tasks_md_is_read_with_its_part_and_archived_from_it() {
    let tmp = TempDir::new("guard-features-tasks-rolled");
    let root = tmp.path().to_path_buf();
    git_at(&root, &["init", "-q", "-b", "main"]);
    let d = root.join("specs/open/features/9-scratch");
    put(&d, "tasks.md", ROLLED);
    put(&d, "tasks/01-t1-to-t2.md", PART);
    assert_eq!(all_text(&d).unwrap(), WHOLE);
    for args in [
        &["add", "-A"][..],
        &[
            "-c",
            "user.email=t@t",
            "-c",
            "user.name=t",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "-m",
            "base",
        ],
    ] {
        git_at(&root, args);
    }
    assert_eq!(all_text_at(&root, "HEAD", "9"), WHOLE);
    assert_eq!(archive(&d).unwrap(), vec!["T1".to_owned()]);
    let part = std::fs::read_to_string(d.join("tasks/01-t1-to-t2.md")).unwrap();
    let ok = !part.contains("T1 first") && part.contains("- [ ] T2 second");
    assert!(ok, "{part}");
    assert!(done_text(&d).unwrap().contains("- [x] T1 first\n"));
    // T2 ticked in its part and archived: the emptied part and the list go
    std::fs::write(
        d.join("tasks/01-t1-to-t2.md"),
        part.replace("- [ ] T2", "- [x] T2"),
    )
    .unwrap();
    assert_eq!(archive(&d).unwrap(), vec!["T2".to_owned()]);
    assert!(!d.join("tasks/01-t1-to-t2.md").exists());
    let now = std::fs::read_to_string(d.join("tasks.md")).unwrap();
    let ok = !now.contains("<!--") && now.contains("- [ ] T3 third");
    assert!(ok, "{now}");
}

// The ticked ids of a text, in either case of the tick, a box not at column 0 none.
#[test]
fn every_ticked_id_is_read_once() {
    let text = "# h\n- [x] T10 a\n- [X] T2 b\n- [ ] T3 c\n  - [x] T4 d\n- [x] T10 again\n- [x] GM review\n";
    let got: Vec<String> = ticked_ids(text).into_iter().collect();
    assert_eq!(got, ["T10", "T2"]);
}

// The ids reserved for a feature, one file in the common directory for every tree of the clone; none outside git.
#[test]
fn a_feature_s_reserved_ids_are_its_own_lines_of_the_common_file() {
    let tmp = TempDir::new("guard-features-reserved");
    let root = std::fs::canonicalize(tmp.path()).unwrap();
    let d = root.join("specs/open/features/9-x");
    std::fs::create_dir_all(&d).unwrap();
    assert!(reserved(&d).is_empty());
    let common = root.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    assert_eq!(reserved_path(&d), Some(common.join(RESERVED)));
    put(
        &common,
        RESERVED,
        "9-x T4\n10-y T5\n9-x T12\n9-x Tx\nbad\n9-x 7\n",
    );
    assert_eq!(reserved(&d), [4, 12]);
}

// The task map and a feature's directory as the rev holds them, never the working tree's.
#[test]
fn a_rev_s_task_map_and_spec_directories_are_the_rev_s() {
    let tmp = TempDir::new("guard-features-moves");
    let root = tmp.path().to_path_buf();
    git_at(&root, &["init", "-q", "-b", "main"]);
    put(&root, "specs/open/features/9-x/tasks.md", "- [ ] T1 a\n");
    let map = super::super::moved::MAP;
    put(&root, map, "9 T1\t10 T2\t2026-12-18\n");
    git_at(&root, &["add", "-A"]);
    let who = ["-c", "user.email=t@t", "-c", "user.name=t"];
    let commit = ["-c", "commit.gpgsign=false", "commit", "-qm", "c"];
    git_at(&root, &[&who[..], &commit[..]].concat());
    put(&root, map, "");
    let mut at = TextsAt::new(&root, "HEAD");
    let moves = at.moves();
    assert_eq!(moves.len(), 1);
    assert_eq!(moves[0].to, ("10".to_owned(), "T2".to_owned()));
    assert!(std::sync::Arc::ptr_eq(&moves, &at.moves()));
    assert!(at.holds("9") && !at.holds("10"));
    assert!(TextsAt::new(&root, "no-such-rev").moves().is_empty());
}

// A task is ticked on a rev where its own box is, or its successor's where the rev's map moved it, or where its closed feature is gone.
#[test]
fn every_task_is_ticked_only_where_each_box_or_its_successor_s_is() {
    let tmp = TempDir::new("guard-features-all-ticked");
    let root = tmp.path().to_path_buf();
    git_at(&root, &["init", "-q", "-b", "main"]);
    put(
        &root,
        "specs/open/features/9-x/tasks.md",
        "- [x] T1 a\n- [ ] T2 b\n",
    );
    let moved = "8 T1\t9 T1\t2026-12-18\n8 T2\t9 T2\t2026-12-18\nS5\t9 T1\t2026-12-25\n8 T4\tS6\t2026-12-25\n";
    put(&root, super::super::moved::MAP, moved);
    git_at(&root, &["add", "-A"]);
    let who = ["-c", "user.email=t@t", "-c", "user.name=t"];
    let commit = ["-c", "commit.gpgsign=false", "commit", "-qm", "c"];
    git_at(&root, &[&who[..], &commit[..]].concat());
    let mut at = TextsAt::new(&root, "HEAD");
    let mut ticked = |key: &str, tasks: &[&str]| {
        let tasks: Vec<String> = tasks.iter().map(|t| (*t).to_owned()).collect();
        all_ticked(&mut at, &tasks, key)
    };
    assert!(ticked("9", &["T1"]) && ticked("9", &["T1", "9:T1"]));
    assert!(!ticked("9", &["T1", "T2"]) && !ticked("9", &[]));
    // moved: read at its successor; left by the move, its feature's directory gone: closed; a feature the rev does not know: open
    assert!(ticked("8", &["T1"]) && !ticked("8", &["T2"]) && ticked("8", &["T3"]));
    assert!(!ticked("7", &["T1"]));
    // a standalone task moved into a feature is read there, and one that is no file yet is open though others were moved out
    assert!(ticked("standalone", &["S5"]) && !ticked("standalone", &["S7"]));
    assert!(!ticked("8", &["T4"]));
}
