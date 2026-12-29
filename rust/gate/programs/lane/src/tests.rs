// The lane program answers its verbs and no other.

use super::{dispatch, VERBS};

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn it_answers_the_lane_s_verbs_alone() {
    let _none = karo_gate_core::ci::fixtures::no_repo("program-verbs");
    assert_eq!(VERBS, ["lane", "lane-step"]);
    assert_eq!(dispatch(&words(&["lane"])).unwrap().code, 2);
    let step = dispatch(&words(&["lane-step"])).unwrap();
    assert_eq!(step.code, 2);
    assert!(step.stderr.starts_with("usage: karo-gate lane-step"));
    assert!(dispatch(&words(&["land"])).is_none());
    assert!(dispatch(&[]).is_none());
    assert!(super::exe().is_absolute());
    assert_eq!(super::var("PATH"), std::env::var("PATH").ok());
    assert_eq!(super::var("KARO_NO_SUCH_VAR"), None);
}
