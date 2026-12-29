// Which commands are filings, and the quiet job one is run as.

use std::path::Path;

use karo_os::tempdir::TempDir;
use serde_json::json;

use super::super::tests::{ask, asked, call, rewritten, told, world};
use super::{apart, is};
use karo_hooks::protocol::Answer;

// The session's own shapes: a filing written plain, in a script the call writes and runs, and in one it runs that runs another. Would
// catch a wake kept for a filing, and a wake taken from a command whose result the session needs or that cannot be read.
// Asserts COORDINATOR_KEPT_AWAKE.quiet_job.
#[test]
fn a_filing_is_known_wherever_its_make_stands_and_any_doubt_leaves_the_call_as_it_was() {
    let d = TempDir::new("guard-filing");
    let at = d.path().display();
    let write = |name: &str, text: &str| std::fs::write(d.path().join(name), text).unwrap();
    write(
        "adds.sh",
        "cd /c || exit 1\na=(); make -s task-add FORM=file \"$@\" > ta.log 2>&1\n",
    );
    write(
        "two.sh",
        &format!("J={at}\n. $J/adds.sh; make -s file-staged\n"),
    );
    write("test.sh", "make rust-test CRATE=x\n");
    write("loop.sh", &format!("bash {at}/loop.sh; make tick\n"));
    let wrote = |body: &str| {
        format!("J={at}; cat > $J/new.sh <<'E'\n# the GM's words\n{body}\nE\nbash $J/new.sh > \"$J/log\" 2>&1; tail -3 $J/log")
    };
    let derived = |body: &str| {
        format!("J={at}; python3 -I - <<'E'\nJ='{at}/'; {body}\nE\ncd /c; bash $J/new.sh")
    };
    let filings = [
        "make file-staged MSG=\"a b\"".to_owned(),
        "cd /c && KARO_GATE_TOOLS=1 make -s tick F=1 T=T2 NOTE='x' 2>&1 | tail -2".to_owned(),
        "make owed-done ID=3; make prioritize T=S9".to_owned(),
        // filed and put on the GM's list, as S2551 was
        "WAKE_OK=\"the GM is told its number\" make -s task-add TITLE=x; make -s designate ADD=S9"
            .to_owned(),
        "timeout 600 make land F=1 T=T2".to_owned(),
        wrote("for i in 1 2 3; do make -s file-staged COMMITTED=1 && break; done; echo NOT FILED"),
        format!("bash {at}/adds.sh KIND=docs/tooling TITLE=\"a\""),
        format!("J=\"{at}\"; bash -x ${{J}}/two.sh"),
        "bash adds.sh".to_owned(),
        format!("cat > {at}/t.sh <<-E\n\tmake tick\n\tE\nbash {at}/t.sh"),
        "make tick; git fetch -q . ; if . ./adds.sh; then true; fi".to_owned(),
        // a script that a program makes of another, as the session's of 2026-12-28T14:29Z, and one that waits before it files
        derived("open(J+'new.sh','w').write(open(J+'adds.sh').read())"),
        "for i in 1 2; do test -e asleep && break; sleep 5; done\nmake -s file-staged".to_owned(),
    ];
    for cmd in &filings {
        assert!(is(cmd, d.path()), "{cmd}");
    }
    let others = [
        "ls".to_owned(),
        "echo make file-staged".to_owned(),
        "make owed-done ID=3".to_owned(),
        "make -s designate".to_owned(),
        // a result beside the filing
        "make file-staged && make rust-test CRATE=x".to_owned(),
        wrote("make file-staged\nmake process-format-bundle"),
        // the word behind a blank ends no script, so the check after it is the script's
        wrote("make file-staged\n E\nmake process-format-bundle"),
        format!("make tick; bash {at}/test.sh"),
        // a wait, whose end is what the session sent it for
        "make tick; until [ -e /x/red ]; do sleep 20; done".to_owned(),
        "make file-staged; sleep 5; make owed-done ID=3".to_owned(),
        // a script made of one that checks, of one not there, of none, and one that no program names
        derived("open(J+'new.sh','w').write(open(J+'adds.sh').read()+open(J+'test.sh').read())"),
        derived("open(J+'new.sh','w').write(open(J+'adds.sh').read()+open(J+'gone.sh').read())"),
        derived("open(J+'new.sh','w').write('make tick')"),
        derived("open(J+'adds.sh').read()"),
        // what cannot be read: a script not there, a make by its path, scripts too deep
        "make file-staged; bash /no/such.sh".to_owned(),
        "/usr/bin/make file-staged".to_owned(),
        format!("bash {at}/loop.sh"),
        // a script written and not run, and one only named
        format!("cat > {at}/later.sh <<E\nmake tick\nE"),
        format!("sed -n 1p {at}/adds.sh"),
    ];
    for cmd in &others {
        assert!(!is(cmd, d.path()), "{cmd}");
    }
}

