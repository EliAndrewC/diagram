// Tests of the guards a project hands over: each project is a scratch repository whose list names a shell script.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{asked_at, decide, dropped, judge, GUARD};
use crate::protocol::{run, Answer, Event, Guard};
use karo_os::session::Session;
use karo_os::tempdir::TempDir;

fn put(at: &Path, text: &str) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
    std::fs::set_permissions(at, std::fs::Permissions::from_mode(0o755)).unwrap();
}

// A repository whose `guards.toml` is `list` and whose program `tools/guard` is the shell script `does`.
fn project(name: &str, list: &str, does: &str) -> TempDir {
    let d = TempDir::new(name);
    std::fs::create_dir_all(d.join(".git")).unwrap();
    put(&d.join(".settings/project/guards.toml"), list);
    put(&d.join("tools/guard"), &format!("#!/bin/sh\n{does}\n"));
    d
}

const ASKED: &str = "PreToolUse = \"tools/guard\"\nStop = \"tools/guard\"\n";

fn call(name: &str, d: &Path, input: &Value) -> Event {
    let input = json!({"session_id": "s", "cwd": d, "tool_name": "Bash", "tool_input": input});
    Event {
        name: name.to_owned(),
        input,
    }
}

fn judged(event: &Event, places: &[&Path]) -> Vec<Answer> {
    let places: Vec<PathBuf> = places.iter().map(|p| p.to_path_buf()).collect();
    judge(event, &Session::from_input(&event.input), &places)
}

// What the project whose program does `does` answers the call `ls`.
fn said(does: &str) -> Vec<Answer> {
    let d = project("listed-said", ASKED, does);
    judged(
        &call("PreToolUse", &d, &json!({"command": "ls"})),
        &[d.path()],
    )
}

// Catches a tree whose list is older than the guards' move, where every one of them would go unasked and nothing say so.
// Asserts MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said.
#[test]
fn a_list_from_before_the_guards_moved_has_its_program_judge_calls_and_turn_ends() {
    let refused = [Answer::Refuse("no".to_owned())];
    let ask = |list: &str, event: &str| {
        let d = project("listed-older", list, "echo no >&2; exit 2");
        judged(&call(event, &d, &json!({"command": "ls"})), &[d.path()])
    };
    let older = "SubagentStart = \"tools/guard\"\n";
    for event in ["PreToolUse", "Stop", "SubagentStart"] {
        assert_eq!(ask(older, event), refused, "{event}");
    }
    assert_eq!(ask(older, "PostToolUse"), []);
    // a list that names another event says itself where it is asked
    let newer = format!("{older}Stop = \"tools/guard\"\n");
    assert_eq!(ask(&newer, "PreToolUse"), []);
}

// Catches the recipe of an older tree that exits 0 with nothing recorded, while the refusal that names it holds the session.
// Asserts MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said.
#[test]
fn a_dispatch_dropped_in_an_older_tree_is_recorded_by_the_program_that_judges() {
    let ask = |list: &str, does: &str| {
        let d = project("listed-dropped", list, does);
        let at = d.to_string_lossy();
        dropped(&["drop", "--root", &at, "--why", "folded into it"].map(str::to_owned))
    };
    let older = "SubagentStart = \"tools/guard judge\"\n";
    let got = ask(older, "echo \"$1|$2|$6\"; echo told >&2; exit 3");
    let want = ("dropped|drop|folded into it\n", "told\n", 3);
    assert_eq!((got.stdout.as_str(), got.stderr.as_str(), got.code), want);
    let none = "SubagentStart = \"tools/guard\"\n";
    for (list, does, why) in [
        (older, "echo building >&2; exit 75", "building"),
        (older, "exit 127", "could not be started"),
        (none, "exit 0", "is a `judge`"),
        ("not toml", "exit 0", "guards.toml"),
    ] {
        let got = ask(list, does);
        assert_eq!((got.code, got.stdout.as_str()), (1, ""), "{list} {does}");
        let said = got.stderr.starts_with("dispatch-dropped: not recorded: ");
        assert!(said && got.stderr.contains(why), "{}", got.stderr);
    }
    let nowhere = dropped(&["drop".to_owned()]);
    assert_eq!(nowhere.code, 1);
    assert!(nowhere.stderr.contains("no project here lists its guards"));
}

