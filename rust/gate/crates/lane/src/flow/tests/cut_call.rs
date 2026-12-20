// 497 T14: a hand-in whose call was cut at its time limit goes on, and the same words asked after its real release are told how it
// ended, with nothing started again. On 2026-12-19 495 T29's hand-in was cut twice so, and ended at its third run.

use std::os::unix::process::CommandExt as _;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use l7r_base::signal::{send, Target, SIGKILL};

use super::{handed, World, STAGING};

#[test]
fn a_hand_in_whose_call_was_cut_answers_the_same_words_after_its_release() {
    let w = World::new("flow-cut-call");
    let side = w.common.join("cut-call");
    std::fs::create_dir_all(&side).unwrap();
    // the run stands at its gate while the real hand-in does its work and frees the tree, then ends
    let rules = side.join("rules.mk");
    let at = side.display();
    let recipe = format!(
        "builder-done:\n\t@echo ran >> {at}/count; touch {at}/began; until [ -e {at}/gate ]; do sleep 0.05; done; echo handed in to the lane\n"
    );
    std::fs::write(&rules, recipe).unwrap();
    let stand_in =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../scripts/gates/last-run.sh");
    let ask = || {
        let mut c = Command::new("bash");
        c.arg(&stand_in)
            .args(["builder-done", "T=T01", "F=900", "MSG=a subject"])
            .current_dir(&w.tree)
            .env("MAKEFILES", &rules)
            .env_remove("MAKEFLAGS")
            .env_remove("MAKELEVEL")
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .stdout(Stdio::piped());
        c
    };
    let mut call = ask().process_group(0).spawn().unwrap();
    let began = l7r_base::poll::until(Duration::from_secs(30), Duration::from_millis(20), || {
        side.join("began").exists()
    });
    assert!(send(Target::Group(call.id()), SIGKILL));
    call.wait().unwrap();
    let before = w.tip(STAGING);
    let said = w.hand_in();
    std::fs::write(side.join("gate"), "").unwrap();
    let out = ask().output().unwrap();
    assert!(began);
    handed(&said);
    assert_ne!(w.tip(STAGING), before);
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "handed in to the lane\n"
    );
    let count = std::fs::read_to_string(side.join("count")).unwrap();
    assert_eq!((out.status.code(), count.as_str()), (Some(0), "ran\n"));
}
