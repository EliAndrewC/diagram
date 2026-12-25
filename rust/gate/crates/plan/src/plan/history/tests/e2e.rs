// The module's one test on real git: the command `batch` starts is git's own, and what is tested is that git answers it in the form
// `fetch` reads. Everything else asks the git in memory.

use std::process::Command;

use super::super::batch;
use crate::checks::scratch;

#[test]
fn a_batch_is_answered_by_git_itself() {
    let root = scratch("real-batch");
    std::fs::write(root.join("big.txt"), "x".repeat(200_000)).unwrap();
    let real = |args: &[&str]| {
        let done = Command::new("git")
            .arg("-C")
            .arg(&*root)
            .args(args)
            .output();
        String::from_utf8(done.unwrap().stdout).unwrap()
    };
    real(&["init", "-q"]);
    let id = real(&["hash-object", "-w", "big.txt"]);
    let got = batch(&root, &id).unwrap();
    assert!(got.starts_with(format!("{} blob 200000\nxxx", id.trim()).as_bytes()));
    assert_eq!(got.iter().filter(|b| **b == b'x').count(), 200_000);
}
