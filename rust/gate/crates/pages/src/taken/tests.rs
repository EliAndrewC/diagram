// What a start may say it works on. The claims themselves are tested with the trees they are made for (`trees/tests/claims.rs`).

use super::{claimed, work, Work};

fn briefs(of: &[&str]) -> Vec<String> {
    of.iter().map(|b| (*b).to_owned()).collect()
}

// Catches a form of naming a task that the record would hold under another name than the runner's.
// Asserts POOL_TREES_KEPT_BUSY.research_claimed.
#[test]
fn tasks_are_read_in_every_form_they_are_written_in() {
    let read = |t: &str| work(t, &briefs(&["a.md"]));
    let two = Ok(Work::Tasks(briefs(&["521 T03", "521 T04a"])));
    for form in [
        "521 T03 T04a",
        "521 T03, 521 T04a",
        "F521.T03 F521.T04a",
        "521:T03,T04a",
    ] {
        assert_eq!(read(form), two, "{form}");
    }
    let of_two = Ok(Work::Tasks(briefs(&[
        "521 T03",
        "518 T09",
        "standalone S118",
    ])));
    assert_eq!(read("521 T03, 518 T09, S118"), of_two);
    for form in ["T03", "521", "521 T", "the reply", ","] {
        let refused = read(form).unwrap_err().contains("names no tasks");
        assert!(refused, "{form}");
    }
}

// Asserts POOL_TREES_KEPT_BUSY.research_claimed.
#[test]
fn a_start_on_no_task_gives_its_reason_and_a_resumed_one_alone_says_nothing() {
    let read = |t: &str, b: &[&str]| work(t, &briefs(b));
    assert_eq!(
        read("none: a trial of the judge", &["a.md"]),
        Ok(Work::Tasks(Vec::new()))
    );
    for short in ["none", "none:", "none: trial"] {
        assert!(read(short, &["a.md"])
            .unwrap_err()
            .contains("needs its reason"));
    }
    assert_eq!(read("", &["resume:s:a.md"]), Ok(Work::Resumed));
    for unsaid in [&["a.md"][..], &["resume:s:a.md", "b.md"], &[]] {
        assert!(read(" ", unsaid).unwrap_err().contains("say which tasks"));
    }
}

// Asserts POOL_TREES_KEPT_BUSY.research_claimed.
#[test]
fn a_line_that_is_no_claim_is_none() {
    assert_eq!(
        claimed("521 T03 pages8 x"),
        Some(("521 T03".to_owned(), "pages8"))
    );
    assert_eq!(claimed("521 T03"), None);
}
