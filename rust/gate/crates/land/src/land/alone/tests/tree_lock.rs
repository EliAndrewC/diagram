//! THE LANE'S TREE HAS ONE LOCK (461 T113): the landing alone runs in the lane's tree, so where the lane's batch holds that tree's
//! lock (`land-alone.lock`, the lane crate's `tree_lock`) it waits up to `LAND_ALONE_WAIT_S`, saying on what, and is refused naming
//! it past that - nothing landed, nothing run in the tree; let go within the bound, it lands. Nothing the landing leaves running keeps
//! the lock once the script has ended.

use std::path::Path;
use std::time::Duration;

use l7r_shared::tool::flock;

use super::{alone, script, world};

/// The lock held as the lane's runner holds it, its holder's words in the file.
fn hold(c: &Path, who: &str) -> std::fs::File {
    let path = c.join(".git/land-alone.lock");
    std::fs::write(&path, format!("{who}\n")).unwrap();
    let f = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
        .unwrap();
    assert!(flock(&f, "-n"));
    f
}

/// The script run as [`alone`] runs it, waiting up to 30 s, its stdout written to `out` as it goes (read by a watcher while it runs):
/// (its exit, its stdout and stderr together).
fn alone_into(dir: &Path, c: &Path, out: &Path) -> (i32, String) {
    let file = std::fs::File::create(out).unwrap();
    let done = std::process::Command::new("bash")
        .arg(script())
        .args(["451-x", "T1"])
        .current_dir(c)
        .env_remove("LAND_BOXES")
        .env_remove("COVER_OK")
        .env("LAND_ALONE_TREE", dir.join("wt"))
        .env("LAND_ALONE_MAKE", dir.join("make"))
        .env("L7R_EVENTS_DIR", dir.join("events"))
        .env("STUB_LOG", dir.join("stub.log"))
        .env("LAND_NOTE", "checked")
        .env("LAND_ALONE_WAIT_S", "30")
        .stdout(file)
        .output()
        .unwrap();
    let said = std::fs::read_to_string(out).unwrap() + &String::from_utf8_lossy(&done.stderr);
    (done.status.code().unwrap_or(-1), said)
}

/// Whether the lock is free now: taken and let go at once.
fn free(c: &Path) -> bool {
    let f = std::fs::File::open(c.join(".git/land-alone.lock")).unwrap();
    let got = flock(&f, "-n");
    let _ = flock(&f, "-u");
    got
}

#[test]
fn a_batch_holding_the_tree_is_waited_on_then_the_landing_is_refused_naming_it() {
    let (dir, c) = world("alone-lock-refused");
    let _held = hold(&c, "the lane's batch 461-6 (runner pid 1)");
    let (rc, said) = alone(&dir, &c, &[("LAND_ALONE_WAIT_S", "0.5")]);
    assert_eq!(rc, 6, "{said}");
    let waited = "the lane's tree is held by the lane's batch 461-6 (runner pid 1) - waiting up to 0.5 s for it";
    let refused = "refused - nothing landed: the lane's tree is still held by the lane's batch 461-6 (runner pid 1) after 0.5 s";
    let both = said.contains(waited) && said.contains(refused);
    assert!(both, "{said}");
    // nothing ran in the tree
    assert!(!dir.join("stub.log").exists());
    assert!(!dir.join("wt").exists());
}

#[test]
fn a_batch_that_lets_go_within_the_bound_is_waited_for_and_the_task_lands() {
    let (dir, c) = world("alone-lock-waited");
    let held = hold(&c, "the lane's batch 461-6 (runner pid 1)");
    // let go once the script says it waits, however loaded the machine (a fixed delay could let go before the script asks)
    let out = dir.join("said.txt");
    let watched = out.clone();
    let go = std::thread::spawn(move || {
        let waits = || {
            std::fs::read_to_string(&watched)
                .unwrap_or_default()
                .contains("waiting up to")
        };
        while !waits() {
            std::thread::sleep(Duration::from_millis(20));
        }
        drop(held);
    });
    let (rc, said) = alone_into(&dir, &c, &out);
    go.join().unwrap();
    assert_eq!(rc, 0, "{said}");
    assert!(said.contains("waiting up to 30 s"), "{said}");
    assert!(said.contains("the clone took"), "{said}");
    // its own words were the holder's while it ran, and it let go
    let text = std::fs::read_to_string(c.join(".git/land-alone.lock")).unwrap();
    let named = text.starts_with("a hand landing of 451-x T1 (pid ");
    assert!(named, "{text}");
    assert!(free(&c));
}

#[test]
fn what_the_landing_leaves_running_does_not_keep_the_lock() {
    let (dir, c) = world("alone-lock-detached");
    // the landing starts a detached child, as its fresh block does
    let pid = dir.join("child.pid");
    let mid = format!(
        "setsid sh -c 'echo $$ > {}; exec sleep 20' >/dev/null 2>&1 < /dev/null &",
        pid.display()
    );
    let (rc, said) = alone(&dir, &c, &[("STUB_MID", &mid)]);
    let child = (0..100)
        .find_map(|_| {
            std::thread::sleep(Duration::from_millis(20));
            std::fs::read_to_string(&pid)
                .ok()
                .filter(|p| !p.trim().is_empty())
        })
        .unwrap();
    let was_free = free(&c);
    let _ = std::process::Command::new("kill")
        .arg(child.trim())
        .status();
    assert_eq!(rc, 0, "{said}");
    assert!(was_free);
}
