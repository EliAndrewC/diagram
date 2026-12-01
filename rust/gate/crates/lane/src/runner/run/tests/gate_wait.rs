//! THE GATE OF A KILLED RUNNER WAITED OUT (feature 464 T82; `bring.rs`'s `gate_left`): a live `make done` holding the lane's tree's
//! gate lock - a runner killed while its landing's gate ran on - is waited out before the tree is brought, with one `gate-wait`
//! line, so the next batch's landing is never refused by it nor its tree moved under it (batch lane-26, 2026-11-30, 01:27Z).

use super::*;

/// A process whose command line a gate lock reads as a live `make done` (`l7r_gate_tree::lock`'s `running_gate`): `/bin/sh` run as
/// `<dir>/make -c 'sleep <s>; :' done`, alive for `s` seconds - killed and waited for when dropped, so a red test leaves none.
struct Gate(std::process::Child);

impl Drop for Gate {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn fake_gate(w: &World, s: u32) -> Gate {
    let make = w.dir.path().join("bin").join("make");
    std::fs::create_dir_all(make.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink("/bin/sh", &make).unwrap();
    std::process::Command::new(&make)
        .args(["-c", &format!("sleep {s}; :"), "done"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(Gate)
        .unwrap()
}

#[test]
fn a_killed_runner_s_gate_still_running_in_the_lane_s_tree_is_waited_out_before_the_batch_runs() {
    let w = world("lane-gate-wait");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let mut gate = fake_gate(&w, 3);
    let land = w.dir.path().join("repo-land");
    let dir = git(&land, &["rev-parse", "--absolute-git-dir"]);
    let lock = json!({"pid": gate.0.id(), "t": 0.0}).to_string();
    std::fs::write(std::path::Path::new(&dir).join("gate.lock"), lock).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    // the gate had ended before the batch's tree was brought, and the batch landed
    assert!(gate.0.try_wait().unwrap().is_some());
    let waits: Vec<Value> = w
        .lane()
        .into_iter()
        .filter(|x| x["event"] == "gate-wait")
        .collect();
    assert_eq!(waits.len(), 1, "{:?}", w.events());
    assert_eq!(waits[0]["pid"], json!(gate.0.id()));
    let landed: Vec<Value> = w
        .lane()
        .into_iter()
        .filter(|x| x["event"] == "landed")
        .collect();
    assert_eq!(landed[0]["landed"], json!([one]));
}

/// A tree's git dir is git's answer, never its failure read as a path (462 T637): a git that could not run or answer is asked again.
#[test]
fn a_git_that_cannot_name_the_tree_s_git_dir_is_asked_again_never_read_as_an_empty_path() {
    use super::super::gate_lock::git_dir;
    let tree = std::path::Path::new("/the/tree");
    for failed in [
        (Some(128), String::new(), "fatal: simulated".to_owned()),
        (None, String::new(), String::new()),
        (Some(0), "\n".to_owned(), String::new()),
    ] {
        let asked = std::cell::Cell::new(0);
        let ask = || {
            asked.set(asked.get() + 1);
            if asked.get() == 1 {
                failed.clone()
            } else {
                (Some(0), "/the/tree/.git\n".to_owned(), String::new())
            }
        };
        assert_eq!(
            git_dir(tree, 5.0, &ask),
            Ok(std::path::PathBuf::from("/the/tree/.git"))
        );
        assert_eq!(asked.get(), 2);
    }
    let never = || (Some(128), String::new(), "fatal: simulated\n".to_owned());
    let err = git_dir(tree, 0.0, &never).unwrap_err();
    assert_eq!(
        err,
        "git -C /the/tree could not name its git dir (exit Some(128): fatal: simulated)"
    );
}

#[test]
fn a_refused_gate_whose_tree_git_cannot_name_stops_the_runner_saying_so_never_no_live_gate() {
    let w = world("lane-gate-lock-no-git");
    let l = lane_of(&w);
    let nowhere = w.dir.path().join("nowhere");
    let err =
        super::super::gate_lock::wait_within(&l, "lane-1", 1, &nowhere, "GATE REFUSED", "at", 0.0)
            .unwrap_err();
    assert!(err.contains("could not name its git dir"), "{err}");
    assert!(
        err.contains("whether a live gate holds it is not known"),
        "{err}"
    );
    assert!(!err.contains("no live gate holds it now"), "{err}");
    let owed: Vec<Value> = w
        .lane()
        .into_iter()
        .filter(|x| x["event"] == "owed")
        .collect();
    assert_eq!(owed.len(), 1, "{:?}", w.events());
    assert_eq!(owed[0][crate::wake::STOPPED], true);
    assert!(!w.events().contains(&"again".to_owned()));
}

#[test]
fn a_lane_tree_git_cannot_name_is_not_brought_as_if_no_gate_held_it() {
    let w = world("lane-gate-wait-no-git");
    let land = w.dir.path().join("repo-land");
    let dot = land.join(".git");
    if dot.is_dir() {
        std::fs::rename(&dot, land.join("git-aside")).unwrap();
    } else {
        std::fs::remove_file(&dot).unwrap();
    }
    std::fs::write(&dot, "gitdir: /nowhere/at/all\n").unwrap();
    let l = lane_of(&w);
    let err = super::super::bring::gate_left(&l, "lane-1", 0.0).unwrap_err();
    assert!(err.starts_with("lane: batch lane-1: git -C "), "{err}");
    assert!(err.contains("could not name its git dir"), "{err}");
    assert!(!w.events().contains(&"gate-wait".to_owned()));
}
