// The cases of the stale-value search, and every way of asking.

use std::collections::BTreeSet;
use std::path::Path;

use super::{
    all_found, cli, criteria_left_behind, dirs_cli, origins, read_dir, render, stale_candidates,
    tokens, watched_lines, Candidate, Files,
};

fn files(list: &[(&str, &str)]) -> Files {
    list.iter()
        .map(|(n, t)| ((*n).to_owned(), (*t).to_owned()))
        .collect()
}

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

const OLD: &str = "the `tier` runs on Sonnet here\n";
const NEW: &str = "the `tier` runs on Opus here\n";

// Asserts STALE_TERMS_SEARCHED.old_value_beside_subject.
#[test]
fn a_line_naming_the_subject_with_the_old_value_is_a_candidate() {
    let old = files(&[("spec.md", OLD), ("plan.md", "keep `tier` on Sonnet\n")]);
    let new = files(&[("spec.md", NEW), ("plan.md", "keep `tier` on Sonnet\n")]);
    let found = stale_candidates(&old, &new);
    assert_eq!(found.len(), 1);
    assert_eq!(
        (
            found[0].file.as_str(),
            found[0].line,
            found[0].subject.as_str()
        ),
        ("plan.md", 1, "tier")
    );
    assert_eq!(found[0].old_values, ["sonnet"]);
    assert!(render(&found, "").contains("plan.md:1  `tier` still with sonnet\n      keep `tier` on Sonnet\n      (changed in spec.md to: the `tier` runs on Opus here)"));
}

// Asserts STALE_TERMS_SEARCHED.old_value_beside_subject.
#[test]
fn no_subject_no_value_or_a_pure_insertion_yields_nothing() {
    let one = |a: &str, b: &str| {
        stale_candidates(
            &files(&[("s.md", a)]),
            &files(&[("s.md", b), ("p.md", "`tier` Sonnet\n")]),
        )
    };
    assert!(one("no ticks on Sonnet\n", "no ticks on Opus\n").is_empty());
    assert!(one("`tier` the\n", "`tier` was\n").is_empty());
    assert!(one("`tier` only\n", "`tier` only\nanother line\n").is_empty());
    assert!(stale_candidates(&files(&[]), &files(&[("s.md", NEW)])).is_empty());
}

// Asserts STALE_TERMS_SEARCHED.records_not_searched.
#[test]
fn skipped_files_and_history_and_verify_notes_keep_their_old_values() {
    karo_project::testkit::shop();
    assert!(watched_lines("request.md", "x\n").is_empty());
    assert!(watched_lines("request/01-the-question.md", "x\n").is_empty());
    assert!(watched_lines("measure/a.md", "x\n").is_empty());
    for record in [
        "archive/plan-review/001-T1-T2.json",
        "archive/tasks-done/001.md",
        "arbiter.jsonl",
        "plan-done.md",
        "tasks-done.md",
    ] {
        assert!(watched_lines(record, "x\n").is_empty(), "{record}");
    }
    // and what the project lists as keeping the value that was tested
    for kept in karo_project::here().list("kept-as-tested") {
        assert!(watched_lines(kept, "x\n").is_empty(), "{kept}");
    }
    assert!(watched_lines("measurements.json", "x\n").is_empty());
    assert_eq!(watched_lines("archive-notes.md", "x\n").len(), 1);
    let text = "a\n## Review history\nb\n## Next\nc\n      verify: d\n";
    assert_eq!(
        watched_lines("s.md", text)
            .iter()
            .map(|l| l.1)
            .collect::<Vec<_>>(),
        ["a", "## Next", "c"]
    );
    let old = files(&[("request.md", OLD)]);
    let new = files(&[("request.md", NEW), ("p.md", "`tier` Sonnet\n")]);
    assert!(stale_candidates(&old, &new).is_empty());
}

