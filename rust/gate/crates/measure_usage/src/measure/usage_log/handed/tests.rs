// The lines of the hand-ins the pool's log names, on a fixture log.

use super::super::tests::{homes, logged, login, reading, NOW};
use super::*;
use karo_os::iso::utc;
use karo_os::tempdir::TempDir;

fn row(event: &str, detail: &str, at: u64) -> String {
    json!({"utc": utc(at), "event": event, "tree": "/t/b2", "detail": detail}).to_string()
}

fn add(common: &Path, text: &str) {
    use std::io::Write as _;
    std::fs::create_dir_all(common).unwrap();
    let pool = common.join(karo_text::names::POOL_LOG);
    let mut open = std::fs::OpenOptions::new();
    let mut f = open.create(true).append(true).open(pool).unwrap();
    f.write_all(text.as_bytes()).unwrap();
}

fn said(common: &Path) -> Vec<(String, String, Value)> {
    let of = |r: Value| {
        let tasks = format!("{} {}", r["feature"].as_str().unwrap(), r["tasks"]);
        let at = r["utc"].as_str().unwrap().to_owned();
        (tasks, at, r["percent"].clone())
    };
    logged(common).into_iter().map(of).collect()
}

// Catches a finished task with no line now that its hand-in writes none, a line twice after the sampler starts again, a percentage of
// now given to a hand-in of an hour ago, and a row of the pool's log cut or missed between two looks.
// Asserts TASK_USAGE_LOGGED.logged_as_task_finishes.
// Asserts TASK_USAGE_LOGGED.unread_is_unknown.
#[test]
fn each_hand_in_the_pool_log_names_has_its_line_once() {
    let dir = TempDir::new("usage-handed");
    let (homes, common) = (homes(&dir), dir.join("git"));
    login(&dir, "x", "eli-refresh");
    reading(&dir, 58, NOW + 400_000);
    let mut looks = Looks::default();
    // no pool log yet
    looks.look(&common, &homes, NOW);
    assert!(logged(&common).is_empty());
    let rows = [
        row("done", "494 T7", NOW - 3600),
        row("brief", "494 T86", NOW - 600),
        row("release", "494 T86 \"done\"", NOW - 9),
        "{\"event\":\"done\"".to_owned(),
        row("done", "494 T86,T87", NOW - 5),
    ];
    add(&common, &format!("{}\n", rows.join("\n")));
    looks.look(&common, &homes, NOW);
    let mut want = vec![
        ("494 [\"T7\"]".to_owned(), utc(NOW - 3600), json!("unknown")),
        ("494 [\"T86\",\"T87\"]".to_owned(), utc(NOW - 5), json!(58)),
    ];
    assert_eq!(said(&common), want);
    // nothing new, then a row half written, read once it is whole
    looks.look(&common, &homes, NOW + 10);
    let late = row("withdrawn", "main r5", NOW + 12);
    add(&common, &late[..30]);
    looks.look(&common, &homes, NOW + 20);
    assert_eq!(said(&common), want);
    add(&common, &format!("{}\n", &late[30..]));
    looks.look(&common, &homes, NOW + 30);
    want.push(("main [\"r5\"]".to_owned(), utc(NOW + 12), json!(58)));
    assert_eq!(said(&common), want);
    // a sampler started again adds only what has no line, the same task handed in again among it
    add(&common, &format!("{}\n", row("done", "494 T7", NOW + 35)));
    Looks::default().look(&common, &homes, NOW + 40);
    want.push(("494 [\"T7\"]".to_owned(), utc(NOW + 35), json!(58)));
    assert_eq!(said(&common), want);
    Looks::default().look(&common, &homes, NOW + 50);
    assert_eq!(said(&common), want);
}
