// The decider over a fixture file; `tests/hooks/test-source-block-hooks.sh` runs the guard's case table
// (`rust/guard/src/guards/case_tables.rs`).

use serde_json::{json, Value};

use super::{decide, report};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

const BLOCK: &str =
    "<!-- SOURCE: GM NOTES - DO NOT MODIFY -->\nThe color of the sky.\n<!-- END SOURCE -->";

fn file(tag: &str, text: &str) -> karo_os::tempdir::Held<String> {
    karo_os::log::quiet();
    let dir = karo_os::tempdir::TempDir::new(&format!("guard-source-{tag}"));
    // a project's file, not a scratch one
    std::fs::create_dir(dir.join(".git")).unwrap();
    let path = dir.join("doc.md");
    std::fs::write(&path, text).unwrap();
    let held = path.to_string_lossy().into_owned();
    dir.hold(held)
}

// An Edit that takes `old` out, or, with no `old`, a Write of `content`.
fn judged(path: &str, old: &str, content: &str) -> Option<String> {
    report(&if old.is_empty() {
        json!({"file_path": path, "content": content})
    } else {
        json!({"file_path": path, "old_string": old, "new_string": ""})
    })
}

fn run(input: &Value) -> Vec<Answer> {
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Edit", "tool_input": input}),
    };
    decide(&e, &Session::from_input(&e.input))
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.blocks_kept.
#[test]
fn an_edit_inside_a_block_and_a_write_dropping_one_are_named() {
    let path = file("report", &format!("before\n{BLOCK}\nafter\n"));
    assert!(judged(&path, " color of ", "")
        .unwrap()
        .contains("an Edit that would change or drop 1 SOURCE block(s)"));
    assert_eq!(judged(&path, "before", ""), None);
    assert_eq!(judged(&path, "  ", ""), None);
    assert!(judged(&path, "", "all new")
        .unwrap()
        .contains("change or drop 1 SOURCE block(s)"));
    assert_eq!(judged(&path, "", &format!("kept {BLOCK}")), None);
    assert_eq!(judged("/no/such", "x", ""), None);
    let plain = file("plain", "nothing protected");
    assert_eq!(judged(&plain, "nothing", "all new"), None);
}

// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.blocks_kept.
// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.gm_instruction_escape.
#[test]
fn the_refusal_and_the_escape() {
    let path = file("decide", &format!("{BLOCK}\n"));
    assert!(refused(
        &run(&json!({"file_path": path, "old_string": "color"})),
        "the GM's own writing"
    ));
    assert!(run(&json!({"file_path": path, "old_string": "color", "new_string": "color SOURCE_EDIT_OK: the GM asked for this spelling"})).is_empty());
    assert!(refused(
        &run(
            &json!({"file_path": path, "old_string": "color", "new_string": "color SOURCE_EDIT_OK"})
        ),
        "with no reason"
    ));
    assert!(run(&json!({"file_path": path, "old_string": "absent"})).is_empty());
    let bare = Event {
        name: "PreToolUse".to_owned(),
        input: json!({}),
    };
    assert!(decide(&bare, &Session::from_input(&bare.input)).is_empty());
}

// Catches the token read before the file, which refused or logged as an escape an edit that changes no block.
// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.gm_instruction_escape.
#[test]
fn text_that_names_the_token_and_changes_no_block_passes() {
    let named = "the escape is SOURCE_EDIT_OK";
    let plain = file("token-plain", "a report\n");
    let beside = file("token-beside", &format!("ours\n{BLOCK}\n"));
    for input in [
        json!({"file_path": plain, "old_string": "a report", "new_string": named}),
        json!({"file_path": plain, "content": named}),
        json!({"file_path": format!("{plain}.new"), "content": named}),
        json!({"file_path": beside, "old_string": "ours", "new_string": named}),
        json!({"file_path": beside, "content": format!("{named}\n{BLOCK}\n")}),
    ] {
        assert!(run(&input).is_empty(), "{input}");
    }
    assert!(refused(
        &run(&json!({"file_path": beside, "content": named})),
        "with no reason"
    ));
}

