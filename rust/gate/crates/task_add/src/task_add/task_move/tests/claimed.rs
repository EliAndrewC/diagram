// A move that stops after it claimed a further successor names what it claimed, never `nothing written`.

use std::path::{Path, PathBuf};

use super::super::{run, Settings};
use super::{read, world};
use crate::held::unborn;

// Why the move of 9001 into 9002 stopped, 9002 filled to `fill` and each further successor claimed by `claim`, from the features'
// directory, how many were claimed before it, and the slug.
fn stopped(
    name: &str,
    fill: usize,
    claim: &dyn Fn(&Path, usize, &str) -> Result<PathBuf, String>,
) -> String {
    let dir = unborn(name);
    let (root, d, _) = world(&dir);
    let features = root.join("specs/open/features");
    let to = features.join("9002-y-2");
    let was = (read(&d.join("tasks.md")), read(&to.join("tasks.md")));
    let asked = std::cell::Cell::new(0);
    let claim = |slug: &str| claim(&features, asked.replace(asked.get() + 1), slug);
    let s = Settings {
        fill,
        cap: 100,
        date: "2026-12-26".into(),
        common: None,
        open_repairs: Vec::new(),
        stay: std::collections::BTreeSet::new(),
        one: false,
        claim: &claim,
    };
    let why = run(&root, &d, std::slice::from_ref(&to), &s).unwrap_err();
    // whatever stopped it, no task moved
    assert_eq!((read(&d.join("tasks.md")), read(&to.join("tasks.md"))), was);
    why
}

// The directory `name` made in `features`.
fn made(features: &Path, name: &str) -> PathBuf {
    let p = features.join(name);
    std::fs::create_dir_all(&p).unwrap();
    p
}

// The words after the reason, for the successors `names` claimed and the rerun into `to`.
fn stands(names: &str, to: &str) -> String {
    format!("\nClaimed before it stopped, and standing empty: {names}. That mended, fill what stands: make task-move F=9001 TO=\"{to}\"")
}

// It would catch a second claim's failure that leaves the first claimed feature unsaid. A first claim that fails has nothing to name.
#[test]
fn a_claim_that_fails_names_the_one_before_it() {
    let one = |f: &Path, n: usize, slug: &str| match n {
        0 => Ok(made(f, &format!("9003-{slug}"))),
        _ => Err(format!("no number is free for {slug}")),
    };
    assert_eq!(
        stopped("task-move-claim-second", 3, &one),
        format!(
            "task-move: refused, no task moved - no number is free for y-4{}",
            stands("9003-y-3", "9002 9003")
        )
    );
    let none = |_: &Path, _: usize, _: &str| Err("no number is free".to_owned());
    assert_eq!(
        stopped("task-move-claim-first", 4, &none),
        "no number is free"
    );
}

// It would catch the old words, `refused, nothing written`, said by the map's refusal once a successor was claimed. An id the map holds
// is never given again, so the line refused here is one of a claimed directory with no feature number.
#[test]
fn a_map_refusal_after_a_claim_names_the_claim() {
    let odd = |f: &Path, _: usize, slug: &str| Ok(made(f, &format!("odd-{slug}")));
    let why = stopped("task-move-claim-map", 4, &odd);
    assert!(
        why.starts_with("task-move: refused, no task moved - specs/task-map.tsv line 1: not "),
        "{why}"
    );
    assert!(why.ends_with(&stands("odd-y-3", "9002 odd")), "{why}");
}

// A claimed successor whose first files cannot be written, or whose ids cannot be read, is itself named.
#[test]
fn a_claimed_successor_that_cannot_be_started_or_read_is_named() {
    let blocked = |f: &Path, _: usize, slug: &str| {
        let p = made(f, &format!("9003-{slug}"));
        made(&p, "tasks.md");
        Ok(p)
    };
    let why = stopped("task-move-claim-started", 4, &blocked);
    assert!(
        why.starts_with("task-move: refused, no task moved - "),
        "{why}"
    );
    assert!(why.ends_with(&stands("9003-y-3", "9002 9003")), "{why}");
    let unread = |f: &Path, _: usize, slug: &str| {
        let p = made(f, &format!("9003-{slug}"));
        std::fs::write(p.join("tasks-done.md"), [0xff]).unwrap();
        Ok(p)
    };
    let why = stopped("task-move-claim-read", 4, &unread);
    assert!(
        why.starts_with("task-move: refused, no task moved - "),
        "{why}"
    );
    assert!(why.ends_with(&stands("9003-y-3", "9002 9003")), "{why}");
}
