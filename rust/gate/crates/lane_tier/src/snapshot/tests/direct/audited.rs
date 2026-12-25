// Before its push the route asks the audit register's delta check of what main would take: a blocking hand-in that adds a mechanism no
// entry names is left to the batch, by the fast-forward and by the pick, and one that brings its entry goes.

use l7r_gate_core::ci::fixtures::put;

use super::*;

const AGENT: &str = ".claude/agents/new-check.md";
const ENTRY: &str = "docs/process/audits/new-check.md";
const FIELDS: &str = "---\nkind: adopted\ntitle: t\nfor: f\nmeasured: 2026-12-18\nmeasurement: m\ncommand: c\nfalsifier: f\nthreshold: t\ncost: c\nlast-audited: never\ncadence-days: 7\n";

// The entry that covers [`AGENT`].
fn entry() -> String {
    format!("{FIELDS}covers: .claude/agents/new-check.md\n---\nWhy.\n")
}

// The last `direct` line, its push refused by the check: main at `before`, the finding with the file adding it said.
fn left_to_the_batch(w: &World, origin: &Path, before: &str) -> Value {
    assert_eq!(bare_main(origin), before);
    let l = of(w, direct::EVENT).last().unwrap().clone();
    assert_eq!(l["pushed"], false, "{l}");
    let why = l["why"].as_str().unwrap();
    assert!(
        why.contains("audit-register: REFUSED - this delta adds a")
            && why.contains(AGENT)
            && why.ends_with("left to the batch"),
        "{why}"
    );
    l
}

// It would catch the route fast-forwarding main over a mechanism with no entry, or refusing it still once its entry is in.
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.asked_at_landing.
#[test]
fn a_blocking_hand_in_whose_mechanism_no_entry_names_is_not_pushed_until_its_entry_is_in() {
    let (w, origin) = world("direct-audit");
    let before = bare_main(&origin);
    put(&hand(&w), AGENT, "---\nname: new-check\n---\n");
    let s = handed_in(&w, "T01", BLOCKING, "");
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    // develop moves all the same: the batch asks the check again
    assert_eq!(w.tip(DEVELOP), s);
    let l = left_to_the_batch(&w, &origin, &before);
    assert!(l["picked"].is_null(), "{l}");
    put(&hand(&w), ENTRY, &entry());
    let s = handed_in(&w, "T05", "- [ ] T05 [blocking] its entry", "");
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    assert_eq!(bare_main(&origin), s);
}

// It would catch the pick going unasked, or judged with the entry of a change it leaves behind.
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.asked_at_landing.
#[test]
fn a_pick_whose_entry_stands_in_a_change_left_behind_is_not_pushed() {
    let (w, origin) = world("direct-audit-pick");
    let before = bare_main(&origin);
    put(&hand(&w), ENTRY, &entry());
    handed_in_to(&w, "78-y", "T02", "- [ ] T02 the entry alone", "");
    put(&hand(&w), AGENT, "---\nname: new-check\n---\n");
    handed_in(&w, "T01", BLOCKING, "");
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = left_to_the_batch(&w, &origin, &before);
    assert_eq!(l["left"], serde_json::json!(["78 T02"]));
    assert!(l["picked"].is_string(), "{l}");
}

// It would catch a commit the check cannot be asked of, gone or measured from a base that is, passing as clean.
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.asked_at_landing.
#[test]
fn a_commit_the_check_cannot_be_asked_of_is_refused() {
    let (w, _origin) = world("direct-audit-unasked");
    let tip = git(&w.root, &["rev-parse", "HEAD"]);
    let gone = "0123456789012345678901234567890123456789";
    let tree = brought(&w.common, "").unwrap();
    assert_eq!(direct::audited(&tree, &tip, &tip), Ok(()));
    for (main, commit) in [(tip.as_str(), gone), (gone, tip.as_str())] {
        let e = direct::audited(&tree, main, commit).unwrap_err();
        assert!(
            e.starts_with("the audit register could not be asked: "),
            "{e}"
        );
    }
}
