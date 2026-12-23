// `scripts/take-tip.sh`'s tests (feature 461 T30, plan D11): the coordinator's tree takes a tip with its uncommitted work kept - the
// one step of the retired `land-alone.sh` (its step 7) that tree still needs, run now by `sync-with-main.sh`'s `sync-in` where
// `git pull` would stop on a dirty sectioned file. The take gave up three times on 2026-11-21, each needing a hand merge (451 T105) - the
// review ledger's rows written on both sides, plan.md and tasks.md after the same landing, and at T113's landing an archived section
// beside the tree's new ones - and twice on 2026-11-23 on an archive mark the tree changed only by a blank line (451 T202). Each
// shape is taken; only a piece both sides changed otherwise still gives up, named, nothing moved. Kept in this crate, whose tests ran
// the take inside land-alone's since 451 T88 (its `Cargo.toml` declares the read).

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::put;

use super::tests::has;

// `scripts/take-tip.sh` itself, from the tree this crate is built in.
fn script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../scripts/take-tip.sh")
}

// A shell line in `cwd`, its stdout; it must succeed.
fn sh(cwd: &Path, line: &str) -> String {
    let out = std::process::Command::new("bash")
        .args(["-c", line])
        .current_dir(cwd)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{line}: {err}");
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

// The stub gate's answer to the lookup (`find --paths`, 498 T05): each path of a feature on stdin as its name, directory and file.
const FIND: &str = "if [ \"$1\" = find ]; then sed -nE 's#^(specs/((open|closed)/features/)?([^/]+))/(.+)$#\\4\\t\\1\\t\\5#p'; exit; fi";

// A bare origin, the coordinator's tree `c` and another clone `o` that pushes the tip; each `(rel, text)` of `base` committed and
// pushed from the main checkout before `o` clones it. THE DEVELOP BRANCH LAYOUT (476 T57, step 11's R-S4): `c` is the linked tree
// `diagram/.worktrees/coordinator` of the main checkout `diagram`, whose `.git` is the common directory, and the pool's registry
// names it the coordinator's (D3), where sync-in runs the take; the origin is named by its absolute path, which a linked tree's
// fetch reads from where it stands.
fn world(tag: &str, base: &[(&str, &str)]) -> (l7r_base::tempdir::TempDir, PathBuf, PathBuf) {
    let dir = l7r_gate_core::ci::fixtures::scratch(tag);
    let (m, o) = (dir.join("diagram"), dir.join("o"));
    let c = m.join(".worktrees/coordinator");
    // the checkout's own identity: the take's `git commit-tree` read the machine's `~/.gitconfig` before (451 T312)
    sh(&dir, "git init -q --bare -b main origin.git && git init -q -b main diagram && git -C diagram config user.name t && git -C diagram config user.email t@t");
    // its gate, which answers the lookup alone: not executable, so no archive merge is asked of it
    put(
        &m,
        "scripts/gates/l7r-gate.sh",
        &format!("{FIND}\nexit 1\n"),
    );
    for (rel, text) in base {
        put(&m, rel, text);
    }
    sh(&m, "printf '.worktrees/\\n' > .git/info/exclude && git add -A && git commit -qm base && git remote add origin \"$(cd .. && pwd)/origin.git\" && git push -q origin HEAD:main 2>/dev/null && git worktree add -q --detach .worktrees/coordinator");
    let registry = format!(
        "{{\"trees\": [{{\"tree\": \"{}\", \"feature\": \"\", \"tasks\": [\"coordinator\"], \"since\": \"\"}}]}}\n",
        c.display()
    );
    std::fs::write(m.join(".git/builder-pool.json"), registry).unwrap();
    sh(&dir, "git clone -q origin.git o && git -C o config user.name t && git -C o config user.email t@t");
    (dir, c, o)
}

// The tip: each `(rel, text)` written in `o`, committed and pushed, then fetched by `c`; its sha.
fn tip(c: &Path, o: &Path, files: &[(&str, &str)]) -> String {
    for (rel, text) in files {
        put(o, rel, text);
    }
    sh(
        o,
        "git add -A && git commit -qm tip && git push -q origin HEAD:main 2>/dev/null",
    );
    sh(c, "git fetch -q origin");
    sh(o, "git rev-parse HEAD")
}

// The script run from the tree: (its exit, its stdout and stderr together).
fn take(c: &Path, args: &[&str]) -> (i32, String) {
    let out = std::process::Command::new("bash")
        .arg(script())
        .args(args)
        .current_dir(c)
        .output()
        .unwrap();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr),
    )
}

