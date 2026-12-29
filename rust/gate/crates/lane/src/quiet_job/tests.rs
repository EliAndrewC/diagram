// `make quiet-job`: its words, its detached start, and the job's own process. What its end says and whom it wakes is in the shared
// `karo_lane::quiet_job`.

use std::path::Path;

use karo_gate_core::ci::fixtures::put;
use karo_lane::lane_wake::{owes, take_unread_split};
use karo_lane::quiet_job::{dir, output, FLAG};

use super::{start, work};
use crate::asks::tests::repo;
use crate::lane::tests::{ask, ask_as};

const NOW: &str = "2026-12-25T13:00:00Z";

fn now() -> String {
    NOW.to_owned()
}

fn some(s: &str) -> Option<String> {
    Some(s.to_owned())
}

// Asserts COORDINATOR_KEPT_AWAKE.quiet_job.
#[test]
fn the_verb_wants_a_script_that_stands_and_what_it_does() {
    let d = repo("quiet-job-words");
    let r = ask(&["quiet-job"], d.path());
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("SCRIPT=<a file"), "{}", r.stderr);
    let env = |k: &str| (k == "SCRIPT" || k == "WHAT").then(|| "gone.sh".to_owned());
    let r = ask_as(&["quiet-job"], d.path(), &env);
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("gone.sh"), "{}", r.stderr);
}

// Would catch a job started before its record stands, or in the call's own process: the stand-in for this program waits for its input
// to end, as the job does, then notes its words and whether the record stood.
// Asserts COORDINATOR_KEPT_AWAKE.quiet_job.
#[test]
fn a_job_is_started_apart_with_its_record_written_first() {
    let d = repo("quiet-job-start");
    let common = d.path().join(".git");
    put(d.path(), "land.sh", "true\n");
    let noted = d.path().join("noted");
    let stood = dir(&common).join("20261225T130000Z-land.json");
    let text = format!(
        "cat >/dev/null; test -e {} && echo \"$@\" > {}.part && mv {}.part {}\n",
        stood.display(),
        noted.display(),
        noted.display(),
        noted.display()
    );
    put(d.path(), "program", &text);
    let program = d.path().join("program");
    let words = || (some("land.sh"), some("land it"));
    let r = start(&common, d.path(), (&program, "bash"), words(), NOW);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout.starts_with("quiet job started: land it - "),
        "{}",
        r.stdout
    );
    assert!(karo_base::poll::until(
        std::time::Duration::from_secs(30),
        std::time::Duration::from_millis(20),
        || noted.exists()
    ));
    let want = format!(
        "lane {FLAG} 20261225T130000Z-land {} land it\n",
        d.path().join("land.sh").display()
    );
    assert_eq!(std::fs::read_to_string(&noted).unwrap(), want);
    // a launcher that is not there, and a record that cannot be written
    let r = start(
        &common,
        d.path(),
        (&program, "/no/such/setsid"),
        words(),
        NOW,
    );
    assert!(
        r.code == 1 && r.stderr.contains("could not start"),
        "{}",
        r.stderr
    );
    std::fs::remove_dir_all(dir(&common)).unwrap();
    std::fs::write(dir(&common), "a file").unwrap();
    let r = start(&common, d.path(), (&program, "bash"), words(), NOW);
    assert!(r.code == 1 && r.stderr.contains("record"), "{}", r.stderr);
}

// Asserts COORDINATOR_KEPT_AWAKE.quiet_job.
#[test]
fn the_job_runs_its_script_keeps_its_output_and_wakes_the_session_only_where_it_fails() {
    let d = repo("quiet-job-work");
    let common = d.path().join(".git");
    std::fs::create_dir_all(dir(&common)).unwrap();
    let run = |id: &str, body: &str| {
        put(d.path(), "job.sh", body);
        let script = d.path().join("job.sh").display().to_string();
        work(
            &common,
            (id, &script, "file S9"),
            &mut std::io::empty(),
            &now,
        )
    };
    assert_eq!(run("a", "echo out; echo err >&2\n").code, 0);
    let kept = std::fs::read_to_string(output(&common, "a")).unwrap();
    assert_eq!(kept, "out\nerr\n");
    assert!(!owes(&common));
    assert_eq!(run("b", "exit 3\n").code, 0);
    assert!(owes(&common));
    let said = take_unread_split(&common);
    assert!(said[1].0.contains("FAILED (exit 3): file S9"), "{said:?}");
    // through the verb, its input at an end
    let script = d.path().join("job.sh").display().to_string();
    assert_eq!(ask(&[FLAG, "c", &script, "x"], d.path()).code, 0);
    // no output file and no log can be written: said to whoever reads the process's own error
    let none = Path::new("/no/such/clone");
    let r = work(none, ("d", &script, "x"), &mut std::io::empty(), &now);
    assert!(
        r.code == 1 && r.stderr.starts_with("quiet-job: "),
        "{}",
        r.stderr
    );
}