// The job runs the very command, in the call's own directory, from a script that takes itself away. Would catch a quote or a `$` of the
// command or its description that make or the shell reads on the way.
// Asserts COORDINATOR_KEPT_AWAKE.quiet_job.
#[test]
fn the_job_runs_the_command_as_it_was_written() {
    let d = TempDir::new("guard-filing-apart");
    let clone = d.path().canonicalize().unwrap().join("it's");
    std::fs::create_dir_all(clone.join(".git")).unwrap();
    let cmd = "printf '%s\\n' \"$PWD\" 'a  b' > out # make file-staged";
    let input = json!({"command": cmd, "description": "File S9's `$(x)`\nnote", "run_in_background": true, "timeout": 9});
    let got = apart(&input, "toolu_0123456789", &clone, &clone).unwrap();
    let made = clone.with_file_name("Makefile");
    std::fs::write(
        &made,
        "quiet-job:\n\t@printf '%s\\n' \"$$WHAT\"; bash \"$$SCRIPT\"\n",
    )
    .unwrap();
    let line = got["command"].as_str().unwrap().to_owned();
    assert_eq!(
        got,
        json!({"command": line, "description": "File S9's `$(x)`\nnote"})
    );
    let job = clone.join(".git/karo-lane/jobs/filing-23456789.sh");
    assert!(line.contains("jobs/filing-23456789.sh"), "{line}");
    std::fs::copy(&made, clone.join("Makefile")).unwrap();
    let ran = std::process::Command::new("bash")
        .args(["-c", &line])
        .current_dir("/")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&ran.stdout);
    assert_eq!(said, "File S9s (x)note\n", "{ran:?}");
    let out = std::fs::read_to_string(clone.join("out")).unwrap();
    assert_eq!(out, format!("{}\na  b\n", clone.display()));
    assert!(!job.exists());
    // a call with no description, and a clone whose jobs cannot be kept
    let bare = apart(&json!({"command": "make tick"}), "", &clone, &clone).unwrap();
    assert!(bare["command"]
        .as_str()
        .unwrap()
        .ends_with("WHAT='a filing'"));
    std::fs::remove_dir_all(clone.join(".git/karo-lane")).unwrap();
    std::fs::write(clone.join(".git/karo-lane"), "").unwrap();
    assert_eq!(apart(&input, "x", &clone, &clone), None);
    assert_eq!(apart(&input, "x", &clone, Path::new("/")), None);
}

// A filing runs as a quiet job, sent in the background or not, and the session is told once. Would catch a wake that `WAKE_OK` keeps for
// a filing alone, whose end only told the GM its number, and one lost where a make beside the filing has a result.
// Asserts COORDINATOR_KEPT_AWAKE.quiet_job.
#[test]
fn a_filing_is_run_as_a_quiet_job_whatever_its_token_unless_a_result_stands_beside_it() {
    let (_dir, clone) = world("filing");
    let sent = |cmd: &str, back: bool| {
        let mut c =
            call(&json!({"command": cmd, "description": "File S9", "run_in_background": back}));
        c["cwd"] = json!(clone);
        ask(&clone, &c)
    };
    // told beside a call another guard refuses, the session is still to be told
    let mut lost = call(&json!({"command": "make file-staged MSG=x"}));
    lost["cwd"] = json!(clone);
    assert!(told(&asked(&clone, &lost)).is_some());
    let first = sent("make file-staged MSG=x", true);
    let line = rewritten(&first).unwrap();
    assert!(line.get("run_in_background").is_none());
    let line = line["command"].as_str().unwrap();
    let named = line.contains(" quiet-job SCRIPT=") && line.ends_with("WHAT='File S9'");
    assert!(named, "{line}");
    assert!(told(&first)
        .unwrap()
        .contains("tell the GM it in your next message"));
    let again = sent("make -s task-add TITLE=x", false);
    assert!(rewritten(&again).is_some() && told(&again).is_none());
    let number = sent(
        "WAKE_OK=\"the GM is told its number\" make task-add TITLE=x",
        true,
    );
    let line = rewritten(&number).unwrap()["command"].as_str().unwrap();
    assert!(line.contains(" quiet-job SCRIPT="), "{line}");
    // kept as it was sent
    let kept = sent(
        "WAKE_OK=\"its test is read\" make task-add TITLE=x; make rust-test CRATE=x",
        true,
    );
    assert!(kept.is_empty(), "{kept:?}");
    let bare = sent("WAKE_OK=1 make task-add TITLE=x", true);
    let refused = matches!(&bare[..], [Answer::Refuse(why)] if why.contains("WAKE_OK"));
    assert!(refused, "{bare:?}");
}
