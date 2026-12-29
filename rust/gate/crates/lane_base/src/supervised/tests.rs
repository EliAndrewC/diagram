// Which runner a supervisor watches: its words, its locks, its command line and its lines of the log.

use crate::locks::tests::locked;

use super::*;

#[test]
fn each_runner_has_its_word_its_locks_and_its_command_line() {
    let dir = karo_gate_core::ci::fixtures::scratch("lane-supervised");
    let common = dir.path();
    let launcher = Path::new("/g.sh");
    for (which, word, said, own, lock) in [
        (
            Which::Lane,
            "lane",
            "the lane's runner",
            "lane.lock",
            "supervise-lane.lock",
        ),
        (
            Which::Check,
            "check",
            "the correctness tier's runner",
            "check.lock",
            "supervise-check.lock",
        ),
    ] {
        assert_eq!(Which::parse(word), Some(which));
        assert_eq!((which.name(), which.said()), (word, said));
        assert!(which.runner_lock(common).ends_with(own), "{own}");
        assert!(lock_path(common, which).ends_with(lock), "{lock}");
        let tier = which.words(launcher, common).contains(&"--tier".to_owned());
        assert_eq!(tier, which == Which::Check);
        assert!(!held(common, which));
        let supervisor = locked(&lock_path(common, which));
        assert!(held(common, which));
        drop(supervisor);
    }
    assert_eq!(Which::parse("both"), None);
}

#[test]
fn each_runner_s_lines_carry_its_supervisor_and_are_read_back_as_its_own() {
    let dir = karo_gate_core::ci::fixtures::scratch("lane-supervised-lines");
    let common = dir.path();
    for which in [Which::Lane, Which::Check] {
        which.append(common, RESTART, json!({"pid": 1})).unwrap();
    }
    let all = log::read(common);
    for which in [Which::Lane, Which::Check] {
        let own = which.own(&all);
        assert_eq!(own.len(), 1);
        assert_eq!(own[0]["supervisor"], which.name());
        assert_eq!(own[0]["tier"] == "check", which == Which::Check);
    }
}
