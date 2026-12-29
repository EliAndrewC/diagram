// The size bar on the .md a change touches.

use super::super::tests::{based, commit, git, put, repo};
use super::{cli, BASELINE, CAP, ROLLING};

fn run(dir: &std::path::Path) -> super::Outcome {
    cli(&[], dir)
}

fn bytes(n: usize) -> String {
    "x".repeat(n)
}

// A tree committed and taken as the base: `files` at the base, `origin/main` at HEAD.
fn at_base(tag: &str, files: &[(&str, &str)]) -> karo_os::tempdir::TempDir {
    let dir = repo(tag);
    put(&dir, "README.md", "a");
    for (rel, text) in files {
        put(&dir, rel, text);
    }
    commit(&dir);
    based(&dir);
    dir
}

// Asserts MARKDOWN_SIZE_CAPPED.bar_refused.
#[test]
fn an_under_bar_md_grown_past_the_bar_is_refused_naming_a_split_or_a_roll_over() {
    let dir = at_base("under", &[("docs/a.md", "short")]);
    put(&dir, "docs/a.md", &bytes(CAP));
    assert_eq!(run(&dir).code, 0, "at the bar is within it");
    put(&dir, "docs/a.md", &bytes(CAP + 1));
    let refused = run(&dir);
    assert_eq!(refused.code, 1);
    assert!(
        refused
            .stderr
            .contains("md-size: docs/a.md is 20,001 bytes, over the 20,000-byte bar"),
        "{}",
        refused.stderr
    );
    assert!(
        refused.stderr.contains("split it") && refused.stderr.contains(ROLLING),
        "{}",
        refused.stderr
    );
}

// Asserts MARKDOWN_SIZE_CAPPED.bar_refused.
#[test]
fn a_new_md_over_the_bar_is_refused_committed_or_not_and_an_untouched_one_is_not_judged() {
    let dir = at_base("new", &[("old.md", &bytes(CAP + 5))]);
    // an untouched file over the bar is no change's
    assert_eq!(run(&dir).code, 0);
    put(&dir, "specs/9/new.md", &bytes(CAP + 1));
    let by_disk = run(&dir);
    assert!(by_disk.stderr.contains("specs/9/new.md is 20,001 bytes"));
    // the reading a builder's checks hand on, as `builder-green.sh tree` makes it
    git(&dir, &["add", "-A"]);
    let read = format!("{} {}", git(&dir, &["write-tree"]).trim(), dir.display());
    git(&dir, &["reset", "-q"]);
    let by_read = karo_base::untracked::given(&read, || run(&dir));
    assert_eq!(by_read.stderr, by_disk.stderr);
    commit(&dir);
    assert!(run(&dir).stderr.contains("specs/9/new.md is 20,001 bytes"));
    put(&dir, "notes.txt", &bytes(CAP + 1));
    std::fs::remove_file(dir.join("specs/9/new.md")).unwrap();
    // a removed .md and a file not .md are not judged
    assert_eq!(run(&dir).code, 0);
}

// Asserts MARKDOWN_SIZE_CAPPED.baseline_shrinks.
#[test]
fn a_baseline_file_may_not_grow_past_its_row_and_may_shrink_and_regrow_to_it() {
    let row = format!("{{\"file\":\"dev/big.md\",\"bytes\":{}}}\n", CAP + 100);
    let dir = at_base(
        "baseline",
        &[("dev/big.md", &bytes(CAP + 100)), (BASELINE, &row)],
    );
    put(&dir, "dev/big.md", &bytes(CAP + 101));
    let refused = run(&dir);
    assert_eq!(refused.code, 1);
    assert!(refused.stderr.contains("dev/big.md is 20,101 bytes, past the 20,100 bytes rust/gate/crates/checks/md-size-baseline.jsonl records for it"), "{}", refused.stderr);
    put(&dir, "dev/big.md", &bytes(CAP + 10));
    assert_eq!(run(&dir).code, 0, "shrinking");
    commit(&dir);
    based(&dir);
    put(&dir, "dev/big.md", &bytes(CAP + 100));
    assert_eq!(run(&dir).code, 0, "regrowing to its row");
}