// Catches an answer of the hook protocol that is lost or taken for another.
#[test]
fn a_program_answers_as_a_hook_does() {
    assert_eq!(said("exit 0"), []);
    assert_eq!(
        said("echo 'not so' >&2; exit 2"),
        [Answer::Refuse("not so".to_owned())]
    );
    assert_eq!(said("echo plain"), [Answer::Print("plain".to_owned())]);
    let all = json!({"decision": "block", "reason": "held", "systemMessage": "shown",
        "hookSpecificOutput": {"updatedInput": {"command": "ls -l"}, "additionalContext": "noted"}});
    assert_eq!(
        said(&format!("echo '{all}'")),
        [
            Answer::StopBlock("held".to_owned()),
            Answer::Rewrite(json!({"command": "ls -l"})),
            Answer::Notice("noted".to_owned()),
            Answer::Show("shown".to_owned()),
        ]
    );
}

// Catches a refusal in another form of the protocol, or in one not known here, that passes the call with nothing said.
// Asserts MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said.
#[test]
fn a_verdict_in_any_form_is_never_lost() {
    let answer = |out: Value| said(&format!("echo '{out}'"));
    let decided = |d: &str| json!({"hookSpecificOutput": {"permissionDecision": d, "permissionDecisionReason": "no"}});
    for d in ["deny", "ask"] {
        assert_eq!(answer(decided(d)), [Answer::Refuse("no".to_owned())]);
    }
    let bare = answer(json!({"hookSpecificOutput": {"permissionDecision": "deny"}}));
    let held_2 = matches!(&bare[..], [Answer::Refuse(t)] if t.contains("gave no reason"));
    assert!(held_2, "{bare:?}");
    assert_eq!(answer(decided("allow")), []);
    assert_eq!(answer(json!({"continue": true})), []);
    for unknown in [
        json!({"continue": false}),
        decided("defer"),
        json!({"verdict": "no"}),
    ] {
        let told = answer(unknown);
        let held_3 = matches!(&told[0], Answer::Notice(t) if t.contains("not understood"));
        assert!(held_3, "{told:?}");
    }
    let held = answer(json!({"decision": "block", "reason": "held", "continue": false}));
    assert_eq!(held, [Answer::StopBlock("held".to_owned())]);
    let bare = answer(json!({"decision": "block"}));
    let held_4 = matches!(&bare[..], [Answer::StopBlock(t)] if t.contains("gave no reason"));
    assert!(held_4, "{bare:?}");
}

// Catches a program asked at another's event, or given another event than the call's.
#[test]
fn a_program_is_asked_at_its_own_event_with_the_hook_s_input() {
    assert!(asked_at("Stop", "Stop") && asked_at("Stop-late", "Stop"));
    assert!(!asked_at("PostToolUseFailure", "PostToolUse") && !asked_at("Stop", "SubagentStop"));
    let d = project("listed-event", ASKED, "cat > got; pwd >> where");
    let mut event = call("PostToolUse", &d, &json!({}));
    assert_eq!(judged(&event, &[d.path()]), []);
    assert!(!d.join("got").exists());
    event.name = "PreToolUse".to_owned();
    assert_eq!(judged(&event, &[d.path()]), []);
    let got: Value =
        serde_json::from_str(&std::fs::read_to_string(d.join("got")).unwrap()).unwrap();
    assert_eq!(
        (&got["hook_event_name"], &got["cwd"]),
        (&json!("PreToolUse"), &json!(d.path()))
    );
    // from a directory below the top it runs at the top all the same
    std::fs::create_dir_all(d.join("a/b")).unwrap();
    let _ = judged(&event, &[&d.join("a/b")]);
    assert_eq!(
        std::fs::read_to_string(d.join("where"))
            .unwrap()
            .lines()
            .count(),
        2
    );
}

