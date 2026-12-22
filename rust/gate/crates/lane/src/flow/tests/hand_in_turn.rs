// HAND-INS TAKE TURNS AT THE LAST STEP, THEIR WORK A COMMIT MEANWHILE (501 T91): while another hand-in is at its apply, its checks
// and its swap, one asked after it waits - its work kept as a commit, `staging` where it stood - and lands once that one ends. On
// 2026-12-22 hand-ins sent each other back to the start, 47 swaps lost for 9 won between 08:00Z and 14:10Z.

use std::fs::File;
use std::time::Duration;

use l7r_gate_core::ci::fixtures::{git, put};

use super::{World, STAGING};

const KEPT: &str = "refs/l7r/hand-in-work/900-T01";

#[test]
fn a_hand_in_waits_for_the_one_before_it_with_its_work_a_commit() {
    let w = World::new("flow-hand-in-turn");
    let was = w.tip(STAGING);
    put(&w.tree, "rust/turned.rs", "fn turned() {}\n");
    // another hand-in's ticket, held as its process holds it
    let line = w.common.join("l7r-hand-in-turn");
    std::fs::create_dir_all(&line).unwrap();
    let ahead = File::create(line.join("1")).unwrap();
    assert!(l7r_base::tool::flock(&ahead, "-n"));
    let (root, stood) = (w.root.clone(), was.clone());
    let other = std::thread::spawn(move || {
        while !line.join("2").exists() {
            std::thread::sleep(Duration::from_millis(5));
        }
        let kept = git(&root, &["show", &format!("{KEPT}:rust/turned.rs")]);
        let now = git(&root, &["rev-parse", STAGING]);
        std::fs::remove_file(line.join("1")).unwrap();
        drop(ahead);
        (kept, now == stood)
    });
    let said = w.hand_in();
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(other.join().unwrap(), ("fn turned() {}".to_owned(), true));
    let tip = w.tip(STAGING);
    assert_eq!(git(&w.root, &["rev-parse", &format!("{tip}^")]), was);
    assert_eq!(git(&w.root, &["for-each-ref", KEPT]), "");
}
