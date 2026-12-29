// What is refused of a task's answers, over the real pages' questions.

use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;

use super::super::tests::{block, with_trial};
use super::super::{AFTER, AFTER_PROMPT, ANSWER, COST_PROMPT, PROMPT, TRIAL_PROMPT};
use super::{aims_refusal, fault, form_told, refusal, with_later};

const SAW: &str = "the test `lane::x` holds it";
const NOTE: &str = "cheap look settled it: yes; changed what was done: no";

// A repository of standalone tasks in the new layout: its directory, and their home.
pub(super) fn home(tag: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(tag);
    let home = dir.path().join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::create_dir_all(dir.path().join("specs/open/features")).unwrap();
    std::fs::create_dir_all(dir.path().join("specs/closed/standalone-tasks")).unwrap();
    (dir, home)
}

// The file of task `id` with `text`, filed with the lists `lists`.
pub(super) fn put(home: &Path, id: &str, lists: &str, text: &str) {
    let text = text.replace("T07", id);
    let file = format!(
        "---\nid: {id}\ntitle: a task\ntype: Hook\nquestions: {lists}\n---\n\n### {id} (a task)\n\nx\n{text}"
    );
    std::fs::write(home.join(format!("{id}.md")), file).unwrap();
}

// Why S1 with `text`, filed with the list Measurement, is refused, "" where it is not. Each case is a home of its own.
pub(super) fn why(text: &str, done: bool) -> String {
    let (_dir, home) = home("answers");
    put(&home, "S1", "Measurement", text);
    refusal(&home, "S1", None, done).unwrap_or_default()
}

// `text` with every answer, note and cost written.
pub(super) fn answered(text: &str) -> String {
    text.replace(PROMPT, SAW)
        .replace(AFTER_PROMPT, "unchanged, `x.log`")
        .replace(TRIAL_PROMPT, NOTE)
        .replace(COST_PROMPT, "6 minutes, 3,000 tokens (GUESS)")
}

// Would catch: a builder told of a form that `make decide` refuses, or told it where every answer is written.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.answer_can_be_looked_up.
#[test]
fn each_form_told_before_an_answer_is_written_is_taken() {
    let empty = block("Measurement", &["quick count"]);
    let told = form_told(&empty);
    for (kind, answer) in [
        ("code or a test's name in backquotes", "It is `a_test`."),
        ("a path", "Seen in rust/gate/a.rs."),
        ("a file's name", "Seen in results.md."),
        ("a task or decision by its id", "As S2281 did."),
        ("a date", "Counted on 2026-12-28."),
        ("`question <n>` of the list", "As question 2 says."),
        (
            "`not settled: <what is missing>`",
            "Not settled: no log is kept.",
        ),
    ] {
        assert!(told.contains(kind), "{told}");
        assert_eq!(fault(answer), None, "{answer}");
    }
    assert_eq!(form_told(&answered(&empty)), "");
}

// Would catch: an empty or a bare answer let through, and one that names something, or says what is missing, refused.
#[test]
fn an_answer_names_something_or_says_what_is_missing() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked.
    for good in [
        "The test `lane::x` fails without it.",
        "Read in rust/gate/a.rs, twice.",
        "Ruled in RN-213.",
        "495 T43 says so.",
        "The row of QUESTIONS_ANSWERED_IN_PROPORTION.",
        "The run of 2026-12-24.",
        "It came with dd6c6b18a5.",
        "lane.jsonl holds none.",
        "What make review-yield prints.",
        "As question 3 of the Hook list.",
        "He said \"high priority, please\".",
        "Not settled: the log of that day is gone.",
        "Not settled - nobody timed a slow run.",
    ] {
        assert_eq!(fault(good), None, "{good}");
    }
    for (bad, said) in [
        ("", "not answered"),
        ("\n", "not answered"),
        (PROMPT, "not answered"),
        ("Yes.", "names nothing"),
        ("No, it is fine and/or not needed", "names nothing"),
        ("Not settled.", "without what is missing"),
    ] {
        assert!(fault(bad).unwrap().contains(said), "{bad}");
    }
}