// Catches a second program that judges the call as it was before the first rewrote it.
#[test]
fn the_next_program_sees_what_the_one_before_rewrote() {
    let list = "PreToolUse = \"tools/guard\"\nPreToolUse-more = \"tools/more\"\n";
    let to = json!({"hookSpecificOutput": {"updatedInput": {"command": "ls -l"}}});
    let d = project("listed-next", list, &format!("echo '{to}'"));
    put(
        &d.join("tools/more"),
        "#!/bin/sh\ngrep -q 'ls -l' && echo seen\n",
    );
    let all = judged(
        &call("PreToolUse", &d, &json!({"command": "ls"})),
        &[d.path()],
    );
    assert_eq!(all.last(), Some(&Answer::Print("seen".to_owned())));
}

// Catches a count spent on a call that another guard refused, and one never written where the call passed.
#[test]
fn what_waits_for_the_call_to_pass_is_handed_back_only_then() {
    let does = "in=$(cat)\ncase $in in *OnPass*) echo \"$in\" > kept ;; *) echo '{\"onPass\": {\"n\": 1}}' ;; esac";
    let d = project("listed-pass", ASKED, does);
    karo_text::env::set("CLAUDE_PROJECT_DIR", d.path());
    let refuses = Guard {
        name: "no-hooks",
        decide: |_, _| vec![Answer::Refuse("no".to_owned())],
        ..GUARD
    };
    let mut event = call("PreToolUse", &d, &json!({"command": "ls"}));
    assert_eq!(run(&mut event, &[GUARD, refuses]).code, 2);
    assert!(!d.join("kept").exists());
    assert_eq!(run(&mut event, &[GUARD]).code, 0);
    karo_text::env::unset("CLAUDE_PROJECT_DIR");
    let kept: Value =
        serde_json::from_str(&std::fs::read_to_string(d.join("kept")).unwrap()).unwrap();
    assert_eq!(kept, json!({"hook_event_name": "OnPass", "with": {"n": 1}}));
    // one that is gone by then is said on stderr, and the call stays through
    super::passed(&json!({"root": d.path(), "name": "gone", "command": "tools/none", "with": 1}));
}

// Catches a program that never ran taken for one that passed the call, and a call stopped for it.
// Asserts MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said.
#[test]
fn a_program_that_gives_no_answer_is_said_once_and_the_call_goes_on() {
    for (does, why) in [
        ("exit 75", "could not be started"),
        ("echo boom >&2; exit 101", "exit 101: boom"),
    ] {
        let d = project("listed-none", ASKED, does);
        let event = call("PreToolUse", &d, &json!({"command": "ls"}));
        let first = judged(&event, &[d.path()]);
        let held = matches!(&first[0], Answer::Notice(t) if t.contains(why));
        assert!(held, "{first:?}");
        for answer in first {
            if let Answer::OnPass(kept) = answer {
                (kept.apply)(&kept.with);
            }
        }
        assert_eq!(judged(&event, &[d.path()]), [], "said once a session");
        // a notice at a Stop would keep the turn going
        let stop = judged(&call("Stop", &d, &json!({})), &[d.path()]);
        assert!(matches!(&stop[..], [Answer::Show(_)]), "{stop:?}");
    }
}