// Asserts MARKDOWN_SIZE_CAPPED.appender_rolls.
#[test]
fn a_declared_file_whose_tool_does_not_roll_yet_is_held_to_its_row_or_the_bar_naming_its_task() {
    let rows = "{\"file\":\"dev/ledger.md\",\"rolls\":false,\"task\":\"485 T07\"}\n{\"file\":\"research/to-download.md\",\"rolls\":false,\"task\":\"486 T01\"}\n";
    let base_row = format!("{{\"file\":\"dev/ledger.md\",\"bytes\":{}}}\n", CAP + 50);
    let dir = at_base(
        "declared",
        &[
            ("dev/ledger.md", &bytes(CAP + 50)),
            ("research/to-download.md", "x"),
            (ROLLING, rows),
            (BASELINE, &base_row),
        ],
    );
    put(&dir, "dev/ledger.md", &bytes(CAP + 51));
    put(&dir, "research/to-download.md", &bytes(CAP + 1));
    let refused = run(&dir);
    assert_eq!(refused.code, 1);
    assert!(
        refused
            .stderr
            .contains("dev/ledger.md is 20,051 bytes, past its recorded 20,050")
            && refused.stderr.contains("485 T07"),
        "{}",
        refused.stderr
    );
    assert!(
        refused
            .stderr
            .contains("research/to-download.md is 20,001 bytes, past the 20,000-byte bar")
            && refused.stderr.contains("486 T01"),
        "{}",
        refused.stderr
    );
    put(&dir, "dev/ledger.md", &bytes(CAP + 50));
    put(&dir, "research/to-download.md", &bytes(CAP));
    assert_eq!(run(&dir).code, 0);
}

// Asserts MARKDOWN_SIZE_CAPPED.appender_rolls.
#[test]
fn each_file_of_a_rolling_series_is_held_within_the_bar() {
    let rows = "{\"file\":\"specs/*/tasks-done*.md\",\"rolls\":true,\"task\":\"484 T04\"}\n";
    let dir = at_base(
        "rolling",
        &[("specs/1/tasks-done.md", "x"), (ROLLING, rows)],
    );
    put(&dir, "specs/1/tasks-done.md", &bytes(CAP));
    put(&dir, "specs/1/tasks-done-2.md", "the next file");
    // an append the tool rolled over lands in a file within the bar
    assert_eq!(run(&dir).code, 0);
    // one the base holds, grown past what a merge makes of it
    put(&dir, "specs/1/tasks-done.md", &bytes(2 * CAP + 1));
    let refused = run(&dir);
    assert!(
        refused.code == 1
            && refused
                .stderr
                .contains("of the rolling series specs/*/tasks-done*.md")
            && refused.stderr.contains("start its next file"),
        "{}",
        refused.stderr
    );
}

// Two sides each appending within the bar to one ledger part merge by row into a part over it - the last part, or one the other side
// already rolled past - which is let through once, up to what two sides within the bar can merge to.
// Asserts MARKDOWN_SIZE_CAPPED.merge_passes_once.
#[test]
fn a_rolling_part_a_merge_took_past_the_bar_is_let_through_once() {
    let rows =
        "{\"file\":\".tooling/logs/review-ledger/*.md\",\"rolls\":true,\"task\":\"484 T04\"}\n";
    let dir = at_base(
        "merged",
        &[
            (".tooling/logs/review-ledger/2026-12.md", &bytes(CAP - 300)),
            (".tooling/logs/review-ledger/2026-12-2.md", "the next part"),
            (ROLLING, rows),
        ],
    );
    // the merged part 1, past the bar though part 2 stands, and part 2 likewise: each crossed it in this change
    put(
        &dir,
        ".tooling/logs/review-ledger/2026-12.md",
        &bytes(CAP + 400),
    );
    put(
        &dir,
        ".tooling/logs/review-ledger/2026-12-2.md",
        &bytes(2 * CAP),
    );
    assert_eq!(run(&dir).code, 0, "{}", run(&dir).stderr);
    // past what two sides within the bar merge to
    put(
        &dir,
        ".tooling/logs/review-ledger/2026-12-2.md",
        &bytes(2 * CAP + 1),
    );
    let refused = run(&dir);
    assert!(
        refused.code == 1
            && refused.stderr.contains("2026-12-2.md is 40,001 bytes")
            && !refused.stderr.contains("2026-12.md is"),
        "{}",
        refused.stderr
    );
    // a part already past the bar at the base grows no more
    commit(&dir);
    based(&dir);
    put(
        &dir,
        ".tooling/logs/review-ledger/2026-12-2.md",
        "the next part",
    );
    put(
        &dir,
        ".tooling/logs/review-ledger/2026-12.md",
        &bytes(CAP + 401),
    );
    let refused = run(&dir);
    assert!(
        refused.code == 1
            && refused
                .stderr
                .contains("2026-12.md is 20,401 bytes, over the 20,000-byte bar"),
        "{}",
        refused.stderr
    );
}