// Would catch: a question asked before its list asks it, or one never asked.
#[test]
fn each_question_is_due_when_its_list_asks_it() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked.
    let filed = block("Measurement", &["two compared"]);
    let before = why(&filed, false);
    // its page marks 1 and 2 `before`, 4, 6 and 11 `both`, the rest `after`
    let opens = "S1's questions due before the work are not all answered - Measurement: ";
    assert!(before.starts_with(opens), "{before}");
    let due = |said: &str| {
        said.split_once("Measurement: ")
            .unwrap()
            .1
            .split(" not answered")
            .next()
            .unwrap()
            .to_owned()
    };
    let marked = |words: &str| -> Vec<String> {
        let lines = filed.lines().filter(|l| {
            words
                .split('|')
                .any(|w| l.ends_with(&format!("(when: {w})")))
        });
        lines
            .map(|l| l.split('.').next().unwrap().to_owned())
            .collect()
    };
    assert_eq!(due(&before), marked("before|both").join(", "));
    let all = why(&filed, true);
    assert_eq!(due(&all), "1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11");
    let both = format!(
        "{} not answered for after the work",
        marked("both").join(", ")
    );
    assert!(all.contains(&both), "{all}");

    let whole = answered(&filed);
    assert_eq!(why(&whole, true), "");
    // before the work the later places may stand empty
    let early: String = whole
        .split_inclusive('\n')
        .map(|l| match l.starts_with(AFTER) {
            true => format!("{}<empty>\n", l.split_inclusive("**: ").next().unwrap()),
            false => l.to_owned(),
        })
        .collect();
    assert_eq!(why(&early, false), "");
    assert!(why(&early, true).contains("not answered for after the work"));
    let bare = whole.replacen(SAW, "Yes.", 1);
    assert!(why(&bare, false).contains("Measurement: 1 names nothing that can be looked up. An"));
}

// Would catch: a task filed before the trial was read held at its tick for a note nobody reads, or such a note taken for the answer above it.
#[test]
fn the_empty_places_of_the_trial_hold_no_task() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked.
    let old = with_trial(&block("Measurement", &["two compared"]));
    let said = old
        .replace(PROMPT, SAW)
        .replace(AFTER_PROMPT, "unchanged, `x.log`");
    assert!(said.contains(TRIAL_PROMPT) && said.contains(COST_PROMPT));
    assert_eq!(why(&said, true), "");
    let noted = old.replace(TRIAL_PROMPT, "`x.log`; yes; no");
    let all = why(&noted, true);
    assert!(all.contains("Measurement: 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11 not answered; "));
}

// Would catch: an answer on the lines under its place read as none, or a comment read as one.
#[test]
fn an_answer_may_run_over_lines_and_a_comment_is_none() {
    let filed = with_trial(&block("Measurement", &["quick count"]));
    let long = answered(&filed.replacen(PROMPT, "The log\n     has it:\n     `x.log`", 1));
    assert_eq!(why(&long, true), "");
    let cost = long.replace("6 minutes,", "Little:\n6 minutes,");
    assert_eq!(why(&cost, true), "");
    let noted = answered(&filed.replacen(
        &format!("{ANSWER}{PROMPT}"),
        &format!("{}\n<!-- `x.log` -->\nmore `x.log`", ANSWER.trim_end()),
        1,
    ));
    assert!(why(&noted, true).contains("Measurement: 1 not answered. An"));
    // words before a list's first question are nobody's answer
    let early = long.replacen("\n\n1. **", "\n\n   - **Answer**: `x`\n   more\n\n1. **", 1);
    assert_eq!(why(&early, true), "");
}

// Would catch: a question or a whole list deleted from the file and never missed, and a list that was attached wrongly impossible to
// take out.
#[test]
fn what_is_taken_out_is_seen_and_a_list_goes_with_a_reason() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked.
    let whole = answered(&block("Measurement", &["quick count"]));
    let at = whole.find("\n3. **").unwrap() + 1;
    let end = whole.find("\n4. **").unwrap() + 1;
    let less = format!("{}{}", &whole[..at], &whole[end..]);
    assert!(why(&less, false).contains("Measurement: 3 taken out of the list."));
    let gone = "Measurement: the task was filed with this list and holds it no more";
    assert!(why("", false).contains(gone));
    // a reason is held as an answer is: it names what shows it
    for reason in ["no", "it counts nothing", "not settled: what it counts"] {
        let line = format!("Questions taken out: Measurement - {reason}\n");
        assert!(why(&line, false).contains(gone), "{reason}");
    }
    let hook = "Questions taken out: Hook - `src/lib.rs` counts nothing\n";
    assert!(why(hook, false).contains(gone));
    let said = "- Questions taken out: Measurement - `src/lib.rs` counts nothing\n";
    assert_eq!(why(said, true), "");
}

// Would catch: the aim's questions dropped from a task for a reason, as a type's list may be, in its own section or in another's it is built
// in, or one of them left open before the work.
#[test]
fn the_aim_s_questions_are_answered_before_the_work_and_cannot_be_taken_out() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.aim_asked_first.
    let (_dir, home) = home("answers-aim");
    let gone = "Questions taken out: Aim - `src/lib.rs` counts nothing\n";
    put(&home, "S1", "Aim", gone);
    let why = refusal(&home, "S1", None, false).unwrap();
    assert!(why.contains("Aim: not in S1's section, and asked of all work, so it cannot be taken out - put S1's back there, its heading `### S1 Questions: Aim, any work (docs/process/question-lists/aim.md)`"), "{why}");
    let filed = block("Aim", &[]);
    put(&home, "S2", "Aim", &filed);
    let why = refusal(&home, "S2", None, false).unwrap();
    assert!(why.contains("Aim: 1, 2, 3 not answered."), "{why}");
    let why = refusal(&home, "S2", Some("S1"), false).unwrap();
    assert!(why.contains("put S2's back there, its heading `### S1 Questions: Aim, any work (docs/process/question-lists/aim.md), for S2`"), "{why}");
    put(&home, "S2", "Aim", &answered(&filed));
    assert_eq!(refusal(&home, "S2", None, true), None);
}

