// `make task-add RESEARCH=`: what a filing by hand says of the research its task's own work does, and what one that is asked nothing gets.

use super::super::research::asked;

fn field(env: &[(&str, &str)], need: bool, how: (bool, bool)) -> Result<String, String> {
    let env = |k: &str| {
        let own = env.iter().find(|(n, _)| *n == k);
        own.map(|(_, v)| (*v).to_owned())
    };
    asked((&env, need), how).map_err(|no| no.stderr)
}

// Asserts RESEARCH_WAITS_ON_SWITCH.asked_at_filing.
#[test]
fn a_filing_by_hand_says_what_research_its_task_does() {
    let none = (false, false);
    let said = |w| field(&[("TASK_RESEARCH", w)], true, none);
    assert_eq!(said("rendering"), Ok("rendering".to_owned()));
    assert_eq!(said("sources"), Ok("sources".to_owned()));
    assert_eq!(
        said("sources, physical"),
        Ok("physical, sources".to_owned())
    );
    // the flag an older make line gives
    let flag = field(&[], true, (false, true));
    assert_eq!(flag, Ok("physical".to_owned()));
    for (words, why) in [
        ("", "say what research"),
        ("web", "RESEARCH=web is no word"),
        ("rendering sources", "stands alone"),
    ] {
        let no = said(words).unwrap_err();
        let whole = no.contains(why) && no.contains("RESEARCH=sources (it searches");
        assert!(whole, "{no}");
    }
}

// Asserts RESEARCH_WAITS_ON_SWITCH.asked_at_filing.
#[test]
fn a_tool_s_filing_and_one_its_text_answers_are_asked_nothing() {
    let none = (false, false);
    let plain = Ok("rendering".to_owned());
    assert_eq!(field(&[], false, none), plain);
    assert_eq!(field(&[], true, (true, false)), plain);
    for var in ["TASK_CLOSE_OUT", "TASK_FOLD_INTO"] {
        assert_eq!(field(&[(var, "T01")], true, none), plain);
    }
}