// Asserts MARKDOWN_SIZE_CAPPED.baseline_shrinks.
#[test]
fn a_moved_baseline_file_keeps_its_row_once_the_row_names_its_new_path() {
    let row = format!("{{\"file\":\"dev/big.md\",\"bytes\":{}}}\n", CAP + 100);
    let dir = at_base(
        "moved",
        &[
            ("dev/big.md", &bytes(CAP + 100)),
            ("docs/keep.md", "k"),
            (BASELINE, &row),
        ],
    );
    git(&dir, &["mv", "dev/big.md", "docs/big.md"]);
    let refused = run(&dir);
    assert_eq!(refused.code, 1);
    assert!(
        refused
            .stderr
            .contains("docs/big.md was moved from dev/big.md")
            && refused
                .stderr
                .contains("change the row's path to docs/big.md"),
        "{}",
        refused.stderr
    );
    put(&dir, BASELINE, &row.replace("dev/big.md", "docs/big.md"));
    assert_eq!(run(&dir).code, 0, "{}", run(&dir).stderr);
    put(&dir, "docs/big.md", &bytes(CAP + 101));
    assert!(run(&dir)
        .stderr
        .contains("docs/big.md is 20,101 bytes, past the 20,100"));
}

// Asserts MARKDOWN_SIZE_CAPPED.baseline_shrinks.
#[test]
fn the_baseline_only_shrinks_against_the_base() {
    let row = |f: &str, n: usize| format!("{{\"file\":\"{f}\",\"bytes\":{n}}}\n");
    let dir = at_base(
        "ratchet",
        &[
            ("dev/big.md", &bytes(CAP + 100)),
            (BASELINE, &row("dev/big.md", CAP + 100)),
        ],
    );
    put(&dir, BASELINE, &row("dev/big.md", CAP + 200));
    put(&dir, "dev/big.md", &bytes(CAP + 200));
    let raised = run(&dir);
    assert!(
        raised.code == 1
            && raised.stderr.contains(
                "rust/gate/crates/checks/md-size-baseline.jsonl raises or adds dev/big.md"
            ),
        "{}",
        raised.stderr
    );
    put(&dir, "dev/big.md", &bytes(CAP + 100));
    put(&dir, "dev/new.md", &bytes(CAP + 1));
    put(
        &dir,
        BASELINE,
        &(row("dev/big.md", CAP + 100) + &row("dev/new.md", CAP + 1)),
    );
    assert!(run(&dir).stderr.contains("raises or adds dev/new.md"));
    put(&dir, BASELINE, &row("dev/big.md", CAP + 90));
    std::fs::remove_file(dir.join("dev/new.md")).unwrap();
    put(&dir, "dev/big.md", &bytes(CAP + 90));
    assert_eq!(run(&dir).code, 0, "a row lowered");
}

// Asserts MARKDOWN_SIZE_CAPPED.baseline_shrinks.
#[test]
fn a_row_naming_no_file_or_not_parsing_is_refused() {
    let dir = at_base("rows", &[]);
    put(
        &dir,
        BASELINE,
        "{\"file\":\"gone.md\",\"bytes\":30000}\nnot json\n",
    );
    put(&dir, ROLLING, "{\"file\":\"a.md\"}\n");
    let refused = run(&dir);
    assert_eq!(refused.code, 1);
    assert!(
        refused
            .stderr
            .contains("rust/gate/crates/checks/md-size-baseline.jsonl names gone.md, no file"),
        "{}",
        refused.stderr
    );
    assert!(
        refused
            .stderr
            .contains("rust/gate/crates/checks/md-size-baseline.jsonl line 2 is not a row"),
        "{}",
        refused.stderr
    );
    assert!(
        refused
            .stderr
            .contains("rust/gate/crates/checks/md-rolling.jsonl line 1 is not a row"),
        "{}",
        refused.stderr
    );
}