// Catches a broken list that turns the guards off unseen, and a refusal that also stops the edit that mends it.
// Asserts MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said.
#[test]
fn a_broken_list_refuses_all_but_its_own_mending() {
    let d = project("listed-broken", "<<<<<<< ours\n", "exit 0");
    let refused = |input: Value| match judged(&call("PreToolUse", &d, &input), &[d.path()]).pop() {
        Some(Answer::Refuse(text)) => text,
        other => format!("{other:?}"),
    };
    assert!(refused(json!({"command": "ls"})).contains("cannot be read"));
    assert!(refused(json!({"file_path": d.join("a.md")})).contains("LISTED_OK"));
    let list = d.join(".settings/project/guards.toml");
    assert_eq!(refused(json!({"file_path": list})), "None");
    assert_eq!(
        refused(json!({"command": "LISTED_OK=\"a merge under way\" git status"})),
        "None"
    );
    assert!(refused(json!({"command": "LISTED_OK=x git status"})).contains("no reason"));
    // a line that no event asks, mistyped or of an event not taken here
    for line in ["PreTooluse", "SessionStart"] {
        put(&list, &format!("{ASKED}{line} = \"tools/guard\"\n"));
        assert!(refused(json!({"command": "ls"})).contains("names no event"));
    }
    let after = judged(&call("PostToolUse", &d, &json!({})), &[d.path()]);
    assert!(matches!(after[0], Answer::Notice(_)), "{after:?}");
}

// Catches a call in a scratch repository, or in none, that the session's own project no longer judges, and a tree of this project with no
// list whose every call is refused.
// Asserts MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said.
#[test]
fn the_session_s_project_judges_a_call_made_outside_it() {
    let d = project("listed-session", ASKED, "echo no >&2; exit 2");
    let scratch = TempDir::new("listed-scratch");
    std::fs::create_dir_all(scratch.join(".git")).unwrap();
    let event = call("PreToolUse", &scratch, &json!({"command": "ls"}));
    let no = [Answer::Refuse("no".to_owned())];
    assert_eq!(judged(&event, &[scratch.path(), d.path()]), no);
    assert_eq!(judged(&event, &[Path::new("/"), scratch.path()]), []);
    karo_text::env::set("KARO_GUARD_TREE", d.path());
    assert_eq!(decide(&event, &Session::from_input(&event.input)), no);
    karo_text::env::unset("KARO_GUARD_TREE");
    // a tree of this project older than its list, which says so and is let through
    put(&scratch.join("rust/Cargo.toml"), "");
    let missing = judged(&event, &[scratch.path()]);
    let held = matches!(&missing[0], Answer::Notice(t) if t.contains("guards.toml"));
    assert!(held, "{missing:?}");
}

// Catches a guard with no program kept that holds the call while its launcher waits for a build, up to half an hour: the launcher skips a
// hook's query alone.
// Asserts TOOL_BUILD_SHARED_BY_CONTENT.hook_never_compiles.
#[test]
fn a_program_is_asked_as_a_hook_s_query_so_nothing_is_built_in_the_call() {
    let does = "[ -z \"$KARO_GATE_HOOK\" ] || exit 75\necho waited for the build";
    let told = said(does);
    let skipped = matches!(&told[0], Answer::Notice(t) if t.contains("could not be started"));
    assert!(skipped, "{told:?}");
}

// Catches a program that judges in its project's folder and not where the call was made, and a suite that tries the guards of another
// checkout than its own.
// Asserts MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said.
#[test]
fn a_program_is_told_the_call_s_folder_and_a_suite_asks_its_own_checkout() {
    let d = project("listed-told", ASKED, "cat >&2; exit 2");
    let mut event = call("PreToolUse", &d, &json!({"command": "ls"}));
    let told = judged(&event, &[d.path()]);
    let [Answer::Refuse(input)] = &told[..] else {
        unreachable!("{told:?}")
    };
    let input: Value = serde_json::from_str(input).unwrap();
    assert_eq!(
        input[super::CALLED_IN],
        json!(std::env::current_dir().unwrap())
    );
    let own = project("listed-own", ASKED, "echo own >&2; exit 2");
    karo_text::env::set("KARO_GUARD_TREE", own.path());
    event.input[super::ONLY] = json!("x-hooks");
    let said = decide(&event, &Session::from_input(&event.input));
    assert_eq!(said, [Answer::Refuse("own".to_owned())]);
}
