//! The archive's cut, its index and its readers over scratch feature directories (451 T537). `GUARD_EDIT_OK`: 451 T537 the new archive
//! module's own tests.

use std::path::Path;

use super::*;
use crate::plan_text::task_sections;
use crate::tempdir::TempDir;

/// A plan section of about `bytes` bytes under `heading`, in lines of 100 bytes as a record's prose stands (its longest line 11,222
/// bytes on 2026-12-08, 477 T201).
fn section(heading: &str, bytes: usize) -> String {
    let line = "word ".repeat(19) + "word\n";
    format!("{heading}\n\n{}\n", line.repeat(bytes / 100))
}

/// A flat plan-done.md: its title, an archive marker, tasks out of id order (a part's name its lowest and highest id), a bundle heading, an Approach heading apart from its
/// task's, a heading with no id, and two sections large enough that the cut makes several parts.
fn flat_plan() -> String {
    let mut t = String::from("# 999-scratch - the plan's finished sections\n\n<!-- plan-archive: archived 2026-11-20 -->\n");
    t += &section("### T10 (the tenth)", 200);
    t += &section("### T2 (the second)", 40_000);
    t += "<!-- plan-archive: archived 2026-11-21 -->\n";
    t += &section("### T3, T4 (bundle)", 300);
    t += &section("### Notes kept with T3's bundle", 100);
    t += &section("### T10 Approach (checklist part A)", 300);
    t += &section("### T7 (the seventh)", 40_000);
    t += &section("### T4 Approach (checklist part A)", 200);
    t
}

fn tasks_done() -> String {
    "# 999-scratch - the ticked tasks\n\n- [x] T2 the second\n      verify: DONE. two\n- [x] T3 the third\n      research: rendering\n- [x] T7 the seventh\n- [x] T10 the tenth\n".to_owned()
}

fn scratch(tag: &str) -> (TempDir, std::path::PathBuf) {
    let t = TempDir::new(&format!("archive-{tag}"));
    let d = t.join("999-scratch");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join(PLAN_DONE), flat_plan()).unwrap();
    std::fs::write(d.join(TASKS_DONE), tasks_done()).unwrap();
    (t, d)
}

/// Every task's own sections, as `make plan-section` finds them, from the whole text.
fn own(text: &str) -> Vec<(String, String)> {
    task_sections(text)
        .into_iter()
        .filter(|(t, s)| {
            let title = s
                .lines()
                .next()
                .unwrap_or("")
                .trim_start_matches('#')
                .trim();
            leading_tasks(title).contains(&t.as_str())
        })
        .collect()
}

#[test]
fn a_split_moves_every_task_whole_and_a_reader_of_one_task_opens_only_its_part() {
    let (_t, d) = scratch("split");
    let before = own(&flat_plan());
    let written = fold(&d, true).unwrap();
    assert!(!d.join(PLAN_DONE).exists() && !d.join(TASKS_DONE).exists());
    // T2 and T7 (40 KB each) larger than the 20,000-byte bound: three parts each of their own, four of the rest, one tasks part
    assert_eq!(written.len(), 10, "{written:?}");
    assert_eq!(written[0], "archive/plan-done/001-T10-T10.md");
    let read = files(&d);
    for (task, text) in &before {
        let opened = task_text(&read, PLAN_DONE, task);
        assert_eq!(task_sections(&opened).get(task), Some(text), "{task}");
        // a task opens its parts alone: T4, in its bundle's part and in the part its own Approach stands in, opens two
        let parts = index(&read)["tasks"][PLAN_DONE][task]
            .as_array()
            .unwrap()
            .len();
        assert!(opened.len() <= parts * MD_BOUND, "{task}");
    }
    // the heading with no id stays with the piece before it, the first marker with the first piece
    assert!(task_text(&read, PLAN_DONE, "T3").contains("### Notes kept with T3's bundle"));
    assert!(text(&read, PLAN_DONE).contains("archived 2026-11-20"));
    let flat = tasks_done();
    let mut lines: Vec<&str> = flat.lines().skip(2).collect();
    let all = text(&read, TASKS_DONE);
    let mut got: Vec<&str> = all
        .lines()
        .filter(|l| !l.starts_with("# ") && !l.is_empty())
        .collect();
    lines.sort_unstable();
    got.sort_unstable();
    assert_eq!(lines, got);
    assert_eq!(
        task_text(&read, TASKS_DONE, "T7")
            .lines()
            .filter(|l| l.starts_with("- ["))
            .count(),
        4
    );
    assert_eq!(ids(&read, TASKS_DONE), ["T2", "T3", "T7", "T10"]);
    assert!(ids(&read, PLAN_DONE).contains(&"T4".to_owned()));
    let paths = paths(&read);
    assert_eq!(paths.len(), 12);
    let note = std::fs::read_to_string(d.join(NOTE)).unwrap();
    assert!(note
        .lines()
        .nth(2)
        .unwrap()
        .starts_with("Load this file when:"));
    assert!(
        note.contains("make plan-section F=999 T=T<n>")
            && note.contains("`plan-done/001-T10-T10.md` |")
            && note.contains("| plan-done.md | ")
            && note.contains("Read the feature's plan-review.json whole, or its parts here")
            && note.contains("WHY: these records grew to megabytes")
    );
    assert!(plan_done_is(&d, &before));
}