#[test]
fn the_report_lists_every_tracked_md_over_the_bar_largest_first() {
    let dir = at_base(
        "report",
        &[
            ("a.md", &bytes(CAP + 1)),
            ("b/c.md", &bytes(CAP + 9)),
            ("d.md", "x"),
        ],
    );
    let said = cli(&["--report".to_owned()], &dir);
    assert_eq!(said.code, 0);
    assert_eq!(said.stdout, "     20,009  b/c.md\n     20,001  a.md\n2 of 4 tracked .md file(s) over the 20,000-byte bar\n");
}

#[test]
fn a_named_base_is_diffed_from_and_a_bad_argument_is_a_usage() {
    let dir = at_base("base", &[("a.md", "x")]);
    put(&dir, "a.md", &bytes(CAP + 1));
    commit(&dir);
    based(&dir);
    assert_eq!(run(&dir).code, 0, "the base holds the grown file");
    assert_eq!(
        cli(&["--base".to_owned(), "HEAD~1".to_owned()], &dir).code,
        1
    );
    assert_eq!(cli(&["--bogus".to_owned()], &dir).code, 2);
    assert_eq!(cli(&["--base".to_owned()], &dir).code, 2);
}

#[test]
fn a_base_that_does_not_resolve_is_a_usage_naming_it_not_a_pass() {
    let dir = at_base("bad-base", &[("a.md", "x")]);
    put(&dir, "a.md", &bytes(CAP + 1));
    commit(&dir);
    let said = cli(&["--base".to_owned(), "no-such-rev".to_owned()], &dir);
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(
        said.stderr.contains("--base no-such-rev"),
        "{}",
        said.stderr
    );
    assert!(said.stderr.contains(super::USAGE), "{}", said.stderr);
    let opt = cli(&["--base".to_owned(), "--all".to_owned()], &dir);
    assert_eq!(opt.code, 2, "an option is no rev: {}", opt.stdout);
    assert_eq!(
        cli(&["--base".to_owned(), "HEAD~1".to_owned()], &dir).code,
        1
    );
}

#[test]
fn the_check_answers_by_name() {
    let dir = at_base("by-name", &[]);
    let said = super::super::cli(&["md-size".to_owned()], &dir);
    assert_eq!(said.code, 0);
    assert!(std::fs::read_to_string(dir.join(".git/tool-usage.jsonl"))
        .unwrap()
        .contains("\"tool\": \"check-md-size\""));
}

// `make static`'s run judges every tracked .md, touched or not, each held as a change would hold it: an unlisted file
// to the bar, a baseline file to its row, a rolling part to what a merge may take it to.
// Asserts MARKDOWN_SIZE_CAPPED.bar_refused.
#[test]
fn with_all_every_tracked_md_is_judged_touched_or_not() {
    let rows = format!(
        "{{\"file\":\"docs/big.md\",\"bytes\":{}}}\n{{\"file\":\"specs/1/plan-done.md\",\"bytes\":{}}}\n",
        CAP + 100,
        3 * CAP
    );
    let rolling = "{\"file\":\"specs/*/plan-done.md\",\"rolls\":true,\"task\":\"477 T201\"}\n{\"file\":\"specs/*/tasks-done.md\",\"rolls\":true,\"task\":\"477 T201\"}\n";
    let dir = at_base(
        "all",
        &[
            ("docs/big.md", &bytes(CAP + 100)),
            ("specs/1/plan-done.md", &bytes(3 * CAP)),
            ("specs/1/tasks-done.md", &bytes(CAP + 500)),
            ("docs/small.md", "s"),
            (BASELINE, &rows),
            (ROLLING, rolling),
        ],
    );
    let all = || cli(&["--all".to_owned()], &dir);
    assert_eq!(all().code, 0, "{}", all().stderr);
    // an over-bar file no row covers, already at the base: no change touched it, `--all` refuses it
    put(&dir, "docs/small.md", &bytes(CAP + 1));
    commit(&dir);
    based(&dir);
    assert_eq!(run(&dir).code, 0, "untouched since the base");
    let refused = all();
    assert!(
        refused.code == 1
            && refused
                .stderr
                .contains("md-size: docs/small.md is 20,001 bytes, over the 20,000-byte bar"),
        "{}",
        refused.stderr
    );
    put(&dir, "docs/small.md", "s");
    put(&dir, "docs/big.md", &bytes(CAP + 101));
    assert!(all()
        .stderr
        .contains("docs/big.md is 20,101 bytes, past the 20,100"));
    put(&dir, "docs/big.md", &bytes(CAP + 100));
    put(&dir, "specs/1/tasks-done.md", &bytes(2 * CAP + 1));
    assert!(all()
        .stderr
        .contains("specs/1/tasks-done.md is 40,001 bytes"));
    assert_eq!(
        cli(&["--all".to_owned(), "--bogus".to_owned()], &dir).code,
        2
    );
}

