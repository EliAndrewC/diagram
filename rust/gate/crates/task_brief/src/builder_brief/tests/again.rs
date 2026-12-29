// The brief made again for a tree its task still holds names the handoff the builder before it left and says to go on from it,
// since a fresh builder does not read a handoff its brief leaves out. Its line in the pool's log keeps the arguments it was briefed
// with, which `make builder-next` and the lane's runner brief it again by.

use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use karo_gate_core::ci::fixtures::put;
use karo_text::builder_pool::Tree;

use super::{checked, common_of, env, pool_of, run, words, world};
use crate::builder_brief::handoffs::{earlier, go_on, notes};

const WORD: &str = "\nGO ON FROM IT: ";

// The file `name` of the handoffs under `common` holding `text`, last written `secs` after the hold of 12:00:00Z.
fn handoff(common: &Path, name: &str, text: &str, secs: impl Into<f64>) {
    let file = format!("karo-handoffs/{name}");
    put(common, &file, text);
    let at = karo_os::iso::parse("2026-11-26T12:00:00Z").unwrap() + secs.into();
    let f = std::fs::File::options()
        .append(true)
        .open(common.join(file))
        .unwrap();
    f.set_modified(UNIX_EPOCH + Duration::from_secs_f64(at))
        .unwrap();
}

// The block of a brief again, its cap not asked: its second line is its own, so it repeats no 2,000 characters of the one before.
fn again(root: &Path, e: &crate::builder_tree::Env, a: &[&str]) -> String {
    let r = run(&words(a), root, e, "");
    assert_eq!(r.code, 0, "{}", r.stderr);
    r.stdout
}

#[test]
fn a_brief_again_in_a_held_tree_names_the_handoff_and_says_to_go_on() {
    let (dir, root) = world("brief-again");
    let e = env(&dir);
    let common = common_of(&root);
    let first = checked(&dir, &root, &e, &["T01", "9001", "fix"]);
    assert!(!first.stdout.contains(WORD), "{}", first.stdout);
    // none left: the tree's own changes
    let said = again(&root, &e, &["T01", "9001", "fix"]);
    assert!(said.contains("it left no handoff, so read `git status` and `git diff` there first. Go on from its next steps, keep the tree's changes, never start over.\n"), "{said}");
    // the marker stays the first line, the word the second
    assert!(said.starts_with("BUILDER-BRIEF 9001 T01 "), "{said}");
    assert!(said.lines().nth(1).unwrap().starts_with(WORD.trim()));
    let tree = pool_of(&root)[0].tree.display().to_string();
    let opening = format!("# Handoff: 9001 T01, tree {tree} (branch x)\n");
    handoff(&common, "T01-a1.md", &opening, 60);
    handoff(&common, "9001-T01-notes.md", "what is left\n", 90);
    // another tree's, one from before this hold, a conversion's source notes and a file of no handoff's form
    let other = format!("# Handoff: 8000 T01, tree {tree}1\n");
    handoff(&common, "T01-b2.md", &other, 60);
    handoff(&common, "T01-old.md", &opening, -60);
    handoff(&common, "9001-T01-sources.md", "sources\n", 60);
    handoff(&common, "9001-T01-x.txt", "notes\n", 60);
    let said = again(&root, &e, &["T01", "9001", "fix"]);
    let at = common.join("karo-handoffs");
    let named = format!(
        "read its handoff first, before anything else: {}, then {}. Do not read again what it tells you, nor the whole diff: `git diff HEAD --stat`, then the files your next step changes. Go on from its next steps",
        at.join("9001-T01-notes.md").display(),
        at.join("T01-a1.md").display()
    );
    assert!(said.contains(&named), "{said}");
}

