// The hand-in's door in: the tree found, its commit made elsewhere kept as a hand-in, and the kind its builder was briefed as.

use std::path::Path;

use serde_json::json;

use super::super::{uncommitted, Ask, Words};
use super::bare::HEAD;
use super::{trailer, world, FREED, OLD, SHA};

// The tree found as `make builder-done` finds it, and the words of its command and its commit.
#[test]
fn a_found_tree_says_its_command_and_its_commit_s_message() {
    let w = world("done-found", "T01");
    let found = |msg: &str| w.found("T01", msg).ok().unwrap();
    let f = found(" the subject ");
    assert_eq!(
        (f.tree(), f.clone_head(), f.feature()),
        (w.b1.as_path(), HEAD, "9001")
    );
    assert_eq!(f.tasks(), ["T01".to_owned()]);
    assert_eq!(f.common(), w.common);
    let command = "make builder-done T=T01 F=9001 MSG='the subject'";
    assert_eq!(f.command(), command);
    assert_eq!(f.message(), format!("the subject\n\n{}\n", trailer()));
    // MSG's body after a blank line, the Decisions list, kept between the subject and the trailer; a line ending of `\r\n` is a blank
    // line too
    let listed = found("the subject\n\nDecisions:\n- one: its why\n");
    let message = format!(
        "the subject\n\nDecisions:\n- one: its why\n\n{}\n",
        trailer()
    );
    assert_eq!(listed.message(), message);
    assert_eq!(found("the subject\r\n\r\nx").body, "x");
    // a re-run carries MSG whole (the subject, a blank line and the body), so that the Decisions list is not lost
    assert_eq!(
        listed.command(),
        "make builder-done T=T01 F=9001 MSG='the subject\n\nDecisions:\n- one: its why'"
    );
    for (stale, set) in [(false, ""), (true, " L7R_GATE_STALE_OK=1")] {
        assert_eq!(
            listed.script_command(Path::new("/g.sh"), stale),
            format!(
                "cd {} && MSG='the subject\n\nDecisions:\n- one: its why' GUARD=''{set} /g.sh land --hand-in T01 9001",
                w.b1.display()
            )
        );
    }
}

// The refusals asked of the tree as it stands, and the stray profile files removed before it is staged.
#[test]
fn a_found_tree_is_unready_with_nothing_to_commit_and_its_profile_files_are_swept() {
    let w = world("done-found-ready", "T01");
    let f = w.found("T01", "m").ok().unwrap();
    assert!(f.unready().unwrap().contains("nothing to commit"));
    let (stray, kept) = (w.b1.join("default_3.profraw"), w.b1.join("kept.profraw"));
    for file in [&stray, &kept] {
        std::fs::write(file, "").unwrap();
    }
    w.says.borrow_mut().strays = "default_3.profraw\0".to_owned();
    f.sweep();
    assert_eq!((stray.exists(), kept.exists()), (false, true));
    w.change(" M", "scripts/a.py", "x = 3\n");
    assert_eq!(f.unready(), None);
}

// A commit made elsewhere than the tree's HEAD kept under the done ref with `"handed_in": true` on its `done` line, the tree released;
// and a stop on a conflict's one line.
#[test]
fn a_found_tree_s_commit_made_elsewhere_is_kept_as_a_hand_in() {
    let w = world("done-found-kept", "T01");
    let f = w.found("T01", "the subject").ok().unwrap();
    let paths = ["scripts/a.py (both changed it)".to_owned()];
    f.conflicted(&paths);
    let stop = w.last("hand-in-conflict");
    assert_eq!(
        (&stop["tasks"], &stop["paths"]),
        (&json!(["T01"]), &json!(paths))
    );
    let said = f.kept(SHA, Some("staged"));
    assert_eq!(said.code, 0);
    // the keep timed its parts, in order, each its span, taken out once
    let parts = f.parts();
    let names: Vec<&str> = parts.iter().map(|p| p.name).collect();
    assert_eq!(names, ["refs", "log", "release", "marks", "next", "list"]);
    assert!(parts.iter().all(|p| p.began <= p.ended));
    assert_eq!(f.parts(), Vec::new());
    // the lane's line where the landing's would stand, the refs `staging` lacks after it
    let lane = "handed in to the lane (make lane for its place)\noff staging\n";
    assert!(said.stdout.ends_with(lane), "{}", said.stdout);
    assert!(said.stdout.contains(FREED), "{}", said.stdout);
    assert!(!said.stdout.contains("make land F="), "{}", said.stdout);
    let done = w.last("done");
    assert_eq!(
        (&done["commit"], &done["handed_in"], &done["base"]),
        (&json!(SHA), &json!(true), &json!("staged"))
    );
    // no start recorded for its tree: no base named
    assert!(done.get("base_at").is_none(), "{done}");
}

