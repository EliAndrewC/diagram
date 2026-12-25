// The words a speed-up is done with, and those it is held for, over the real page's question.

use super::super::super::tests::block;
use super::super::super::AFTER_PROMPT;
use super::super::refusal;
use super::super::tests::{answered, home, put, why};

// Would catch: a speed-up done while it stands far above what it should take, or with a rest nobody explains, and no task that goes on; one
// that says neither; one that names itself; and a part with its next task, or a finished one, refused.
#[test]
fn a_speed_up_far_above_what_it_should_take_names_the_task_that_goes_on() {
    // Asserts TIME_THE_GOAL_COUNT_THE_GATE.unfinished_names_next.
    let (_dir, home) = home("answers-speed");
    let filed = block("Speed-up", &[]);
    let at = filed.find("\n12. **").unwrap();
    let asks = |after: &str, done: bool| {
        let last = filed[at..].replacen(AFTER_PROMPT, after, 1);
        put(
            &home,
            "S1",
            "Speed-up",
            &answered(&format!("{}{last}", &filed[..at])),
        );
        refusal(&home, "S1", None, done).unwrap_or_default()
    };
    for good in [
        "time 1.5 times above, memory 3 times above: the parsing, `x.log`",
        "9.9 times above, `x.log`",
        "memory 1,200 times above, `x.log`; goes on in S2",
        "2 times above, the rest not accounted for, `x.log`; goes on\n     in `F477.T07`",
        "Not settled: nobody timed it alone. Goes on in S2",
    ] {
        assert_eq!(asks(good, true), "", "{good}");
    }
    let far = "Speed-up: 12 stands ten times or more above what it should take, or has a rest";
    for bad in [
        "10 times above, `x.log`",
        "time 2 times above, memory 1,200 times above, `x.log`",
        "2 times above, the rest not accounted for, `x.log`",
        "40 times above, `x.log`; goes on in S1",
        "40 times above, as S2 found",
        "Not settled: nobody timed it alone.",
    ] {
        assert!(asks(bad, true).contains(far), "{bad}");
        // what it came to is not due before the work
        assert_eq!(asks(bad, false), "", "{bad}");
    }
    let unsaid = "Speed-up: 12 does not say after the work how far it stands above";
    assert!(asks("half the old time, `x.log`; goes on in S2", true).contains(unsaid));
    assert!(asks("", true).contains("Speed-up: 12 not answered for after the work"));
    // no other list's twelfth question, nor another question of this one, is read so
    assert_eq!(why(&answered(&block("Measurement", &["a tool"])), true), "");
}