// A filing that failed wakes the session though its script says so in words and exits 0, as the session's own scripts do; one that a later
// try mends does not. A script the hook sent ([`karo_lane::quiet_job::FILING`]) also wakes it where it stopped
// before any filing, its exit code lost in a pipe, and where it did more than file: a program may have written that into it unseen. The makes run a Makefile of the fixture's, as few as tell these apart, for each starts
// half a dozen programs: `file-staged` fails until its second try, and always where the stand-in or the notes reach it.
// Asserts COORDINATOR_KEPT_AWAKE.quiet_job.
#[test]
fn a_filing_that_failed_in_a_script_that_went_on_wakes_the_session() {
    let d = repo("quiet-job-unfiled");
    let common = d.path().join(".git");
    std::fs::create_dir_all(dir(&common)).unwrap();
    let made = "file-staged:\n\t@case \"$$KARO_QUIET_NOTES$$PATH\" in *karo-lane/jobs*) exit 1 ;; esac; test -e tried || { : > tried; exit 1; }\ntick other:\n\t@exit 1\ntask-add:\n\t@:\n";
    put(d.path(), "Makefile", made);
    let run = |id: &str, name: &str, body: &str| {
        let _ = std::fs::remove_file(d.path().join("tried"));
        let text = format!("cd {}\n{body}", d.path().display());
        put(d.path(), name, &text);
        let script = d.path().join(name).display().to_string();
        let words = (id, script.as_str(), "file S9");
        assert_eq!(work(&common, words, &mut std::io::empty(), &now).code, 0);
        for left in ["unfiled", "unfiled.made", "unfiled.beside", "unfiled.slept"] {
            assert!(!dir(&common).join(format!("{id}.{left}")).exists());
        }
        let said = take_unread_split(&common);
        said.into_iter().map(|(line, _)| line).collect::<String>()
    };
    // three that failed, each noted: one said in words, one of two lines under `timeout`, one in a script of the script's; and one that went well
    let went_on = "make -s file-staged || echo NOT FILED\ntimeout 9 make -s tick T='a\nb' > log 2>&1; echo no\nprintf 'make tick' > x.sh; bash x.sh; make task-add\n";
    let named = "`make file-staged`, `make -s tick T=a b`, `make tick`";
    let want = format!("quiet job FAILED ({named}, though its script exited 0): file S9");
    let said = run("a", "job.sh", went_on);
    assert!(said.contains(&want), "{said}");
    // mended by a later try in other words, after a wait
    let mended =
        "sleep 0; { make file-staged MSG=x || { sleep 0; make -s file-staged COMMITTED=1; }; } | cat\n";
    let said = run("b", "filing-1.sh", mended);
    assert!(said.contains("quiet job done, nothing owed"), "{said}");
    // a make that is no filing, and a wait for something else, whose ends the session may want
    let more = "make task-add; make other | cat; sleep 0\n";
    let said = run("d", "filing-3.sh", more);
    let want =
        "done, with more than filings in it (make other, a sleep after the last filing), so read";
    assert!(said.contains(want), "{said}");
    // a job that the session sent itself is as it says
    let said = run("e", "job.sh", more);
    assert!(said.contains("quiet job done, nothing owed"), "{said}");
    let stopped = "{ echo dirty; exit 1; make tick; } | cat\n";
    let said = run("c", "filing-2.sh", stopped);
    let want = "FAILED (it stopped before any filing";
    assert!(said.contains(want), "{said}");
}