#[test]
fn a_piece_whose_lead_continues_the_run_before_it_joins_that_run() {
    // a bundle heading followed by its member's part B (as 451 T352's were): one run, so one part, and the next task, which would fit
    // beside the member's part B alone, in a part of its own
    let mut t = section("### T3, T4 (bundle)", 9_000);
    t += &section("### T4 Approach (checklist part B)", 9_000);
    t += &section("### T5 (the fifth)", 5_000);
    let parts = cut(PLAN_DONE, &t);
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0].2, ["T3", "T4", "T4"]);
    assert_eq!((parts[0].0.as_str(), parts[0].1.as_str()), ("T3", "T4"));
    assert!(parts[0].3.find("### T3, T4") < parts[0].3.find("### T4 Approach"));
    assert_eq!(parts[1].2, ["T5"]);
}

fn plan_done_is(d: &Path, before: &[(String, String)]) -> bool {
    own(&plan_done(d)) == before
}

/// 477 T383: a tick numbers its part after the highest number the index or the disk holds, never by the count of parts. On 2026-12-12
/// the merge f01e2e0a06 renumbered 142-T403 to 144 (a gap at 142), and the next tick, at `parts.len() + 1`, wrote 144-T407 beside
/// it; ten numbers stood twice in 477's plan-done by then.
#[test]
fn a_tick_numbers_its_part_after_the_highest_held_never_by_the_count() {
    let (_t, d) = scratch("gap");
    fold(&d, true).unwrap();
    let mut idx = index(&files(&d));
    let parts = strings(&idx["parts"][PLAN_DONE]);
    let last = parts.last().unwrap().clone();
    assert!(last.starts_with("plan-done/009-"));
    // the merge's renumbering: the last part moved one on, a gap left behind it
    let moved = last.replacen("/009-", "/010-", 1);
    std::fs::rename(d.join(DIR).join(&last), d.join(DIR).join(&moved)).unwrap();
    let text = serde_json::to_string(&idx).unwrap().replace(&last, &moved);
    idx = serde_json::from_str(&text).unwrap();
    std::fs::write(d.join(INDEX), serde_json::to_string(&idx).unwrap()).unwrap();
    // a part on disk the index does not list (477 T381's kind) is a number taken too
    std::fs::write(d.join(DIR).join("plan-done/011-T98-T98.md"), "stray\n").unwrap();
    std::fs::write(
        d.join(PLAN_DONE),
        "# 999-scratch - the plan's finished sections\n\n### T11 (late)\n\nlate\n",
    )
    .unwrap();
    let written = fold(&d, false).unwrap();
    assert_eq!(written, ["archive/plan-done/012-T11-T11.md"]);
    let head = std::fs::read_to_string(d.join(DIR).join("plan-done/012-T11-T11.md")).unwrap();
    assert!(head.contains(", part 12 (T11 to T11)"), "{head}");
}