// A rolling file that was over the bar when the check began holds to its baseline row: an edit in place (a path sweep) passes, an append
// past the row is refused.
// Asserts MARKDOWN_SIZE_CAPPED.baseline_shrinks.
#[test]
fn a_baseline_row_holds_a_rolling_file_over_the_bar_to_its_row() {
    let row = format!(
        "{{\"file\":\"specs/1/plan-done.md\",\"bytes\":{}}}\n",
        3 * CAP
    );
    let rolling = "{\"file\":\"specs/*/plan-done.md\",\"rolls\":true,\"task\":\"477 T201\"}\n";
    let dir = at_base(
        "rolling-row",
        &[
            ("specs/1/plan-done.md", &bytes(3 * CAP)),
            (BASELINE, &row),
            (ROLLING, rolling),
        ],
    );
    put(&dir, "specs/1/plan-done.md", &bytes(3 * CAP - 10));
    assert_eq!(run(&dir).code, 0, "{}", run(&dir).stderr);
    put(&dir, "specs/1/plan-done.md", &bytes(3 * CAP + 1));
    let refused = run(&dir);
    assert!(
        refused.code == 1
            && refused
                .stderr
                .contains("specs/1/plan-done.md is 60,001 bytes"),
        "{}",
        refused.stderr
    );
}

// Where the tree's own rolling rows look for a feature, and their pattern of one: in the layout the rows are written for.
fn features_of(rolling: &str) -> (&'static str, &'static str) {
    if rolling.contains("\"specs/*/plan/") {
        ("specs", "specs/*")
    } else {
        ("specs/open/features", "specs/?*/features/*")
    }
}

// A feature's open plan.md is rolled over by its one writer onto `staging` alone, after its merge, so a clone's or a builder's copy past
// the bar is not judged. Its rolled parts still are, `make plan-split` named; and so is its tasks.md, which nothing rolls.
// Asserts MARKDOWN_SIZE_CAPPED.one_writer_rolls.
#[test]
fn a_features_open_plan_is_left_to_its_writer_s_roll_over_and_a_part_and_tasks_md_are_judged() {
    let real = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let rolling = std::fs::read_to_string(real.join(ROLLING)).unwrap();
    let (home, series) = features_of(&rolling);
    let (tasks, plan) = (format!("{home}/1/tasks.md"), format!("{home}/1/plan.md"));
    let part = format!("{home}/1/plan/01-t01.md");
    let rows = format!(
        "{{\"file\":\"{home}/1/tasks.md\",\"bytes\":{}}}\n{{\"file\":\"{home}/1/plan.md\",\"bytes\":{}}}\n",
        CAP + 5,
        CAP + 5
    );
    let dir = at_base(
        "trees-rows",
        &[
            (&tasks, &bytes(CAP + 5)),
            (&plan, &bytes(CAP + 5)),
            (&part, "x"),
            (BASELINE, &rows),
            (ROLLING, &rolling),
        ],
    );
    put(&dir, &plan, &bytes(3 * CAP));
    let said = run(&dir);
    assert_eq!(said.code, 0, "{}", said.stderr);
    put(&dir, &tasks, &bytes(3 * CAP));
    let grown = run(&dir);
    assert_eq!(grown.code, 1, "{}", grown.stderr);
    assert!(grown.stderr.contains(&tasks), "{}", grown.stderr);
    put(&dir, &tasks, &bytes(CAP + 5));
    put(&dir, &part, &bytes(2 * CAP + 1));
    let refused = run(&dir);
    assert_eq!(refused.code, 1, "{}", refused.stderr);
    let said = format!("md-size: {part} is 40,001 bytes, over the 20,000-byte bar, a file of the rolling series {series}/plan/*.md whose tool rolls over");
    assert!(refused.stderr.contains(&said), "{}", refused.stderr);
    assert!(
        refused
            .stderr
            .contains("a plan part rolls over by hand: `make plan-split F=1`"),
        "{}",
        refused.stderr
    );
    assert!(
        !refused.stderr.contains(&plan) && !refused.stderr.contains(&tasks),
        "{}",
        refused.stderr
    );
}

