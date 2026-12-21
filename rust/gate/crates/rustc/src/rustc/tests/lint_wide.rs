// Validation's lint in one wide slot (468 T225; the GM's option 2, 2026-12-05): `rust lint --wide`, which `make static` runs
// (`make done`, `make land`), runs every owed crate's passes side by side under one wide build slot, each in a target directory
// of its own, and never takes the small lane, which stays the builders'.

use std::path::Path;

use super::super::routed;
use super::alone::{fixture, lane_world};
use super::phases::phases;
use crate::checks::scratch;
use crate::rustc::slot::mark::FILE;
use crate::rustc::World;
use l7r_base::tempdir::Held;

// A fake cargo whose clippy call waits (2 s at the most) for a second clippy call to be running beside it, and notes `overlap` or
// `alone` in `seen` and its target directory, slot mark and jobserver (`pool` where it has one) in `dirs`.
const OVERLAP: &str = r#"[ "$1" = clippy ] || exit 0
d=$(dirname "$0"); touch "$d/in-$$"
running() { ls "$d" | grep -c '^in-'; }
i=0; while [ "$(running)" -lt 2 ] && [ $i -lt 40 ]; do sleep 0.05; i=$((i+1)); done
if [ "$(running)" -ge 2 ]; then echo overlap >> "$d/seen"; else echo alone >> "$d/seen"; fi
echo "$CARGO_TARGET_DIR ${L7R_BUILD_SLOT_HELD:-none} ${CARGO_MAKEFLAGS:+pool}" >> "$d/dirs"
sleep 0.1; rm -f "$d/in-$$"; exit 0"#;

