// A HAND-IN IS NOT EJECTED FOR A RED THAT STOOD BEFORE IT: the lane's runner over `develop`'s snapshot of two changes. The first alters a
// check's rule; the second soundly edits the one file the check then finds red, so the record places the red on it. The gate run just
// before the second is red in the same finding, so the second is spared and lands, and the first is held out for its repair.

use std::cell::RefCell;

use karo_gate_lane_snapshot::run::step;
use serde_json::{json, Value};

use super::bisect::{env, handed, lines, world_of};
use crate::run::Lane;

// The stand-in landing and gate: a finding in `tools/tool.sh` wherever the tree holds the altered rule. Each file has a directory of its
// own, for a change under a directory that a held one made is held out with it.
const MAKEFILE: &str = concat!(
    "FINDS = @if [ -f rules/rule.txt ]; then echo 'pipe-race: tools/tool.sh:6: x'; echo 'hooks-test FAILED: pipe-race'; exit 1; fi\n",
    "land:\n",
    "\t$(FINDS)\n",
    "\tgit push -q origin HEAD:main\n",
    "done hooks-test:\n",
    "\t$(FINDS)\n",
);

// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_batch_s_red_an_earlier_hand_in_brought_ejects_that_one_and_lands_the_file_s_editor() {
    let w = world_of("flow-stood-before", MAKEFILE, &|_| {});
    let rule = handed(&w, "T03", &[("rules/rule.txt", "r\n")], None);
    let edit = handed(&w, "T04", &[("tools/tool.sh", "t\n")], None);
    let moved = RefCell::new(None);
    let l = Lane {
        common: &w.common,
        now: &|| 1000.0,
        env: &env,
        moved: &moved,
    };
    let stepped = step(&l);
    let log = crate::log::read(&w.common).to_vec();
    assert_eq!(stepped, Ok(true), "{log:#?}");
    let told = |event: &str, field: &str| -> Vec<Value> {
        let of = lines(&w, event);
        of.iter().map(|x| x[field].clone()).collect()
    };
    assert_eq!(told("spared", "change"), [json!(edit)], "{log:#?}");
    assert_eq!(told("eject", "change"), [json!(rule)]);
    assert_eq!(told("landed", "landed"), [json!([edit])], "{log:#?}");
}

// The same with the two handed in the other way round and one more after them: the gate run on the file's editor alone is green, so the
// later change that altered the rule is held out, and the editor lands.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_batch_s_red_a_later_hand_in_brought_ejects_that_one_and_lands_the_file_s_editor() {
    let w = world_of("flow-stood-later", MAKEFILE, &|_| {});
    let edit = handed(&w, "T03", &[("tools/tool.sh", "t\n")], None);
    let rule = handed(&w, "T04", &[("rules/rule.txt", "r\n")], None);
    let last = handed(&w, "T05", &[("notes/n.md", "n\n")], None);
    let moved = RefCell::new(None);
    let l = Lane {
        common: &w.common,
        now: &|| 1000.0,
        env: &env,
        moved: &moved,
    };
    let stepped = step(&l);
    let log = crate::log::read(&w.common).to_vec();
    assert_eq!(stepped, Ok(true), "{log:#?}");
    let told = |event: &str, field: &str| -> Vec<Value> {
        let of = lines(&w, event);
        of.iter().map(|x| x[field].clone()).collect()
    };
    assert_eq!(told("spared", "change"), [json!(edit)], "{log:#?}");
    assert_eq!(told("eject", "change"), [json!(rule)]);
    assert_eq!(told("landed", "landed"), [json!([edit, last])], "{log:#?}");
}
