// 477 T611: the runner's launch record read for a tree - the last launch there whose builder lives, on a stand-in `/proc`.

use std::path::Path;

use super::{path, working, Launch};
use crate::tempdir::TempDir;

// A stand-in process `pid` under `proc`, running (`S`) or a zombie (`Z`), its environment holding the runner's marker `mark`.
fn process(proc: &Path, pid: u64, state: &str, mark: &str) {
    let at = proc.join(pid.to_string());
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("stat"), format!("{pid} (claude) {state} 1 0")).unwrap();
    std::fs::write(
        at.join("environ"),
        format!("HOME=/h\0{}={mark}\0", super::agent::ENV),
    )
    .unwrap();
}

#[test]
fn the_last_live_launch_into_the_tree_is_read_and_a_dead_or_other_one_is_not() {
    let t = TempDir::new("launched-working");
    let common = t.path().join(".git");
    let file = path(&common);
    assert!(
        file.ends_with("l7r-lane/agents/launched.jsonl"),
        "{}",
        file.display()
    );
    let proc = t.path().join("proc");
    let tree = Path::new("/w/b2");
    // no record at all
    assert_eq!(working(&file, &proc, tree), None);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let lines = [
        r#"{"utc":"08:00Z","tree":"/w/b2","pid":11,"marker":"run-485-T120","agent_log":"/a/11.log"}"#,
        "torn",
        r#"{"utc":"08:44Z","tree":"/w/b2","pid":12,"marker":"run-485-T126","agent_log":"/a/12.log"}"#,
        r#"{"utc":"08:45Z","tree":"/w/b3","pid":13,"marker":"run-485-T143","agent_log":"/a/13.log"}"#,
        r#"{"utc":"08:46Z","tree":"/w/b2","pid":14,"marker":"run-485-T127","agent_log":"/a/14.log"}"#,
    ];
    std::fs::write(&file, lines.join("\n")).unwrap();
    // none of them lives
    assert_eq!(working(&file, &proc, tree), None);
    process(&proc, 11, "S", "run-485-T120");
    process(&proc, 12, "S", "run-485-T126");
    process(&proc, 13, "S", "run-485-T143");
    // the last launch into b2 a zombie: the one before it is read
    process(&proc, 14, "Z", "run-485-T127");
    assert_eq!(
        working(&file, &proc, tree),
        Some(Launch {
            pid: 12,
            marker: "run-485-T126".to_owned(),
            utc: "08:44Z".to_owned(),
            agent_log: "/a/12.log".to_owned(),
        })
    );
    assert_eq!(working(&file, &proc, Path::new("/w/b3")).unwrap().pid, 13);
    assert_eq!(working(&file, &proc, Path::new("/w/b4")), None);
}
