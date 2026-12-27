// A tag given under `make designate`.

use super::ask;
use crate::held::repo;
use crate::tests::root_of;

// Would catch: a standing task found to stop all work while designated work stands, left outside it, or a failed record not said.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn a_task_tagged_blocking_under_designated_work_is_in() {
    use l7r_lane::pool_hold::designated;
    let dir = repo("task-tag-designated");
    let root = root_of(&dir);
    let common = l7r_text::layout::common_dir(&root).unwrap();
    designated::change(&common, |d| *d = Some(designated::Designated::default())).unwrap();
    let plain = ask(&root, &["9001", "T02", "bugfix"]);
    assert!(!plain.stdout.contains("designate"), "{}", plain.stdout);
    let said = ask(&root, &["9001", "T02", "blocking"]);
    assert!(said
        .stdout
        .contains("designate: 9001 T02 is in the designated work, a new showstopper"));
    let d = designated::read(&common).unwrap();
    assert!(d.marks.contains_key("9001 T02"));
    let lock = common.join(format!("{}.lock", designated::FILE));
    std::fs::remove_file(&lock).unwrap();
    std::fs::create_dir(&lock).unwrap();
    let said = ask(&root, &["9001", "T01", "blocking"]);
    assert!(said
        .stdout
        .contains("task-tag: not written into the designated work"));
}