// Catches a marker an earlier edit left beside the words passing a second change to the block.
// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.gm_instruction_escape.
#[test]
fn a_marker_that_already_stood_does_not_open_the_block_again() {
    let old = "color SOURCE_EDIT_OK: the GM asked for this spelling";
    let text = BLOCK.replace("color of the sky.", &format!("sky. {old}"));
    let path = file("old-marker", &format!("{text}\n"));
    let swap = |new: &str| run(&json!({"file_path": path, "old_string": old, "new_string": new}));
    assert!(refused(
        &swap(&old.replace("color", "hue")),
        "the GM's own writing"
    ));
    let again = run(&json!({"file_path": path, "content": text.replace("sky", "sea")}));
    assert!(refused(
        &again,
        "a Write that would change or drop 1 SOURCE block(s)"
    ));
    assert!(swap("hue SOURCE_EDIT_OK: he then asked for hue").is_empty());
}

// Two openings each met by the next before any closing, then a closed block, as a file of quoted messages can hold them.
const OPEN: &str = "<!-- SOURCE: GM NOTES -->";
const FIRST: &str = "> Okay, carry on then.";
const OURS: &str = "The case (measured 2026-12-02): 106 open, 71 filed.";
const SECOND: &str = "> I see a lot more stuff in the main orchestration session.";
const THEIRS: &str = "The reviewer's measure, repeated on its occasion.";

fn notes() -> String {
    format!(
        "## His forty-ninth message\n\n{OPEN}\n{FIRST}\n\n{OURS}\n\n## His fiftieth message\n\n{OPEN}\n{SECOND}\n\n\
         {THEIRS}\n\n## His fifty-first message\n\n{OPEN}\n> Why am I still seeing so many?\n\n> Also, the third time.\n\
         <!-- END SOURCE -->\n\nafter\n"
    )
}

// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.block_bounds.
#[test]
fn an_unclosed_block_is_its_opening_and_its_quoted_lines() {
    let path = file("unclosed", &notes());
    assert_eq!(judged(&path, OURS, ""), None);
    assert_eq!(judged(&path, THEIRS, ""), None);
    assert_eq!(judged(&path, "## His fiftieth message", ""), None);
    for held in [
        FIRST,
        SECOND,
        "Okay, carry on",
        "> Also, the third time.",
        "so many?\n\n> Also",
    ] {
        assert!(judged(&path, held, "").is_some(), "{held}");
    }
    let closed = notes().replace(
        &format!("{FIRST}\n"),
        &format!("{FIRST}\n<!-- END SOURCE -->\n"),
    );
    let closed = closed.replace(
        &format!("{SECOND}\n"),
        &format!("{SECOND}\n<!-- END SOURCE -->\n"),
    );
    assert_eq!(judged(&path, "", &closed), None);
    let dropped = notes().replace(FIRST, "> Okay.");
    assert!(judged(&path, "", &dropped)
        .unwrap()
        .contains("change or drop 1 SOURCE block(s)"));
    // the file's last opening with no closing after it, its quoted words held, the text after them not
    let trailing = file("trailing", &format!("ours\n{OPEN}\n{FIRST}\n\n{OURS}\n"));
    assert!(judged(&trailing, "carry on", "").is_some());
    assert_eq!(judged(&trailing, OURS, ""), None);
}

// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.block_bounds.
#[test]
fn the_blocks_read() {
    let text = notes();
    let got = super::blocks(&text);
    assert_eq!(got.len(), 3);
    assert_eq!(got[0], format!("{OPEN}\n{FIRST}"));
    assert_eq!(got[1], format!("{OPEN}\n{SECOND}"));
    assert!(
        got[2].starts_with(OPEN)
            && got[2].ends_with("<!-- END SOURCE -->")
            && !got[2].contains(THEIRS)
    );
    let gap = format!("{OPEN}\n\n> one\n   \n> two\nours\n{OPEN}\n> three\n<!-- END SOURCE -->");
    assert_eq!(
        super::blocks(&gap)[0],
        format!("{OPEN}\n\n> one\n   \n> two")
    );
    assert_eq!(
        super::blocks(&format!("{OPEN}\n{OPEN}\nlast <!-- END SOURCE -->"))[0],
        OPEN
    );
    assert_eq!(
        super::blocks(&format!("ours\n{OPEN}\n> never closed\n")),
        [format!("{OPEN}\n> never closed")]
    );
}

// The Edit is made in memory, so where its anchor begins does not matter, only what it leaves of each block.
// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.blocks_kept.
// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.own_text_outside.
#[test]
fn an_edit_is_judged_by_what_it_leaves_of_each_block() {
    let path = file(
        "result",
        &format!("ours\n{BLOCK}\nafter\n\n{BLOCK}\ntail \u{201c}x\u{201d}\n"),
    );
    let edit = |old: &str, new: &str, all: bool| {
        report(
            &json!({"file_path": path, "old_string": old, "new_string": new, "replace_all": all}),
        )
    };
    assert!(edit("ours\n<!-- SOURCE", "ours\n<!-- OTHER", false).is_some());
    assert!(edit(&format!("{BLOCK}\nafter"), "after", false).is_some()); // one of two like blocks dropped
    assert_eq!(
        edit(&format!("ours\n{BLOCK}"), &format!("mine\n{BLOCK}"), false),
        None
    );
    assert!(edit("sky", "sea", true).is_some());
    assert_eq!(edit("", "x", false), None);
    assert_eq!(edit("tail \"x\"", "end", false), None); // the tool's own match of a curly quote by a straight one
    let curly = file(
        "curly",
        "<!-- SOURCE: GM NOTES -->\r\nThe \u{201c}sky\u{201d}.\r\n<!-- END SOURCE -->\r\n",
    );
    assert!(judged(&curly, "The \"sky\".\n", "").is_some());
    // words added to the last line of a block left open change it; a line after it does not
    let open = file("open-tail", &format!("{OPEN}\n{FIRST}\n\n{OURS}\n"));
    let edit =
        |new: &str| report(&json!({"file_path": open, "old_string": FIRST, "new_string": new}));
    assert!(edit(&format!("{FIRST} And on.")).is_some());
    assert_eq!(edit(&format!("{FIRST}\n> And on.")), None);
    // an emptied file keeps no block
    assert!(judged(&open, "", "").is_some());
}

// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.block_bounds.
#[test]
fn the_marker_named_in_prose_opens_no_block() {
    let text = format!("quotes (`{OPEN}` blocks) keep theirs\nour rule\n");
    assert!(super::blocks(&text).is_empty());
    assert_eq!(super::blocks(&format!("a\n  {OPEN}\n  > his\n")).len(), 1);
}

// The shell's writes, a glob's files among them; a path that is no regular file is never read.
// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused.
#[test]
fn a_shell_write_to_a_file_holding_a_block_is_named() {
    let path = file("shell", &format!("{BLOCK}\n"));
    let dir = path.trim_end_matches("/doc.md");
    for cmd in [
        "sed -i s/a/b/ doc.md",
        "perl -pi -e s/a/b/ doc.md",
        "sed -i s/a/b/ *.md",
        "sed -i s/a/b/ ./d?c.md",
        "cp other.md doc.md",
    ] {
        let said = super::shell(cmd, dir).unwrap_or_default();
        assert!(said.contains("doc.md, which holds"), "{cmd}: {said}");
    }
    for cmd in [
        "sed -i s/a/b/ *.txt",
        "cat doc.md",
        "echo x >> doc.md",
        "echo x | tee /dev/stdout",
        "git checkout -- doc.md",
        "cp doc.md other.md",
    ] {
        assert_eq!(super::shell(cmd, dir), None, "{cmd}");
    }
}