// Asserts STALE_TERMS_SEARCHED.rewritten_line_spared.
#[test]
fn a_line_rewritten_from_one_naming_the_subject_was_revisited_on_purpose() {
    let old = files(&[("s.md", OLD), ("p.md", "about `tier` before\n")]);
    let new = files(&[("s.md", NEW), ("p.md", "about `tier` on Sonnet now\n")]);
    assert!(stale_candidates(&old, &new).is_empty());
    let fresh = files(&[("s.md", OLD), ("p.md", "about nothing\n")]);
    assert_eq!(stale_candidates(&fresh, &new).len(), 1);
}

// Two small trees, alike but for the line beside the stale one: whether that one named the subject says nothing about the
// line the stale one came from, so it is listed in both.
// Asserts STALE_TERMS_SEARCHED.rewritten_line_spared.
#[test]
fn a_stale_line_rewritten_beside_one_naming_the_subject_is_listed() {
    let beside = |was: &str, is: &str| {
        let was = format!("{was}\nthe checks go out at night\n");
        let is = format!("{is}\nthe checks of `tier` go out on Sonnet\n");
        let old = files(&[("s.md", OLD), ("p.md", &was)]);
        let new = files(&[("s.md", NEW), ("p.md", &is)]);
        let found = stale_candidates(&old, &new);
        found.iter().map(|c| c.line).collect::<Vec<_>>()
    };
    assert_eq!(beside("about `tier` first", "about `tier` now"), [2]);
    assert_eq!(beside("about nothing first", "about nothing now"), [2]);
}

// The two trees of 2026-12-26: a new line put before the rewritten one hid the value the change dropped.
// Asserts STALE_TERMS_SEARCHED.old_value_beside_subject.
#[test]
fn a_changed_line_is_found_where_its_passage_comes_back_longer_or_shorter() {
    let named = |was: &str, is: &str| {
        let stale = ("p.md", "keep `tier` on Sonnet\n");
        let found = stale_candidates(
            &files(&[("s.md", was), stale]),
            &files(&[("s.md", is), stale]),
        );
        found
            .into_iter()
            .map(|c| (c.file, c.old_values))
            .collect::<Vec<_>>()
    };
    let stale = [("p.md".to_owned(), words(&["sonnet"]))];
    assert_eq!(named(OLD, NEW), stale);
    // longer
    assert_eq!(named(OLD, &format!("a wholly fresh line\n{NEW}")), stale);
    // shorter: the line before it is gone, or joined to it
    let first = "every night it goes round\n";
    assert_eq!(named(&format!("{first}{OLD}"), NEW), stale);
    let joined = "every night the `tier` runs on Opus here\n";
    assert_eq!(named(&format!("{first}{OLD}"), joined), stale);
    // a term of one old line and a word dropped from another are no pair
    assert!(named(
        "every night `tier`\non Sonnet here\n",
        "every night `tier` on Opus here\n"
    )
    .is_empty());
    // the fresh line alone in the place of the other says nothing of it
    assert!(named(OLD, "a wholly fresh line\n").is_empty());
}

const TIER: &str = "the `tier` runs daily";
const NIGHT: &str = "checks go out at night";

fn set(lines: &[usize]) -> BTreeSet<usize> {
    lines.iter().copied().collect()
}

// The lines of a passage that comes back with more lines or fewer are each judged by the lines their kept words stood on.
// Asserts STALE_TERMS_SEARCHED.rewritten_line_spared.
#[test]
fn a_passage_come_back_longer_or_shorter_gives_each_line_its_own_old_lines() {
    // longer: a line split in two gives both halves itself, and its neighbor stays its own
    assert_eq!(
        origins(
            &[TIER, NIGHT],
            &["the `tier`", "runs daily", "checks go out"]
        ),
        [set(&[0]), set(&[0]), set(&[1])]
    );
    // shorter: a line joined from two came from both
    assert_eq!(
        origins(&[TIER, NIGHT], &["`tier` runs daily, checks go out"]),
        [set(&[0, 1])]
    );
    // a line put in between kept words that stood together came from no line
    assert_eq!(
        origins(&[TIER, NIGHT], &[TIER, "wholly fresh", "checks go early"]),
        [set(&[0]), set(&[]), set(&[1])]
    );
}