// `rel` of the tree.
fn read(c: &Path, rel: &str) -> String {
    std::fs::read_to_string(c.join(rel)).unwrap()
}

// `text`'s lines but its blank ones.
fn unblank(text: &str) -> Vec<&str> {
    text.lines().filter(|l| !l.trim().is_empty()).collect()
}

// The line the tick leaves where T1's section was (`plan/sections.rs`'s archive mark).
const MARK: &str =
    "<!-- plan-archive: T1 to T1 moved to plan-done.md, 2026-11-21 (feature 375 FR-044) -->\n";

// The ledger's table head: ten cells, as `settle::COLUMNS` reads a measured row.
const HEAD: &str = "| date | check | subject | verdict | reply | found | fix | applied | wall | tokens |\n|---|---|---|---|---|---|---|---|---|---|\n";

// A measured ledger row of the pass `check` with the wall time `wall`, its `applied or filed as` cell `at`.
fn row(check: &str, wall: &str, at: &str) -> String {
    format!("| 2026-11-21 | {check} | MODE 4: PLAN REVIEW | CLEAR | words | nothing | - | applied or filed as {at} records | {wall} | 1k in (0k cached) / 1k out |\n")
}

// Shapes 1 and 2, the T82-T101 landing: the session's `make ledger-owed` and the landing wrote rows for the same passes (their
// `applied or filed as` cells differ), and the tick archived T1's section and line between the tree's edits of the next ones. The
// tip's rows answer the passes, the tree's other row kept; the tree's text kept, T1's dropped, the tick's mark in its place; and in
// a file no merge knows, the tree's lines that hold the tip's same added line.
#[test]
fn the_tree_takes_a_tip_that_wrote_its_rows_and_archived_beside_its_edits() {
    let plan = "### T0 the section before\n\nT0's words.\n\n### T1 the landing's\n\nT1's words.\n\n### T2 the section after\n\nT2's words.\n";
    let old = row("old-check", "1 s", "x");
    let ledger = format!("{HEAD}{old}");
    let (_dir, c, o) = world(
        "take-tip-rows",
        &[
            ("specs/451-x/plan.md", plan),
            (
                "specs/451-x/tasks.md",
                "- [ ] T0 zero\n- [ ] T1 one\n- [ ] T2 two\n",
            ),
            ("docs/records/review-ledger/2026-11.md", &ledger),
            ("docs/notes.md", "a\n"),
        ],
    );
    // the tree, uncommitted: the session's rows for the two passes and one more, T0's and T2's edits beside T1, a new T3
    let session = |wall: &str| row("spec-fidelity", wall, "451 T1 (CLEAR by its builder)");
    let other = row("quote-check", "9 s", "451 T2");
    let ledger = format!("{HEAD}{old}{}{}{other}", session("56 s"), session("41 s"));
    put(&c, "docs/records/review-ledger/2026-11.md", &ledger);
    let plan = "### T0 the section before\n\nT0's words.\n\nT0's builder's new line.\n\n### T1 the landing's\n\nT1's words.\n\n### T2 the section after, reworded\n\nT2's words.\n\n### T3 a new task\n\nT3's words.\n";
    put(&c, "specs/451-x/plan.md", plan);
    let tasks = "- [ ] T0 zero, reworded\n- [ ] T1 one\n- [ ] T2 two, reworded\n- [ ] T3 three\n";
    put(&c, "specs/451-x/tasks.md", tasks);
    put(&c, "docs/notes.md", "a\nb\nc\n");
    // the tip: its rows for the same passes, T1's section archived to the mark and its line moved out, the same line added
    let landed = |wall: &str| {
        row(
            "spec-fidelity",
            wall,
            "the plan-verdict record (make plan-verdict)",
        )
    };
    let tip_ledger = format!("{HEAD}{old}{}{}", landed("56 s"), landed("41 s"));
    let tip_plan = format!("### T0 the section before\n\nT0's words.\n\n{MARK}### T2 the section after\n\nT2's words.\n");
    let sha = tip(
        &c,
        &o,
        &[
            ("docs/records/review-ledger/2026-11.md", &tip_ledger),
            ("specs/451-x/plan.md", &tip_plan),
            ("specs/451-x/tasks.md", "- [ ] T0 zero\n- [ ] T2 two\n"),
            ("docs/notes.md", "a\nb\n"),
        ],
    );
    // the sectioned files sync-in is owed a take for, and not the plain file
    let (rc, owed) = take(&c, &["--owed", "origin/main"]);
    assert_eq!(rc, 0, "{owed}");
    assert_eq!(
        owed,
        "docs/records/review-ledger/2026-11.md\nspecs/451-x/plan.md\nspecs/451-x/tasks.md\n"
    );
    let (rc, said) = take(&c, &["origin/main"]);
    assert_eq!(rc, 0, "{said}");
    has(&said, "4 of them merged with the tree's uncommitted edits");
    assert_eq!(sh(&c, "git rev-parse HEAD"), sha);
    assert_eq!(
        read(&c, "docs/records/review-ledger/2026-11.md"),
        format!("{tip_ledger}{other}")
    );
    let want = format!("### T0 the section before\n\nT0's words.\n\nT0's builder's new line.\n\n{MARK}### T2 the section after, reworded\n\nT2's words.\n\n### T3 a new task\n\nT3's words.\n");
    assert_eq!(read(&c, "specs/451-x/plan.md"), want);
    let want = "- [ ] T0 zero, reworded\n- [ ] T2 two, reworded\n- [ ] T3 three\n";
    assert_eq!(read(&c, "specs/451-x/tasks.md"), want);
    assert_eq!(read(&c, "docs/notes.md"), "a\nb\nc\n");
    // taken again: the tree already holds it
    let (rc, said) = take(&c, &["origin/main"]);
    assert_eq!(rc, 0, "{said}");
    has(&said, "the tree already holds");
}