// The Bash call's answers: a write to a file holding a block refused, its escape passed with a reason and refused without one, a
// command that writes none let through.
// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused.
// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.gm_instruction_escape.
#[test]
fn a_shell_write_is_refused_and_its_escape_needs_a_reason() {
    let path = file("shell-decide", &format!("{BLOCK}\n"));
    let dir = path.trim_end_matches("/doc.md");
    let bash = |cmd: &str| {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Bash", "cwd": dir, "tool_input": {"command": cmd}}),
        };
        decide(&e, &Session::from_input(&e.input))
    };
    let write = "sed -i s/sky/sea/ doc.md";
    let said = bash(write);
    assert!(refused(&said, "a shell write to doc.md, which holds"));
    assert!(refused(
        &said,
        "SOURCE_EDIT_OK=\"<the GM's instruction: 2+ words, 8+ characters>\""
    ));
    let escaped = format!("SOURCE_EDIT_OK=\"the GM asked for sea\" {write}");
    assert!(bash(&escaped).is_empty());
    let bare = format!("{write}  # SOURCE_EDIT_OK");
    assert!(refused(&bash(&bare), "SOURCE_EDIT_OK with no reason"));
    assert!(bash("cat doc.md").is_empty());
}

// A git write that names a directory is refused by the file it reaches, with the way to the other files, and its escape passes.
// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused.
#[test]
fn a_git_write_over_a_directory_is_refused_and_says_the_way_past() {
    let path = file("git-wide", &format!("{BLOCK}\n"));
    let dir = path.trim_end_matches("/doc.md");
    for args in [&["init", "-q"][..], &["add", "doc.md"]] {
        let mut git = std::process::Command::new("git");
        let done = karo_os::spawn::output(git.args(args).current_dir(dir)).unwrap();
        assert!(done.status.success());
    }
    let bash = |cmd: &str| {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Bash", "cwd": dir, "tool_input": {"command": cmd}}),
        };
        decide(&e, &Session::from_input(&e.input))
    };
    let said = bash("git checkout old -- .");
    assert!(refused(
        &said,
        "a git write that may change doc.md, which holds"
    ));
    assert!(refused(&said, "git checkout <rev or stash> -- <files>"));
    assert!(bash("SOURCE_EDIT_OK=\"the GM asked for it\" git checkout old -- .").is_empty());
    let said = bash("mkdir -p sub && git rm -q doc.md");
    assert!(refused(
        &said,
        "remove, move or replace doc.md, which holds"
    ));
    assert!(refused(&said, "the other files alone, name them"));
}

// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused: a scratch file under `/tmp` that no repository holds is no text of the
// project's, so a glob that removes a session's own and a program that reads one pass (S2430); a clone's file there is held.
#[test]
fn a_scratch_file_in_tmp_passes_and_a_clones_is_held() {
    karo_os::log::quiet();
    let dir = format!("/tmp/karo-source-scratch-{}", std::process::id());
    std::fs::create_dir_all(format!("{dir}/own")).unwrap();
    std::fs::create_dir_all(format!("{dir}/clone/.git")).unwrap();
    for f in ["own/gm.md", "clone/gm.md"] {
        std::fs::write(format!("{dir}/{f}"), BLOCK).unwrap();
    }
    let bash = |cmd: &str| super::shell(cmd, &dir);
    assert_eq!(bash(&format!("rm -rf {dir}/own/*")), None);
    assert_eq!(bash(&format!("sed -i d {dir}/own/gm.md")), None);
    assert!(bash(&format!("rm -f {dir}/clone/*.md")).is_some());
    std::os::unix::fs::symlink(format!("{dir}/clone/gm.md"), format!("{dir}/own/link.md")).unwrap();
    assert!(bash(&format!("sed -i d {dir}/own/link.md")).is_some());
    std::fs::remove_dir_all(&dir).unwrap();
}
