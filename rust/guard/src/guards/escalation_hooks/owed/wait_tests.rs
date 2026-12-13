//! The conditional waiter's commands (477 T397): `make wait-for` on a condition or an owed item, and `make owe` given a
//! condition for its `WHEN=` - recorded, read at once, and waited on; the list, the prompt and the Stop naming an item whose
//! condition holds as due.
// GUARD_EDIT_OK: feature 477 T397 - adding an operation: the conditional waiter's commands' tests

use std::path::{Path, PathBuf};
use std::process::Command;

use super::{cli, list, note, remind};

fn git(repo: &Path, args: &[&str]) -> String {
    let out =
        crate::shared::spawn::output(Command::new("git").arg("-C").arg(repo).args(args)).unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// A repository with two commits, `develop` at the first: the clone, and the commits.
fn world(tag: &str) -> (crate::shared::tempdir::Held<PathBuf>, String, String) {
    crate::shared::log::quiet();
    let d = crate::shared::tempdir::TempDir::new(&format!("guard-owed-wait-{tag}"));
    let at = d.canonicalize().unwrap();
    git(&at, &["init", "-q"]);
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let mut shas = Vec::new();
    for s in ["a", "b"] {
        git(
            &at,
            &[&who[..], &["commit", "-q", "--allow-empty", "-m", s][..]].concat(),
        );
        shas.push(git(&at, &["rev-parse", "HEAD"]));
    }
    git(&at, &["update-ref", "refs/heads/develop", &shas[0]]);
    // a wait that does not hold gives up after a second's ceiling, read once
    crate::shared::env::set("L7R_WAIT_FOR_POLL_S", "1");
    crate::shared::env::set("L7R_WAIT_FOR_CEILING_S", "1");
    let (a, b) = (shas[0].clone(), shas[1].clone());
    (d.hold(at), a, b)
}

fn run(words: &[&str]) -> (String, String, i32) {
    let args: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    let r = cli(&args).unwrap();
    (r.stdout, r.stderr, r.code)
}

/// `text` opens with `head`.
fn opens(text: &str, head: &str) {
    assert!(text.starts_with(head), "{text}");
}

/// `text` holds `part`.
fn has(text: &str, part: &str) {
    assert!(text.contains(part), "{text}");
}

/// `text` ends with `tail`.
fn ends(text: &str, tail: &str) {
    assert!(text.ends_with(tail), "{text}");
}

#[test]
fn a_wait_on_a_condition_that_holds_ends_at_once_and_one_that_does_not_at_its_ceiling() {
    let (d, a, b) = world("cond");
    let at = d.to_string_lossy().into_owned();
    let (out, _, code) = run(&["wait-for", &at, &format!("ref:develop {a}")]);
    assert_eq!(code, 0);
    let short = &a[..10];
    let want = format!("ref:develop {a} HOLDS, already as the wait started: develop is at {short}, at or past {short}\n");
    assert_eq!(out, want);
    let (out, _, code) = run(&["wait-for", &at, &format!("ref:develop {b}")]);
    assert_eq!(code, 1);
    opens(&out, &format!("ref:develop {b} does not hold yet after "));
    has(
        &out,
        &format!("make wait-for COND=\"ref:develop {b}\" with run_in_background"),
    );
}

#[test]
fn a_wait_whose_condition_comes_to_hold_while_it_sleeps_says_so_without_already() {
    let (d, _, b) = world("later");
    let at = d.to_string_lossy().into_owned();
    // develop reaches b after the wait's first reading, by one of its one-second polls; the ceiling is a minute, not world()'s
    // second, so an update or reading slowed by load is read at a later poll, not taken for the ceiling (485 T09: once red,
    // `left: 1`, under 485 T02's builder-checks run). The wait ends at the poll that reads it, so the minute is never waited.
    crate::shared::env::set("L7R_WAIT_FOR_CEILING_S", "60");
    let (repo, tip) = (PathBuf::from(&at), b.clone());
    let thread = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(500));
        git(&repo, &["update-ref", "refs/heads/develop", &tip]);
    });
    let (out, _, code) = run(&["wait-for", &at, &format!("ref:develop {b}")]);
    thread.join().unwrap();
    assert_eq!(code, 0, "{out}");
    opens(&out, &format!("ref:develop {b} HOLDS: develop is at "));
}

