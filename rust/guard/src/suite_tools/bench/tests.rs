// The bench, proven to fire: the prefilter, the four-way classification, the diff in both directions, and a baseline that is develop's
// kept guard of a ref. The
// British forms are SPLIT so that the house-style guard cannot correct these cases as they are written, which would leave them testing
// the American spelling they are meant to avoid.

use std::time::SystemTime;

use serde_json::{json, Value};

use super::{
    answer, classify, classify_printed, cli, diff, guard_named, refresh, verdicts, window_commands,
};
use l7r_base::log::quiet;
use l7r_base::session::Session;
use l7r_hooks::protocol::{Answer, Event, Guard};

mod e2e;

fn center() -> String {
    ["cent", "re"].concat()
}

const EM: char = '\u{2014}';
const EN: char = '\u{2013}';

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

fn no_answer(_: &Event, _: &Session) -> Vec<Answer> {
    Vec::new()
}

fn stub(name: &'static str) -> Guard {
    Guard {
        name,
        events: &["PreToolUse"],
        matcher: "*",
        decide: no_answer,
    }
}

fn base(tag: &str) -> l7r_base::tempdir::TempDir {
    let dir = l7r_base::tempdir::TempDir::new(&format!("guard-bench-{tag}"));
    std::fs::create_dir_all(dir.join("tests/hooks/fixtures")).unwrap();
    dir
}

#[test]
fn a_verdict_is_classified_four_ways() {
    assert_eq!(classify(&[]), "silent");
    assert_eq!(classify(&[Answer::Rewrite(Value::Null)]), "corrected");
    assert_eq!(classify(&[Answer::Notice("told".to_owned())]), "reported");
    assert_eq!(
        classify(&[Answer::Notice(String::new()), Answer::Refuse(String::new())]),
        "blocked"
    );
    assert_eq!(classify_printed("", false), "silent");
    assert_eq!(
        classify_printed(
            "{\"hookSpecificOutput\": {\"updatedInput\": {\"command\": \"x\"}}}",
            false
        ),
        "corrected"
    );
    assert_eq!(
        classify_printed(
            "{\"hookSpecificOutput\": {\"additionalContext\": \"told\"}}",
            false
        ),
        "reported"
    );
    assert_eq!(classify_printed("a | b", false), "blocked");
    assert_eq!(classify_printed("", true), "blocked");
}

#[test]
fn the_house_style_decision_is_called_in_process() {
    quiet();
    let all = crate::guards();
    let guard = guard_named("house-style", &all).unwrap();
    let word = center();
    let commands = [
        format!("echo 'the {word} of it' >> docs/a.md"),
        format!("sed -i 's/{word}/center/g' docs/a.md"),
        format!("grep -n {word} docs/a.md"),
    ];
    assert_eq!(
        verdicts(guard, &commands),
        ["corrected", "reported", "silent"]
    );
    assert!(guard_named("house-style-hooks", &all).is_some());
    assert!(guard_named("no-such", &all).is_none());
}

#[test]
fn the_window_is_frozen_from_transcripts() {
    let dir = base("window");
    let project = dir.join("projects/-x/nested");
    std::fs::create_dir_all(&project).unwrap();
    let word = center();
    let use_of = |c: &str| {
        json!({"message": {"content": [{"type": "tool_use", "name": "Bash", "input": {"command": c}}]}}).to_string()
    };
    let dash = format!("echo a {EN} b");
    let body = [
        use_of(&format!("echo the {word}")),
        use_of(&format!("echo the {word}")),
        use_of("ls -la"),
        use_of(&dash),
        "{\"Bash\": not json".to_owned(),
        String::new(),
    ]
    .join("\n");
    std::fs::write(project.join("s.jsonl"), body).unwrap();
    std::fs::write(project.join("s.txt"), use_of(&format!("echo {word} too"))).unwrap();
    let out = refresh(14.0, &dir, &dir.join("projects"));
    let got: Value = serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
    assert!(out
        .file_name()
        .unwrap()
        .to_string_lossy()
        .starts_with("command-window-"));
    assert_eq!(got["commands"], json!([format!("echo the {word}"), dash]));
    assert!(std::fs::read_to_string(&out)
        .unwrap()
        .starts_with("{\n \"taken\""));
    let later = SystemTime::now() + std::time::Duration::from_secs(40 * 86_400);
    assert!(window_commands(14.0, &dir.join("projects"), later).is_empty(),);
    assert!(window_commands(14.0, &dir.join("absent"), SystemTime::now()).is_empty());
    assert!(!format!("a{EM}").is_empty());
}

#[test]
fn the_diff_reports_both_directions() {
    let commands = strings(&["a", "b", "c"]);
    let changed = diff(
        &commands,
        &["silent", "corrected", "silent"],
        &["corrected", "silent", "silent"],
    );
    assert_eq!(
        changed,
        [("silent", "corrected", "a"), ("corrected", "silent", "b")]
    );
}

#[test]
fn the_command_line_names_what_it_cannot_do() {
    quiet();
    let dir = base("refusals");
    let all = [stub("x-hooks"), stub("gone-hooks")];
    let ask = |words: &[&str]| answer(&dir, &strings(words), &all, &dir.join("projects"));
    assert!(ask(&[]).stderr.contains("name a GUARD"));
    assert!(ask(&["nope"]).stderr.contains("no guard named nope"));
    assert!(ask(&["x"]).stderr.contains("no frozen corpus"));
    assert!(ask(&["--refresh", "3"]).stdout.contains("froze 0 commands"));
    let printed = ask(&["x"]).stdout;
    assert!(printed.contains("hookbench x-hooks: 0 commands from command-window-"));
    assert!(printed.contains("corrected 0  reported 0  silent 0  blocked 0"));
    assert_eq!(cli(&strings(&[])).code, 1);
    let bad_corpus = dir.join("tests/hooks/fixtures/command-window-notes.txt");
    std::fs::write(bad_corpus, "not a corpus").unwrap();
    assert!(ask(&["x"]).stdout.contains(".json"));
}