// A feature's request.md past the bar, or past its baseline row, is refused naming `make request-split`; a file of that name under
// another folder is named the plain split.
// Asserts MARKDOWN_SIZE_CAPPED.bar_refused.
#[test]
fn a_request_past_the_bar_or_its_row_is_named_the_request_split() {
    let row = format!(
        "{{\"file\":\"specs/open/features/451-x/request.md\",\"bytes\":{}}}\n",
        CAP + 100
    );
    let dir = at_base(
        "request",
        &[
            ("specs/open/features/483-y/request.md", "short"),
            ("specs/open/features/451-x/request.md", &bytes(CAP + 100)),
            ("docs/a/request.md", "short"),
            (BASELINE, &row),
        ],
    );
    put(
        &dir,
        "specs/open/features/483-y/request.md",
        &bytes(CAP + 1),
    );
    put(
        &dir,
        "specs/open/features/451-x/request.md",
        &bytes(CAP + 101),
    );
    put(&dir, "docs/a/request.md", &bytes(CAP + 1));
    let refused = run(&dir).stderr;
    assert!(refused.contains("specs/open/features/483-y/request.md is 20,001 bytes, over the 20,000-byte bar - split it with `make request-split F=483`"), "{refused}");
    assert!(refused.contains("records for it - it may shrink but never grow past that: split it with `make request-split F=451`"), "{refused}");
    let plain = "docs/a/request.md is 20,001 bytes, over the 20,000-byte bar - split it into files";
    assert!(refused.contains(plain), "{refused}");
}

// The tree's own rows declare a plan's parts a rolling series, its roll-over the hand-in's and `make plan-split`'s: a part a section was
// appended to past the bar is refused naming that roll-over, not told to split by topic; a part's merge overflow is let through once as
// any rolling file's is.
// Asserts MARKDOWN_SIZE_CAPPED.appender_rolls.
#[test]
fn the_trees_rows_declare_a_plans_parts_rolling_naming_their_roll_over() {
    let real = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let rolling = std::fs::read_to_string(real.join(ROLLING)).unwrap();
    let (home, series) = features_of(&rolling);
    let part = format!("{home}/1-x/plan/65-t487-to-t491.md");
    let part = part.as_str();
    let dir = at_base(
        "plan-part",
        &[(part, &bytes(CAP - 10)), (ROLLING, &rolling)],
    );
    // within twice the bar from a base within it: a merge's overflow, let through once
    put(&dir, part, &bytes(CAP + 1_922));
    assert_eq!(run(&dir).code, 0);
    put(&dir, part, &bytes(2 * CAP + 1));
    let refused = run(&dir);
    assert_eq!(refused.code, 1, "{}", refused.stderr);
    let said = format!("md-size: {part} is 40,001 bytes, over the 20,000-byte bar, a file of the rolling series {series}/plan/*.md whose tool rolls over");
    assert!(refused.stderr.contains(&said), "{}", refused.stderr);
    assert!(refused.stderr.contains("; a plan part rolls over by hand: `make plan-split F=1`, its newest sections moved whole into a new part listed after it.\n"), "{}", refused.stderr);
    assert!(!refused.stderr.contains("split it"), "{}", refused.stderr);
    // a path of no feature's plan parts names no roll-over
    assert_eq!(super::by_hand("specs/1/plan/deeper/a.md"), "");
    assert_eq!(super::by_hand("docs/plan/a.md"), "");
}