// Shape 3, T113's landing (its sides as they were, `take_tip/fixtures/t113-take/`, each piece cut to its first lines): the tick
// archived T113's section and line, its marks left at the end of T112's text, which the tree had rewritten, with T114's new section
// after. Taken as the hand resolution was: the tree's text, T113's section and line dropped, the tick's marks kept - but for one
// blank line the hand resolution put after the marks, where the tick puts none.
#[test]
fn t113_s_landing_is_taken_beside_the_tree_s_new_sections() {
    let side = |name: &str, which: &str| match (name, which) {
        ("plan.md", "base") => include_str!("take_tip/fixtures/t113-take/plan.md.base"),
        ("plan.md", "ours") => include_str!("take_tip/fixtures/t113-take/plan.md.ours"),
        ("plan.md", "theirs") => include_str!("take_tip/fixtures/t113-take/plan.md.theirs"),
        ("plan.md", _) => include_str!("take_tip/fixtures/t113-take/plan.md.resolved"),
        (_, "base") => include_str!("take_tip/fixtures/t113-take/tasks.md.base"),
        (_, "ours") => include_str!("take_tip/fixtures/t113-take/tasks.md.ours"),
        (_, "theirs") => include_str!("take_tip/fixtures/t113-take/tasks.md.theirs"),
        _ => include_str!("take_tip/fixtures/t113-take/tasks.md.resolved"),
    };
    let (_dir, c, o) = world(
        "take-tip-t113",
        &[
            ("specs/451-x/plan.md", side("plan.md", "base")),
            ("specs/451-x/tasks.md", side("tasks.md", "base")),
        ],
    );
    for name in ["plan.md", "tasks.md"] {
        put(&c, &format!("specs/451-x/{name}"), side(name, "ours"));
    }
    tip(
        &c,
        &o,
        &[
            ("specs/451-x/plan.md", side("plan.md", "theirs")),
            ("specs/451-x/tasks.md", side("tasks.md", "theirs")),
        ],
    );
    let (rc, said) = take(&c, &["origin/main"]);
    assert_eq!(rc, 0, "{said}");
    let plan = read(&c, "specs/451-x/plan.md");
    assert_eq!(unblank(&plan), unblank(side("plan.md", "resolved")));
    assert!(!plan.contains("### T113"), "{plan}");
    let archived = plan.matches("<!-- plan-archive: T113 to T1").count();
    assert_eq!(archived, 2, "{plan}");
    assert_eq!(
        read(&c, "specs/451-x/tasks.md"),
        side("tasks.md", "resolved")
    );
}