// The kind a tree's builder was briefed as is its last `brief` line's since the take, for its own holder only; none where no brief
// names one. The hand-in reads it from the log, never from the builder.
#[test]
fn the_kind_is_the_tree_s_last_brief_since_its_take() {
    let w = world("done-kind", "T01");
    let f = || w.found("T01", "s").ok().unwrap();
    assert_eq!(f().kind(), None);
    w.log("brief", "9001 T01", &json!({"kind": "fix"}));
    w.log("brief", "9001 T01", &json!({"kind": "build-half"}));
    w.log("brief", "9001 T09", &json!({"kind": "measurement"}));
    assert_eq!(f().kind().as_deref(), Some("build-half"));
    // the last brief's time, as its line stamps it; none where no brief line holds one
    assert_eq!(f().briefed(), None);
    let stamp = "2026-12-01T19:25:01Z";
    let stamped = json!({"utc": stamp, "kind": "build-half"});
    w.log("brief", "9001 T01", &stamped);
    assert_eq!(f().briefed().as_deref(), Some(stamp));
    // a take since: the briefs before it were another hold's
    w.log("take", "9001 T01", &json!({}));
    assert_eq!(f().kind(), None);
}

// A hand-in's `done` line names the commit its start base stood at (`base_at`), so that the correctness tier can hold it while a change the
// base held is ejected and unrepaired, and no list of commits, which every reader of the log would read. A tree with no start recorded,
// and a commit that is no hand-in, name none.
#[test]
fn a_hand_in_s_done_line_names_the_commit_its_base_stood_at_and_no_list() {
    let w = world("done-base-at", "T01");
    let kept = |handed: Option<&str>| {
        assert_eq!(w.found("T01", "s").ok().unwrap().kept(SHA, handed).code, 0);
        let line = w.last("done");
        w.log("take", "9001 T01", &json!({}));
        line
    };
    assert!(kept(Some("staged")).get("base_at").is_none());
    w.says.borrow_mut().base_at = Some(OLD.to_owned());
    let line = kept(Some("staged"));
    assert_eq!(line["base_at"], json!(OLD));
    assert!(line.get("built_on").is_none());
    assert!(kept(None).get("base_at").is_none());
}

// The same command finishes a fix-up's merge owed in its tree, its `done` line written already; with none owed the tree is refused as
// handed in.
#[test]
fn a_tree_whose_fix_up_s_merge_is_owed_is_found_again_past_its_done_line() {
    let w = world("done-found-owed", "T01");
    let handed = json!({"commit": "abc", "handed_in": true});
    w.log("done", "9001 T01", &handed);
    let no = w.found("T01", "x").err().unwrap().stderr;
    assert!(no.contains("was handed in from"), "{no}");
    w.says.borrow_mut().owed = true;
    assert_eq!(w.found("T01", "x").ok().unwrap().tree(), w.b1);
}

// Work that cannot be kept is not turned back, the reason said; kept, the tree's release is the reply.
#[test]
fn a_tree_whose_work_cannot_be_kept_is_not_turned_back() {
    let w = world("done-found-back", "T01");
    let f = w.found("T01", "x").ok().unwrap();
    let code = ["rust/new.rs".to_owned()];
    assert_eq!(f.turned_back(HEAD, &code).unwrap().stdout, FREED);
    w.says.borrow_mut().back = Some("not kept".to_owned());
    assert_eq!(f.turned_back(HEAD, &code).err().unwrap(), "not kept");
}

// A waiting task's tree is freed with its work kept, or stays held where the work cannot be kept.
#[test]
fn a_waiting_task_s_tree_is_freed_with_its_work_kept() {
    let w = world("done-found-waits", "T01");
    let f = w.found("T01", "x").ok().unwrap();
    let (kept, freed) = f.freed_to_wait(HEAD).unwrap();
    assert_eq!(
        (kept.as_str(), freed.stdout.as_str()),
        ("its work kept", FREED)
    );
    assert_eq!(w.acts(), [format!("wait 9001 T01 {HEAD}")]);
    w.says.borrow_mut().back = Some("not kept".to_owned());
    assert_eq!(f.freed_to_wait(HEAD).err().unwrap(), "not kept");
}

// Catches a hand-in whose trailer is not the model its caller handed in, or that reads one from the process where none was.
#[test]
fn the_commit_names_the_model_the_caller_hands_in() {
    let w = world("done-model", "T01");
    let args = ["T01".to_owned(), "9001".to_owned()];
    let trailed = |model: &str| {
        let words = Words {
            msg: "m",
            guard: "",
            model,
        };
        let f = super::super::found::found_by(&args, &w.b1, words, w.doors());
        f.ok().unwrap().message()
    };
    let by = |name: &str| format!("m\n\nCo-Authored-By: {name} <noreply@anthropic.com>\n");
    assert_eq!(trailed("claude-opus-5-5"), by("Claude Opus 5.5"));
    assert_eq!(trailed(""), by("Claude"));
}

// Catches a light builder with nothing to hand in sent to a release alone, which records no turn-back, so its task goes to a light tree
// again; and a Rust builder told the light builder's step.
#[test]
fn a_light_tree_with_nothing_to_commit_is_told_the_step_that_turns_its_task_back() {
    let tasks = ["T01".to_owned()];
    let ask = Ask {
        tasks: &tasks,
        feature: "9001",
        subject: "m",
        body: "",
        guard: "",
    };
    let said = |tree: &str| uncommitted(Path::new(tree), &ask);
    let step = "`RUNNER: a Rust builder takes it` under FOR THE SESSION";
    let release = "make builder-tree-release T=T01 F=9001 frees the tree\n";
    let (light, rust) = (said("/x/.worktrees/light1"), said("/x/.worktrees/b1"));
    assert!(light.contains(step) && light.ends_with(release), "{light}");
    assert!(
        !rust.contains("RUNNER") && rust.ends_with(release),
        "{rust}"
    );
}