// The hand-in and the filing roll a process ident's history.md over, so past the bar it passes, up to twice the bar; past that it
// is named its roll-over - its oldest entries moved whole into `history/<nn>.md` parts, which
// every reader of the history reads before it - not told to split by topic.
// Asserts MARKDOWN_SIZE_CAPPED.one_writer_rolls.
// Asserts MARKDOWN_SIZE_CAPPED.bar_refused.
#[test]
fn a_process_history_is_left_to_its_writers_roll_over_until_twice_the_bar() {
    let dir = at_base("history", &[("docs/process/SOME_RULE/history.md", "short")]);
    put(&dir, "docs/process/SOME_RULE/history.md", &bytes(2 * CAP));
    assert_eq!(run(&dir).code, 0);
    put(
        &dir,
        "docs/process/SOME_RULE/history.md",
        &bytes(2 * CAP + 1),
    );
    let refused = run(&dir).stderr;
    let said = "docs/process/SOME_RULE/history.md is 40,001 bytes, over the 20,000-byte bar - roll it over: move its oldest entries whole, each `## ` heading with its bullets, into docs/process/SOME_RULE/history/<nn>.md, the next number from 01";
    assert!(refused.contains(said), "{refused}");
}

// A feature's request, plan part and open files are known by their paths in either layout of `specs/`.
#[test]
fn a_feature_s_files_are_known_in_either_layout() {
    for home in [
        "specs/open/features/498-x",
        "specs/open/features/498-x",
        "specs/closed/features/498-x",
    ] {
        let said = super::split(&format!("{home}/request.md"), "other");
        assert!(said.contains("`make request-split F=498`"));
        let part = super::by_hand(&format!("{home}/plan/01-a.md"));
        assert!(part.contains("`make plan-split F=498`"), "{home}: {part}");
        assert!(super::open_file(&format!("{home}/plan.md")), "{home}");
        assert!(!super::open_file(&format!("{home}/tasks.md")), "{home}");
        assert!(!super::open_file(&format!("{home}/spec.md")), "{home}");
    }
    assert_eq!(super::split("docs/request.md", "other"), "other");
    assert!(!super::open_file("specs/open/standalone-tasks/plan.md"));
}

// Catches a filing refused for a ledger part its own later step rolls over: `--filing` judges no part of the ledger, and every other file as
// before.
// Asserts MARKDOWN_SIZE_CAPPED.ledger_rolled_at_merge.
#[test]
fn a_filing_s_own_ask_leaves_the_ledger_to_its_roll_over_and_nothing_else() {
    let part = ".tooling/logs/review-ledger/2026-12.md";
    let rows =
        "{\"file\":\".tooling/logs/review-ledger/*.md\",\"rolls\":true,\"task\":\"484 T04\"}\n";
    let dir = at_base("filing", &[(part, "the part"), (ROLLING, rows)]);
    put(&dir, part, &bytes(2 * CAP + 7_097));
    let asked = |more: &[&str]| {
        let args: Vec<String> = more.iter().map(|a| (*a).to_owned()).collect();
        super::cli(&args, dir.path())
    };
    assert!(asked(&[]).stderr.contains("2026-12.md is 47,097 bytes"));
    assert_eq!(asked(&["--filing"]).stderr, "");
    put(&dir, "docs/a.md", &bytes(CAP + 1));
    let said = asked(&["--filing"]).stderr;
    assert!(said.contains("docs/a.md") && !said.contains("2026-12.md"));
}

// A rolling part born since the base has no copy there, so its two sides' union past the bar is let through, up to twice the bar, as one
// from a copy within the bar is; one moved from a path past the bar at the base is no such part.
// Asserts MARKDOWN_SIZE_CAPPED.merge_passes_once.
#[test]
fn a_rolling_part_the_base_lacks_is_let_through_as_a_merge_s_overflow() {
    let rows = "{\"file\":\"ledger/*.md\",\"rolls\":true,\"task\":\"484 T04\"}\n";
    let dir = at_base(
        "born",
        &[("ledger/1.md", &bytes(CAP + 400)), (ROLLING, rows)],
    );
    put(&dir, "ledger/48.md", &"y".repeat(CAP + 561));
    let said = run(&dir);
    assert_eq!(said.code, 0, "{}", said.stderr);
    put(&dir, "ledger/48.md", &"y".repeat(2 * CAP + 1));
    let said = run(&dir).stderr;
    assert!(said.contains("ledger/48.md is 40,001 bytes"), "{said}");
    std::fs::remove_file(dir.join("ledger/48.md")).unwrap();
    git(&dir, &["mv", "ledger/1.md", "ledger/2.md"]);
    let said = run(&dir).stderr;
    assert!(said.contains("ledger/2.md is 20,400 bytes"), "{said}");
}

