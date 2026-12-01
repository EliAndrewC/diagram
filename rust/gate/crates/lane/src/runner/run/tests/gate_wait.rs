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
