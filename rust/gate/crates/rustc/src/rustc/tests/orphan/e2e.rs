// A token taken back from a real process (491 D4). No description stands in for it: the holder is found by its lock, its deleted working
// directory and its missing compiler in the machine's own `/proc`, and is ended by a real SIGTERM, whose number its exit then says.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use super::super::pool::pool_at;
use super::holder;
use crate::checks::scratch;
use crate::rustc::slot::pool::Wait;

const FIVE_S: Duration = Duration::from_secs(5);
const LOOK: Duration = Duration::from_millis(1);

fn world(dir: &Path) -> PathBuf {
    let at = dir.join("world");
    std::fs::create_dir_all(&at).unwrap();
    at
}

// Without the taking back, the waiter waits to its ceiling and the token is held for good.
// Asserts COMPILER_PLACES_SHARED.abandoned_place_taken_back.
#[test]
fn a_waiter_takes_back_a_token_whose_holder_has_no_compiler_and_no_directory() {
    let dir = scratch("orphan-taken");
    let at = world(&dir);
    let mut child = holder(&dir, "token-0", &at, "exec sleep 60");
    std::fs::remove_dir(&at).unwrap();
    let said = Mutex::new(Vec::new());
    let say = |l: &str| said.lock().unwrap().push(l.to_owned());
    let w = Wait {
        ceiling: FIVE_S,
        notice: Duration::from_millis(1),
        poll: LOOK,
        say: &say,
    };
    let (got, _) = pool_at(&dir, 1, 0).take_first(Some(&w));
    let _ = child.kill();
    let status = child.wait().unwrap();
    assert!(got.is_some());
    // ended by the waiter's SIGTERM, not by this test's kill
    assert_eq!(
        std::os::unix::process::ExitStatusExt::signal(&status),
        Some(15)
    );
    let lines = said.lock().unwrap().join("");
    assert!(
        lines.contains("a compiler token taken back: pid "),
        "{lines}"
    );
}
