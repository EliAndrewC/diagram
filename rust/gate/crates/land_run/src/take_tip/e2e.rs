// The script itself run over real trees, four times (491 T60): it is bash and Python over git, so nothing stands in for it. Each run's
// trees hold every shape it can be asked at once, since a take judges each file by itself and names every conflict together.

use super::*;

// A side of a fixture: a file's text at the base, in the tree, in the tip, and resolved.
macro_rules! sides {
    ($at:literal) => {
        [
            include_str!(concat!("fixtures/", $at, ".base")),
            include_str!(concat!("fixtures/", $at, ".ours")),
            include_str!(concat!("fixtures/", $at, ".theirs")),
            include_str!(concat!("fixtures/", $at, ".resolved")),
        ]
    };
}

// Real landings' sides, each piece cut to its first lines. `t113-take`: the tick archived T113's section and line, its marks left at the
// end of T112's text, which the tree had rewritten, with T114's new section after. Taken as the hand resolution was: the tree's text,
// T113's section and line dropped, the tick's marks kept - but for one blank line the hand resolution put after the marks, where the
// tick puts none. `t196-take`: the tick archived T196's section and rewrote the marks after T186's, and the tree's one change to T186's
// mark was the blank line it put after it, before T193's new section. A piece changed only in its blank lines is no change of the
// tree's: taken as the tip has it, T196's section dropped, T193's kept.
const LANDINGS: [(&str, [&str; 4]); 3] = [
    (
        "specs/open/features/113-x/plan.md",
        sides!("t113-take/plan.md"),
    ),
    (
        "specs/open/features/113-x/tasks.md",
        sides!("t113-take/tasks.md"),
    ),
    (
        "specs/open/features/196-x/plan.md",
        sides!("t196-take/plan.md"),
    ),
];

const LEDGER: &str = ".tooling/logs/review-ledger/2026-11.md";
const LOG: &str = "specs/open/features/451-x/arbiter.jsonl";

// The ledger rows of the tree and of the tip over the base's one: the session's `make ledger-owed` and the landing wrote rows for the
// same passes, their `applied or filed as` cells differing, and the tree holds one more.
fn ledgers() -> [String; 4] {
    let base = format!("{HEAD}{}", row("old-check", "1 s", "x"));
    let session = |wall: &str| row("spec-fidelity", wall, "451 T1 (CLEAR by its builder)");
    let landed = |wall: &str| {
        let at = "the plan-verdict record (make plan-verdict)";
        row("spec-fidelity", wall, at)
    };
    let other = row("quote-check", "9 s", "451 T2");
    let ours = format!("{base}{}{}{other}", session("56 s"), session("41 s"));
    let theirs = format!("{base}{}{}", landed("56 s"), landed("41 s"));
    let taken = format!("{theirs}{other}");
    [base, ours, theirs, taken]
}