// Asserts STALE_TERMS_SEARCHED.rewritten_line_spared.
#[test]
fn a_line_keeping_no_word_came_from_what_was_written_over_in_its_place() {
    // the line no other line kept a word of, "the" being no kept word
    assert_eq!(
        origins(&[TIER, NIGHT], &["the `tier` rests", "the lane sleeps"]),
        [set(&[0]), set(&[1])]
    );
    assert_eq!(
        origins(&[TIER, NIGHT], &["the lane sleeps", "checks go early"]),
        [set(&[0]), set(&[1])]
    );
    // where every old line there kept a word elsewhere, that line
    assert_eq!(
        origins(&[TIER], &["the `tier` rests", "lane sleeps"]),
        [set(&[0]), set(&[0])]
    );
}

// Asserts STALE_TERMS_SEARCHED.old_value_beside_subject.
#[test]
fn a_subjects_own_words_are_no_old_value_and_each_line_is_named_once() {
    let old = files(&[(
        "s.md",
        "the `tier list` x-value Sonnet\nthe `tier list` Haiku here\n",
    )]);
    let new = files(&[
        (
            "s.md",
            "the `tier list` x-value Opus\nthe `tier list` Fable here\n",
        ),
        ("p.md", "`tier list` Sonnet Haiku\n"),
    ]);
    let found = stale_candidates(&old, &new);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].old_values, ["sonnet"]);
    assert!(!tokens("the Sonnet").contains("the"));
}

const SPEC_A: &str =
    "- **FR-001**: must do one\n  and more\n- **SC-001** (FR-001, FR-002): holds\n";
const SPEC_B: &str =
    "- **FR-001**: must do two\n  and more\n- **SC-001** (FR-001, FR-002): holds\n";

// Asserts STALE_TERMS_SEARCHED.criterion_left_behind.
#[test]
fn a_criterion_citing_a_rewritten_requirement_and_left_untouched_is_named() {
    let found = criteria_left_behind(
        &files(&[("spec.md", SPEC_A)]),
        &files(&[("spec.md", SPEC_B)]),
    );
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].old_values, ["FR-001"]);
    let shown = render(&found, "");
    assert!(shown.contains("spec.md:3  `SC-001` cites FR-001, which the change rewrote - the criterion was not touched"), "{shown}");
    let touched = "- **FR-001**: must do two\n- **SC-001** (FR-001): holds, changed\n";
    assert!(criteria_left_behind(
        &files(&[("spec.md", SPEC_A)]),
        &files(&[("spec.md", touched)])
    )
    .is_empty());
    assert!(criteria_left_behind(
        &files(&[("plan.md", SPEC_A)]),
        &files(&[("plan.md", SPEC_B)])
    )
    .is_empty());
    assert!(criteria_left_behind(&files(&[]), &files(&[("spec.md", SPEC_B)])).is_empty());
    let unrelated = "- **FR-001**: must do one\n- **SC-001** (FR-009): holds\n";
    assert!(criteria_left_behind(
        &files(&[("spec.md", unrelated)]),
        &files(&[("spec.md", unrelated)])
    )
    .is_empty());
}

// Catches a criterion missed where the requirement it cites was rewritten in a part of the spec, in the form 503 writes: a title in the
// bold, the text in the paragraphs under it, the citation at the criterion's end, a range among them.
// Asserts STALE_TERMS_SEARCHED.criterion_left_behind.
#[test]
fn a_requirement_rewritten_in_a_part_names_its_criterion() {
    let head = "## Success Criteria\n\n- **SC-001**: one\n  holds (FR-001 to FR-002).\n- **SC-002**: two (FR-003).\n- **SC-003** (US1): three (FR-002)\n";
    let part = |two: &str, three: &str| {
        format!("# Part\n\n**FR-002 - A folder\nmoves.** Said.\n\n- {two}\n\n**FR-003 - Kept.** {three}\n\n## Next\n\nx\n")
    };
    let spec = |part: &str| files(&[("spec.md", head), ("spec/02-b.md", part)]);
    let old = spec(&part("one day", "a"));
    assert!(criteria_left_behind(&old, &old).is_empty());
    let found = criteria_left_behind(&old, &spec(&part("two days", "a")));
    let named: Vec<(&str, usize, &str)> = found
        .iter()
        .map(|c| (c.subject.as_str(), c.line, c.file.as_str()))
        .collect();
    assert_eq!(named, [("SC-001", 3, "spec.md"), ("SC-003", 6, "spec.md")]);
    assert_eq!(found[0].old_values, ["FR-002"]);
    assert_eq!(found[0].changed_in, "spec/02-b.md");
}

