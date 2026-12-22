// A BUILD HALF'S HAND-IN NEVER WAITS SILENTLY (465 T12): 461 T236 (refs/l7r/done/461-T236 1a0adc863f) and T248 (ef56e44934) were
// briefed `build-half`, reported the whole task built ("no closing half needed"), and were told `handed in to the lane` - but a
// build half's commit is kept off `staging` until its closing half hands in, and none was ever briefed, so neither reached
// `staging`, `develop` or main. A build half whose message says it completes its task is a fix's hand-in; any other is told, loudly,
// that it waits on its closing half, with that brief; and every done ref whose commit `staging` (or main) lacks is listed.

use serde_json::json;

use super::{world, SHA};

#[test]
fn a_build_half_that_says_it_completes_its_task_is_a_fix_s_hand_in() {
    let w = world("done-whole", "T01");
    let kind = |msg: &str| w.found("T01", msg).ok().unwrap().kind();
    w.log("brief", "9001 T01", &json!({"kind": "build-half"}));
    assert_eq!(kind("s").as_deref(), Some("build-half"));
    for whole in [
        "s\n\nCompletes: T01",
        "s\n\nDecisions:\n- the whole command fit in this half, no closing half needed",
        "s\n\nNo Closing Half: it all fit",
    ] {
        assert_eq!(kind(whole).as_deref(), Some("fix"), "{whole}");
    }
    // a measurement's `Completes:` line keeps its kind
    w.log("brief", "9001 T01", &json!({"kind": "measurement"}));
    let measured = kind("s\n\nCompletes: T01");
    assert_eq!(measured.as_deref(), Some("measurement"));
}

#[test]
fn a_build_half_kept_off_staging_is_told_it_waits_on_its_closing_half_never_handed_in_to_the_lane()
{
    let w = world("done-half", "T01");
    let f = w.found("T01", "the build half").ok().unwrap();
    let said = f.kept(SHA, Some("start"));
    assert_eq!(said.code, 0);
    let lane = said.stdout.contains("handed in to the lane");
    assert!(!lane, "{}", said.stdout);
    let waits = "NOT on refs/heads/staging: a build half's commit waits on its closing half - make builder-brief T=T01 F=9001 KIND=closing-half";
    assert!(said.stdout.contains(waits), "{}", said.stdout);
    // the check of the done refs staging lacks (`dones/whole.rs`) closes the reply
    assert!(said.stdout.ends_with("off staging\n"), "{}", said.stdout);
}