#[test]
fn a_wait_refuses_what_is_no_condition_and_an_item_not_open() {
    let (d, ..) = world("refused");
    let at = d.to_string_lossy().into_owned();
    let (_, err, code) = run(&["wait-for", &at, "when 483 T38 lands"]);
    assert_eq!(code, 2);
    opens(
        &err,
        "make wait-for: COND=\"when 483 T38 lands\" is no condition: on-develop:<feature>",
    );
    let (_, err, _) = run(&["wait-for", &at, "landed:483"]);
    opens(&err, "make wait-for: `landed:483` is no condition");
    let (_, err, code) = run(&["wait-for", &at, "#4"]);
    let want = "make wait-for: no open owed item #4; `make owed` lists them\n";
    assert_eq!((err.as_str(), code), (want, 2));
    let (_, err, code) = run(&["wait-for", &at, "ref:nowhere 1234567"]);
    assert_eq!(code, 2);
    opens(
        &err,
        "make wait-for: ref:nowhere 1234567 cannot be read: git cannot say",
    );
}

#[test]
fn an_owe_on_a_condition_is_recorded_read_at_once_and_waited_on() {
    let (d, a, b) = world("owe");
    let at = d.to_string_lossy().into_owned();
    // a broken condition is refused and nothing written
    let (_, err, code) = run(&["owe", &at, "brief T38", "on-develop:T38"]);
    assert_eq!(code, 2);
    opens(&err, "make owe: WHEN=`on-develop:T38` is no condition");
    assert!(list(&d).is_empty());
    // holding already: said at once, the item kept open for its owed-done
    let (out, _, code) = run(&["owe", &at, "brief T38", &format!("ref:develop {a}")]);
    assert_eq!(code, 0);
    let head = format!("owed #1: brief T38 (when: ref:develop {a})\nref:develop {a} HOLDS, already as the wait started");
    opens(&out, &head);
    ends(&out, "do it now, then: make owed-done ID=1\n");
    // not yet: waited on to the ceiling, which names the item's own wait
    let (out, _, code) = run(&["owe", &at, "brief T39", &format!("ref:develop {b}")]);
    assert_eq!(code, 1);
    has(&out, "make wait-for OWED=2 with run_in_background");
    assert_eq!(list(&d).len(), 2);
    // the item's wait reads its own condition
    git(&d, &["update-ref", "refs/heads/develop", &b]);
    let (out, _, code) = run(&["wait-for", &at, "2"]);
    assert_eq!(code, 0);
    ends(&out, "do it now, then: make owed-done ID=2\n");
    let (_, err, _) = run(&["owe", &at, "x", "when it lands"]);
    assert_eq!(err, "");
}

#[test]
fn the_list_the_prompt_and_the_stop_name_an_item_whose_condition_holds() {
    let (d, a, b) = world("named");
    let at = d.to_string_lossy().into_owned();
    crate::shared::env::set("L7R_OWED_NOW", "86400");
    let row = |note: &str, when: &str| {
        serde_json::json!({"utc": "1970-01-02T00:00:00Z", "at": 86400, "note": note, "when": when, "state": "open", "reminded": 0}).to_string()
    };
    let rows = [
        row("held", &format!("ref:develop {a}")),
        row("not yet", &format!("ref:develop {b}")),
        row("words", "it lands"),
    ];
    std::fs::write(d.join(".git/l7r-owed.jsonl"), rows.join("\n") + "\n").unwrap();
    let (out, ..) = run(&["owed", &at]);
    let lines: Vec<&str> = out.lines().collect();
    let head = format!(
        "#1 held (when: ref:develop {a}; owed 1970-01-02T00:00:00Z) - HOLDS NOW: develop is at"
    );
    opens(lines[0], &head);
    let others_held = lines[1].contains("HOLDS NOW") || lines[2].contains("HOLDS NOW");
    assert!(!others_held, "{out}");
    let said = note(&d, "").unwrap();
    opens(&said, "OWED, DUE");
    has(&said, "#1 held");
    assert!(!said.contains("#2"), "{said}");
    // the Stop names it once its hold interval has passed, as a dated item
    assert!(remind(&d, 86400, "").is_empty());
    let late = remind(&d, 86400 + 3600, "");
    assert_eq!(late.len(), 1);
    opens(&late[0], "#1 held");
}

#[test]
fn an_owe_on_a_condition_git_cannot_read_is_refused_and_nothing_written() {
    // a ref git does not know: the item would never be due - no date, and a condition that never reads as holding
    let (d, a, _) = world("unreadable");
    let at = d.to_string_lossy().into_owned();
    let (out, err, code) = run(&["owe", &at, "brief T38", &format!("ref:nowhere {a}")]);
    assert_eq!((out.as_str(), code), ("", 2));
    opens(
        &err,
        &format!("make owe: WHEN=ref:nowhere {a} cannot be read: git cannot say"),
    );
    assert!(list(&d).is_empty());
}