#[test]
fn a_tail_written_after_the_split_is_folded_into_new_parts_and_read_with_them() {
    let (_t, d) = scratch("tail");
    fold(&d, true).unwrap();
    std::fs::write(
        d.join(PLAN_DONE),
        "# 999-scratch - the plan's finished sections\n\n### T11 (late)\n\nlate\n",
    )
    .unwrap();
    let read = files(&d);
    // before the fold the tail is read beside the parts, by the whole reader and the by-task reader alike
    assert!(text(&read, PLAN_DONE).ends_with("late\n"));
    assert!(task_text(&read, PLAN_DONE, "T11").contains("### T11 (late)"));
    // a tick's fold: archive/ stands, so no force is needed
    let written = fold(&d, false).unwrap();
    assert_eq!(written, ["archive/plan-done/010-T11-T11.md"]);
    assert!(!d.join(PLAN_DONE).exists());
    assert_eq!(
        task_text(&read, PLAN_DONE, "T11")
            .matches("### T11")
            .count(),
        1
    );
}

#[test]
fn a_flat_feature_is_left_flat_unasked_and_a_task_over_the_bound_stands_alone() {
    let (_t, d) = scratch("small");
    // a flat record within the trigger waits for `make archive-split`
    let small = section("### T1 (small)", 2_000) + &section("### T2 (small)", 2_000);
    std::fs::write(d.join(PLAN_DONE), &small).unwrap();
    assert!(fold(&d, false).unwrap().is_empty());
    assert!(d.join(PLAN_DONE).is_file() && !d.join(DIR).exists());
    // the flat layout reads as before: no index, the file whole
    let read = files(&d);
    assert_eq!(text(&read, PLAN_DONE), small);
    assert_eq!(task_text(&read, PLAN_DONE, "T2"), small);
    assert!(ids(&read, PLAN_DONE).is_empty() && paths(&read).is_empty());
    // one task larger than the bound stands in parts of its own, named for it alone
    std::fs::write(d.join(PLAN_DONE), section("### T1 (big)", 2 * MD_BOUND)).unwrap();
    let written = fold(&d, true).unwrap();
    assert_eq!(
        written[..3],
        [
            "archive/plan-done/001-T1-T1.md",
            "archive/plan-done/002-T1-T1.md",
            "archive/plan-done/003-T1-T1.md"
        ]
    );
}

/// 473 T01 (462 T546): a flat record past [`TRIGGER`] folds at a tick unasked, where none stands yet - 449's plan-done.md stood at
/// 1.9 MB on 2026-11-27, waiting on a `make archive-split` nobody ran; one at the trigger, or a small tasks-done.md beside, waits.
#[test]
fn a_flat_record_past_the_trigger_is_folded_unasked() {
    let (_t, d) = scratch("trigger");
    let head = "### T1 (at the trigger)\n\n";
    let at = head.to_owned() + &"x".repeat(TRIGGER - head.len());
    assert_eq!(at.len(), TRIGGER);
    std::fs::write(d.join(PLAN_DONE), &at).unwrap();
    assert!(fold(&d, false).unwrap().is_empty());
    assert!(d.join(PLAN_DONE).is_file() && !d.join(DIR).exists());
    // one byte more: both records folded, the small tasks-done.md with it, as `make archive-split` would
    std::fs::write(d.join(PLAN_DONE), at + "\n").unwrap();
    let written = fold(&d, false).unwrap().join(" ");
    assert!(written.contains("archive/plan-done/"), "{written}");
    assert!(written.contains("archive/tasks-done/"), "{written}");
    assert!(!d.join(PLAN_DONE).exists() && !d.join(TASKS_DONE).exists());
    assert!(text(&files(&d), TASKS_DONE).contains("- [x] T7 the seventh"));
    // a tasks-done.md past it triggers alike
    let (_u, e) = scratch("trigger-tasks");
    std::fs::write(
        e.join(TASKS_DONE),
        "- [x] T1 big\n".to_owned() + &"x".repeat(TRIGGER),
    )
    .unwrap();
    assert!(!fold(&e, false).unwrap().is_empty());
}