// Catches a baseline or rolling row that names its feature by number and is taken for a missing file, or loses its file when the feature
// closes: the same rows hold the same file before the feature moves and after, and still cap it.
#[test]
fn a_row_by_its_feature_s_number_holds_wherever_the_feature_stands() {
    let open = "specs/open/features/498-y";
    let row = |n: usize| format!("{{\"file\":\"F498/big.md\",\"bytes\":{n}}}\n");
    let rolls = "{\"file\":\"F498/log*.md\",\"rolls\":true,\"task\":\"498 T12\"}\n";
    let big = bytes(CAP + 100);
    let files = [
        (&*format!("{open}/spec.md"), "# y\n"),
        (&*format!("{open}/big.md"), &*big),
        (BASELINE, &*row(CAP + 100)),
        (ROLLING, rolls),
    ];
    let dir = at_base("numbered", &files);
    let log = format!("{open}/log-1.md");
    put(&dir, &log, &bytes(CAP + 1));
    // past the bar, which is refused in a new file of no rolling row
    assert_eq!(run(&dir).stderr, "");
    std::fs::remove_file(dir.join(&log)).unwrap();
    std::fs::create_dir_all(dir.join("specs/closed/features")).unwrap();
    git(&dir, &["mv", open, "specs/closed/features/498-y"]);
    assert_eq!(run(&dir).stderr, "");
    put(
        &dir,
        "specs/closed/features/498-y/big.md",
        &bytes(CAP + 101),
    );
    let grown = run(&dir).stderr;
    assert!(grown.contains("big.md is 20,101 bytes, past the 20,100"));
    put(&dir, BASELINE, &row(CAP + 101));
    let raised = run(&dir).stderr;
    assert!(raised.contains("raises or adds"), "{raised}");
}

// A feature's part that was past the bar already is no merge's overflow when its feature moves, though the change rewrites it so far that
// git pairs it with no old path, as git pairs none in a change past its rename limit.
// Asserts MARKDOWN_SIZE_CAPPED.merge_passes_once.
#[test]
fn a_moved_feature_s_part_is_judged_against_the_folder_it_left() {
    let rows = "{\"file\":\"F1/plan/*.md\",\"rolls\":true,\"task\":\"1 T01\"}\n";
    let old = "specs/open/features/1-a/plan/01-x.md";
    let dir = at_base(
        "feature-moved",
        &[(old, &bytes(CAP + 400)), (ROLLING, rows)],
    );
    std::fs::remove_dir_all(dir.join("specs/open/features/1-a")).unwrap();
    let new = "specs/closed/features/1-a/plan/01-x.md";
    put(&dir, new, &"y".repeat(CAP + 500));
    git(&dir, &["add", "-A"]);
    let said = run(&dir).stderr;
    assert!(said.contains(&format!("{new} is 20,500 bytes")), "{said}");
}

// A feature's part past the bar moves with its feature at the size it had, and is refused where the feature stayed and the part alone
// took another name.
// Asserts MARKDOWN_SIZE_CAPPED.moved_part_not_grown.
#[test]
fn a_part_past_the_bar_moves_with_its_feature_where_it_does_not_grow() {
    let rows = "{\"file\":\"F1/plan/*.md\",\"rolls\":true,\"task\":\"1 T01\"}\n";
    let old = "specs/open/features/1-a/plan/01-x.md";
    let held: &[(&str, &str)] = &[(old, &bytes(CAP + 400)), (ROLLING, rows)];
    for (new, refused) in [
        ("specs/closed/features/1-a/plan/01-x.md", false),
        ("specs/open/features/1-a/plan/02-x.md", true),
    ] {
        let dir = at_base("part-moved", held);
        std::fs::remove_dir_all(dir.join("specs/open/features/1-a")).unwrap();
        put(&dir, new, &bytes(CAP + 400));
        git(&dir, &["add", "-A"]);
        let said = run(&dir).stderr;
        assert_eq!(said.contains("over the 20,000-byte bar"), refused, "{said}");
    }
}