// The tree takes a tip that wrote its rows and archived beside its edits. Of the ledger the tip's rows answer the passes, the tree's
// other row kept. Of a feature whose T1 the tick archived between the tree's edits of the next tasks: the tree's text kept, T1's
// dropped, the tick's mark in its place. Of a file no merge knows, the tree's lines that hold the tip's same added line. Of the
// arbiter's log, appended on both sides (the tree's `make arbiter-ask` row, the tip's settled row), both sides' new lines, the tree's
// first, a line both wrote once. And of the real landings ([`LANDINGS`]), the hand resolution.
//
// The directories the tip's moves and deletions emptied go with their files, each up to the first that holds anything. One left
// behind can break a build: a crate's old directory with no `Cargo.toml` is still a member to a workspace glob over its parent. A
// directory holding a file git does not track stays, that file kept. A file the tree had deleted itself, uncommitted, that the tip
// deletes too is gone on both sides, so gone, its emptied directory with it, never written back empty as a merge of two absences.
#[test]
fn the_tree_takes_a_tip_with_its_uncommitted_work_kept() {
    let ledger = ledgers();
    let plan = "### T0 the section before\n\nT0's words.\n\n### T1 the landing's\n\nT1's words.\n\n### T2 the section after\n\nT2's words.\n";
    let mut base = vec![
        ("specs/open/features/451-x/plan.md", plan),
        (
            "specs/open/features/451-x/tasks.md",
            "- [ ] T0 zero\n- [ ] T1 one\n- [ ] T2 two\n",
        ),
        (LEDGER, &ledger[0]),
        (LOG, "{\"trigger\": \"a\"}\n"),
        ("docs/notes.md", "a\n"),
        ("shared/src/lib.rs", "l\n"),
        ("shared/src/deep/er/x.rs", "x\n"),
        ("shared/Cargo.toml", "c\n"),
        ("kept/a.rs", "a\n"),
        ("kept/old/b.rs", "b\n"),
        ("mine/old/c.rs", "c\n"),
        ("gone/both.md", "b\n"),
    ];
    base.extend(LANDINGS.map(|(rel, side)| (rel, side[0])));
    let (_dir, c, o) = world("take-tip-taken", &base);
    // the tree, uncommitted: the session's rows, T0's and T2's edits beside T1, a new T3
    let ours_plan = "### T0 the section before\n\nT0's words.\n\nT0's builder's new line.\n\n### T1 the landing's\n\nT1's words.\n\n### T2 the section after, reworded\n\nT2's words.\n\n### T3 a new task\n\nT3's words.\n";
    let mut ours = vec![
        ("specs/open/features/451-x/plan.md", ours_plan),
        (
            "specs/open/features/451-x/tasks.md",
            "- [ ] T0 zero, reworded\n- [ ] T1 one\n- [ ] T2 two, reworded\n- [ ] T3 three\n",
        ),
        (LEDGER, &ledger[1]),
        (
            LOG,
            "{\"trigger\": \"a\"}\n{\"trigger\": \"same\"}\n{\"trigger\": \"the tree's\"}\n",
        ),
        ("docs/notes.md", "a\nb\nc\n"),
        ("mine/old/notes.txt", "the tree's\n"),
    ];
    ours.extend(LANDINGS.map(|(rel, side)| (rel, side[1])));
    for (rel, text) in ours {
        put(&c, rel, text);
    }
    std::fs::remove_file(c.join("gone/both.md")).unwrap();
    // the tip: its rows for the same passes, T1's section archived to the mark and its line moved out, the same line added
    let tip_plan = format!("### T0 the section before\n\nT0's words.\n\n{MARK}### T2 the section after\n\nT2's words.\n");
    let mut theirs = vec![
        ("specs/open/features/451-x/plan.md", tip_plan.as_str()),
        (
            "specs/open/features/451-x/tasks.md",
            "- [ ] T0 zero\n- [ ] T2 two\n",
        ),
        (LEDGER, &ledger[2]),
        (
            LOG,
            "{\"trigger\": \"a\"}\n{\"trigger\": \"same\"}\n{\"trigger\": \"the landing's\"}\n",
        ),
        ("docs/notes.md", "a\nb\n"),
        ("shared/one/Cargo.toml", "one\n"),
    ];
    theirs.extend(LANDINGS.map(|(rel, side)| (rel, side[2])));
    sh(
        &o,
        "git rm -rq shared/src shared/Cargo.toml kept/old mine/old gone",
    );
    let sha = tip(&c, &o, &theirs);
    // the sectioned files sync-in is owed a take for, and not the plain ones
    let sectioned = [
        LEDGER,
        "specs/open/features/113-x/plan.md",
        "specs/open/features/113-x/tasks.md",
        "specs/open/features/196-x/plan.md",
        "specs/open/features/451-x/plan.md",
        "specs/open/features/451-x/tasks.md",
    ];
    let owed = take(&c, &["--owed", "origin/main"]);
    assert_eq!(owed, (0, sectioned.join("\n") + "\n"));
    let (rc, said) = take(&c, &["origin/main"]);
    assert_eq!(rc, 0, "{said}");
    has(&said, "8 of them merged with the tree's uncommitted edits");
    assert_eq!(sh(&c, "git rev-parse HEAD"), sha, "the tree holds the tip");
    let taken = [
        ("specs/open/features/451-x/plan.md", ours_plan.replace("### T1 the landing's\n\nT1's words.\n\n", MARK)),
        ("specs/open/features/451-x/tasks.md", "- [ ] T0 zero, reworded\n- [ ] T2 two, reworded\n- [ ] T3 three\n".to_owned()),
        (LEDGER, ledger[3].clone()),
        (LOG, "{\"trigger\": \"a\"}\n{\"trigger\": \"same\"}\n{\"trigger\": \"the tree's\"}\n{\"trigger\": \"the landing's\"}\n".to_owned()),
        ("docs/notes.md", "a\nb\nc\n".to_owned()),
        ("specs/open/features/113-x/tasks.md", LANDINGS[1].1[3].to_owned()),
        ("shared/one/Cargo.toml", "one\n".to_owned()),
        ("kept/a.rs", "a\n".to_owned()),
        ("mine/old/notes.txt", "the tree's\n".to_owned()),
    ];
    for (rel, text) in taken {
        assert_eq!(read(&c, rel), text, "{rel}");
    }
    the_landings_are_resolved(&c);
    for gone in [
        "shared/src",
        "shared/Cargo.toml",
        "kept/old",
        "mine/old/c.rs",
        "gone",
    ] {
        assert!(!c.join(gone).exists(), "{gone}");
    }
    let status = sh(&c, "git status --porcelain");
    assert!(status.contains("?? mine/"), "{status}");
    for settled in ["gone", "shared", "kept"] {
        assert!(!status.contains(settled), "{status}");
    }
    // taken again: the tree already holds it
    let (rc, said) = take(&c, &["origin/main"]);
    assert_eq!(rc, 0, "{said}");
    has(&said, "the tree already holds");
}

