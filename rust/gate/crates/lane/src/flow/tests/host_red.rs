// A RED OF THE MACHINE THAT A KEPT GREEN HIDES ON `origin/main` (501 T78): a test that reads the host is red wherever it runs, and the
// gate runs it only where a change touched its crate; elsewhere its kept green answers. The lane's runner over `develop`'s snapshot, as
// in `bisect.rs`, its stand-in `make` red in that test at a `land` whose tree holds [`TOUCHED`] and at a `rust-test` of the crate run
// fresh; `done` and a `rust-test` not fresh are green. Whether the change that touched the crate is the chain's first or stands behind
// a green one, no change is ejected and main's one repair is filed.

use std::cell::RefCell;

use l7r_gate_core::ci::fixtures::{git, put};
use serde_json::{json, Value};

use super::bisect::{env, handed, lines, world_of};
use crate::run::Lane;
use l7r_gate_lane_snapshot::run::step;

// The file whose change makes the gate run the crate's test.
const TOUCHED: &str = "notes/touched.txt";

const MAKEFILE: &str = concat!(
    "RED = echo \"thread 'host' panicked at gate/host/src/lib.rs:1:1:\"; exit 1\n",
    "land:\n",
    "\t@if [ -f notes/touched.txt ]; then $(RED); fi\n",
    "\tgit push -q origin HEAD:main\n",
    "done:\n",
    "\t@true\n",
    "rust-test:\n",
    "\t@if [ \"$(CRATE) $(L7R_RUST_FRESH)\" = 'rust/gate/host 1' ]; then $(RED); fi\n",
);

// The runner's one step over a snapshot holding `before`, each a change of its own, and then the change that touched the crate:
// nothing ejected, `before` landed, main's repair filed.
fn is_main_s_red(tag: &str, before: &[(&str, &str)]) {
    let w = world_of(tag, MAKEFILE, &|root| {
        put(
            root,
            "rust/gate/host/Cargo.toml",
            "[package]\nname = \"host\"\n",
        );
        git(root, &["add", "rust"]);
    });
    let sound: Vec<String> = before
        .iter()
        .map(|(task, file)| handed(&w, task, &[(file, "s\n")], None))
        .collect();
    handed(&w, "T06", &[(TOUCHED, "t\n")], None);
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
    assert!(lines(&w, "eject").is_empty(), "{log:#?}");
    let landed: Vec<Value> = lines(&w, "landed")
        .iter()
        .map(|x| x["landed"].clone())
        .collect();
    assert_eq!(landed, [json!(sound)], "{log:#?}");
    let filed: Vec<Value> = crate::repairs::read(&w.common)
        .iter()
        .map(|r| r["why"].clone())
        .collect();
    assert_eq!(filed, ["main"], "{log:#?}");
}

#[test]
fn a_red_of_the_machine_met_at_the_first_change_is_main_s() {
    is_main_s_red("flow-host-first", &[]);
}

#[test]
fn a_red_of_the_machine_met_behind_a_green_change_is_main_s() {
    is_main_s_red("flow-host-later", &[("T05", "notes/sound.txt")]);
}
