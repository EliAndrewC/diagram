// The landing-wait Stop rule, on a session's own words and on fixture logs: a final message that puts the session's next step off until
// a task in flight lands is held until something reads that landing.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::super::{owed, stop};
use super::{waited, waits, Task};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

// Two lines that put a step off until a landing, one by a pronoun for the task and one by its id.
const FILED: &str = "The workflow fix is filed as 490 T54, and the runner is briefing it to a builder itself. Once it lands, I'll resume the close-out at the triage step; the earlier steps' results are cached.";
const WAITING: &str = "I'm still waiting on 490 T54, the close-out workflow fix, before resuming trial 1's close-out.";

// A clone with no git behind its `.git`: a landing is read from the lane's `landed` lines alone.
fn world(tag: &str) -> karo_os::tempdir::Held<PathBuf> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-landing-{tag}"));
    std::fs::create_dir_all(d.join(".git")).unwrap();
    karo_text::env::set("KARO_OWED_NOW", "1000000");
    let held = d.canonicalize().unwrap();
    d.hold(held)
}

// `490 <id>` handed in at `commit`, and landed where `landed`.
fn hand_in(d: &Path, id: &str, commit: &str, landed: bool) {
    let common = d.join(".git");
    let done = json!({"event": "done", "handed_in": true, "detail": format!("490 {id}"), "commit": commit, "utc": "2026-12-18T13:38:47Z"});
    let log = common.join(karo_text::names::POOL_LOG);
    std::fs::write(log, format!("{done}\n")).unwrap();
    let lane = karo_text::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let on = if landed { vec![commit] } else { vec![] };
    let line = json!({"event": "landed", "batch": "lane-584", "landed": on, "ejected": []});
    let log = lane.join(karo_text::names::LANE_LOG);
    std::fs::write(log, format!("{line}\n")).unwrap();
}

// What a Stop on the final message `last` refuses, by one rule at most; "" where it passes.
fn said(d: &Path, last: &str) -> String {
    let e = Event {
        name: "Stop".to_owned(),
        input: json!({"session_id": "t", "last_assistant_message": last}),
    };
    let got = stop(&e, &Session::from_input(&e.input), d);
    assert!(got.len() < 2, "{got:?}");
    let [Answer::Refuse(text)] = &got[..] else {
        return String::new();
    };
    text.clone()
}

fn run(d: &Path, words: &[&str]) -> karo_hooks::protocol::Reply {
    let mut args = vec![words[0].to_owned(), d.to_string_lossy().into_owned()];
    args.extend(words[1..].iter().map(|w| (*w).to_owned()));
    owed::cli_held(&args, &|| ()).unwrap()
}

// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_step_put_off_until_a_task_lands_is_held_until_its_landing_is_owed() {
    let d = world("held");
    for last in [FILED, WAITING] {
        let got = said(&d, last);
        assert!(got.starts_with("A STEP WAITS ON A LANDING"), "{got}");
        assert!(got.contains("WHEN=\"landed:490 T54\""), "{got}");
    }
    // words in the list read no landing, and a condition on another task reads another
    run(&d, &["owe", "resume the close-out", "T54 lands"]);
    run(&d, &["owe", "tick T53", "landed:490 T51"]);
    assert!(said(&d, WAITING).contains("landed:490 T54"));
    run(&d, &["owe", "resume the close-out", "landed:490 T54"]);
    assert_eq!(said(&d, WAITING), "");
    run(&d, &["owed-done", "3"]);
    assert!(said(&d, WAITING).contains("landed:490 T54"));
}

// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn an_owe_whose_words_name_a_landing_is_refused_with_its_condition() {
    let d = world("owe");
    // words that name a landing, which nothing would read
    let r = run(&d, &["owe", "tick 490 T53", "490 T51 landed"]);
    assert_eq!(r.code, 2);
    let named = r.stderr.contains("WHEN=\"landed:490 T51\"");
    assert!(named && owed::list(&d).is_empty(), "{}", r.stderr);
    let r = run(&d, &["owe", "x", "once 490 T51 and T54 land"]);
    let named = r.stderr.contains("WHEN=\"landed:490 T51,T54\"");
    assert!(named, "{}", r.stderr);
    let r = run(&d, &["owe", "x", "S2 landed"]);
    let named = r.stderr.contains("WHEN=\"landed:standalone S2\"");
    assert!(named, "{}", r.stderr);
    let words = [
        "r9's hand-in lands",
        "490 T51's line on develop",
        "T125 lands",
    ];
    for w in words {
        assert_eq!(run(&d, &["owe", "x", w]).code, 0, "{w}");
    }
}

// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_landed_task_holds_nothing() {
    let d = world("landed");
    let commit = "dbb0911590dbb0911590dbb0911590dbb0911590";
    hand_in(&d, "T54", commit, true);
    assert_eq!(said(&d, WAITING), "");
    // a hand-in git cannot place, and no landed line: unreadable, so nothing is held on it
    hand_in(&d, "T54", commit, false);
    assert_eq!(said(&d, WAITING), "");
}

// Every landing `text` puts a step off until, as `490 T54`.
fn read(text: &str) -> Vec<String> {
    let all = waits(text).into_iter().flat_map(|(_, t)| t);
    all.map(|(f, id)| format!("{f} {id}")).collect()
}

// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn the_words_that_wait_on_a_landing_and_those_that_do_not() {
    let wait: [(&str, &[&str]); 11] = [
        (FILED, &["490 T54"]),
        (WAITING, &["490 T54"]),
        ("I'll resume it once 490 T54 lands.", &["490 T54"]),
        (
            "As soon as `490 T54` has landed, I will run the trial.",
            &["490 T54"],
        ),
        (
            "I\u{2019}m waiting for 490 T51 and T54 to land.",
            &["490 T51", "490 T54"],
        ),
        // a bare id by the feature the message gives it, whatever its own line names last
        (
            "490 T51 is handed in.\n\nOn 489 I can tick it when T51 lands.",
            &["490 T51"],
        ),
        // the trigger's own task, not the one its step acts on
        ("490 T51 is in; I'll tick T53 when T51 lands.", &["490 T51"]),
        // a pronoun is the last task its line names before it
        (
            "490 T51 landed, 490 T54 has not. Once that lands I'll go on.",
            &["490 T54"],
        ),
        (
            "490 T51 is in. After they land I can go on, 490 T9 too.",
            &["490 T51"],
        ),
        // a standalone task by its id alone, and it gives a bare `T<n>` after it no feature
        ("Once S2 lands I'll go on.", &["standalone S2"]),
        (
            "I'm waiting for 490 T51, S2 and T54 to land.",
            &["490 T51", "standalone S2", "490 T54"],
        ),
    ];
    for (text, tasks) in wait {
        assert_eq!(read(text), tasks, "{text}");
    }
    let quiet = [
        "When T125 lands I'll restart the lane.",
        "490 T54 landed, and I'll resume now.",
        "490 T54 is in. Once the batch lands, I'll resume.",
        "Once it lands, I'll resume.",
        "Once 490 T54 lands the runner briefs T55.",
        "I'm waiting on 490 T54's review.",
        "I'm waiting on your answer about 490 T54.",
        "> Once 490 T54 lands, I'll resume.",
        "```\nOnce 490 T54 lands, I'll resume.\n```",
        "He wrote \"once 490 T54 lands, I'll resume\".",
    ];
    for text in quiet {
        assert!(read(text).is_empty(), "{text}: {:?}", read(text));
    }
}

// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_running_wait_for_reads_the_landing() {
    let d = world("proc");
    let task = ("490".to_owned(), "T54".to_owned());
    let argv = |pid: &str, args: &[&str]| {
        std::fs::create_dir_all(d.join(pid)).unwrap();
        std::fs::write(d.join(pid).join("cmdline"), args.join("\0") + "\0").unwrap();
    };
    assert!(!waited(&d, &task));
    argv("1", &["make", "wait-for", "COND=landed:490 T51"]);
    argv("2", &["grep", "landed:490 T54"]);
    assert!(!waited(&d, &task));
    argv("3", &["make", "wait-for", "COND=landed:490 T51,T54"]);
    assert!(waited(&d, &task));
    argv(
        "3",
        &[
            "karo-guard",
            "--escalation",
            "wait-for",
            "/c",
            "landed:490 T54",
        ],
    );
    assert!(waited(&d, &task));
}

// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn the_landing_escape_takes_a_reason() {
    let d = world("escape");
    let got = said(&d, &format!("{WAITING}\nLANDING_OK: no"));
    assert!(got.starts_with("LANDING_OK WITH NO REASON"), "{got}");
    let passed = format!("{WAITING}\nLANDING_OK: the runner resumes it");
    assert_eq!(said(&d, &passed), "");
}

// Each branch of each pattern still matches through its word check.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn each_branch_of_a_landing_passes_its_word_check() {
    use crate::guards::escalation_hooks::builds::matched;
    matched(&super::SENTENCE, &["a b. c"]);
    matched(
        &super::LANDS,
        &[
            "once it lands",
            "when it landed",
            "after the landing",
            "as soon as they land",
            "until it lands",
        ],
    );
    matched(&super::I_DO, &["I'll", "I will", "I can"]);
    matched(
        &super::PRONOUN,
        &[
            "once it",
            "when  that",
            "after this",
            "as soon as they",
            "until both",
        ],
    );
    matched(
        &super::WAITS,
        &[
            "I'm still waiting on 490 T54 and T55",
            "I am waiting for the task T5",
        ],
    );
    matched(&super::TASK, &["490 T54", "T5"]);
}

// Would catch a landing awaited by its task's whole id, `F490.T54`, read as no feature's, so that the promise is never asked for.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_landing_awaited_by_a_whole_id_is_read() {
    let want = |ids: &[&str]| -> Vec<Task> {
        ids.iter()
            .map(|t| ("490".to_owned(), (*t).to_owned()))
            .collect()
    };
    for (said, ids) in [
        ("I'm waiting on F490.T54 and F490.T55.", &["T54", "T55"][..]),
        ("Once F490.T54 lands, I'll resume.", &["T54"][..]),
    ] {
        let got = waits(said);
        assert_eq!(got.len(), 1, "{said}");
        assert_eq!(got[0].1, want(ids), "{said}");
    }
}
