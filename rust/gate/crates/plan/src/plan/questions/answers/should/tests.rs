// The line a small speed-up gives its sum in: asked for, read, and told to its judge.

use std::path::Path;

use super::super::super::tests::block;
use super::super::super::{AFTER_PROMPT, PROMPT};
use super::super::tests::{answered, home, put};
use super::super::{aims_refusal, refusal};
use super::*;

const SMALL: &str =
    "\n**Small change.** a word.\n\n**Aims.** (1) yes, `x.log` (2) it is (3) the cause goes\n\n";
const GOOD: &str = "**Should take.** 3 git starts at 15 ms, 0.045 processor seconds;";

fn put_typed(home: &Path, id: &str, types: &str, text: &str) {
    put(home, id, "", text);
    let at = home.join(format!("{id}.md"));
    let was = std::fs::read_to_string(&at).unwrap();
    let now = was.replacen("type: Hook", &format!("type: {types}"), 1);
    std::fs::write(at, now.replacen("questions: \n", "", 1)).unwrap();
}

// Would catch: a small speed-up let through with no sum, a bare time taken for one, one of another type asked, and a sum refused.
// Asserts TIME_THE_GOAL_COUNT_THE_GATE.sum_judged_by_another.
#[test]
fn a_small_speed_up_gives_its_sum_in_one_line() {
    let (_dir, home) = home("should-small");
    let ask = |types: &str, line: &str, done: bool| {
        put_typed(&home, "S1", types, &format!("{SMALL}{line}\n"));
        aims_refusal(&home, "S1", None, done).unwrap_or_default()
    };
    assert_eq!(ask("Hook", "", true), "");
    for (line, why) in [
        ("", "is not written"),
        ("**Should take.** <each thing>", "is not written"),
        (
            "**Should take.** about 1 s (GUESS), as S2202 said on 2026-12-28",
            "holds no sum",
        ),
        (
            "**Should take.** about 1 s; 2.5 times above",
            "holds no sum",
        ),
        ("**Should take.** not settled", "without what is missing"),
    ] {
        let said = ask("Hook, Speed-up", line, false);
        assert!(said.contains(why) && said.contains(MARK), "{line}: {said}");
    }
    let sum = format!("{GOOD} 2 times above");
    assert_eq!(ask("Speed-up", &sum, true), "");
    assert_eq!(ask("Speed-up", &format!("{GOOD} not yet"), false), "");
    assert!(ask("Speed-up", GOOD, true).contains("does not say after the work"));
    let open = "**Should take.** not settled: nobody has timed the disk";
    assert_eq!(ask("Speed-up", open, false), "");
    assert!(ask("Speed-up", open, true).contains("go on, or file the task"));
    // said beside the aims it still owes
    put_typed(
        &home,
        "S1",
        "Speed-up",
        "\n**Small change.** a word.\n\n**Aims.** (1) x\n",
    );
    let both = aims_refusal(&home, "S1", None, false).unwrap();
    assert!(both.contains("does not answer (2)"));
    assert!(both.contains(MARK));
}

// Would catch: a speed-up with no list let through, one with the list asked twice, and the list's answer not taken for a small change.
// Asserts TIME_THE_GOAL_COUNT_THE_GATE.sum_judged_by_another.
#[test]
fn the_question_in_the_list_does_as_well() {
    let (_dir, home) = home("should-list");
    put_typed(&home, "S1", "Speed-up", "");
    assert!(refusal(&home, "S1", None, true).unwrap().contains(MARK));
    let list = block("Speed-up", &[]);
    put_typed(&home, "S1", "Speed-up", &list);
    assert!(!refusal(&home, "S1", None, true).unwrap().contains(MARK));
    let far = |said: &str| {
        let text = list
            .replace(PROMPT, "3 reads, `x.log`")
            .replace(AFTER_PROMPT, said);
        put_typed(
            &home,
            "S1",
            "Speed-up",
            &format!("{SMALL}{}", answered(&text)),
        );
        aims_refusal(&home, "S1", None, true)
    };
    assert_eq!(far("2 times above, `x.log`"), None);
    assert!(far("half the old, `x.log`").unwrap().contains(MARK));
    assert_eq!(sum_of(&list), "");
    assert_eq!(sum_of(&list.replace(PROMPT, "3 reads")), "3 reads");
    assert_eq!(aims_refusal(&home, "S99", None, true), None);
}

// Would catch: a task built inside another taking the other's sum for its own.
// Asserts TIME_THE_GOAL_COUNT_THE_GATE.sum_judged_by_another.
#[test]
fn a_task_built_inside_another_has_a_line_of_its_own() {
    let (_dir, home) = home("should-inside");
    put_typed(&home, "S2", "Speed-up", "");
    put_typed(
        &home,
        "S1",
        "Hook",
        &format!("{SMALL}{GOOD} 1 times above\n"),
    );
    let why = owed(&home, "S2", Some("S1"), true, false).unwrap();
    assert!(why.contains("**Should take, for S2.**"), "{why}");
    assert_eq!(line_now(&home, "S2", Some("S1")), "");
    let own = GOOD.replace("take.", "take, for S2.");
    put_typed(
        &home,
        "S1",
        "Hook",
        &format!("{SMALL}{own} 1 times above\n"),
    );
    assert_eq!(owed(&home, "S2", Some("S1"), true, false), None);
    assert!(line_now(&home, "S2", Some("S1")).starts_with("3 git starts"));
    assert!(holds_sum(&own) && !holds_sum(SMALL));
}
