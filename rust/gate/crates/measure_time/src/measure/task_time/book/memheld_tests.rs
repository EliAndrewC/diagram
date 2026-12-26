// A handout held past the memory line, booked as blocking of its task from the refusal to its next handout; one never handed
// out is held to its last refusal, never to the window's end.

use serde_json::json;

use super::super::super::events::ts;
use super::memheld::{book, holds_in, Held, MEM_HELD};
use super::Ledger;

fn t(hms: &str) -> f64 {
    ts(&format!("2026-12-02T{hms}Z")).unwrap()
}

fn row(hms: &str, event: &str, detail: &str) -> String {
    json!({"utc": format!("2026-12-02T{hms}Z"), "event": event, "tree": "/x/b1", "detail": detail})
        .to_string()
}

fn log() -> String {
    [
        row("08:00:00", "memory-refused", "472 T23"),
        // a retry, and another feature's handout of a task of the same name: neither ends the hold
        row("08:01:00", "memory-refused", "472 T23"),
        row("08:02:00", "take", "471 T23"),
        // a brief is no handout
        row("08:03:00", "brief", "472 T23"),
        row("08:04:00", "take", "472 T23"),
        // a fix-up bundle, its first task of its own number read plain, ended by a `make` of one of its tasks
        row("08:10:00", "memory-refused", "463 463:T79,467:T57"),
        row("08:12:30", "make", "463 467:T57"),
        // a yield retried, never handed out; another task's refusal after it
        row("08:20:00", "memory-refused", "474 T47"),
        row("08:22:00", "memory-refused", "474 T47"),
        row("08:23:00", "memory-refused", "474 T46"),
        // handed in with no handout logged, then taken again in another feature's bundle
        row("08:24:00", "memory-refused", "486 T17"),
        row("08:24:30", "done", "486 T17"),
        row("08:26:00", "memory-refused", "486 T17"),
        row("08:27:00", "take", "477 477:T546,486:T17"),
        "not json".to_owned(),
        row("bad", "memory-refused", "474 T48"),
        row("08:30:00", "memory-refused", ""),
    ]
    .join("\n")
}

#[test]
fn each_refusal_holds_its_task_to_that_task_s_next_handout() {
    let held = holds_in(&[log()]);
    let span = |f: &str, from: &str| {
        held.iter()
            .find(|h| h.feature == f && (h.from - t(from)).abs() < 1e-6)
            .map(|h| h.until)
    };
    assert_eq!(held.len(), 8, "{held:?}");
    assert_eq!(span("472", "08:00:00"), Some(t("08:04:00")));
    assert_eq!(span("472", "08:01:00"), Some(t("08:04:00")));
    assert_eq!(span("463", "08:10:00"), Some(t("08:12:30")));
    assert_eq!(span("474", "08:20:00"), Some(t("08:22:00")));
    assert_eq!(span("474", "08:23:00"), Some(t("08:23:00")));
    assert_eq!(span("486", "08:24:00"), Some(t("08:24:30")));
    assert_eq!(span("486", "08:26:00"), Some(t("08:27:00")));
    // a bundle ends at the first handout of any of its tasks, else at the last refusal of any; a row out of time order is none after it
    let of = |rows: &[String]| holds_in(&[rows.join("\n")]).remove(0).until;
    let two = row("08:10:00", "memory-refused", "472 T1 T2");
    let (one, other) = (
        row("08:14:00", "take", "472 T1"),
        row("08:12:00", "make", "472 T2"),
    );
    assert_eq!(of(&[two.clone(), other, one]), t("08:12:00"));
    let again = |hms: &str, task: &str| row(hms, "memory-refused", &format!("472 {task}"));
    let retried = [two, again("08:13:00", "T2"), again("08:15:00", "T1")];
    assert_eq!(of(&retried), t("08:15:00"));
    let early = [again("08:10:00", "T1"), row("08:09:00", "take", "472 T1")];
    assert_eq!(of(&early), t("08:10:00"));
}

#[test]
fn a_task_s_holds_book_once_as_blocking_cut_to_the_window() {
    let held = holds_in(&[log()]);
    let features = ["472-measurement-trials-perf".to_owned(), "463-x".to_owned()];
    let mut l = Ledger::default();
    book(&mut l, &held, &features, (t("08:00:30"), t("08:25:00")));
    let cell = |f: &str, task: &str| {
        l.cells
            .get(&(
                (f.to_owned(), task.to_owned()),
                MEM_HELD.to_owned(),
                String::new(),
            ))
            .copied()
            .unwrap_or_default()
    };
    // 08:00:30 (the window's start) to 08:04:00, the retry inside it counted once
    let t23 = cell("472-measurement-trials-perf", "T23");
    assert!((t23.block - 210.0).abs() < 1e-6, "{}", t23.block);
    assert!(t23.min.abs() < f64::EPSILON);
    assert!((cell("463-x", "T79").block - 150.0).abs() < 1e-6);
    // no feature named: the number itself; no handout: held to the last refusal, so one refused once books nothing
    assert!((cell("474", "T47").block - 120.0).abs() < 1e-6);
    assert!(cell("474", "T46").block.abs() < f64::EPSILON);
    // a window after every refusal books nothing for a task never handed out
    let mut after = Ledger::default();
    book(&mut after, &held, &features, (t("09:00:00"), t("21:00:00")));
    assert!(after.cells.is_empty());
    // a hold wholly outside the window books nothing
    let mut none = Ledger::default();
    let early = [Held {
        feature: "472".to_owned(),
        tasks: vec!["T1".to_owned()],
        from: t("07:00:00"),
        until: t("07:10:00"),
    }];
    book(&mut none, &early, &features, (t("08:00:00"), t("09:00:00")));
    assert!(none.cells.is_empty());
}
