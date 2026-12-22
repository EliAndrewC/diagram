// A RED REPAIR'S OWN EJECTED CHANGE SETTLES ITS DONE REF (477 T469): r488 (483 T59, 2026-12-13) was briefed `REPAIR=r488` on the
// tree its task already held - taken at `staging`'s tip while it held the ejected 7237f27e26, so the tree held that change's work
// and no `builds-on` line was logged - and its hand-in was refused twice: `refs/heads/task/483-T59 (7237f27e26) is done and not yet
// carried - carry it first`. Carrying it would have applied its work twice; the repair's own hand-in supersedes that ref.

use serde_json::json;

use super::{world, OLD, SHA, T01};

#[test]
fn a_red_repair_s_hand_in_is_not_held_by_its_own_ejected_change_s_done_ref() {
    let w = world("done-ejected-own", "T01");
    w.waits(T01, OLD, "9001 T01: the ejected change");
    w.repair(&["T01"], OLD);
    w.log("brief", "9001 T01", &json!({"kind": "fix", "repair": "r1"}));
    w.change("??", "scripts/n.py", "n = 1\n");
    // RED FIRST: refused - "refs/l7r/done/9001-T01 (<own>, \"9001 T01: the ejected change\") is done and not yet carried"
    let said = w.done("T01", "9001 T01 (repair r1): the fix");
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    // the repair's done answers the entry and supersedes the ejected ref
    assert_eq!(w.last("done")["repair_of"], "r1");
    assert_eq!(w.acts()[2], format!("update-ref {T01} {SHA}"));
}

#[test]
fn a_done_ref_the_repair_did_not_eject_still_waits_on_its_carry() {
    let w = world("done-ejected-other", "T01");
    w.waits(T01, OLD, "9001 T01: a later hand-in");
    w.repair(&["T01"], SHA);
    w.log("brief", "9001 T01", &json!({"kind": "fix", "repair": "r1"}));
    w.change("??", "scripts/n.py", "n = 1\n");
    let said = w.done("T01", "9001 T01 (repair r1): the fix");
    let why = format!(
        "{T01} ({}, \"9001 T01: a later hand-in\") is done and not yet carried",
        &OLD[..10]
    );
    w.refused(&said, &why);
}

// 461 T193: a hand-in before an integrate repair's rest is applied is refused, nothing done - its done would supersede the rest's
// ref and drop its change. Which change is lacking is `dones/rest.rs`'s to say.
#[test]
fn a_hand_in_before_its_repair_s_rest_is_applied_is_refused() {
    let w = world("done-rest", "T01");
    w.change("??", "scripts/n.py", "n = 1\n");
    w.says.borrow_mut().unapplied = Some("the rest stands\n".to_owned());
    w.refused(&w.done("T01", "m"), "the rest stands\n");
}