// A fake cargo whose clippy calls over crate `a` fail, each pass with its own words on stderr.
const A_RED: &str = r#"[ "$1" = clippy ] || exit 0
case "$*" in
  *--all-features*rust/a/*) echo 'second pass red' >&2; exit 101 ;;
  *rust/a/*) echo 'first pass red' >&2; exit 101 ;;
esac
exit 0"#;

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

fn lines(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

// The start marks of the marks' file at `path`, its `Token` lines (499 T30) passed over.
fn holds(path: &Path) -> Vec<String> {
    let mut marks = lines(path);
    marks.retain(|m| m.contains("\"ev\":\"Hold\""));
    marks
}

// `world` with the knob `L7R_LINT_WIDE` set to `width` (the default is none since 468 T256).
fn wide(world: Held<World>, root: &Path, width: &str) -> Held<World> {
    world.map(|w| World {
        root: l7r_base::env::Rooted::with(root, &[("L7R_LINT_WIDE", width)]),
        ..w
    })
}

// The steps of the `Phase` lines written past the first `before`.
fn steps_since(root: &Path, before: usize) -> Vec<String> {
    phases(root)[before..]
        .iter()
        .map(|l| l["step"].as_str().unwrap_or_default().to_owned())
        .collect()
}

#[test]
fn validation_s_lint_runs_its_passes_side_by_side_in_one_wide_slot_and_never_the_lane() {
    let (root, _) = fixture();
    let dir = scratch("lint-wide-slot");
    let world = wide(lane_world(&root, OVERLAP, &dir), &root, "3").map(|w| World {
        slots: crate::rustc::slot::Slots {
            pool: Some(super::pool::pool_at(&dir, 8, 0)),
            ..w.slots
        },
        ..w
    });
    let before = phases(&root).len();
    let got = routed(&world, &words(&["lint", "--wide"]));
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    assert!(
        got.stdout.contains("lint clean on 2 crate(s)"),
        "{}",
        got.stdout
    );
    // the two crates' four passes side by side, never one at a time
    let seen = lines(&world.target.join("seen"));
    assert_eq!(seen.len(), 4, "{seen:?}");
    assert!(
        seen.iter().filter(|s| *s == "overlap").count() >= 2,
        "{seen:?}"
    );
    // each in a target directory of its own under the tree's, under the one slot's mark, which nothing under it takes again, on
    // the jobserver the one slot's take joined, shared among the three side by side (477 T700)
    for line in lines(&world.target.join("dirs")) {
        let (rest, jobs) = line.rsplit_once(' ').unwrap();
        assert_eq!(jobs, "pool", "{line}");
        let (target, held) = rest.split_once(' ').unwrap();
        assert!(
            target.starts_with(&format!("{}/lint-wide-", world.target.display())),
            "{line}"
        );
        assert_eq!(held, "1", "{line}");
    }
    // one wide slot's mark, the lint's, naming both crates; no lane taken, a lint line a crate
    let marks = holds(&dir.join(FILE));
    assert_eq!(marks.len(), 1, "{marks:?}");
    let mark: serde_json::Value = serde_json::from_str(&marks[0]).unwrap();
    assert_eq!(mark["slot"], "wide");
    assert_eq!(mark["step"], "lint");
    assert_eq!(mark["crates"], serde_json::json!(["rust/a", "rust/b"]));
    let steps = steps_since(&root, before);
    assert!(!steps.iter().any(|s| s == "slot-small"), "{steps:?}");
    assert_eq!(
        steps.iter().filter(|s| *s == "lint").count(),
        2,
        "{steps:?}"
    );
    // both green and kept: the next run asks nothing
    let again = routed(&world, &words(&["lint", "--wide"]));
    assert_eq!(again.code, 0);
    assert_eq!(
        again.stdout.matches("unchanged on").count(),
        2,
        "{}",
        again.stdout
    );
    assert_eq!(lines(&world.target.join("seen")).len(), 4);
    // nothing owed takes no slot: the all-kept run writes no second mark (468 T233)
    assert_eq!(holds(&dir.join(FILE)).len(), 1);
}

#[test]
fn a_crate_s_first_red_pass_is_its_answer_beside_the_rest_green() {
    let (root, _) = fixture();
    let dir = scratch("lint-wide-red");
    let world = wide(lane_world(&root, A_RED, &dir), &root, "3");
    let got = routed(&world, &words(&["lint", "--wide"]));
    assert_eq!(got.code, 1);
    assert!(
        got.stderr.contains("lint FAILED on rust/a"),
        "{}",
        got.stderr
    );
    assert!(got.stderr.contains("first pass red"), "{}", got.stderr);
    assert!(!got.stderr.contains("second pass red"), "{}", got.stderr);
    assert!(!got.stderr.contains("FAILED on rust/b"), "{}", got.stderr);
    assert!(
        got.stderr.contains("1 crate(s) failed lint"),
        "{}",
        got.stderr
    );
    // one place: every crate's first pass queued before any second, so `a`'s second, queued after its red first ended, never runs
    let dir = scratch("lint-wide-red-one");
    let one = wide(lane_world(&root, A_RED, &dir), &root, "1");
    let got = routed(&one, &words(&["lint", "--wide"]));
    assert_eq!(got.code, 1);
    assert!(got.stderr.contains("first pass red"), "{}", got.stderr);
    let clippy: Vec<String> = lines(&one.target.join("calls"))
        .into_iter()
        .filter(|c| c.starts_with("clippy "))
        .collect();
    let on = |c: &str| clippy.iter().filter(|l| l.contains(c)).count();
    // (`b` stands green from the run above)
    assert_eq!((on("rust/a/"), on("rust/b/")), (1, 0), "{clippy:?}");
}

#[test]
fn a_width_of_none_and_a_lint_with_no_flag_keep_the_lane() {
    let (root, _) = fixture();
    let dir = scratch("lint-wide-none");
    let none = wide(lane_world(&root, "exit 0", &dir), &root, "0");
    let before = phases(&root).len();
    assert_eq!(routed(&none, &words(&["lint", "--wide"])).code, 0);
    let steps = steps_since(&root, before);
    assert_eq!(
        steps.iter().filter(|s| *s == "slot-small").count(),
        4,
        "{steps:?}"
    );
    // the flag is the lint's alone
    let test = routed(&none, &words(&["test", "--wide"]));
    assert_eq!(test.code, 2);
    assert!(test.stderr.starts_with("usage:"), "{}", test.stderr);
}

// The width's default is none (468 T256, from 468 T231's measurement): `--wide` with no knob set keeps the lane, a pass at a time.
#[test]
fn a_wide_lint_with_no_knob_set_keeps_the_lane() {
    let (root, _) = fixture();
    let dir = scratch("lint-wide-default");
    let world = lane_world(&root, "exit 0", &dir);
    let before = phases(&root).len();
    assert_eq!(routed(&world, &words(&["lint", "--wide"])).code, 0);
    let steps = steps_since(&root, before);
    assert_eq!(
        steps.iter().filter(|s| *s == "slot-small").count(),
        4,
        "{steps:?}"
    );
    // the lane's own marks, never the wide slot's
    let marks = holds(&dir.join(FILE));
    let slots: Vec<serde_json::Value> = marks
        .iter()
        .map(|m| serde_json::from_str::<serde_json::Value>(m).unwrap()["slot"].clone())
        .collect();
    assert!(!slots.contains(&serde_json::json!("wide")), "{marks:?}");
}

#[test]
fn a_crate_s_answer_is_its_first_red_pass_though_a_later_one_ran_beside_it() {
    use crate::rustc::lint::wide::joined;
    use crate::rustc::run::Ran;
    let ran = |code: i32, said: &str| Ran {
        code,
        stdout: String::new(),
        stderr: said.to_owned(),
    };
    // a pass already running when its crate's earlier pass ended red ends as it would: the red one stays the answer
    let (got, count) = joined(vec![
        (ran(0, "first"), Some(1)),
        (ran(101, "second red"), Some(2)),
        (ran(0, "third"), Some(4)),
    ]);
    assert_eq!(
        (got.code, got.stderr.as_str(), count),
        (101, "second red", Some(3))
    );
    // all green: the last pass, its counts summed, none where one gave none
    let (got, count) = joined(vec![(ran(0, "a"), Some(1)), (ran(0, "b"), None)]);
    assert_eq!((got.stderr.as_str(), count), ("b", None));
}