// T184+T196's landing (`take_tip/fixtures/t196-take/`, the sides as they were, each section cut to its first lines; T187+T191's had
// the same shape on T188-T190's mark): the tick archived T196's section and rewrote the marks after T186's, and the tree's one change
// to T186's mark was the blank line it put after it, before T193's new section. A piece changed only in its blank lines is no change
// of the tree's: taken as the tip has it, T196's section dropped, T193's kept.
#[test]
fn an_archive_mark_the_tree_changed_only_by_a_blank_line_is_taken_from_the_tip() {
    let side = |which: &str| match which {
        "base" => include_str!("take_tip/fixtures/t196-take/plan.md.base"),
        "ours" => include_str!("take_tip/fixtures/t196-take/plan.md.ours"),
        "theirs" => include_str!("take_tip/fixtures/t196-take/plan.md.theirs"),
        _ => include_str!("take_tip/fixtures/t196-take/plan.md.resolved"),
    };
    let (_dir, c, o) = world("take-tip-t196", &[("specs/451-x/plan.md", side("base"))]);
    put(&c, "specs/451-x/plan.md", side("ours"));
    let sha = tip(&c, &o, &[("specs/451-x/plan.md", side("theirs"))]);
    let (rc, said) = take(&c, &["origin/main"]);
    assert_eq!(rc, 0, "{said}");
    assert_eq!(sh(&c, "git rev-parse HEAD"), sha, "the tree holds the tip");
    let plan = read(&c, "specs/451-x/plan.md");
    assert_eq!(unblank(&plan), unblank(side("resolved")));
    assert!(!plan.contains("### T196"), "{plan}");
    assert!(!plan.contains("T186 to T186"), "{plan}");
    assert!(plan.contains("### T193 (the GM"), "{plan}");
}

// A real conflict - the same section changed otherwise on both sides, and a line two ways in a file no merge knows - still gives up,
// every conflict named at once, the section by its task, and nothing moved.
#[test]
fn a_section_both_sides_changed_otherwise_still_gives_up_naming_it() {
    let plan = "### T1 the landing's\n\nT1's words.\n\n### T2 the section after\n\nT2's words.\n";
    let (_dir, c, o) = world(
        "take-tip-conflict",
        &[("specs/451-x/plan.md", plan), ("docs/notes.md", "a\n")],
    );
    let before = sh(&c, "git rev-parse HEAD");
    let ours = "### T1 the landing's\n\nT1's words.\n\n### T2 the section after\n\nT2's words, the tree's.\n";
    put(&c, "specs/451-x/plan.md", ours);
    put(&c, "docs/notes.md", "a\nthe tree's\n");
    let tip_plan = format!("{MARK}### T2 the section after\n\nT2's words, the landing's.\n");
    tip(
        &c,
        &o,
        &[
            ("specs/451-x/plan.md", &tip_plan),
            ("docs/notes.md", "a\nthe landing's\n"),
        ],
    );
    let (rc, said) = take(&c, &["origin/main"]);
    assert_eq!(rc, 1, "{said}");
    has(&said, "take-tip: nothing moved: docs/notes.md - the tip's change and the tree's uncommitted edit conflict: a hunk both changed otherwise; specs/451-x/plan.md - the tip's change and the tree's uncommitted edit conflict: T2's section, changed otherwise on both sides");
    assert_eq!(sh(&c, "git rev-parse HEAD"), before);
    assert_eq!(read(&c, "specs/451-x/plan.md"), ours);
    assert_eq!(read(&c, "docs/notes.md"), "a\nthe tree's\n");
}