#[test]
fn a_part_with_no_header_line_is_read_whole() {
    // a part edited by hand, its header gone: no line of it is dropped as one
    let (_t, d) = scratch("headless");
    fold(&d, true).unwrap();
    let part = d.join(DIR).join("tasks-done/001-T2-T10.md");
    std::fs::write(&part, "- [x] T2 the second\n\n- [x] T3 the third\n").unwrap();
    assert_eq!(
        text(&files(&d), TASKS_DONE),
        "- [x] T2 the second\n\n- [x] T3 the third\n"
    );
}

#[test]
fn a_part_that_cannot_be_written_is_named_and_the_flat_file_kept() {
    let (_t, d) = scratch("unwritable");
    std::fs::create_dir_all(d.join(DIR)).unwrap();
    std::fs::write(
        d.join(DIR).join("plan-done"),
        "a file where the directory goes",
    )
    .unwrap();
    let why = fold(&d, false).unwrap_err();
    assert!(why.contains("archive/plan-done"), "{why}");
    assert!(d.join(PLAN_DONE).is_file());
}

/// 462 T545: a closed task's review entries added as JSON parts are read back for that task beside the flat (live) record, the flat
/// entry over a part's; the index, the note and the paths name them; a part that does not parse is passed over.
#[test]
fn a_review_part_is_read_for_its_task_beside_the_live_record() {
    let (_t, d) = scratch("review");
    fold(&d, true).unwrap();
    let part = json!({"part": "999 - plan-review.json", "blocks": {"### T2 x": {"verdict": "CLEAR"}}, "tasks": {"T2": {"verdict": "CLEAR"}, "T3": {"verdict": "OLD"}}, "block_reviews": [{"blocks": ["### T2 x"], "tasks": ["T2"]}]});
    let cut = vec![(
        "T2".to_owned(),
        "T3".to_owned(),
        vec!["T2".to_owned(), "T3".to_owned()],
        part.to_string(),
    )];
    assert_eq!(
        add_review(&d, cut).unwrap(),
        ["archive/plan-review/001-T2-T3.json"]
    );
    std::fs::write(d.join(REVIEW), json!({"feature": "999-scratch", "blocks": {}, "tasks": {"T3": {"verdict": "CLEAR"}}, "block_reviews": [{"blocks": ["## Summary"]}]}).to_string()).unwrap();
    let read = files(&d);
    let r = review(&read, "T3");
    assert_eq!(r["tasks"]["T3"]["verdict"], "CLEAR");
    assert_eq!(r["tasks"]["T2"]["verdict"], "CLEAR");
    assert_eq!(r["feature"], "999-scratch");
    assert!(r.get("part").is_none());
    assert_eq!(r["block_reviews"].as_array().unwrap().len(), 2);
    // a task no part holds reads the flat record alone
    assert!(review(&read, "T9")["tasks"].get("T2").is_none());
    assert!(paths(&read).contains(&"archive/plan-review/001-T2-T3.json".to_owned()));
    let note = std::fs::read_to_string(d.join(NOTE)).unwrap();
    assert!(
        note.contains("| plan-review.json | 1 | ")
            && note.contains("`plan-review/001-T2-T3.json` | `plan-review/001-T2-T3.json` |")
    );
    std::fs::write(d.join(DIR).join("plan-review/001-T2-T3.json"), "not json").unwrap();
    std::fs::write(d.join(REVIEW), "[]").unwrap();
    assert_eq!(
        review(&read, "T3"),
        json!({"blocks": {}, "tasks": {}, "block_reviews": []})
    );
    // a part that cannot be written is named
    std::fs::remove_dir_all(d.join(DIR).join("plan-review")).unwrap();
    std::fs::write(d.join(DIR).join("plan-review"), "in the way").unwrap();
    assert!(add_review(&d, Vec::new())
        .unwrap_err()
        .contains("archive/plan-review"));
}