// A section moved whole to a part, `spec.md` keeping a short line of its requirement, rewrites nothing.
// Asserts STALE_TERMS_SEARCHED.criterion_left_behind.
#[test]
fn a_requirement_moved_whole_to_a_part_is_not_rewritten() {
    let short = "- **FR-001**: one\n- **SC-001** (FR-001, FR-002): holds\n";
    let moved = "# Part\n\n- **FR-001**: must do one\n  and more\n";
    let new = files(&[("spec.md", short), ("spec/01-a.md", moved)]);
    assert!(criteria_left_behind(&files(&[("spec.md", SPEC_A)]), &new).is_empty());
}

fn lines(one: impl Fn(usize) -> String) -> String {
    (0..30).map(one).collect::<Vec<_>>().join("\n") + "\n"
}

// The listing asked for by hand prints every candidate, however many: it is the command the shortened report names.
// Asserts STALE_TERMS_SEARCHED.searched_by_hand.
#[test]
fn the_report_says_none_and_lists_every_candidate() {
    assert!(render(&[], "").starts_with("stale-terms: no candidate"));
    let old = lines(|i| format!("`s{i}` value{i}x"));
    let new = lines(|i| format!("`s{i}` other{i}y"));
    let also = lines(|i| format!("`s{i}` value{i}x again"));
    let found = all_found(
        &files(&[("a.md", &old)]),
        &files(&[("a.md", &new), ("b.md", &also)]),
    );
    assert_eq!(found.len(), 30);
    let all = render(&found, "");
    assert!(all.starts_with("stale-terms: 30 candidate(s):\n  ") && !all.contains(" more"));
}

