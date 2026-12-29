// The program's answers by the hook protocol. What each guard judges is its own tests'.

use serde_json::{json, Value};

use super::{all, answer, judge, NAME};
use karo_hooks::protocol::{Answer, Event, Guard, OnPass};
use karo_os::session::Session;

fn asked(words: &[&str], input: &[u8]) -> (i32, String, String) {
    let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    let r = answer(&words, &mut &*input, &|_| {});
    (r.code, r.stdout, r.stderr)
}

// Catches a mistyped line of the list, or an input cut short, that would refuse every call: only exit 2 refuses.
// Asserts MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said.
#[test]
fn words_and_input_it_does_not_know_are_no_verdict() {
    for words in [&[] as &[&str], &["judge", "more"]] {
        let (code, _, said) = asked(words, b"{}");
        assert_eq!(code, 64);
        assert!(said.starts_with(&format!("usage: {NAME} judge")), "{said}");
    }
    for input in [b"{" as &[u8], &[0xff]] {
        let (code, _, said) = asked(&["judge"], input);
        assert_eq!(code, 1);
        assert!(said.contains("the input: "), "{said}");
    }
}

// Catches a guard this program leaves out, and one that judges an event at which the project's list does not ask the program.
// Asserts MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said.
#[test]
fn a_call_is_refused_and_every_guard_s_events_are_listed() {
    karo_os::log::quiet();
    let input = |event: &str| {
        json!({"hook_event_name": event, "tool_name": "Bash",
            "tool_input": {"command": "make budget-change PHASE=web"}})
        .to_string()
    };
    let (code, out, why) = asked(&["judge"], input("PreToolUse").as_bytes());
    assert_eq!((code, out.as_str()), (2, ""));
    assert!(why.contains("no WORDS= given"), "{why}");
    assert_eq!(
        asked(&["judge"], input("SubagentStart").as_bytes()),
        (0, String::new(), String::new())
    );
    assert_eq!(all().len(), 12);
    let list = include_str!("../../../../.settings/project/guards.toml");
    let listed = |e: &str| list.lines().any(|l| l.starts_with(&format!("{e} = ")));
    assert!(all().iter().all(|g| g.events.iter().all(|e| listed(e))));
}

fn keeps(e: &Event, _: &Session) -> Vec<Answer> {
    let mut said = vec![Answer::OnPass(OnPass {
        apply: drop_it,
        with: json!({"id": 7}),
    })];
    match e.input["say"].as_str() {
        Some("print") => said.push(Answer::Print("plain".to_owned())),
        Some("notice") => said.push(Answer::Notice("told".to_owned())),
        Some("refuse") => said.push(Answer::Refuse("no".to_owned())),
        _ => {}
    }
    said
}

fn drop_it(_: &Value) {}

// Catches a dispatch counted by this program though a guard of `karo-guard` refuses it afterwards, and words lost beside what is kept.
// Asserts MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said.
#[test]
fn what_is_written_once_the_call_has_passed_is_handed_back() {
    drop_it(&Value::Null);
    let guards = [Guard {
        name: "keeps",
        events: &["PreToolUse"],
        matcher: "*",
        decide: keeps,
    }];
    let say = |what: &str| {
        let input = json!({"hook_event_name": "PreToolUse", "tool_name": "Agent", "say": what});
        judge(input, &guards)
    };
    let out = |what: &str| serde_json::from_str::<Value>(&say(what).stdout).unwrap();
    assert_eq!(out(""), json!({"onPass": [{"id": 7}]}));
    assert_eq!(out("print")["systemMessage"], "plain");
    let notice = out("notice");
    assert_eq!(notice["hookSpecificOutput"]["additionalContext"], "told");
    assert_eq!(notice["onPass"], json!([{"id": 7}]));
    let refused = say("refuse");
    assert_eq!((refused.code, refused.stdout.as_str()), (2, ""));
}

// Catches a kept write that is never made: the quote-check comes back with the call passed, and its footnotes are kept.
// Asserts MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said.
#[test]
fn what_was_kept_is_written_when_it_comes_back() {
    let root = karo_os::testkit::memory_clone_at("maps-guards-passed");
    let bundle = root.join("MANIFEST.md");
    std::fs::write(&bundle, "unit: quote-check:0105#bath new\n").unwrap();
    let with = json!({"tool_use_id": "t1", "cwd": root, "tool_name": "Agent",
        "tool_input": {"subagent_type": "quote-check", "prompt": format!("Read {}", bundle.display())}});
    let input = json!({"hook_event_name": "OnPass", "with": [with]}).to_string();
    assert_eq!(asked(&["judge"], input.as_bytes()).0, 0);
    let kept = karo_check_rounds::checks::load(&root.join(".git/quote-flags.json"));
    assert_eq!(kept["sent"]["t1"]["notes"], json!({"0105#bath": "new"}));
}