// Catches a mechanism's brief again refused as two builders' work, which it was sized past when first briefed.
// Asserts BUILDER_BRIEF_FROM_TOOLING.mechanism_split.
#[test]
fn a_brief_again_is_not_sized_again_and_its_line_keeps_its_arguments() {
    let (dir, root) = world("brief-again-args");
    let e = env(&dir);
    let args = [
        "T02",
        "9001",
        "fix",
        "2",
        "",
        "rust/a rust/b",
        "9001 T03",
        "1",
    ];
    let ok = "the line names the guard it repairs";
    let r = run(&words(&args), &root, &e, ok);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let last = || {
        let log = common_of(&root).join(karo_text::names::POOL_LOG);
        let lines = karo_lane::lane_log::lines_with(&log, &["\"brief\""]);
        lines.last().unwrap().clone()
    };
    assert_eq!(
        last()["args"],
        "JOBS=2 CRATE=\"rust/a rust/b\" BLOCKS=\"9001 T03\" LOAD=1"
    );
    assert!(again(&root, &e, &["T02", "9001", "fix"]).contains(WORD));
    assert!(last()["args"].is_null());
    // a value a shell would read further is left out
    again(&root, &e, &["T02", "9001", "fix", "", "", "$(x)"]);
    assert!(last()["args"].is_null());
}

// Catches a fix-up's brief again left without its handoff: its hold is of a batch's tasks, its handoff named by its session alone.
#[test]
fn a_fix_up_s_hold_finds_the_handoff_its_session_named() {
    let dir = karo_os::tempdir::TempDir::new("brief-again-fixup");
    let common = dir.path();
    let hold = Tree {
        tree: common.join("b11"),
        feature: "491".to_owned(),
        tasks: vec!["491:T19".to_owned(), "500:T04".to_owned()],
        since: "2026-11-26T12:00:00Z".to_owned(),
    };
    karo_text::builder_pool::write(common, std::slice::from_ref(&hold)).unwrap();
    let tasks = ["491:T19".to_owned()];
    assert_eq!(earlier("491", &tasks, common), None);
    let brief = |utc: &str| {
        let line = serde_json::json!({"utc": utc, "event": "brief", "tree": hold.tree});
        put(common, karo_text::names::POOL_LOG, &format!("{line}\n"));
    };
    // a brief of an earlier hold of the tree is none of this one's
    brief("2026-11-26T11:00:00Z");
    assert_eq!(earlier("491", &tasks, common), None);
    brief("2026-11-26T12:00:01Z");
    assert_eq!(earlier("491", &tasks, common), Some(hold.clone()));
    let text = format!(
        "# Handoff: lane-648's fix-up r692\n\nin `{}`\n",
        hold.tree.display()
    );
    handoff(common, "50703cc0.md", &text, 60);
    assert!(go_on(common, &hold).contains("50703cc0.md. Do not read again"));
}

// Catches a handoff missed for the file clock's lag: written just after the second its hold began in, its last write can read a tick
// before it. One written well before the hold stays another's.
#[test]
fn a_handoff_written_as_its_hold_s_second_turned_is_named() {
    let dir = karo_os::tempdir::TempDir::new("brief-again-tick");
    let common = dir.path();
    let hold = Tree {
        tree: common.join("b11"),
        feature: "491".to_owned(),
        tasks: vec!["T19".to_owned()],
        since: "2026-11-26T12:00:00Z".to_owned(),
    };
    handoff(common, "491-T19-late.md", "what is left\n", -0.01);
    handoff(common, "491-T19-old.md", "what is left\n", -1);
    let said = go_on(common, &hold);
    assert!(
        said.contains("491-T19-late.md. Do not read again"),
        "{said}"
    );
}

// Would catch: notes an earlier builder wrote before this hold left unnamed, as r729's brief left 529 T01's; named twice; or another task's.
// Asserts BUILDER_BRIEF_FROM_TOOLING.notes_named.
#[test]
fn a_first_brief_names_the_notes_left_before_its_hold() {
    let (dir, root) = world("brief-notes");
    let e = env(&dir);
    let common = common_of(&root);
    handoff(&common, "9001-T01-notes.md", "what is left\n", -60);
    handoff(&common, "9001-T02-notes.md", "another's\n", -60);
    let at = common.join("karo-handoffs/9001-T01-notes.md");
    let line = format!(
        "NOTES FOR YOU: an earlier builder of this task left them; read them first: {}\n",
        at.display()
    );
    let first = checked(&dir, &root, &e, &["T01", "9001", "fix"]);
    assert_eq!(first.stdout.lines().nth(1), Some(line.trim_end()));
    // a repair of another feature's task, and one the lines before name already
    let of = |t: &str, said: &str| notes(&common, "468", &[t.to_owned()], said);
    assert_eq!(of("9001:T01", ""), line);
    assert_eq!(of("9001:T01", &line), "");
    assert_eq!(of("T01", ""), "");
}