fn write(root: &Path, name: &str, text: &[u8]) {
    let path = root.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

#[test]
fn a_directory_is_read_as_text_alone() {
    let d = karo_gate_core::checks::scratch("stale-read");
    write(&d, "deep/a.md", b"x");
    write(&d, "__pycache__/b.md", b"y");
    write(&d, "bin.dat", &[0xff, 0xfe]);
    write(&d, "big.md", &vec![b'x'; 1_000_001]);
    assert_eq!(read_dir(&d).keys().collect::<Vec<_>>(), ["deep/a.md"]);
}

fn clone(tag: &str) -> karo_os::tempdir::TempDir {
    let root = karo_gate_core::checks::scratch(tag);
    karo_gate_core::ci::fixtures::held(&root, &["-b", "main"]);
    write(&root, "specs/open/features/449-x/spec.md", OLD.as_bytes());
    write(
        &root,
        "specs/open/features/449-x/plan.md",
        b"keep `tier` on Sonnet\n",
    );
    write(&root, "specs/open/features/449-x/raw.dat", &[0xff]);
    karo_gate_core::ci::fixtures::commit_all(&root, "a");
    write(&root, "specs/open/features/449-x/spec.md", NEW.as_bytes());
    root
}

// Asserts STALE_TERMS_SEARCHED.searched_by_hand.
#[test]
fn a_ref_a_snapshot_and_their_absence_are_each_answered() {
    let root = clone("stale-cli");
    let there = root.display().to_string();
    let got = cli(&words(&["449", "--clone", &there, "--against", "HEAD"]));
    assert_eq!(got.code, 1, "{}", got.stderr);
    assert!(got.stdout.contains("plan.md:1"));
    let got = cli(&words(&["449-x", "--clone", &there]));
    // Catches a refusal naming the gate's own `--against`, which the make target does not take.
    assert!(got.code == 2 && got.stderr.contains("no snapshot of 449-x"));
    assert!(
        got.stderr
            .contains("make stale-terms F=449-x AGAINST=<git ref>")
            && !got.stderr.contains("--against")
    );
    write(
        &root,
        ".git/review-round/449-x/snapshot/spec.md",
        NEW.as_bytes(),
    );
    let got = cli(&words(&["449", "--clone", &there]));
    assert!(got.code == 0 && got.stdout.starts_with("stale-terms: no candidate"));
    assert_eq!(cli(&words(&["zzz", "--clone", &there])).code, 2);
    assert_eq!(cli(&[]).code, 2);
    assert_eq!(cli(&words(&["--clone", &there])).code, 2);
    assert_eq!(cli(&words(&["449", "--clone", "/nonexistent/c"])).code, 2);
}

// Asserts STALE_TERMS_SEARCHED.searched_before_sent.
#[test]
fn the_guards_question_gives_the_count_and_the_report_or_nothing() {
    let root = karo_gate_core::checks::scratch("stale-dirs");
    write(&root, "old/s.md", OLD.as_bytes());
    write(&root, "old/p.md", b"keep `tier` on Sonnet\n");
    write(&root, "new/s.md", NEW.as_bytes());
    write(&root, "new/p.md", b"keep `tier` on Sonnet\n");
    let (old, new) = (
        root.join("old").display().to_string(),
        root.join("new").display().to_string(),
    );
    let got = dirs_cli(&words(&[&old, &new]));
    assert!(
        got.stdout.starts_with("1 0\nstale-terms: 1 candidate(s)"),
        "{}",
        got.stdout
    );
    // The guard refuses on a criterion alone, so it is counted apart and shown before the lines that hold a dropped word.
    let spec = |rule: &str| format!("- **FR-001** {rule}\n- **SC-001** (FR-001) it holds.\n");
    write(&root, "old/spec.md", spec("one.").as_bytes());
    write(&root, "new/spec.md", spec("two.").as_bytes());
    let got = dirs_cli(&words(&[&old, &new])).stdout;
    assert!(got.starts_with("2 1\n"), "{got}");
    assert!(got.find("SC-001") < got.find("keep `tier`"), "{got}");
    assert_eq!(dirs_cli(&words(&[&new, &new])).stdout, "");
    assert_eq!(dirs_cli(&[]).code, 2);
}

// Given the command that lists them all, the report shows the first few candidates and names it, so that a guard's refusal stays
// short; without it, every one is shown.
// Asserts GUARD_MESSAGE_TERSE.list_capped.
#[test]
fn the_guards_report_shows_a_few_candidates_and_the_command_for_the_rest() {
    let many: Vec<Candidate> = (1..=40)
        .map(|line| Candidate {
            file: "plan.md".to_owned(),
            line,
            subject: "tier".to_owned(),
            old_values: vec!["sonnet".to_owned()],
            text: "keep `tier` on Sonnet".to_owned(),
            changed_in: "spec.md".to_owned(),
            changed_to: "the `tier` runs on Opus here".to_owned(),
            criterion: false,
        })
        .collect();
    let short = render(&many, "make stale-terms F=451");
    assert!(short.contains("plan.md:2 ") && !short.contains("plan.md:3 "));
    assert!(short.ends_with("\n  and 38 more: `make stale-terms F=451`"));
    let all = render(&many, "");
    assert!(all.contains("plan.md:40 ") && !all.contains(" more"));
    let root = karo_gate_core::checks::scratch("stale-dirs-rest");
    write(&root, "old/s.md", OLD.as_bytes());
    write(&root, "old/p.md", b"keep `tier` on Sonnet\n");
    write(&root, "new/s.md", NEW.as_bytes());
    write(&root, "new/p.md", b"keep `tier` on Sonnet\n");
    let (old, new) = (
        root.join("old").display().to_string(),
        root.join("new").display().to_string(),
    );
    assert!(dirs_cli(&words(&[&old, &new, "make stale-terms F=451"]))
        .stdout
        .starts_with("1 0\n"));
}

// A plain word names its subject only as a code span. The lines are a real amendment's, whose changed line named `end` in a span:
// "end" stands in most of them as the ordinary word or inside another (Independent, `append_row`), and one still gives the
// definition the change replaced.
const LANDING_OLD: &str = "- **A landing** (one definition, D11's too) is a `make land` of the task that SUCCEEDED: D5's `end` line of code 0 whose `tasks` names\ntask; the REWORK counts refused landings (D5's `end` lines with a non-zero code) and plan re-rounds (a task's `spec-fidelity` and\n";
const LANDING_NEW: &str = "- **A landing** (one definition, D11's too) is a `make land` of the task that SUCCEEDED: D5's `end` line whose `landed` is true (its\ntask; the REWORK counts refused landings (D5's `end` lines whose `landed` is false: a push that went out with a later raise, or\n";
const HISTORY: &str = "  - the unit figure's unit is the clause, cut at `;` too and even inside a code span, so a label at a sentence's end does not
5. **The order.** Independent of T03-T24. It touches the plan crate alone, beside T23's `rustc` and the builder in `rust/stages/`.
  - **The end is filed beside its launch.** It goes in the log that holds the launching call's line, not feature.json's fallback log where the prompt's line goes (a notice names no command or brief, so T26's chain has nothing to file it by). Its fields are data-model's: `id`, `bg`, `status`, and `exit`, the summary's last `exit code N`.
  - **`append_row`** stamps `t` where the row has none. It takes `sid` from `CLAUDE_CODE_SESSION_ID` where the row names none, files the row by its `task` through T26's chain.
