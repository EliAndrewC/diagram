// The tracked file, `docs/settings/status-line.jinja`, that the GM reads the status line by: these tests alone read it.

use super::super::{faults, STATES};
use super::{said, Fields, Value, FILE};

fn tracked() -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    std::fs::read_to_string(root.join(FILE)).unwrap()
}

// Every field is one this build names, and no state gives an error. A misspelt field would show as nothing in the line, so it has
// to be red here.
#[test]
fn the_tracked_format_reads() {
    assert_eq!(faults(&tracked()), Vec::<String>::new());
}

// No word that a reader sees is set in code: each state the code names has its word in the file.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.words_in_template.
#[test]
fn the_tracked_format_holds_the_word_of_every_state() {
    let text = tracked();
    let states = STATES.iter().flat_map(|(_, values)| values.iter());
    for state in states.chain(&["review", "fix-up", "fix-up check"]) {
        assert!(text.contains(&format!("\n  \"{state}\": \"")), "{state}");
    }
}

// The file words promotion's checks as `testing`, `retesting` and, past the first run, `retest #<n>`, whatever the code calls the
// states; validation's words are not changed with them.
#[test]
fn promotion_reads_testing_and_retesting() {
    let text = tracked();
    let mut f = Fields::default();
    f.count("builders", 5);
    f.count("doc", 3);
    f.count("max", 9);
    f.count("queued", 17);
    f.count("promoting", 3);
    f.count("promoting_run", 1);
    f.set("promoting_since", "11:55");
    f.count("promotion_queued", 2);
    f.count("validating", 6);
    f.set("validating_since", "11:50");
    f.count("validating_run", 1);
    f.set("validating_state", "gate");
    f.set("validating_also", vec!["review"]);
    let mut reads = |state: &'static str, run: usize| {
        f.set("promoting_state", state);
        f.count("promoting_run", run);
        said(&text, &f)
    };
    let line = |state: &str| {
        format!("5 + 3doc / 9 builders, 17 queued · 3 promoting since 11:55 ({state}), 2 queued · 6 validating since 11:50 (gate + review)")
    };
    assert_eq!(reads("checking", 1), line("testing"));
    assert_eq!(reads("rechecking", 1), line("retesting"));
    assert_eq!(reads("rechecking", 2), line("retest #2"));
    // stuck says what it is stuck on, whatever its run
    let red = Value::from_pairs([
        ("cause", "develop red"),
        ("repair", "r2"),
        ("state", "queued"),
    ]);
    let clash = Value::from_pairs([
        ("cause", "task ID clash"),
        ("repair", ""),
        ("state", "coordinator alerted"),
    ]);
    f.set("promoting_state", "stuck");
    f.set("promoting_causes", vec![red, clash]);
    assert_eq!(
        said(&text, &f),
        line("stuck - develop red: r2 queued; task ID clash: coordinator alerted")
    );
    // a state newer than the file prints as its name
    f.set("promoting_causes", Vec::<Value>::new());
    f.set("promoting_state", "resting");
    f.count("promoting_run", 1);
    assert_eq!(said(&text, &f), line("resting"));
}

// What the line says with no snapshot and no batch open, with validation off, and of what holds each stage.
#[test]
fn the_tracked_format_reads_as_it_did_with_nothing_open() {
    let text = tracked();
    let mut f = Fields::default();
    let head = "0 / 0 builders · ";
    let both = format!("{head}promotion queue empty · validation queue empty");
    assert_eq!(said(&text, &f), both);
    // a held tree with no builder in it, by what still runs there
    let mut trees = Fields::default();
    trees.set("handing_in", vec!["light6"]);
    trees.set("filing", vec!["light4"]);
    let own = "0 / 0 builders (handing in: light6; filing: light4) · ";
    assert_eq!(said(&text, &trees), both.replacen(head, own, 1));
    trees.set("empty", vec!["b1", "b2"]);
    let all = "0 / 0 builders (handing in: light6; filing: light4; empty: b1, b2) · ";
    assert_eq!(said(&text, &trees), both.replacen(head, all, 1));
    trees.set("waiting", vec!["b9"]);
    let all = "0 / 0 builders (handing in: light6; filing: light4; waiting: b9; empty: b1, b2) · ";
    assert_eq!(said(&text, &trees), both.replacen(head, all, 1));
    let mut waits = Fields::default();
    waits.set("waiting", vec!["b9"]);
    let alone = "0 / 0 builders (waiting: b9) · ";
    assert_eq!(said(&text, &waits), both.replacen(head, alone, 1));
    f.count("promotion_queued", 2);
    f.set("promotion_stuck", "ejected change");
    f.set("promotion_stuck_repair", "r634");
    f.set("promotion_stuck_state", "running");
    f.set("main_waits", true);
    f.count("validation_queued", 4);
    f.set("validation_stuck", "main conflict");
    f.set("validation_rebuilding", true);
    f.set("validation_rebuilding_since", "8:22");
    let held = "promotion: 2 queued (stuck - ejected change: r634 running) · main change waiting on its conflict's repair · ";
    assert_eq!(
        said(&text, &f),
        format!("{head}{held}validation: 4 queued (stuck - main conflict) (rebuilding tools since 8:22)")
    );
    f.set("main_waits_repair", "r635");
    f.set("main_waits_state", "handed in");
    f.set("validation_off", true);
    let held = held.replace("its conflict's repair", "r635 (handed in)");
    assert_eq!(
        said(&text, &f),
        format!("{head}{held}validation off, 4 queued")
    );
}

// The GM's words of 2026-12-27: "don't list them individually, just say e.g. `21 designated queued`".
// Asserts STATUS_LINE_SAYS_EACH_ONCE.words_in_template.
#[test]
fn the_tracked_format_says_the_designated_tasks_queued() {
    let mut f = Fields::default();
    f.count("queued", 21);
    let head = |f: &Fields| said(&tracked(), f).split(" · ").next().unwrap().to_owned();
    assert_eq!(head(&f), "0 / 0 builders, 21 queued");
    f.set("designated", true);
    assert_eq!(head(&f), "0 / 0 builders, 21 designated queued");
}