// The arbiter's log, appended on both sides (the tree's `make arbiter-ask` row, the tip's settled row): an append-only `.jsonl`
// keeps both sides' new lines, the tree's first; a line both sides wrote is kept once; a line rewritten on both sides conflicts.
#[test]
fn an_append_only_log_appended_on_both_sides_keeps_both() {
    let rel = "specs/451-x/arbiter.jsonl";
    let (_dir, c, o) = world("take-tip-jsonl", &[(rel, "{\"trigger\": \"a\"}\n")]);
    put(
        &c,
        rel,
        "{\"trigger\": \"a\"}\n{\"trigger\": \"same\"}\n{\"trigger\": \"the tree's\"}\n",
    );
    let theirs =
        "{\"trigger\": \"a\"}\n{\"trigger\": \"same\"}\n{\"trigger\": \"the landing's\"}\n";
    tip(&c, &o, &[(rel, theirs)]);
    let (rc, said) = take(&c, &["origin/main"]);
    assert_eq!(rc, 0, "{said}");
    assert_eq!(
        read(&c, rel),
        "{\"trigger\": \"a\"}\n{\"trigger\": \"same\"}\n{\"trigger\": \"the tree's\"}\n{\"trigger\": \"the landing's\"}\n"
    );
    let (_dir, c, o) = world("take-tip-jsonl-rewrite", &[(rel, "{\"trigger\": \"a\"}\n")]);
    put(&c, rel, "{\"trigger\": \"a\", \"by\": \"the tree\"}\n");
    tip(
        &c,
        &o,
        &[(rel, "{\"trigger\": \"a\", \"by\": \"the landing\"}\n")],
    );
    let (rc, said) = take(&c, &["origin/main"]);
    assert_eq!(rc, 1, "{said}");
}

// The tree holding a commit of its own the tip lacks: the take builds the merge of the two without touching the tree - the tip's
// deleted file removed, its clean file written, the dirty one merged - and HEAD has both parents. A merge that conflicts moves nothing.
#[test]
fn a_tree_with_its_own_commit_takes_a_merge_of_the_two() {
    let tasks = "- [ ] T1 one\n- [ ] T2 two\n";
    let base = [
        ("specs/451-x/tasks.md", tasks),
        ("gone.md", "x\n"),
        ("clean.md", "a\n"),
        ("mine.md", "m\n"),
    ];
    let (_dir, c, o) = world("take-tip-merge", &base);
    put(&c, "mine.md", "m, the tree's commit\n");
    sh(&c, "git commit -qam 'the tree' ");
    let own = sh(&c, "git rev-parse HEAD");
    put(
        &c,
        "specs/451-x/tasks.md",
        "- [ ] T1 one, reworded\n- [ ] T2 two\n",
    );
    sh(&o, "git rm -q gone.md");
    let sha = tip(
        &c,
        &o,
        &[
            ("clean.md", "a\nb\n"),
            ("specs/451-x/tasks.md", "- [ ] T1 one\n- [x] T2 two\n"),
        ],
    );
    let (rc, said) = take(&c, &["origin/main"]);
    assert_eq!(rc, 0, "{said}");
    assert_eq!(
        sh(&c, "git rev-parse HEAD^1 HEAD^2"),
        format!("{own}\n{sha}")
    );
    assert!(!c.join("gone.md").exists());
    assert_eq!(read(&c, "clean.md"), "a\nb\n");
    assert_eq!(read(&c, "mine.md"), "m, the tree's commit\n");
    assert_eq!(
        read(&c, "specs/451-x/tasks.md"),
        "- [ ] T1 one, reworded\n- [x] T2 two\n"
    );
    assert_eq!(sh(&c, "git status --porcelain"), "M specs/451-x/tasks.md");
    // the tree's commit and the tip's change one line two ways: nothing moved
    put(&c, "clean.md", "a\nthe tree's\n");
    sh(&c, "git commit -qam 'the tree again'");
    let before = sh(&c, "git rev-parse HEAD");
    tip(&c, &o, &[("clean.md", "a\nb\nthe tip's\n")]);
    let (rc, said) = take(&c, &["origin/main"]);
    assert_eq!(rc, 1, "{said}");
    has(&said, "the tree's commits conflict with");
    assert_eq!(sh(&c, "git rev-parse HEAD"), before);
}

