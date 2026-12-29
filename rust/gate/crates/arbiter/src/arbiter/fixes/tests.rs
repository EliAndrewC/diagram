// `LANDING=` naming a task that the map moved is read as the task it moved to, its old feature's directory gone.

use karo_os::tempdir::TempDir;

use super::landing_task;

#[test]
fn a_landing_naming_a_moved_task_is_read_as_its_new_reference() {
    let root = TempDir::new("arbiter-fix-moved");
    std::fs::create_dir_all(root.join("specs/open/features/489-next")).unwrap();
    std::fs::write(
        root.join(karo_records::features::moved::MAP),
        "477 T241\t489 T7\t2026-12-17\n477 T9\tS7\t2026-12-25\n",
    )
    .unwrap();
    let home = root.join("specs/open/features/489-next");
    let got = |landing: &str, named: &str| {
        landing_task(&root, &home, landing, named)
            .ok()
            .map(|(f, t)| (f.to_string(), t.to_string()))
    };
    let new = Some(("489".to_owned(), "T7".to_owned()));
    assert_eq!(got("477:T241", ""), new);
    assert_eq!(got("477:T241", "477"), new);
    assert_eq!(got("T241", "477"), new);
    assert_eq!(got("489:T7", ""), new);
    // now a standalone task: its own home, never the fix's
    let alone = Some(("standalone".to_owned(), "S7".to_owned()));
    assert_eq!(got("477:T9", ""), alone);
    assert_eq!(got("T9", "477"), alone);
    assert_eq!(got("T3", ""), Some((String::new(), "T3".to_owned())));
}