// Catches a suite whose guard is not asked, or is asked beside the others, and a call judged in the project's folder and not its own.
// Asserts MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said.
#[test]
fn a_suite_s_call_asks_its_one_guard_in_the_folder_it_was_made_in() {
    karo_os::log::quiet();
    let ask = |guard: &str| {
        let input = json!({"hook_event_name": "PreToolUse", "tool_name": "Bash", "only_guard": guard,
            "called_in": "/made/here", "tool_input": {"command": "make budget-change PHASE=web"}});
        let at = std::cell::RefCell::new(String::new());
        let stand = |to: &str| to.clone_into(&mut at.borrow_mut());
        let said = answer(
            &["judge".to_owned()],
            &mut input.to_string().as_bytes(),
            &stand,
        );
        assert_eq!(at.into_inner(), "/made/here");
        (said.code, said.stderr)
    };
    assert_eq!(ask("budget-change-hooks").0, 2);
    assert_eq!(ask("claims-file-hooks").0, 0);
    let (code, why) = ask("x-hooks");
    assert_eq!(code, 64);
    assert!(why.contains("no guard named \"x-hooks\""), "{why}");
}

// Catches a dropped dispatch that `make dispatch-dropped` can no longer record.
// Asserts REVIEW_OWED_ON_OCCASION.dispatch_answered.
#[test]
fn a_dropped_dispatch_is_the_program_s_own_command() {
    let (code, _, said) = asked(&["dropped"], b"");
    assert_eq!(code, 2);
    assert!(said.contains("dropped drop --root"), "{said}");
}

// Each message that grows with a list, at many items, is within its budget (`suite_tools/messages.rs` of `karo-guard` holds them to it) and
// shows few of them, but for the pop-ups' batch refusal, whose list is its fix command's argument. The lists they keep in a file go under
// the git directory that every worktree shares.
// Asserts GUARD_MESSAGE_TERSE.worst_case_held.
#[test]
fn the_longest_messages_are_handed_over_with_their_lists_kept_in_the_common_directory() {
    let d = karo_os::tempdir::TempDir::new("maps-guards-worst");
    let (common, tree) = (d.join("m/.git"), d.join("m/.worktrees/a"));
    std::fs::create_dir_all(common.join("worktrees/a")).unwrap();
    std::fs::write(common.join("worktrees/a/commondir"), "../..\n").unwrap();
    std::fs::create_dir_all(&tree).unwrap();
    let gitdir = format!("gitdir: {}\n", common.join("worktrees/a").display());
    std::fs::write(tree.join(".git"), gitdir).unwrap();
    let input = json!({"hook_event_name": "WorstMessages", "root": tree}).to_string();
    let (code, out, _) = asked(&["judge"], input.as_bytes());
    assert_eq!(code, 0);
    let out: Value = serde_json::from_str(&out).unwrap();
    let all = out["messages"].as_array().unwrap();
    let guards: Vec<&str> = all.iter().filter_map(|m| m["guard"].as_str()).collect();
    let of = [
        "blocked-fetch-hooks",
        "pair-hooks",
        "pair-hooks",
        "checks-hooks",
    ];
    assert_eq!(guards, of);
    let text = |i: usize| all[i]["text"].as_str().unwrap();
    let lists = common.canonicalize().unwrap().join("karo-lists");
    assert!((0..3).all(|i| text(i).contains(" more: `")));
    assert!((1..3).all(|i| text(i).contains(&*lists.to_string_lossy())));
    let batch = text(3);
    assert!(
        batch.contains("common40\" FOR=modal-depiction, batched") && batch.contains("BATCH_OK=")
    );
}

// Asserts GUARD_EDIT_STATES_REASON.files_held.
// Catches a library of `rust/maps` that these guards are built on and whose edits ask no reason.
#[test]
fn the_libraries_these_guards_judge_by_are_held_as_guard_files() {
    let manifest = include_str!("../Cargo.toml");
    let built_on = manifest
        .lines()
        .filter_map(|l| l.split_once("path = \"../"))
        .filter_map(|(_, rest)| rest.split('"').next())
        .filter(|path| !path.starts_with(".."));
    let built_on: Vec<String> = built_on.map(|path| format!("rust/maps/{path}")).collect();
    assert!(built_on.contains(&"rust/maps/shared".to_owned()));
    let held = karo_project::here().list("guard-libraries");
    for library in built_on {
        assert!(held.contains(&library.as_str()), "{library}");
    }
}
