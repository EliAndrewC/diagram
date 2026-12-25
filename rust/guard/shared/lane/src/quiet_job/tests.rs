use super::{dir, ended, fallen, output, running, write, End, FLAG};
use crate::lane_wake::{owes, take_unread_split};
use std::path::Path;

const NOW: &str = "2026-12-25T13:00:00Z";

// A process `pid` under `proc` with the command line `args`.
fn process(proc: &Path, pid: u32, args: &[&str]) {
    let at = proc.join(pid.to_string());
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("cmdline"), args.join("\0") + "\0").unwrap();
}

// Would catch a job's good end that wakes the session, a failed one that does not, and a record left behind.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn a_job_that_went_well_wakes_no_one_and_any_other_wakes() {
    let d = l7r_base::tempdir::TempDir::new("quiet-job-ended");
    for (id, code, woke, says) in [
        (
            "a",
            Some(0),
            false,
            "quiet job done, nothing owed: file S9 (its output ",
        ),
        (
            "b",
            Some(3),
            true,
            "quiet job FAILED (exit 3): file S9 (its output ",
        ),
        (
            "c",
            None,
            true,
            "quiet job ENDED WITH NO RESULT, killed perhaps: file S9",
        ),
    ] {
        write(&d, id, "file S9", 41).unwrap();
        ended(&d, id, "file S9", &End::Code(code), NOW).unwrap();
        assert_eq!(owes(&d), woke, "{id}");
        let said = take_unread_split(&d);
        assert!(said[0].0.contains(says), "{said:?}");
        assert!(!dir(&d).join(format!("{id}.json")).exists());
    }
    assert!(output(&d, "a").ends_with("l7r-lane/jobs/a.log"));
}

// Would catch a killed job that nobody hears of, one at work said to have died, and a pid given again read as the job.
// Asserts COORDINATOR_KEPT_AWAKE.quiet_job.
#[test]
fn a_job_whose_process_is_gone_is_said_once_and_one_at_work_is_not() {
    let d = l7r_base::tempdir::TempDir::new("quiet-job-fallen");
    let proc = d.join("proc");
    assert!(!running(&d, &proc));
    write(&d, "live", "land it", 41).unwrap();
    process(&proc, 41, &["l7r-gate", "lane", FLAG, "live"]);
    write(&d, "dead", "file S9", 42).unwrap();
    process(&proc, 42, &["bash", "dead"]);
    std::fs::write(output(&d, "live"), "at work").unwrap();
    assert!(running(&d, &proc));
    fallen(&d, &proc, NOW).unwrap();
    fallen(&d, &proc, NOW).unwrap();
    let said = take_unread_split(&d);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].0.contains("NO RESULT") && said[0].0.contains("file S9") && !said[0].1);
    process(&proc, 41, &["l7r-gate", "lane", FLAG, "another"]);
    assert!(!running(&d, &proc));
}

// Asserts COORDINATOR_KEPT_AWAKE.quiet_job.
#[test]
fn a_record_or_a_line_that_cannot_be_written_is_an_error() {
    let d = l7r_base::tempdir::TempDir::new("quiet-job-unwritable");
    std::fs::write(d.join("l7r-lane"), "a file").unwrap();
    assert!(write(&d, "a", "x", 1)
        .unwrap_err()
        .starts_with("the job's record could not"));
    assert!(ended(&d, "a", "x", &End::Code(Some(0)), NOW).is_err());
}

// Would catch a job whose script exited 0 said to have gone well, though a filing in it failed or none was made.
// Asserts COORDINATOR_KEPT_AWAKE.quiet_job.
#[test]
fn a_filing_that_failed_under_a_good_exit_wakes_and_is_named() {
    let d = l7r_base::tempdir::TempDir::new("quiet-job-unfiled");
    for (how, says) in [
        (
            End::Unfiled("tick T=a\nfile-staged\n"),
            "FAILED (`make tick T=a`, `make file-staged`, though its script exited 0)",
        ),
        (End::Idle, "FAILED (it stopped before any filing"),
    ] {
        write(&d, "a", "file S9", 41).unwrap();
        ended(&d, "a", "file S9", &how, NOW).unwrap();
        assert!(owes(&d));
        let said = take_unread_split(&d);
        assert!(said[0].0.contains(says), "{said:?}");
    }
}