";
const CONTRACT: &str = "| FR-007 | `static_runs_hooks` (new guard), PreToolUse Bash | the third `make static` of a task since its last landing that succeeded (D5's `end` line of code 0 naming it), or since its first start if it has never landed |\n";

// Asserts STALE_TERMS_SEARCHED.subject_in_its_sense.
#[test]
fn a_plain_word_subject_is_named_only_as_its_code_span_and_the_real_catch_stands() {
    let old = files(&[
        ("plan.md", LANDING_OLD),
        ("plan/01-t1.md", HISTORY),
        ("contracts/refusals.md", CONTRACT),
    ]);
    let new = files(&[
        ("plan.md", LANDING_NEW),
        ("plan/01-t1.md", HISTORY),
        ("contracts/refusals.md", CONTRACT),
    ]);
    let found = stale_candidates(&old, &new);
    let named: Vec<(&str, usize, &str)> = found
        .iter()
        .map(|c| (c.file.as_str(), c.line, c.subject.as_str()))
        .collect();
    assert_eq!(named, [("contracts/refusals.md", 1, "end")], "{found:#?}");
    assert_eq!(found[0].old_values, ["0", "code"]);
}

// What a rule that read code spans alone would lose: a phrase (`780 sq ft`) and a capitalized name (`GUESS`) left standing as
// bare text. Both lines were real catches.
// Asserts STALE_TERMS_SEARCHED.subject_in_its_sense.
#[test]
fn a_phrase_or_a_capitalized_name_is_named_bare_but_not_inside_a_longer_word() {
    let size = (
        "  `780 sq ft` it drew (observed 2026-09-28; method: its rect 88 x 80 px at 3 px a foot, as the rear strip's 160 x 44): its sunny corner holds no more without moving the roji, and that is recorded in its notes.\n",
        "  `780 sq ft` (observed 2026-09-28; method: its rect 88 x 80 px at 3 px a foot, as the rear strip's 160 x 44), under that\n",
        "  the inner garden; the pines, the well and the roji's last stones moved clear. The sheet drew it at 780 sq ft, under\n",
    );
    let label = (
        "  - *guess*: each occurrence of the capitalized word `GUESS` in the question's visible text; the item's text is the\n",
        "  - *guess*: each occurrence of the capitalized label `GUESS` (or its plural `GUESSES`, plan.md R3) in the question's visible text; the item's text is the\n",
        "- The word GUESS in a heading or a quoted source passage is still a label the reader sees; it is listed.\n",
    );
    for (was, now, other, subject) in [
        (size.0, size.1, size.2, "780 sq ft"),
        (label.0, label.1, label.2, "GUESS"),
    ] {
        let found = stale_candidates(
            &files(&[("plan.md", was), ("spec.md", other)]),
            &files(&[("plan.md", now), ("spec.md", other)]),
        );
        assert_eq!(found.len(), 1, "{subject}: {found:#?}");
        assert_eq!(
            (found[0].file.as_str(), found[0].subject.as_str()),
            ("spec.md", subject)
        );
    }
    let inside = |line: &str| {
        stale_candidates(
            &files(&[("plan.md", label.0), ("spec.md", line)]),
            &files(&[("plan.md", label.1), ("spec.md", line)]),
        )
    };
    assert!(inside("- The word GUESSES in a heading\n").is_empty());
    assert!(inside("- The word XGUESS in a heading\n").is_empty());
    assert_eq!(inside("- The word GUESS.\n").len(), 1);
}