// The directories the tip's moves and deletions emptied go with their files (496 T30), each up to the first that holds anything: on
// 2026-12-18 a take over 494 T40's crate split left `rust/guard/shared/src` with no `Cargo.toml`, a member to the workspace's
// `guard/shared/*`, and every cargo build in the tree failed. A directory holding a file git does not track stays, that file kept.
#[test]
fn a_directory_the_tip_emptied_goes_with_its_files() {
    let base = [
        ("shared/src/lib.rs", "l\n"),
        ("shared/src/deep/er/x.rs", "x\n"),
        ("shared/Cargo.toml", "c\n"),
        ("kept/a.rs", "a\n"),
        ("kept/old/b.rs", "b\n"),
        ("mine/old/c.rs", "c\n"),
    ];
    let (_dir, c, o) = world("take-tip-emptied", &base);
    put(&c, "mine/old/notes.txt", "the tree's\n");
    sh(
        &o,
        "git rm -rq shared/src shared/Cargo.toml kept/old mine/old",
    );
    tip(&c, &o, &[("shared/one/Cargo.toml", "one\n")]);
    let (rc, said) = take(&c, &["origin/main"]);
    assert_eq!(rc, 0, "{said}");
    assert!(!c.join("shared/src").exists());
    assert!(!c.join("kept/old").exists());
    assert_eq!(read(&c, "shared/one/Cargo.toml"), "one\n");
    assert_eq!(read(&c, "kept/a.rs"), "a\n");
    assert_eq!(read(&c, "mine/old/notes.txt"), "the tree's\n");
    assert_eq!(sh(&c, "git status --porcelain"), "?? mine/");
}

// A file the tree had deleted itself, uncommitted, that the tip deletes too: gone on both sides, so gone, its emptied directory with
// it - the take merged the two absences and wrote the file back empty (496 T30).
#[test]
fn a_file_both_sides_deleted_stays_deleted() {
    let base = [("a.md", "a\n"), ("old/b.md", "b\n")];
    let (_dir, c, o) = world("take-tip-both-gone", &base);
    std::fs::remove_file(c.join("old/b.md")).unwrap();
    sh(&o, "git rm -q old/b.md");
    tip(&c, &o, &[("a.md", "a2\n")]);
    let (rc, said) = take(&c, &["origin/main"]);
    assert_eq!(rc, 0, "{said}");
    assert!(!c.join("old/b.md").exists());
    assert!(!c.join("old").exists());
    assert_eq!(read(&c, "a.md"), "a2\n");
    assert_eq!(sh(&c, "git status --porcelain"), "");
}

// `--owed` names only a dirty sectioned file the tip changed: not a dirty one it left, not a dirty plain file it changed; none at
// all where the tree shares no history with the tip; and outside a git checkout the script exits 2.
#[test]
fn owed_names_only_the_dirty_sectioned_files_the_tip_changed() {
    let (dir, c, o) = world(
        "take-tip-owed",
        &[
            ("specs/451-x/tasks.md", "- [ ] T1 one\n"),
            ("specs/451-x/plan.md", "### T1\n"),
            ("specs/451-x/plan-review.json", "{}\n"),
            ("docs/notes.md", "a\n"),
        ],
    );
    for (rel, text) in [
        ("specs/451-x/tasks.md", "- [ ] T1 one, the tree's\n"),
        ("specs/451-x/plan-review.json", "{\"feature\": \"x\"}\n"),
        ("docs/notes.md", "a, the tree's\n"),
    ] {
        put(&c, rel, text);
    }
    tip(
        &c,
        &o,
        &[
            ("specs/451-x/tasks.md", "- [ ] T1 one\n- [ ] T2 two\n"),
            ("specs/451-x/plan.md", "### T1\n\nwords\n"),
            ("docs/notes.md", "a\nb\n"),
        ],
    );
    assert_eq!(
        take(&c, &["--owed", "origin/main"]),
        (0, "specs/451-x/tasks.md\n".to_owned())
    );
    sh(&dir, "git init -q -b main lone && git -C lone commit -q --allow-empty -m lone && git -C lone fetch -q ../origin.git main");
    assert_eq!(
        take(&dir.join("lone"), &["--owed", "FETCH_HEAD"]),
        (0, String::new())
    );
    std::fs::create_dir_all(dir.join("bare")).unwrap();
    assert_eq!(take(&dir.join("bare"), &["origin/main"]).0, 2);
}