// Would catch: a list whose filing named no sort passed with no word of which sort it is, or asked of every sort.
#[test]
fn a_list_filed_with_no_sort_says_it_and_answers_that_sort_s_questions() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked.
    let filed = block("Measurement", &[]);
    assert!(why(&filed, false).contains("Measurement: its heading still says `sort not said`"));
    let as_sort = |sort: &str| filed.replacen("sort not said (", &format!("{sort} ("), 1);
    assert!(why(&as_sort("odd"), false).contains("`odd` is no sort its questions are asked of"));
    let quick = why(&as_sort("quick count"), true);
    let open = "Measurement: 1, 3, 4, 10 not answered;";
    assert!(quick.contains(open), "{quick}");
    let both = why(&as_sort("Quick count and a tool"), true);
    let open = "Measurement: 1, 2, 3, 4, 5, 9, 10, 11 not answered;";
    assert!(both.contains(open), "{both}");
    let hook = block("Hook", &[]).replacen("sort not said (", "small change: 5 (", 1);
    let (_dir, home) = home("answers-touched");
    put(&home, "S1", "Hook", &hook);
    assert!(refusal(&home, "S1", None, true)
        .unwrap()
        .contains("Hook: 1, 5 not answered. "));
}

// Would catch: a task built inside another's section done with its own questions unanswered.
#[test]
fn a_task_built_inside_another_is_answered_in_that_section() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked.
    let (dir, home) = home("answers-inside");
    let filed = block("Hook", &["small change"]);
    put(&home, "S1", "Hook", &answered(&filed));
    put(&home, "S2", "Hook", &filed);
    // the host's own list is not the other's
    let why = refusal(&home, "S2", Some("S1"), false).unwrap();
    assert!(why.contains("Hook: not in S1's section, where S2 is built - copy S2's list there, its heading `### S1 Questions: Hook, <its sort> (docs/process/question-lists/hooks.md), for S2`"), "{why}");
    let copied = filed.replacen("hooks.md)\n", "hooks.md), for S2\n", 1);
    put(
        &home,
        "S1",
        "Hook",
        &format!("{}{copied}", answered(&filed)),
    );
    assert!(refusal(&home, "S2", Some("S1"), false)
        .unwrap()
        .contains("Hook: 1 not answered."));
    assert_eq!(refusal(&home, "S1", None, true), None);
    put(&home, "S1", "Hook", &answered(&format!("{filed}{copied}")));
    assert_eq!(refusal(&home, "S2", Some("S1"), true), None);
    // where the host is done first, its closed file is read
    let closed = dir.path().join("specs/closed/standalone-tasks/S1.md");
    std::fs::rename(home.join("S1.md"), closed).unwrap();
    super::super::super::once::held(|| assert_eq!(refusal(&home, "S2", Some("S1"), true), None));
    assert!(refusal(&home, "S2", Some("S9"), true).is_some());
    let line = "Questions taken out of S2: Hook - it changes `src/lib.rs` and no hook\n";
    put(&home, "S3", "Hook", &format!("{}{line}", answered(&filed)));
    assert_eq!(refusal(&home, "S2", Some("S3"), true), None);
}

// Would catch: a review voided by the answers written after the work, and one that stands over a changed answer it judged.
#[test]
fn the_later_places_are_put_back_and_no_other() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.later_answers_void_nothing.
    let filed = with_trial(&block("Measurement", &["two compared"]));
    let mut was = String::new();
    let mut later = false;
    for line in filed.split_inclusive('\n') {
        if line.contains(". **") {
            later = line.contains("(when: after)");
        }
        let line = if later {
            line.to_owned()
        } else {
            line.replace(PROMPT, SAW)
        };
        was += &line;
    }
    assert_ne!(was, answered(&filed));
    assert_eq!(with_later(&was, &answered(&filed)), was);
    let changed = answered(&filed).replacen(SAW, "the test `y`", 1);
    let back = with_later(&was, &changed);
    assert_ne!(back, was);
    assert_eq!(back.replacen("the test `y`", SAW, 1), was);
    // a list the review never read is left whole
    assert_eq!(with_later("x\n", &changed), changed);
}