/// `git <args>` in `at`, asserted to succeed.
fn git_in(at: &Path, args: &[&str]) -> String {
    let out = crate::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(at)
            .args(args),
    )
    .unwrap();
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// 464 T81: what the archive steps wrote is staged - new parts, the index, the note, a first flat tail and a folded tail's removal -
/// nothing outside a repository, and a held index lock said.
#[test]
fn what_the_archive_wrote_is_staged() {
    // outside a repository: nothing to do
    let (_t, d) = scratch("stage-bare");
    stage(&d).unwrap();
    // a repository whose flat tails are new: both added
    let (t, d) = scratch("stage");
    let root = t.join("999-scratch");
    git_in(&root, &["init", "-q", "-b", "main"]);
    git_in(&root, &["config", "user.email", "t@t"]);
    git_in(&root, &["config", "user.name", "t"]);
    git_in(&root, &["config", "commit.gpgsign", "false"]);
    git_in(&root, &["commit", "-q", "--allow-empty", "-m", "base"]);
    std::fs::write(d.join("other.md"), "not the archive's\n").unwrap();
    stage(&d).unwrap();
    let staged = git_in(&d, &["diff", "--cached", "--name-only"]);
    assert_eq!(staged, "plan-done.md\ntasks-done.md\n");
    git_in(&d, &["commit", "-q", "-m", "tails"]);
    // folded: the parts, the index and the note added, the tails' removal staged, nothing else
    fold(&d, true).unwrap();
    stage(&d).unwrap();
    let status = git_in(
        &d,
        &[
            "status",
            "--porcelain",
            "--no-renames",
            "--untracked-files=all",
        ],
    );
    let loose: Vec<&str> = status.lines().filter(|l| l.starts_with("??")).collect();
    assert_eq!(loose, ["?? other.md"]);
    let staged = [
        "D  plan-done.md",
        "A  archive/index.json",
        "A  archive/INDEX.md",
    ];
    let got: Vec<bool> = staged.iter().map(|l| status.contains(l)).collect();
    assert_eq!(got, [true; 3], "{status}");
    // nothing of the archive's standing or tracked: nothing to add
    let (_e, empty) = scratch("stage-empty");
    std::fs::remove_file(empty.join(PLAN_DONE)).unwrap();
    std::fs::remove_file(empty.join(TASKS_DONE)).unwrap();
    git_in(&empty, &["init", "-q", "-b", "main"]);
    stage(&empty).unwrap();
    // an index lock held: the add fails, said
    std::fs::write(d.join(PLAN_DONE), "a new tail\n").unwrap();
    std::fs::write(d.join(".git/index.lock"), "").unwrap();
    let why = stage(&d).unwrap_err();
    let said = why.starts_with("git add in ") && why.contains("index.lock");
    assert!(said, "{why}");
}

#[test]
fn an_io_error_names_its_path() {
    let r: std::io::Result<()> = Err(std::io::Error::other("full"));
    assert_eq!(
        io(Path::new("specs/x/archive/index.json"), r),
        Err("specs/x/archive/index.json: full".to_owned())
    );
    // each type it is used with: a file read, and a git run
    let read: std::io::Result<String> = Err(std::io::Error::other("gone"));
    assert_eq!(io(Path::new("a"), read).err(), Some("a: gone".to_owned()));
    let ran: std::io::Result<std::process::Output> = Err(std::io::Error::other("no git"));
    assert_eq!(io(Path::new("b"), ran).err(), Some("b: no git".to_owned()));
}