// THE ARCHIVE MERGE'S SCRATCH TREE IN THE DEVELOP BRANCH LAYOUT (463 T072, plan D2; today's-clone case removed by 476 T57): where the
// coordinator's commits and the tip's conflict only in a feature's done file, take-tip makes its scratch worktree in the git common
// directory the tree's `l7r-gate layout common` names (asked, never derived): the take run in the linked tree under `.worktrees/`,
// whose common directory is the main checkout's `.git`. The tree's gate is a stub that logs each call, answers `layout common` as
// git does (the resolver's own answers are `rust/gate/programs/rest/src/layout/tests.rs`'s) and refuses `land --merge-archive`, so the take
// stops, nothing moved, and the scratch tree is gone after.
#[test]
fn the_archive_merge_asks_the_resolver_for_its_scratch_tree_s_home() {
    let (dir, tree, o) = world(
        "layout-new",
        &[(
            "specs/465-x/tasks-done.md",
            "# 465-x - ticked\n\n- [x] T1 one\n",
        )],
    );
    let log = dir.join("gate.log");
    let stub = format!(
        "#!/usr/bin/env bash\n{FIND}\necho \"$* | $PWD\" >> '{}'\ncase \"$1\" in\n  layout) git rev-parse --path-format=absolute --git-common-dir ;;\n  *) exit 1 ;;\nesac\n",
        log.display()
    );
    put(&tree, "scripts/gates/l7r-gate.sh", &stub);
    sh(&tree, "chmod +x scripts/gates/l7r-gate.sh && git add -A && git commit -qm gate && git push -q origin HEAD:main 2>/dev/null");
    sh(&o, "git pull -q origin main 2>/dev/null");
    let common = std::fs::canonicalize(dir.join("diagram/.git")).unwrap();
    sh(&tree, "printf -- '- [x] T92 ninety-two\\n' >> specs/465-x/tasks-done.md && git commit -qam 'tick T92'");
    tip(
        &tree,
        &o,
        &[(
            "specs/465-x/tasks-done.md",
            "# 465-x - ticked\n\n- [x] T1 one\n- [x] T240 two-four-oh\n",
        )],
    );
    let before = sh(&tree, "git rev-parse HEAD");
    let (code, out) = take(&tree, &["origin/main"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("nothing moved"), "{out}");
    assert_eq!(sh(&tree, "git rev-parse HEAD"), before);
    let calls = std::fs::read_to_string(&log).unwrap_or_default();
    let lines: Vec<&str> = calls.lines().collect();
    assert_eq!(lines.len(), 2, "{calls}");
    let first = format!("layout common | {}", tree.display());
    assert_eq!(lines[0], first);
    let scratch = format!("land --merge-archive | {}/take-tip-", common.display());
    assert!(lines[1].starts_with(&scratch), "{calls}");
    let trees = sh(&tree, "git worktree list");
    assert!(!trees.contains("/take-tip-"), "{trees}");
    let left = std::fs::read_dir(&common).unwrap().flatten();
    let names: Vec<String> = left
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    let stray = names.iter().any(|n| n.starts_with("take-tip-"));
    assert!(!stray, "{names:?}");
}

// A feature in the new layout (498 T05) is merged as one in today's: its tasks.md, edited on both sides, piece by piece, and its
// done file's conflict between commits by the archive's rule, in a scratch tree that holds that feature and no other. The stub's
// `land --merge-archive` lists what the scratch tree holds and settles the file with both sides' ticks.
#[test]
fn a_feature_in_the_new_layout_is_taken_as_one_in_today_s() {
    let (tasks, done) = (
        "specs/open/features/498-x/tasks.md",
        "specs/open/features/498-x/tasks-done.md",
    );
    let (dir, c, o) = world(
        "take-tip-moved",
        &[
            (tasks, "- [ ] T1 one\n- [ ] T2 two\n"),
            (done, "# ticked\n\n- [x] T0 none\n"),
            ("specs/open/features/499-y/tasks.md", "- [ ] T1 y\n"),
            ("specs/465-z/tasks.md", "- [ ] T1 z\n"),
        ],
    );
    let held = dir.join("held");
    let stub = format!(
        "#!/usr/bin/env bash\n{FIND}\nif [ \"$1\" = layout ]; then git rev-parse --path-format=absolute --git-common-dir; exit; fi\nfind specs -type f | sort > '{}'\nprintf '# ticked\\n\\n- [x] T0 none\\n- [x] T8 tip\\n- [x] T9 tree\\n' > {done}\ngit add {done} && git -c user.name=t -c user.email=t@t commit -q --no-edit\n",
        held.display()
    );
    put(&c, "scripts/gates/l7r-gate.sh", &stub);
    sh(&c, "chmod +x scripts/gates/l7r-gate.sh && git add -A && git commit -qm gate && git push -q origin HEAD:main 2>/dev/null");
    sh(&o, "git pull -q origin main 2>/dev/null");
    put(&c, done, "# ticked\n\n- [x] T0 none\n- [x] T9 tree\n");
    sh(&c, "git commit -qam 'tick T9'");
    put(&c, tasks, "- [ ] T1 one, reworded\n- [ ] T2 two\n");
    tip(
        &c,
        &o,
        &[
            (done, "# ticked\n\n- [x] T0 none\n- [x] T8 tip\n"),
            (tasks, "- [ ] T1 one\n- [x] T2 two\n"),
        ],
    );
    let (code, said) = take(&c, &["origin/main"]);
    assert_eq!(code, 0, "{said}");
    assert_eq!(
        read(&c, done),
        "# ticked\n\n- [x] T0 none\n- [x] T8 tip\n- [x] T9 tree\n"
    );
    assert_eq!(read(&c, tasks), "- [ ] T1 one, reworded\n- [x] T2 two\n");
    let held = std::fs::read_to_string(held).unwrap();
    assert_eq!(held, format!("{done}\n{tasks}\n"));
}

// A gate that cannot say which files are a feature's moves nothing, and its words are shown (498 T05).
#[test]
fn a_gate_that_does_not_answer_the_lookup_moves_nothing() {
    let tasks = "specs/open/features/498-x/tasks.md";
    let (_dir, c, o) = world("take-tip-no-lookup", &[(tasks, "- [ ] T1 one\n")]);
    put(
        &c,
        "scripts/gates/l7r-gate.sh",
        "echo no lookup >&2\nexit 1\n",
    );
    sh(
        &c,
        "git add -A && git commit -qm gate && git push -q origin HEAD:main 2>/dev/null",
    );
    sh(&o, "git pull -q origin main 2>/dev/null");
    put(&c, tasks, "- [ ] T1 one, reworded\n");
    let before = sh(&c, "git rev-parse HEAD");
    tip(&c, &o, &[(tasks, "- [x] T1 one\n")]);
    for args in [&["origin/main"][..], &["--owed", "origin/main"]] {
        let (code, said) = take(&c, args);
        assert_eq!(code, 1, "{said}");
        has(&said, "no lookup");
        has(&said, "nothing moved: l7r-gate find --paths failed");
    }
    assert_eq!(sh(&c, "git rev-parse HEAD"), before);
    assert_eq!(read(&c, tasks), "- [ ] T1 one, reworded\n");
}