// Would catch: a small change that no review reads let through with its aims open, asked another list too, or asked them where its section
// does not say small change and the reviewer rules on them.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.aims_answered_unreviewed.
#[test]
fn a_small_change_with_no_review_still_owes_its_three_aims() {
    let (_dir, home) = home("answers-aims");
    let lists = block("Aim", &[]) + &block("Hook", &["new"]);
    let line = "\n**Small change.** One bound is mended.\n";
    let ask = |text: &str, done: bool| {
        put(&home, "S7", "Aim, Hook", text);
        aims_refusal(&home, "S7", None, done)
    };
    assert_eq!(ask(&lists, true), None);
    for done in [false, true] {
        let said = ask(&format!("{line}{lists}"), done).unwrap();
        let why = "no plan review rules on its three aims";
        assert!(said.contains(why), "{said}");
        assert!(said.contains("Aim: 1, 2, 3 not answered"), "{said}");
        assert!(!said.contains("Hook"), "{said}");
    }
    let answered = block("Aim", &[]).replace(PROMPT, SAW) + &block("Hook", &["new"]);
    assert_eq!(ask(&format!("{line}{answered}"), true), None);
    let gone = ask(line, true).unwrap();
    assert!(gone.contains("Aim: not in S7's section"), "{gone}");
    // one paragraph stands for the lists, answered or not, and each of its three parts is asked for
    let one = |said: &str| {
        ask(
            &format!("{line}\n**Aims.** {said}\n\n(3) apart.\n{lists}"),
            true,
        )
    };
    assert_eq!(
        one("(1) No complaint. (2) No amount,\nas #587 shows.\n(3) `x.rs` goes."),
        None
    );
    for (said, why) in [
        (
            "(1) No complaint. (2) (3) `x.rs` goes.",
            "does not answer (2)",
        ),
        ("(1) No complaint. (2) No amount.", "does not answer (3)"),
        (
            "(1) <is it right> (2) No. (3) `x.rs`.",
            "does not answer (1)",
        ),
        (
            "(1) No. (2) No. (3) Yes.",
            "names nothing that can be looked up",
        ),
    ] {
        let refused = one(said).unwrap();
        assert!(refused.contains(why), "{said}: {refused}");
    }
    // a paragraph answers for its own section's task, not for one built inside it
    put(
        &home,
        "S7",
        "Aim",
        &format!("{line}\n**Aims.** (1) No. (2) No. (3) `x.rs`.\n"),
    );
    let inside = aims_refusal(&home, "S8", Some("S7"), true);
    assert_eq!(inside, None, "S8 was filed with no list");
    put(&home, "S8", "Aim", "");
    let inside = aims_refusal(&home, "S8", Some("S7"), true).unwrap();
    assert!(inside.contains("Aim: not in S7's section"), "{inside}");
}

// Would catch: a task built inside a small change told that one paragraph answers its aims, which is read for the host alone; and what the
// refusal asks for, or a list with no question in it, refused again in words that do not say what is wrong.
#[test]
fn a_task_built_inside_a_small_change_is_asked_for_its_aims_as_a_list() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.aims_answered_unreviewed.
    let (_dir, home) = home("answers-aims-inside");
    let host =
        "\n**Small change.** One bound is mended.\n\n**Aims.** (1) No. (2) No. (3) `x.rs`.\n";
    let head = "\n### S7 Questions: Aim, any work (docs/process/question-lists/aim.md), for S8\n\n";
    put(&home, "S8", "Aim", "");
    let ask = |more: &str| {
        put(&home, "S7", "Aim", &format!("{host}{more}"));
        assert_eq!(aims_refusal(&home, "S7", None, true), None);
        aims_refusal(&home, "S8", Some("S7"), true)
    };
    let form = "each of its questions a line `<number>. **<the question>**` and under it a line `   - **Answer**: <what was seen>`";
    let gone = ask("").unwrap();
    for said in [
        "S8 is built in S7's section, which says small change, so no plan review rules on its three aims",
        head.trim(),
        "The `**Aims.**` paragraph there answers for S7 alone: S8's three are answered in S8's own list, ",
        form,
    ] {
        assert!(gone.contains(said), "{said}: {gone}");
    }
    assert!(!gone.contains("One paragraph does"), "{gone}");
    // the paragraph's form under the heading: it was called no sort of work
    let bare = ask(&format!("{head}**Aims.** (1) No. (2) No. (3) `x.rs`.\n")).unwrap();
    let why = format!("Aim: no question stands under its heading in the list's form, {form}");
    assert!(bare.contains(&why), "{bare}");
    assert!(!bare.contains("is no sort"), "{bare}");
    // the form the refusal gives is one it takes
    let list: String = (1..=3)
        .map(|n| format!("{n}. **It**\n   - **Answer**: `x.rs`\n"))
        .collect();
    assert_eq!(ask(&format!("{head}{list}")), None);
}
