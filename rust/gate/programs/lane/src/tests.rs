// 499 T38: the lane program answers its verbs and no other.

use super::{dispatch, VERBS};

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn it_answers_the_lane_s_verbs_alone() {
    assert_eq!(VERBS, ["lane", "lane-step"]);
    assert_eq!(dispatch(&words(&["lane"])).unwrap().code, 2);
    let step = dispatch(&words(&["lane-step"])).unwrap();
    assert_eq!(step.code, 2);
    assert!(step.stderr.starts_with("usage: l7r-gate lane-step"));
    assert!(dispatch(&words(&["land"])).is_none());
    assert!(dispatch(&[]).is_none());
    assert!(super::exe().is_absolute());
}
