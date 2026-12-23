// TWO REFUSED CHANGES EJECTED IN ONE ATTEMPT (501 T15; spec US3 scenario 7's flow test; the round arbiter's ruling
// `ask:lane-634-bar`): the lane's runner over `develop`'s snapshot of three changes, the second's line hidden by the third. The landing is
// refused on the third alone; without it the push's rows, asked again over the candidate formed anew, name the second, and it goes too
// before anything else runs. The next attempt lands the first. Red on the old code: the second was met by an attempt of its own, 7.5 to
// 9.6 minutes past its gate's build on lane-634.

use std::cell::RefCell;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_lane_snapshot::run::step;
use serde_json::{json, Value};

use super::bisect::{env, handed, lines, world_of};
use crate::run::Lane;

// The stand-in rows: `notes/b.md` stands wrong wherever `notes/c.md` does not hide it.
const LAUNCHER: &str = "#!/bin/sh
if [ -f notes/b.md ] && [ ! -f notes/c.md ]; then
  echo 'sync-with-main: a pointer does not resolve (above) - it said: notes/b.md:1: no such page' >&2; exit 1
fi
";

// The stand-in landing: refused on `notes/c.md`, then on what the rows refuse, else pushed.
const MAKEFILE: &str = concat!(
    "land:\n",
    "\t@if [ -f notes/c.md ]; then echo 'land: refused before anything ran - nothing landed, nothing ticked. Every refusal:'; echo '  push-checks: notes/c.md:1: no such page'; exit 1; fi\n",
    "\t@if [ -f notes/b.md ]; then echo 'land: refused before anything ran - nothing landed, nothing ticked. Every refusal:'; echo '  push-checks: notes/b.md:1: no such page'; exit 1; fi\n",
    "\tgit push -q origin HEAD:main\n",
);

#[test]
fn a_batch_with_two_refused_changes_ejects_both_in_one_attempt() {
    let w = world_of("flow-rows-again", MAKEFILE, &|root| {
        let at = root.join("scripts/gates/l7r-gate.sh");
        put(root, "scripts/gates/l7r-gate.sh", LAUNCHER);
        let exec = std::os::unix::fs::PermissionsExt::from_mode(0o755);
        std::fs::set_permissions(at, exec).unwrap();
        git(root, &["add", "-f", "scripts/gates/l7r-gate.sh"]);
    });
    let one = handed(&w, "T03", &[("notes/a.md", "a\n")], None);
    let two = handed(&w, "T04", &[("notes/b.md", "b\n")], None);
    let three = handed(&w, "T05", &[("notes/c.md", "c\n")], None);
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
    assert_eq!(told("eject", "change"), [json!(three), json!(two)]);
    assert_eq!(told("run", "code"), [json!(2), json!(0)], "{log:#?}");
    assert_eq!(told("landed", "landed"), [json!([one])], "{log:#?}");
}
