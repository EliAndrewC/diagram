use karo_os::iso::epoch;
use karo_os::tempdir::TempDir;

use super::line;

// Asserts COMPILER_PLACES_SHARED.further_wait_logged.
#[test]
fn the_waits_of_started_builds_are_summed_over_the_window_and_the_builders_told_apart() {
    let dir = TempDir::new("sampler-short");
    let span = (epoch("2026-12-26T10:00:00Z"), epoch("2026-12-26T12:00:00Z"));
    assert_eq!(line(&dir, span), "");
    let token = |pid: u32, tree: &str| {
        format!("{{\"ev\":\"Token\",\"t0\":\"2026-12-26T09:00:00.1Z\",\"clone\":\"/d/.worktrees/{tree}\",\"pid\":{pid}}}\n")
    };
    let lack = |pid: u32, at: &str, s: u32| {
        format!("{{\"ev\":\"Lack\",\"t0\":\"2026-12-26T{at}Z\",\"pid\":{pid},\"s\":{s}}}\n")
    };
    // the older file's calls began the process ids the newer one's end by
    std::fs::write(
        dir.join("holds.1.jsonl"),
        token(1, "b1") + &token(2, "check") + &lack(1, "09:59:59.9", 600),
    )
    .unwrap();
    std::fs::write(
        dir.join("holds.jsonl"),
        [
            lack(1, "10:30:00.123", 90),
            lack(2, "11:00:00", 30),
            lack(1, "12:00:01.0", 600),
            "{\"ev\":\"Hold\"}\nbroken\n".to_owned(),
        ]
        .concat(),
    )
    .unwrap();
    let said = line(&dir, span);
    let wanted = "2.0 min over 2 builds, 1.5 of them in builders' trees";
    assert!(said.contains(wanted), "{said}");
}