// A line the change rewrote from one that wrote "the split" in prose now names `split` with its new list. It was revisited on
// purpose, so it is no candidate, though its old text never wrote the span.
// Asserts STALE_TERMS_SEARCHED.rewritten_line_spared.
#[test]
fn a_line_rewritten_from_one_writing_the_word_in_any_form_was_revisited_on_purpose() {
    let before = "  counting more than four, or counting none without an exempt kind, naming the split and the escape. Only three named\n  kinds are exempt, and feature 250's `brief.py` MUST declare them on the briefs that are those kinds.\n";
    let after = "  Only four named kinds are exempt (`check`, `assertions`, `split`, `handover`), and feature 250's `brief.py` MUST declare\n";
    let old = files(&[
        (
            "plan.md",
            "  the `split` kind is feature 250's handover brief\n",
        ),
        ("spec.md", before),
    ]);
    let new = files(&[
        (
            "plan.md",
            "  the `split` kind is the over-cap question's own brief\n",
        ),
        ("spec.md", after),
    ]);
    assert!(stale_candidates(&old, &new).is_empty());
    let fresh = files(&[
        (
            "plan.md",
            "  the `split` kind is feature 250's handover brief\n",
        ),
        ("spec.md", "  nothing about it\n"),
    ]);
    assert_eq!(stale_candidates(&fresh, &new).len(), 1);
}

// A line that opens inside a span wrapped from the line before: pairing its backticks in order reads its `end` as prose, so the
// plain word is looked for as the literal `` `end` ``.
// Asserts STALE_TERMS_SEARCHED.subject_in_its_sense.
#[test]
fn a_plain_words_span_is_read_on_a_line_that_opens_inside_a_wrapped_span() {
    let wrapped = "done`), `group` (`make group-landing`), `claims` (the wait), `push` - and a last `end` line with its exit code and `tasks`, the task\n";
    let found = stale_candidates(
        &files(&[("plan.md", LANDING_OLD), ("w.md", wrapped)]),
        &files(&[("plan.md", LANDING_NEW), ("w.md", wrapped)]),
    );
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(
        (found[0].file.as_str(), found[0].subject.as_str()),
        ("w.md", "end")
    );
}

// A word that was only wrapped onto the next line (`tasks`, `names`, `plan`) is no old value. `code` is one, though the rewritten
// passage still writes it, because it stands there in a rewritten clause; the two lines that still use it in the old sense are
// caught by it alone, so reading the values from the whole passage would lose them. The passages and lines are a real spec's.
const REWORK_OLD: &str = "task; the REWORK counts refused landings (D5's `end` lines with a non-zero code) and plan re-rounds (a task's `spec-fidelity` and\n";
const REWORK_NEW: &str = "task; the REWORK counts refused landings (D5's `end` lines whose `landed` is false: a push that went out with a later raise, or\nexit 3 with its ticks standing, is a landing whatever its code) and plan re-rounds (a task's `spec-fidelity` and\n";
const DEFINED_OLD: &str = "- **A landing** (one definition, D11's too) is a `make land` of the task that SUCCEEDED: D5's `end` line of code 0 whose `tasks` names\n  it. The `end` line names its own tasks, so no span is matched: a `run_in_background` landing's call returns at once and its `end`\n";
const DEFINED_NEW: &str = "- **A landing** (one definition, D11's too) is a `make land` of the task that SUCCEEDED: D5's `end` line whose `landed` is true (its\n  push went out - code 0, or 3 with its ticks standing, or a raise after the push; T06) and whose `tasks` names it. The\n  `end` line names its own tasks, so no span is matched: a `run_in_background` landing's call returns at once and its `end`\n";
const BETWEEN: &str = "`spec-fidelity-verify` dispatches after its first).\n";
const PLAN_TAIL: &str = "  booked to the runs its `Stop` line names `inflight`, else to the launch whose span holds it. Red first: a background `make land`, its\n  landing `end` with code 1 and a second `spec-fidelity` dispatch count as rework.\n";