// The plans of [`LANDINGS`] as the hand resolutions left them, but for blank lines.
fn the_landings_are_resolved(c: &Path) {
    for at in [0, 2] {
        let (rel, side) = LANDINGS[at];
        assert_eq!(unblank(&read(c, rel)), unblank(side[3]), "{rel}");
    }
    let plan = read(c, "specs/open/features/113-x/plan.md");
    assert!(!plan.contains("### T113"), "{plan}");
    let archived = plan.matches("<!-- plan-archive: T113 to T1").count();
    assert_eq!(archived, 2, "{plan}");
    let plan = read(c, "specs/open/features/196-x/plan.md");
    assert!(!plan.contains("### T196"), "{plan}");
    assert!(!plan.contains("T186 to T186"), "{plan}");
    assert!(plan.contains("### T193 (the GM"), "{plan}");
}

// Real conflicts still give up, every one named at once and nothing moved: the same section changed otherwise on both sides, named by
// its task; a line two ways in a file no merge knows; a line of an append-only log rewritten on both sides. Asked `--owed`, only a dirty
// sectioned file the tip changed is named: not a dirty one it left, not one it changed that the tree holds clean, not a dirty plain file
// it changed; none at all where the tree shares no history with the tip. A gate that cannot say which files are a feature's moves
// nothing, its words shown; and outside a git checkout the script exits 2.
#[test]
fn a_take_that_cannot_be_made_moves_nothing_and_names_why() {
    let plan = "### T1 the landing's\n\nT1's words.\n\n### T2 the section after\n\nT2's words.\n";
    let list = "specs/open/features/451-x/tasks.md";
    let (dir, c, o) = world(
        "take-tip-conflict",
        &[
            ("specs/open/features/451-x/plan.md", plan),
            ("specs/452-y/plan.md", "### T1\n"),
            (list, "- [ ] T1 a\n"),
            (LOG, "{\"trigger\": \"a\"}\n"),
            ("docs/notes.md", "a\n"),
        ],
    );
    let before = sh(&c, "git rev-parse HEAD");
    let ours_plan = plan.replace("T2's words.", "T2's words, the tree's.");
    let ours = [
        ("specs/open/features/451-x/plan.md", ours_plan.as_str()),
        (list, "- [ ] T1 a\n- [ ] T2 b\n"),
        (LOG, "{\"trigger\": \"a\", \"by\": \"the tree\"}\n"),
        ("docs/notes.md", "a\nthe tree's\n"),
    ];
    for (rel, text) in ours {
        put(&c, rel, text);
    }
    let tip_plan = format!("{MARK}### T2 the section after\n\nT2's words, the landing's.\n");
    let theirs = [
        ("specs/open/features/451-x/plan.md", tip_plan.as_str()),
        ("specs/452-y/plan.md", "### T1\n\nwords\n"),
        (LOG, "{\"trigger\": \"a\", \"by\": \"the landing\"}\n"),
        ("docs/notes.md", "a\nthe landing's\n"),
    ];
    tip(&c, &o, &theirs);
    let owed = take(&c, &["--owed", "origin/main"]);
    assert_eq!(owed, (0, "specs/open/features/451-x/plan.md\n".to_owned()));
    let (rc, said) = take(&c, &["origin/main"]);
    assert_eq!(rc, 1, "{said}");
    has(&said, "take-tip: nothing moved: docs/notes.md - the tip's change and the tree's uncommitted edit conflict: a hunk both changed otherwise; ");
    has(
        &said,
        &format!("; {LOG} - the tip's change and the tree's uncommitted edit conflict"),
    );
    has(&said, "; specs/open/features/451-x/plan.md - the tip's change and the tree's uncommitted edit conflict: T2's section, changed otherwise on both sides");
    put(
        &c,
        "scripts/gates/karo-gate.sh",
        "echo no lookup >&2\nexit 1\n",
    );
    for args in [&["origin/main"][..], &["--owed", "origin/main"]] {
        let (code, said) = take(&c, args);
        assert_eq!(code, 1, "{said}");
        has(&said, "no lookup");
        has(&said, "nothing moved: karo-gate find --paths failed");
    }
    assert_eq!(sh(&c, "git rev-parse HEAD"), before);
    for (rel, text) in ours {
        assert_eq!(read(&c, rel), text, "{rel}");
    }
    sh(&dir, "git init -q -b main lone && git -C lone commit -q --allow-empty -m lone && git -C lone fetch -q ../origin.git main");
    let owed = take(&dir.join("lone"), &["--owed", "FETCH_HEAD"]);
    assert_eq!(owed, (0, String::new()));
    std::fs::create_dir_all(dir.join("bare")).unwrap();
    assert_eq!(take(&dir.join("bare"), &["origin/main"]).0, 2);
}