/// 477 T201 (484 spec US4 scenario 3): a feature's records are held within the md-size bar (`l7r-gate check md-size`, 20,000
/// bytes) - a flat record past it folds at a tick unasked, and every part a fold writes is within it, its header line counted: a
/// task larger than the bar is cut at line breaks into parts of its own, each named for it, so its reader still opens it whole.
#[test]
fn every_part_a_fold_writes_is_within_the_md_size_bar() {
    let (_t, d) = scratch("bar");
    let before = own(&flat_plan());
    // the scratch plan-done.md (about 81 KB) is past the bar: a tick's fold, unforced, folds it
    let written = fold(&d, false).unwrap();
    assert!(!written.is_empty() && !d.join(PLAN_DONE).exists());
    for w in &written {
        let n = std::fs::metadata(d.join(w)).unwrap().len();
        assert!(n <= 20_000, "{w} is {n} bytes");
    }
    let read = files(&d);
    for (task, text) in &before {
        let opened = task_text(&read, PLAN_DONE, task);
        assert_eq!(task_sections(&opened).get(task), Some(text), "{task}");
    }
    // T2's 40 KB section stands in parts of its own, each named for T2 alone
    let index = index(&read);
    let t2 = strings(&index["tasks"][PLAN_DONE]["T2"]);
    assert!(t2.len() >= 3, "{t2:?}");
    for part in &t2 {
        let holders: Vec<&String> = index["tasks"][PLAN_DONE]
            .as_object()
            .unwrap()
            .iter()
            .filter(|(_, named)| strings(named).contains(part))
            .map(|(t, _)| t)
            .collect();
        assert_eq!(holders, ["T2"], "{part}");
    }
    assert!(plan_done_is(&d, &before));
}

#[test]
fn the_note_stays_within_the_bar_however_many_parts_a_feature_has() {
    // 477 T214: a row a part ran past the md-size bar as 477 T201's 20,000-byte parts tripled a feature's count (461's note 12,714
    // bytes on 2026-12-08); a row a record holds it whatever the count, index.json listing every part
    let (_t, d) = scratch("note-cap");
    let names = |record: &str| -> Vec<String> {
        (1..=2_000)
            .map(|n| {
                format!(
                    "{}/{n:03}-T{n}-T{}.md",
                    record.trim_end_matches(".md"),
                    n + 1
                )
            })
            .collect()
    };
    let index = json!({"parts": {PLAN_DONE: names(PLAN_DONE), TASKS_DONE: names(TASKS_DONE), REVIEW: ["plan-review/001-T2-T3.json"]}});
    let note = note_text(&d, "999-scratch", &index);
    assert!(note.len() < MD_BOUND, "{}", note.len());
    assert!(note.contains(
        "| plan-done.md | 2000 | 0 | `plan-done/001-T1-T2.md` | `plan-done/2000-T2000-T2001.md` |"
    ));
    assert!(note.contains("| plan-review.json | 1 | 0 | `plan-review/001-T2-T3.json` | `plan-review/001-T2-T3.json` |"));
    // a record with no parts has no row
    let bare = note_text(&d, "999-scratch", &json!({"parts": {}}));
    assert!(!bare.contains("| tasks-done.md |"));
}

/// 477 T354: an eject's untick takes a task out of its tasks-done part - the part kept while another task's piece stands in it, its
/// index entry for that task alone dropped; removed with its index rows and its note row once no piece is left.
#[test]
fn a_task_taken_out_of_a_part_drops_its_entry_and_an_emptied_part_goes() {
    let (_t, d) = scratch("take-out");
    fold(&d, true).unwrap();
    let name = strings(&index(&files(&d))["parts"][TASKS_DONE])[0].clone();
    let part = d.join(DIR).join(&name);
    let text = std::fs::read_to_string(&part).unwrap();
    std::fs::write(
        &part,
        text.replace("- [x] T2 the second\n      verify: DONE. two\n", ""),
    )
    .unwrap();
    assert_eq!(take_out(&d, TASKS_DONE, &name, "T2"), Ok(false));
    let now = index(&files(&d));
    assert!(now["tasks"][TASKS_DONE].get("T2").is_none());
    assert!(now["tasks"][TASKS_DONE].get("T3").is_some());
    let head = text.lines().next().unwrap().to_owned() + "\n\n";
    std::fs::write(&part, head).unwrap();
    assert_eq!(take_out(&d, TASKS_DONE, &name, "T3"), Ok(true));
    assert!(!part.exists());
    let now = index(&files(&d));
    assert_eq!(now["parts"][TASKS_DONE], json!([]));
    assert_eq!(now["tasks"][TASKS_DONE], json!({}));
    assert!(!std::fs::read_to_string(d.join(NOTE))
        .unwrap()
        .contains(&name));
}
