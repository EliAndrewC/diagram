// A hand-in confirms the builder's green and tests nothing itself: with none it is refused at once, `staging` where it stood and the
// tree still held; with one of exactly what the tree holds its work goes on to `staging`. A hand-in that tested would build again, for
// many minutes, what its builder has tested already.

use std::path::Path;
use std::process::Command;

use l7r_gate_core::ci::fixtures::git;

use super::{World, STAGING, WORK};

const WRITER: &str = "scripts/gates/builder-green.sh";

#[test]
fn a_hand_in_with_no_green_of_its_work_is_refused_and_one_with_it_goes_to_staging() {
    let w = World::new("flow-hand-in-green");
    let script = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../..")
        .join(WRITER);
    l7r_gate_core::write_executable(
        &w.tree.join(WRITER),
        &std::fs::read_to_string(script).unwrap(),
    );
    let was = w.tip(STAGING);
    let said = w.hand_in();
    assert_eq!(said.code, 2, "{}", said.stdout);
    let why = "no green make builder-checks stands for exactly what this tree holds";
    assert!(said.stderr.contains(why), "{}", said.stderr);
    assert_eq!(w.tip(STAGING), was);
    assert!(w.tree.join(WORK).is_file());
    // the builder runs its checks, whose recipe keeps their green
    let green = |args: &[&str]| {
        let mut cmd = Command::new(w.tree.join(WRITER));
        let out = cmd.args(args).current_dir(&w.tree).output().unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    };
    green(&["record", &green(&["tree"])]);
    let said = w.hand_in();
    assert_eq!(said.code, 0, "{}", said.stderr);
    let tip = w.tip(STAGING);
    assert_eq!(git(&w.root, &["rev-parse", &format!("{tip}^")]), was);
}