// The tree holding a commit of its own the tip lacks: the take builds the merge of the two without touching the tree - the tip's
// deleted file removed, its clean file written, the dirty one merged - and HEAD has both parents. A merge that conflicts moves nothing.
#[test]
fn a_tree_with_its_own_commit_takes_a_merge_of_the_two() {
    let tasks = "- [ ] T1 one\n- [ ] T2 two\n";
    let base = [
        ("specs/open/features/451-x/tasks.md", tasks),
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
        "specs/open/features/451-x/tasks.md",
        "- [ ] T1 one, reworded\n- [ ] T2 two\n",
    );
    sh(&o, "git rm -q gone.md");
    let sha = tip(
        &c,
        &o,
        &[
            ("clean.md", "a\nb\n"),
            (
                "specs/open/features/451-x/tasks.md",
                "- [ ] T1 one\n- [x] T2 two\n",
            ),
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
        read(&c, "specs/open/features/451-x/tasks.md"),
        "- [ ] T1 one, reworded\n- [x] T2 two\n"
    );
    assert_eq!(
        sh(&c, "git status --porcelain"),
        "M specs/open/features/451-x/tasks.md"
    );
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

const OLD: &str = "specs/465-x/tasks-done.md";
const NEW: &str = "specs/open/features/498-x/tasks-done.md";

// Where the coordinator's commits and the tip's conflict only in features' done files, the files are merged by the archive's rule in a
// scratch tree that holds those features and no other, one under `specs/open/features/` as one directly under `specs/`. The scratch tree
// stands in the git common directory the tree's `karo-gate layout common` names (asked, never derived), here for a take run in the linked
// tree under `.worktrees/`, whose common directory is the main checkout's `.git`. A `land --merge-archive` that refuses stops the take,
// nothing moved; one that settles the files lets it go on, a tasks.md edited on both sides merged piece by piece. The scratch tree is
// gone after either. The tree's gate is a stub: it logs each call, answers `layout common` as git does (the resolver's own answers are
// `rust/gate/programs/rest/src/layout/tests.rs`'s), and settles the files with both sides' ticks once the test has made `settles`.
#[test]
fn done_files_in_conflict_are_merged_in_a_scratch_tree_of_their_features() {
    let done = |ticks: &str| format!("# ticked\n\n- [x] T0 none\n{ticks}");
    let (base, ours) = (done(""), done("- [x] T9 tree\n"));
    let (theirs, both) = (
        done("- [x] T8 tip\n"),
        done("- [x] T8 tip\n- [x] T9 tree\n"),
    );
    let tasks = "specs/open/features/498-x/tasks.md";
    let (dir, c, o) = world(
        "take-tip-archive",
        &[
            (OLD, &base),
            (NEW, &base),
            (tasks, "- [ ] T1 one\n- [ ] T2 two\n"),
            ("specs/open/features/499-y/tasks.md", "- [ ] T1 y\n"),
            ("specs/466-z/tasks.md", "- [ ] T1 z\n"),
        ],
    );
    put(&dir, "both", &both);
    let at = dir.display();
    let stub = format!(
        "#!/usr/bin/env bash\n{FIND}\necho \"$* | $PWD\" >> '{at}/gate.log'\n\
         if [ \"$1\" = layout ]; then git rev-parse --path-format=absolute --git-common-dir; exit; fi\n\
         [ -e '{at}/settles' ] || exit 1\nfind specs -type f | sort > '{at}/held'\n\
         for f in {OLD} {NEW}; do cp '{at}/both' $f; git add $f; done\n\
         git -c user.name=t -c user.email=t@t commit -q --no-edit\n"
    );
    put(&c, "scripts/gates/karo-gate.sh", &stub);
    sh(&c, "chmod +x scripts/gates/karo-gate.sh && git add -A && git commit -qm gate && git push -q origin HEAD:main 2>/dev/null");
    sh(&o, "git pull -q origin main 2>/dev/null");
    put(&c, OLD, &ours);
    put(&c, NEW, &ours);
    sh(&c, "git commit -qam 'tick T9'");
    put(&c, tasks, "- [ ] T1 one, reworded\n- [ ] T2 two\n");
    tip(
        &c,
        &o,
        &[
            (OLD, &theirs),
            (NEW, &theirs),
            (tasks, "- [ ] T1 one\n- [x] T2 two\n"),
        ],
    );
    let before = sh(&c, "git rev-parse HEAD");
    let common = std::fs::canonicalize(dir.join("karo/.git")).unwrap();
    let refused = take(&c, &["origin/main"]);
    assert_eq!(refused.0, 1, "{}", refused.1);
    has(&refused.1, "nothing moved");
    assert_eq!(sh(&c, "git rev-parse HEAD"), before);
    no_scratch_tree(&c, &common);
    let calls = read(&dir, "gate.log");
    let lines: Vec<&str> = calls.lines().collect();
    assert_eq!(lines.len(), 2, "{calls}");
    assert_eq!(lines[0], format!("layout common | {}", c.display()));
    let scratch = format!("land --merge-archive | {}/take-tip-", common.display());
    assert!(lines[1].starts_with(&scratch), "{calls}");
    put(&dir, "settles", "");
    let (code, said) = take(&c, &["origin/main"]);
    assert_eq!(code, 0, "{said}");
    assert_eq!((read(&c, OLD), read(&c, NEW)), (both.clone(), both));
    assert_eq!(read(&c, tasks), "- [ ] T1 one, reworded\n- [x] T2 two\n");
    assert_eq!(read(&dir, "held"), format!("{OLD}\n{NEW}\n{tasks}\n"));
    no_scratch_tree(&c, &common);
}

// No scratch tree of a take's is left, neither among the repository's trees nor in its common directory.
fn no_scratch_tree(c: &Path, common: &Path) {
    let trees = sh(c, "git worktree list");
    assert!(!trees.contains("/take-tip-"), "{trees}");
    let left = std::fs::read_dir(common).unwrap().flatten();
    let mut names = left.map(|e| e.file_name().to_string_lossy().into_owned());
    let stray = names.find(|n| n.starts_with("take-tip-"));
    assert_eq!(stray, None);
}
