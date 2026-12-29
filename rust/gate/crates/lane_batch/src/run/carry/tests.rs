// The carries' loop on picks held in memory: no git, no `make`. A real carry's conflict put back is shown in the crate
// `lane_snapshot`, `run/tests/e2e/fixup.rs`.

use super::super::bare::{bare, hand_ins, ID};
use super::super::fixup::tests::strings;
use super::*;

fn stopped(code: i32, output: &str, conflict: &[&str]) -> Picked {
    Picked {
        code,
        output: output.to_owned(),
        err: output.to_owned(),
        conflict: strings(conflict),
    }
}

#[test]
fn a_carry_in_conflict_or_unverified_ejects_its_change_and_the_rest_is_carried() {
    let b = bare("lane-carry-out");
    let (l, all) = (b.lane(), hand_ins("abc"));
    let todo: Vec<&HandIn> = all.iter().collect();
    let pick = |h: &HandIn| match &h.commit[..1] {
        "a" => stopped(1, "CONFLICT in a.txt\n", &["a.txt"]),
        "b" => stopped(1, "  land: the carry did not end verified\n", &[]),
        _ => Picked::default(),
    };
    let out = |h: &HandIn, p: &Picked| conflicted(&l, ID, &b.tree, h, &p.conflict, &p.output);
    let carried = each(&l, ID, &todo, pick, out).unwrap();
    assert_eq!(carried, [todo[2]]);
    assert_eq!(b.events(), ["eject", "owed", "eject", "owed", "carry"]);
    let lines = b.lines();
    assert_eq!(
        (&lines[4]["code"], &lines[4]["conflict"]),
        (&json!(0), &json!(["a.txt"]))
    );
    let kept = |c: &str| {
        let at = b.common.join("karo-lane/attempts");
        let at = at.join(format!("lane-1-carry-{}.log", c.repeat(10)));
        at.to_string_lossy().into_owned()
    };
    assert_eq!(
        lines[1]["line"],
        format!("lane: batch lane-1's carry of aaaaaaaaaa stopped in conflict - 461 T01 ejected as repair r1 (integrate, conflict: a.txt) - make builder-next hands it to a fresh builder; the rest of the batch goes on: {}", kept("a"))
    );
    assert_eq!(
        lines[3]["line"],
        format!("lane: batch lane-1's carry of bbbbbbbbbb stopped - 461 T02 ejected as repair r2 (integrate, carry: land: the carry did not end verified) - make builder-next hands it to a fresh builder; the rest of the batch goes on: {}", kept("b"))
    );
    assert_eq!(lines[1].get(crate::lines::STOPPED), None);
    assert!(std::fs::read_to_string(kept("a"))
        .unwrap()
        .contains("a.txt"));
    let entry = |r: &str, t: &str, c: &str, why: &str, unit: &str| {
        json!({"repair": r, "feature": "461-x", "tasks": [t], "kind": "integrate", "ejected": [c.repeat(40)], "batch": ID,
            "why": why, "units": [unit], "attempt": kept(c)})
    };
    let unverified = "land: the carry did not end verified";
    assert_eq!(
        b.entries(),
        [
            entry("r1", "T01", "a", "conflict", "a.txt"),
            entry("r2", "T02", "b", "carry", unverified)
        ]
    );
    // a conflict pins nothing for the tripwire
    let pins = crate::tripwire::pins(&lines, &b.entries(), &all, "461", "T01");
    assert!(pins.is_empty());
}

#[test]
fn a_carry_stopped_on_the_lane_s_own_tree_ejects_nothing_and_leaves_the_batch_open() {
    let b = bare("lane-carry-tree");
    let (l, one) = (b.lane(), hand_ins("a"));
    let refused = format!("{CARRY_REFUSED}; /land holds unfinished work:");
    let out = |_: &HandIn, _: &Picked| Err("ejected".to_owned());
    for (code, said) in [(2, refused.as_str()), (-1, "No such file or directory")] {
        let pick = |_: &HandIn| stopped(code, said, &[]);
        let err = each(&l, ID, &[&one[0]], pick, out).unwrap_err();
        assert_eq!(
            err,
            format!("lane: batch lane-1: the carry of aaaaaaaaaa stopped (exit {code}) on the lane's own tree, no change named - the batch stays open, resumed at the next make lane-start: {said}")
        );
        let line = b.lines().pop().unwrap();
        assert_eq!(
            (&line["code"], &line["conflict"]),
            (&json!(code), &json!([]))
        );
    }
    assert!(b.entries().is_empty());
    // a refusal's words beside a conflict are the change's own
    let pick = |_: &HandIn| stopped(2, &refused, &["a.txt"]);
    let ejected = each(&l, ID, &[&one[0]], pick, out);
    assert_eq!(ejected, Err("ejected".to_owned()));
}