// Asserts STALE_TERMS_SEARCHED.touched_words_alone.
#[test]
fn a_word_re_wrapped_onto_the_next_line_is_no_old_value_and_the_real_catches_stand() {
    let unchanged = [
        ("contracts/refusals.md", CONTRACT),
        ("tasks.md", "- T12 before T13 (one guard). T13 and T14 after T03 (the line's `task`) and T06 (the landing's `end` line naming its tasks, D5), T14\n"),
        ("plan/01-t1.md", "    T18's) and `landed`. THE PUSH IS THE LANDING (the plan review's T06-stop-after-push): the `end` is written the moment the push\n"),
        ("quickstart.md", "- `make land F=<n> T=\"T1,T2\" NOTE=...`: both tasks land.\n"),
    ];
    let with = |plan: String| {
        let mut all = files(&unchanged);
        all.insert("plan.md".to_owned(), plan);
        all
    };
    let found = stale_candidates(
        &with(format!("{REWORK_OLD}{BETWEEN}{DEFINED_OLD}{PLAN_TAIL}")),
        &with(format!("{REWORK_NEW}{BETWEEN}{DEFINED_NEW}{PLAN_TAIL}")),
    );
    let mut named: Vec<(&str, usize, &str, &[String])> = found
        .iter()
        .map(|c| {
            (
                c.file.as_str(),
                c.line,
                c.subject.as_str(),
                c.old_values.as_slice(),
            )
        })
        .collect();
    named.sort_unstable();
    let code = words(&["code"]);
    assert_eq!(
        named,
        [
            ("contracts/refusals.md", 1, "end", code.as_slice()),
            ("plan.md", 8, "end", code.as_slice()),
        ]
    );
    let rewrapped = "the `tier` stays on Sonnet and\nOpus is named here\n";
    let refilled = "the `tier` stays on\nSonnet and Opus is named here\n";
    assert!(stale_candidates(
        &files(&[("s.md", rewrapped), ("p.md", "keep `tier` on Sonnet\n")]),
        &files(&[("s.md", refilled), ("p.md", "keep `tier` on Sonnet\n")]),
    )
    .is_empty());
}

// The review-round guard snapshots the feature into the common git directory, so `--clone` naming a linked worktree must read the
// snapshot from there and not from `<tree>/.git`, which is a file.
// Asserts STALE_TERMS_SEARCHED.searched_by_hand.
#[test]
fn a_linked_worktree_reads_the_clones_snapshot() {
    let root = clone("stale-linked");
    let wt = root.join("linked");
    karo_gate_core::ci::fixtures::git(&root, &["worktree", "add", "-q", "--detach", "linked"]);
    write(
        &root,
        ".git/review-round/449-x/snapshot/spec.md",
        NEW.as_bytes(),
    );
    let got = cli(&words(&["449", "--clone", &wt.display().to_string()]));
    assert!(!got.stderr.contains("no snapshot"), "{}", got.stderr);
}

// Catches a feature asked by its number alone answered by whichever directory the listing gave first: of two opening with it,
// the first by name.
#[test]
fn a_feature_s_number_finds_its_first_directory_by_name() {
    let t = karo_gate_core::checks::scratch("stale-terms-feature-dir");
    let root = t.path();
    for d in ["specs/open/features/470-b", "specs/open/features/470-a"] {
        std::fs::create_dir_all(root.join(d)).unwrap();
    }
    assert_eq!(
        super::feature_dir(root, "470"),
        Some(root.join("specs/open/features/470-a"))
    );
    assert_eq!(
        super::feature_dir(root, "470-b"),
        Some(root.join("specs/open/features/470-b"))
    );
}
