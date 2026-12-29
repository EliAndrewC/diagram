// The runner's fix-up builder: nothing briefed or started at the knob's default; at `runner` the brief's command run, its
// marker's tree taken and the builder started there with the batch's marker on the prompt pinned here; the wakes held to the
// gate's end; and a builder that ended with nothing handed in written again unmoved, once. No real `claude` is ever started.

use std::path::{Path, PathBuf};

use karo_lane::tiers::{set, By, LANE_DISPATCH};
use karo_os::tempdir::TempDir;
use serde_json::json;

use super::{
    appended, brief, command, defer, deferred, descendants, ended_for, mend, owe, prompt, ride,
    send, stop, stranded, wake, Appended, CLAIMED, DEFERRED, FIELD, SHELL,
};
use crate::dispatch::stand::{self, git, Stand};
use crate::dispatch::PROGRAM;
use crate::log;

const BY: By = By {
    why: "the trial of 468 T87",
    who: "test",
    utc: "2026-12-03T12:00:00Z",
};

// A described repository at a scratch directory, one commit made: the stand, its common directory and that commit.
fn repo(tag: &str) -> (Stand, PathBuf, String) {
    let (t, common) = stand::repo(tag);
    let base = git(t.path(), &["rev-parse", "HEAD"]);
    (t, common, base)
}

// The brief's command a test runs in `make builder-brief`'s place: a block whose marker names `tree`.
fn block_of(tree: &Path) -> String {
    format!(
        "printf 'BUILDER-BRIEF 468 T5 KIND=fixup JOBS=1 TREE={}\\nSTOP POINT (fixup): x\\n'",
        tree.display()
    )
}

#[test]
fn the_command_is_a_headless_builder_agent_and_the_prompt_the_block_then_the_task() {
    // on the builder's defined agent, which omits the root CLAUDE.md
    assert_eq!(
        command("claude"),
        [
            "claude",
            "-p",
            "--agent",
            "builder",
            "--permission-mode",
            "bypassPermissions"
        ]
    );
    let p = prompt(
        "BUILDER-BRIEF 468 T5 KIND=fixup JOBS=1 TREE=/t\nSTOP POINT x\n\n",
        ("lane-9", "r7"),
        &[
            "lane: batch lane-9 red".to_owned(),
            "a minor finding".to_owned(),
        ],
    );
    assert_eq!(p, "BUILDER-BRIEF 468 T5 KIND=fixup JOBS=1 TREE=/t\nSTOP POINT x\nTHE TASK: batch lane-9's one fix-up, repair r7, started headless by the lane's runner (468 T87): no session reads your final message - your report file is the record, and an end with nothing handed in wakes the coordinator. Mend:\n- lane: batch lane-9 red\n- a minor finding\n");
}

#[test]
fn the_brief_gives_its_block_and_tree_and_none_where_refused_or_unmarked() {
    let (t, common, _) = repo("t87-brief");
    let tree = t.path().join("pool-t5");
    let none = |_: &str| None;
    let (block, at) = brief(&common, &none, &block_of(&tree), "lane-9").unwrap();
    assert!(block.starts_with("BUILDER-BRIEF 468 T5") && block.contains("STOP POINT"));
    assert_eq!(at, tree);
    // the shell named by the environment
    let sh = |k: &str| (k == SHELL).then(|| "sh".to_owned());
    assert_eq!(
        brief(&common, &sh, &block_of(&tree), "lane-9").unwrap().1,
        tree
    );
    // a refusal, though it prints a marker; no marker; a shell that cannot start
    let refused = format!("{}; exit 2", block_of(&tree));
    assert_eq!(brief(&common, &none, &refused, "lane-9"), None);
    assert_eq!(
        brief(&common, &none, "echo builder-brief: refused", "lane-9"),
        None
    );
    let gone = |k: &str| (k == SHELL).then(|| "/no/such/shell".to_owned());
    assert_eq!(brief(&common, &gone, &block_of(&tree), "lane-9"), None);
    // the brief runs with the runner's marker, so make builder-brief reads it as the runner's own
    let marked = format!(
        "[ \"$KARO_LANE_AGENT\" = lane-9 ] || exit 2; {}",
        block_of(&tree)
    );
    assert_eq!(brief(&common, &none, &marked, "lane-9").unwrap().1, tree);
    assert_eq!(brief(&common, &none, &marked, "lane-8"), None);
}

#[test]
fn nothing_is_briefed_at_the_knob_s_default_and_the_builder_starts_in_its_tree_at_runner() {
    let (t, common, _) = repo("t87-send");
    let tree = t.path().join("pool-t5");
    std::fs::create_dir_all(&tree).unwrap();
    let stub = t.path().join("stub");
    stand::script(
        &stub,
        "#!/bin/sh\necho \"started $KARO_LANE_AGENT in $PWD: $(cat)\"\nexec sleep 30\n",
    );
    let program = stub.to_string_lossy().into_owned();
    let env = |k: &str| (k == PROGRAM).then(|| program.clone());
    let marker = t.path().join("briefed");
    // the brief's command leaves a mark, so its run at the default is seen not to happen
    let cmd = format!("touch {}; {}", marker.display(), block_of(&tree));
    let line = "lane: batch lane-9 red - brief it: make builder-brief ...";
    assert_eq!(send(&common, &env, ("lane-9", "r7"), &cmd, &[]), Err(None));
    assert_eq!(owe(&common, &env, ("lane-9", "r7"), &cmd, line), Ok(None));
    assert!(!marker.exists());
    // the default's line is the session's: unmoved, its repair named, no move logged
    let lines = log::read(&common).to_vec();
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["line"], line);
    assert_eq!(lines[0]["repair"], "r7");
    assert!(lines[0].get("moved").is_none());
    assert_eq!(stand::unread(&common), [line]);
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let built = owe(&common, &env, ("lane-9", "r7"), &cmd, line)
        .unwrap()
        .unwrap();
    assert!(marker.exists());
    assert_eq!(built.tree, tree);
    let lines = log::read(&common).to_vec();
    let owed = &lines[lines.len() - 2];
    assert_eq!(owed["moved"], true);
    assert_eq!(owed["pid"], built.sent.pid);
    assert_eq!(owed[FIELD], tree.to_string_lossy().as_ref());
    let mv = &lines[lines.len() - 1];
    assert_eq!(mv["move"], "dispatch");
    assert_eq!(mv["repair"], "r7");
    assert_eq!(mv[FIELD], tree.to_string_lossy().as_ref());
    // the moved line wakes nothing, and the builder runs in its pool tree with the batch's marker on the pinned prompt
    assert!(stand::unread(&common).is_empty());
    let want = format!("started lane-9 in {}: BUILDER-BRIEF 468 T5", tree.display());
    assert!(std::fs::read_to_string(&built.sent.log).is_ok_and(|t| t.contains(&want)));
    stand::end(built.sent.pid);
    assert!(ended_for(&log::read(&common).to_vec(), "lane-9", "r7"));
    assert!(!ended_for(&log::read(&common).to_vec(), "lane-9", "r8"));
    // a refused brief: the line unmoved, the session's, and the repair no longer held
    let refused = owe(&common, &env, ("lane-9", "r8"), "exit 1", "lane: r8").unwrap();
    assert_eq!(refused, None);
    assert_eq!(stand::unread(&common), ["lane: r8"]);
    assert!(!deferred(&common, ("lane-9", "r8")));
    // a start that fails once the brief claimed its tree: the line unmoved, naming that tree and why; r7's builder is gone first,
    // so that no live builder works the tree
    let proc = &crate::dispatch::proc();
    let pid = u64::from(built.sent.pid);
    assert!(!karo_lane_facts::agent::lives(proc, pid, "lane-9"));
    let gone = |k: &str| (k == PROGRAM).then(|| "/no/such/claude".to_owned());
    let failed = owe(&common, &gone, ("lane-9", "r9"), &cmd, "lane: r9").unwrap();
    assert_eq!(failed, None);
    let head = format!(
        "lane: r9 - the runner's brief claimed the pool tree {} but its builder did not start (/no/such/claude could not start: ",
        tree.display()
    );
    let said = stand::unread(&common);
    assert_eq!(said.len(), 1);
    assert!(said[0].starts_with(&head), "{said:?}");
    let tail = said[0].ends_with("): that tree is held for this fix-up");
    assert!(tail, "{said:?}");
    let last = log::read(&common).to_vec().pop().unwrap();
    assert_eq!(last[CLAIMED], tree.to_string_lossy().as_ref());
    assert!(last.get("moved").is_none() && last.get(FIELD).is_none());
    assert!(!deferred(&common, ("lane-9", "r9")));
}

#[test]
fn a_wake_is_held_for_the_gate_s_end_only_at_runner_and_before_the_builder_starts() {
    let (t, common, _) = repo("t87-defer");
    assert!(!deferred(&common, ("lane-9", "r7")));
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    assert!(deferred(&common, ("lane-9", "r7")));
    let mut fields = json!({"batch": "lane-9", "line": "x"});
    defer(&mut fields);
    assert_eq!(fields["moved"], true);
    assert_eq!(fields[DEFERRED], true);
    let mut not_object = json!("x");
    defer(&mut not_object);
    assert_eq!(not_object, "x");
    log::append(
        &common,
        "2026-12-03T10:00:00Z",
        "owed",
        &json!({"batch": "lane-9", "repair": "r7", "line": "y", FIELD: "/t"}),
    )
    .unwrap();
    assert!(!deferred(&common, ("lane-9", "r7")));
}

// A deferred line keeps its repair held; any line not deferred - the gate's end written, whatever its outcome - frees it.
#[test]
fn only_a_line_not_deferred_ends_the_hold() {
    let (t, common, _) = repo("t87-ended");
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let mut held = json!({"batch": "lane-9", "repair": "r7", "line": "early"});
    defer(&mut held);
    log::append(&common, "2026-12-03T10:00:00Z", "owed", &held).unwrap();
    assert!(deferred(&common, ("lane-9", "r7")));
    let unmoved = json!({"batch": "lane-9", "repair": "r7", "line": "the gate ended"});
    log::append(&common, "2026-12-03T10:05:00Z", "owed", &unmoved).unwrap();
    assert!(!deferred(&common, ("lane-9", "r7")));
    assert!(ended_for(&log::read(&common).to_vec(), "lane-9", "r7"));
    assert!(!ended_for(&log::read(&common).to_vec(), "lane-8", "r7"));
}

#[test]
fn a_builder_that_ended_with_nothing_handed_in_is_written_again_unmoved_once() {
    let (t, common, base) = repo("t87-wake");
    let proc = t.path().join("proc");
    let at = |utc: &str, event: &str, fields: serde_json::Value| {
        log::append(&common, utc, event, &fields).unwrap();
    };
    at(
        "2026-12-03T10:00:00Z",
        "batch",
        json!({"batch": "lane-9", "changes": ["a"]}),
    );
    // awaiting its fix-up, but no builder line yet: nothing stranded
    at(
        "2026-12-03T10:01:00Z",
        "fixup",
        json!({"batch": "lane-9", "n": 1, "repair": "r7", "base": base, "ref": "refs/karo/batch/lane-9"}),
    );
    assert!(stranded(&common, &proc).is_empty());
    at(
        "2026-12-03T10:02:00Z",
        "owed",
        json!({"batch": "lane-9", "line": "lane: batch lane-9 red - brief it", "repair": "r7", "moved": true, "pid": 4242, "agent_log": "/a/lane-9.log", FIELD: "/pool/t5"}),
    );
    // the ref not yet made reads as nothing arrived
    assert_eq!(stranded(&common, &proc).len(), 1);
    // the fix-up ceiling's line of its builder at work owes nothing, so the builder's own line is still found behind it
    at(
        "2026-12-03T10:20:00Z",
        "owed",
        json!({"batch": "lane-9", "why": "fixup-at-work", "line": "at work", "info": true}),
    );
    let found = stranded(&common, &proc);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["repair"], "r7");
    // a commit at the ref: the builder handed in, nothing to wake
    git(t.path(), &["commit", "-q", "--allow-empty", "-m", "fix"]);
    git(t.path(), &["update-ref", "refs/karo/batch/lane-9", "HEAD"]);
    assert!(stranded(&common, &proc).is_empty());
    git(t.path(), &["update-ref", "refs/karo/batch/lane-9", &base]);
    let made = wake(&common, "2026-12-03T10:30:00Z", &proc);
    assert_eq!(made.len(), 1);
    assert_eq!(made[0]["move"], "woke");
    assert_eq!(made[0][FIELD], "/pool/t5");
    let lines = stand::unread(&common);
    // the at-work line is shown, ahead of the wake
    assert_eq!(lines, ["at work", "lane: the runner's fix-up builder ended with nothing handed in (its output: /a/lane-9.log, its stderr /a/lane-9.log.err; its tree /pool/t5 still held) - lane: batch lane-9 red - brief it"]);
    let again = log::read(&common).to_vec();
    let owed = again.iter().rev().find(|l| l["event"] == "owed").unwrap();
    assert_eq!(owed["repair"], "r7");
    assert!(owed.get("moved").is_none() && owed.get(FIELD).is_none());
    assert!(wake(&common, "2026-12-03T10:31:00Z", &proc).is_empty());
}

#[test]
fn a_batch_with_no_fixup_line_has_nothing_arrived_read_as_false() {
    let (_t, common, _) = repo("t87-none");
    assert!(!super::nothing_arrived(&common, &[], "lane-9"));
}

// An appended red's line rides the runner's builder's own only where the repair's last `owed` line is that builder's (moved, its
// tree); it then is the line [`stranded`] finds once the builder ends with nothing handed in.
#[test]
fn an_appended_red_rides_the_started_builder_s_line_and_wakes_at_its_end() {
    let (t, common, base) = repo("t92-ride");
    let proc = t.path().join("proc");
    let at = |utc: &str, event: &str, fields: serde_json::Value| {
        log::append(&common, utc, event, &fields).unwrap();
    };
    let mut fields = json!({"batch": "lane-9", "repair": "r7", "line": "appended"});
    // nothing owed yet, or a line no builder of the runner's took: no ride
    assert!(!ride(&common, ("lane-9", "r7"), &mut fields));
    at(
        "2026-12-03T10:00:00Z",
        "batch",
        json!({"batch": "lane-9", "changes": ["a"]}),
    );
    at(
        "2026-12-03T10:01:00Z",
        "fixup",
        json!({"batch": "lane-9", "n": 1, "repair": "r7", "base": base, "ref": "refs/karo/batch/lane-9"}),
    );
    at(
        "2026-12-03T10:02:00Z",
        "owed",
        json!({"batch": "lane-9", "repair": "r7", "line": "unmoved"}),
    );
    assert!(!ride(&common, ("lane-9", "r7"), &mut fields));
    at(
        "2026-12-03T10:03:00Z",
        "owed",
        json!({"batch": "lane-9", "repair": "r7", "line": "started", "moved": true, "pid": 4242, "agent_log": "/a/l.log", FIELD: "/pool/t5"}),
    );
    // another repair's line, and a value that is no object, take nothing
    assert!(!ride(&common, ("lane-9", "r8"), &mut fields));
    assert!(!ride(&common, ("lane-9", "r7"), &mut json!("x")));
    assert!(ride(&common, ("lane-9", "r7"), &mut fields));
    assert_eq!(
        (
            fields["moved"].clone(),
            fields["pid"].clone(),
            fields[FIELD].clone()
        ),
        (json!(true), json!(4242), json!("/pool/t5"))
    );
    at("2026-12-03T10:04:00Z", "owed", fields.clone());
    let made = wake(&common, "2026-12-03T10:30:00Z", &proc);
    assert_eq!(made.len(), 1);
    let owed = log::read(&common)
        .to_vec()
        .into_iter()
        .rev()
        .find(|l| l["event"] == "owed")
        .unwrap();
    assert!(owed["line"].as_str().unwrap().ends_with("- appended"));
}

// The headless builder's list of what to mend is the owed line, then each review finding the batch has open, with its id, class,
// change and text, since the block's RED line names it by id alone. An answered finding, or another batch's, is not on it.
#[test]
fn the_list_to_mend_is_the_line_then_each_open_review_finding_with_its_text() {
    let (_t, common, _) = repo("t91-mend");
    let line = "lane: batch lane-9 red - brief it: make builder-brief ...";
    assert_eq!(mend(&common, "lane-9", line), [line]);
    let file = karo_gate_reviews::reviews::tier_review::path(&common);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let c = "c".repeat(40);
    let rows = [
        json!({"event": "finding", "id": "f1", "batch": "lane-9", "commit": c, "class": "prose", "text": "the doc says three, the code four"}),
        json!({"event": "finding", "id": "f2", "batch": "lane-9", "commit": c, "class": "edge", "text": "an empty path is read as the root"}),
        json!({"event": "finding", "id": "f3", "batch": "lane-8", "commit": c, "class": "prose", "text": "another batch's"}),
        json!({"event": "reviewed", "batch": "lane-9", "changes": [c], "findings": ["f1", "f2"], "verdict": "FINDINGS"}),
        json!({"event": "reviewed", "batch": "lane-8", "changes": [c], "findings": ["f3"], "verdict": "FINDINGS"}),
        json!({"event": "fixed", "batch": "lane-9", "ids": ["f1"], "open": [], "findings": [], "commit": "d".repeat(40), "checked": true}),
    ];
    let text = rows.each_ref().map(ToString::to_string).join("\n") + "\n";
    std::fs::write(&file, text).unwrap();
    assert_eq!(
        mend(&common, "lane-9", line),
        [
            line.to_owned(),
            "review f2 (edge, on cccccccccc): an empty path is read as the root".to_owned()
        ]
    );
}

// A process `pid` of a scratch `/proc`: its parent `parent`, its environment `env` and its command line `cmd`.
fn fake(proc: &Path, pid: u32, parent: u32, env: &str, cmd: &str) {
    let at = proc.join(pid.to_string());
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("stat"), format!("{pid} (x y) S {parent} {pid} 0")).unwrap();
    std::fs::write(at.join("environ"), env.replace(' ', "\0")).unwrap();
    std::fs::write(at.join("cmdline"), cmd.replace(' ', "\0")).unwrap();
}

// Reds appended after the runner's builder started restart it where it has ended, and leave it at work where it lives. They ride
// its line where the knob is the session's, the batch's ref holds its hand-in or a `builder-done` runs under it; where no builder
// of the runner's owns the line, it is the session's (unowned).
#[test]
fn an_appended_red_restarts_an_ended_builder_leaves_one_at_work_and_never_cuts_its_hand_in() {
    let (t, common, base) = repo("t100-appended");
    let proc = t.path().join("proc");
    let at = |utc: &str, event: &str, fields: serde_json::Value| {
        log::append(&common, utc, event, &fields).unwrap();
    };
    let key = ("lane-9", "r7");
    assert_eq!(appended(&common, &proc, key), Appended::Unowned);
    at(
        "2026-12-03T10:00:00Z",
        "fixup",
        json!({"batch": "lane-9", "n": 1, "repair": "r7", "base": base, "ref": "refs/heads/main"}),
    );
    at(
        "2026-12-03T10:01:00Z",
        "owed",
        json!({"batch": "lane-9", "repair": "r7", "line": "x", "moved": true, "pid": 4242, FIELD: "/pool/t5"}),
    );
    // the knob still the session's
    assert_eq!(appended(&common, &proc, key), Appended::Rides);
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    // the builder ended (no such process): restarted, nothing to stop
    assert_eq!(appended(&common, &proc, key), Appended::Restart);
    // alive, a shell and its make under it, another batch's process beside
    let marker = "KARO_LANE_AGENT=lane-9 HOME=/h";
    // a command line that carries the prompt, whose block names the hand-in, is never read as a hand-in under way
    let asked = prompt(
        "STOP POINT (fix-up)\nHAND IN last: `make builder-done T=r7 F=468`",
        key,
        &[],
    );
    fake(&proc, 4242, 1, marker, &format!("claude -p {asked}"));
    fake(&proc, 5000, 4242, marker, "bash -c make builder-checks");
    fake(&proc, 5001, 5000, marker, "make builder-checks");
    fake(
        &proc,
        6000,
        1,
        "KARO_LANE_AGENT=lane-9",
        "claude -p --agent tier-cycle",
    );
    std::fs::create_dir_all(proc.join("self")).unwrap();
    std::fs::write(proc.join("7000"), "a file, not a process").unwrap();
    // at work, no hand-in under it: never stopped, its hand-in names the reds
    assert_eq!(appended(&common, &proc, key), Appended::AtWork);
    // its hand-in under way: never cut
    fake(&proc, 5001, 5000, marker, "make builder-done T=r7 F=468");
    assert_eq!(appended(&common, &proc, key), Appended::Rides);
    // its hand-in arrived at the batch's ref (the ref moved past the `fixup` line's base)
    git(t.path(), &["commit", "-q", "--allow-empty", "-m", "fix"]);
    fake(&proc, 5001, 5000, marker, "make builder-checks");
    assert_eq!(appended(&common, &proc, key), Appended::Rides);
}

// The processes under a pid, by their parents: a broken `stat` read as no process.
#[test]
fn the_processes_under_a_builder_are_read_by_their_parents() {
    let t = TempDir::new("t100-under");
    let proc = t.path().join("proc");
    fake(&proc, 10, 1, "", "a");
    fake(&proc, 11, 10, "", "b");
    fake(&proc, 12, 11, "", "c");
    fake(&proc, 13, 1, "", "d");
    std::fs::create_dir_all(proc.join("14")).unwrap();
    std::fs::write(proc.join("14").join("stat"), "14 no paren").unwrap();
    let mut under = descendants(&proc, 10);
    under.sort_unstable();
    assert_eq!(under, [11, 12]);
    assert!(descendants(&t.path().join("none"), 10).is_empty());
}

// A trivial finding folded by one batch's fix-up check is in the list to mend of the next fix-up, another batch's, with its text.
// Once that builder has started, the finding is handed to that batch and so in no later batch's list, while the list of a restart
// of that same fix-up still names it.
#[test]
fn a_folded_finding_is_in_the_next_fix_up_s_list_and_handed_to_that_batch_alone() {
    use karo_gate_reviews::reviews::tier_review::{self, fold, Change};
    let (t, common, _) = repo("t152-folded");
    let changes = [Change {
        commit: "48c4a2da2d".to_owned(),
        feature: "468".to_owned(),
        tasks: vec!["T106".to_owned()],
    }];
    let f183 = "`env_of` and its test sit between `within`'s doc comment and `fn within`";
    let review = format!(
        "FINDING 48c4a2da2d | prose | dependent: no | occurred: no | {f183}\nVERDICT: FINDINGS\n"
    );
    tier_review::record(&common, "t", "lane-125", &changes, &review).unwrap();
    fold::fold(&common, "u", "lane-125", "f1").unwrap();
    let line = "lane: batch lane-130 red - brief it: make builder-brief ...";
    let want = format!("folded f1 of lane-125 (prose, a trivial finding folded here in place of a task, 468 T152): {f183} - mend it");
    let listed = mend(&common, "lane-130", line);
    assert_eq!(listed.len(), 2, "{listed:?}");
    assert!(listed[1].starts_with(&want), "{listed:?}");
    // the runner's builder started on it: handed to lane-130
    let tree = t.path().join("pool-t5");
    std::fs::create_dir_all(&tree).unwrap();
    let stub = t.path().join("stub");
    stand::script(&stub, "#!/bin/sh\ncat\nexec sleep 30\n");
    let program = stub.to_string_lossy().into_owned();
    let env = |k: &str| (k == PROGRAM).then(|| program.clone());
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let built = owe(&common, &env, ("lane-130", "r9"), &block_of(&tree), line)
        .unwrap()
        .unwrap();
    assert!(std::fs::read_to_string(&built.sent.log).is_ok_and(|t| t.contains(&want)));
    stand::end(built.sent.pid);
    let log = tier_review::read(&common);
    let handed: Vec<_> = log.iter().filter(|l| l["event"] == "folded-to").collect();
    assert_eq!(handed.len(), 1);
    assert_eq!(handed[0]["to"], "lane-130");
    assert_eq!(mend(&common, "lane-131", line), [line]);
    assert_eq!(mend(&common, "lane-130", line).len(), 2);
}

// Catches a fix-up or a tier's repair started at another effort than the setting's, or its line silent on it.
// Asserts CHECK_AGENT_PINS_ITS_TIER.session_tier_named.
#[test]
fn a_builder_that_mends_a_red_starts_at_the_setting_s_effort() {
    let (t, common, _) = repo("s2879-send");
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let stub = t.path().join("stub");
    stand::script(&stub, "#!/bin/sh\necho \"given $*\"\n");
    let program = stub.to_string_lossy().into_owned();
    let env = |k: &str| (k == PROGRAM).then(|| program.clone());
    let start = |repair: &str| {
        let tree = t.path().join(repair);
        std::fs::create_dir_all(&tree).unwrap();
        let built = send(&common, &env, ("lane-9", repair), &block_of(&tree), &[]).unwrap();
        let said = std::fs::read_to_string(&built.sent.log).unwrap();
        (built.fields(), said)
    };
    // a clone that does not list the setting passes none
    let (line, said) = start("r7");
    assert!(line.get("effort").is_none() && !said.contains("--effort"));
    let knobs = t.path().join(".settings/knobs.json");
    std::fs::create_dir_all(knobs.parent().unwrap()).unwrap();
    std::fs::write(
        &knobs,
        r#"{"builder-effort": {"takes": ["low"], "default": "low", "sets": "x"}}"#,
    )
    .unwrap();
    let (line, said) = start("r8");
    assert_eq!(line["effort"], "low");
    assert!(said.contains(" --effort low"), "{said}");
}

// Asserts AGENT_OMITS_ROOT_CLAUDE_MD.user_file_left_out.
#[test]
fn the_builder_launch_carries_the_prompt_cache_s_flags() {
    // the skills and connectors dropped on every launch; the user CLAUDE.md touched only where it exists
    let (t, common, _) = repo("t109-send");
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let tree = t.path().join("pool-t5");
    std::fs::create_dir_all(&tree).unwrap();
    let stub = t.path().join("stub");
    stand::script(
        &stub,
        "#!/bin/sh\nprintf '%s\\n' \"$@\" END\nexec sleep 30\n",
    );
    let program = stub.to_string_lossy().into_owned();
    let home = t.path().join("home");
    let home_s = home.to_string_lossy().into_owned();
    let env = |k: &str| match k {
        PROGRAM => Some(program.clone()),
        "HOME" => Some(home_s.clone()),
        _ => None,
    };
    let built = send(&common, &env, ("lane-9", "r7"), &block_of(&tree), &[]).unwrap();
    assert!(std::fs::read_to_string(&built.sent.log).is_ok_and(|t| t.lines().any(|l| l == "END")));
    stand::end(built.sent.pid);
    // r7's stub gone before r8 is sent into the same tree, else the launch is refused as a second builder there
    let pid = u64::from(built.sent.pid);
    assert!(!karo_lane_facts::agent::lives(
        &crate::dispatch::proc(),
        pid,
        "lane-9"
    ));
    let argv: Vec<String> = std::fs::read_to_string(&built.sent.log)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    let has = |a: &str| argv.iter().any(|x| x == a);
    let trimmed = has("--disable-slash-commands") && has("--strict-mcp-config");
    assert!(trimmed, "{argv:?}");
    // no user CLAUDE.md under this HOME: nothing to move, so no append and no exclude
    let moved = has("--append-system-prompt-file") || argv.concat().contains("claudeMdExcludes");
    assert!(!moved, "{argv:?}");
    // a user CLAUDE.md under HOME is excluded and not appended, so it never reaches the builder
    let user = home.join(".claude/CLAUDE.md");
    std::fs::create_dir_all(user.parent().unwrap()).unwrap();
    std::fs::write(&user, "x\n").unwrap();
    let built = send(&common, &env, ("lane-9", "r8"), &block_of(&tree), &[]).unwrap();
    assert!(std::fs::read_to_string(&built.sent.log).is_ok_and(|t| t.lines().any(|l| l == "END")));
    stand::end(built.sent.pid);
    let argv: Vec<String> = std::fs::read_to_string(&built.sent.log)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    let has = |a: &str| argv.iter().any(|x| x == a);
    assert!(!has("--append-system-prompt-file"), "{argv:?}");
    let at = argv.iter().position(|x| x == "--settings").unwrap();
    let settings: serde_json::Value = serde_json::from_str(&argv[at + 1]).unwrap();
    assert_eq!(
        settings["claudeMdExcludes"][0],
        user.to_string_lossy().as_ref()
    );
    assert_eq!(settings["permissions"]["deny"][0], "Agent(Explore)");
}

// Catches a builder that opens on agents it never starts, and one refused an agent its work needs.
// Asserts AGENT_SHARED_PROMPT_IN_FILE.builder_listed_its_agents.
#[test]
fn a_builder_is_denied_every_agent_but_those_builders_start() {
    let t = stand::dir("s2556-agents");
    let agents = t.path().join(".claude/agents");
    std::fs::create_dir_all(&agents).unwrap();
    for f in ["pace-look.md", "spec-fidelity.md", "notes.txt"] {
        std::fs::write(agents.join(f), "x\n").unwrap();
    }
    let flags = super::flags(None, t.path());
    let settings: serde_json::Value = serde_json::from_str(flags.last().unwrap()).unwrap();
    let own = [
        "Explore",
        "Plan",
        "claude",
        "pace-look",
        "statusline-setup",
        "web-fetch",
    ];
    let want = own.map(|a| format!("Agent({a})"));
    assert_eq!(settings, serde_json::json!({"permissions": {"deny": want}}));
    // each agent let through is one this repository defines, Claude Code's own, or one that stands in another project's
    let ours = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../.claude/agents");
    let gone: Vec<_> = super::STARTS
        .iter()
        .filter(|a| !ours.join(format!("{a}.md")).is_file())
        .collect();
    let elsewhere = karo_project::testkit::elsewhere("agents");
    let gone: Vec<_> = gone
        .into_iter()
        .filter(|a| !elsewhere.iter().any(|e| e == **a))
        .collect();
    assert_eq!(gone, [&"general-purpose"]);
}

#[test]
fn a_test_s_builder_dispatch_names_its_program_or_briefs_and_starts_none() {
    // no real `claude` started, nor the brief's command run for it
    let (t, common, _) = repo("t158-send");
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let tree = t.path().join("pool-t5");
    std::fs::create_dir_all(&tree).unwrap();
    let marker = t.path().join("briefed");
    let cmd = format!("touch {}; {}", marker.display(), block_of(&tree));
    let none = |_: &str| None;
    assert_eq!(send(&common, &none, ("lane-9", "r7"), &cmd, &[]), Err(None));
    assert!(!marker.exists());
}

// No pid list makes the stop's kill(2) reach init, every process or the runner's own group: the targets are read through the
// guard's `arg`, and nothing is sent.
#[test]
fn a_stop_never_targets_init_every_process_or_its_own_group() {
    let sent = |pids: &[u32]| -> Vec<i32> {
        super::stop_targets(pids)
            .into_iter()
            .filter_map(karo_os::signal::arg)
            .collect()
    };
    assert_eq!(sent(&[1, 4242]), [4242]);
    assert_eq!(sent(&[0, 4242]), [4242]);
    assert_eq!(sent(&[u32::MAX, 4242]), [4242]);
    assert_eq!(sent(&[4242, 1]), [-4242, 4242]);
    assert!(sent(&[]).is_empty());
}

// A fix-up's prompt carries a bounded part of each long item, as the tier's repair carries its line.
#[test]
fn a_long_mend_item_is_carried_cut() {
    let long = "lane: batch lane-9 red ".repeat(20_000);
    let p = prompt(
        "BUILDER-BRIEF x\nSTOP\n\n",
        ("lane-9", "r7"),
        &[long, "a minor finding".to_owned()],
    );
    assert!(p.len() < 8_000, "{}", p.len());
    let cut = "bytes more cut; the whole line is the `owed` line of the lane's log";
    assert!(p.contains(cut), "{p}");
    assert!(p.ends_with("- a minor finding\n"), "{p}");
}

// A wind-down starts no fix-up builder, even at `runner`: the brief is not run, and the line, unmoved, says so. Once the hold is
// lifted the runner's sweep briefs it on its line as it stood, once, and only while its batch is open
// (`lane_batch/src/run/park.rs`, `wound.rs`).
#[test]
fn under_a_wind_down_no_fix_up_builder_is_briefed_and_the_release_s_sweep_briefs_it() {
    let (t, common, _) = repo("t751-owe");
    let tree = t.path().join("pool-t5");
    std::fs::create_dir_all(&tree).unwrap();
    let stub = t.path().join("stub");
    stand::script(&stub, "#!/bin/sh\ncat >/dev/null\nsleep 30\n");
    let program = stub.to_string_lossy().into_owned();
    let env = |k: &str| (k == PROGRAM).then(|| program.clone());
    let marker = t.path().join("briefed");
    let cmd = format!("touch {}; {}", marker.display(), block_of(&tree));
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    log::append(
        &common,
        "t",
        "batch",
        &json!({"batch": "lane-9", "changes": ["fffffff6"]}),
    )
    .unwrap();
    let hold = karo_lane::lane_hold::Hold {
        utc: "2026-12-17T16:14:00Z".to_owned(),
        reason: "the GM's cutover".to_owned(),
        who: "the coordinator".to_owned(),
        wind_down: true,
    };
    karo_lane::lane_hold::write(&common, &hold).unwrap();
    assert_eq!(
        owe(&common, &env, ("lane-9", "r7"), &cmd, "lane: r7"),
        Ok(None)
    );
    // a wound line of a batch long ended is never briefed
    let ended = json!({"batch": "lane-2", "repair": "r1", "line": "lane: r1", super::wound::WOUND: cmd, super::wound::LINE: "lane: r1"});
    log::append(&common, "t", "owed", &ended).unwrap();
    assert!(!marker.exists());
    let lines = log::read(&common);
    let owed = &lines[lines.len() - 2];
    assert_eq!(owed["repair"], "r7");
    assert!(owed.get("moved").is_none());
    assert_eq!(owed["line"], "lane: r7 - no builder started: the lane is wound down by make lane-hold WIND_DOWN=1 (by the coordinator: the GM's cutover); the runner briefs it once make lane-release lifts the hold");
    // under the wind-down the sweep briefs nothing
    assert!(super::wound::rewind(&common, &env).is_empty());
    // the release: briefed on its line as it stood, its builder started, and once only
    karo_lane::lane_hold::remove(&common).unwrap();
    let made = super::wound::rewind(&common, &env);
    assert_eq!(made.len(), 1);
    assert_eq!(
        made[0]["line"],
        "lane: r7 - briefed after the wind-down's release (477 T751)"
    );
    assert_eq!(made[0]["moved"], true);
    assert!(made[0].get(super::wound::WOUND).is_none());
    assert!(marker.exists());
    assert!(super::wound::rewind(&common, &env).is_empty());
    stop(&[u32::try_from(made[0]["pid"].as_u64().unwrap()).unwrap()]);
}

// The builder of a fix-up the runner started reads as running while its process carries the batch's marker.
#[test]
fn a_started_fix_up_s_builder_runs_while_its_process_lives() {
    let (t, common, base) = repo("t486-running");
    let proc = t.path().join("proc");
    let owed = json!({"batch": "lane-9", "line": "lane: batch lane-9 red", "repair": "r7", "moved": true, "pid": 4242, FIELD: "/pool/t5"});
    for (event, fields) in [
        ("batch", json!({"batch": "lane-9", "changes": ["a"]})),
        (
            "fixup",
            json!({"batch": "lane-9", "n": 1, "repair": "r7", "base": base, "ref": "refs/karo/batch/lane-9"}),
        ),
        ("owed", owed),
    ] {
        log::append(&common, "2026-12-03T10:00:00Z", event, &fields).unwrap();
    }
    assert!(!super::running(&common, &proc));
    fake(&proc, 4242, 1, "KARO_LANE_AGENT=lane-9", "claude -p");
    assert!(super::running(&common, &proc));
}

// An account that refuses the start - a key account with no secrets file - briefs nothing, so no tree is taken.
#[test]
fn a_refused_account_briefs_nothing_and_starts_none() {
    let (t, common, _) = repo("t26-send-account");
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    set(t.path(), karo_lane::tiers::BUILDER_ACCOUNT, "eli", BY).unwrap();
    let tree = t.path().join("pool-t5");
    std::fs::create_dir_all(&tree).unwrap();
    let marker = t.path().join("briefed");
    let cmd = format!("touch {}; {}", marker.display(), block_of(&tree));
    let env = |k: &str| (k == PROGRAM).then(|| "/no/such/claude".to_owned());
    assert!(karo_lane::tiers::runner_dispatches(&common));
    let refused = crate::dispatch::account::at_dispatch(&common, &env).unwrap_err();
    assert!(refused.contains("builder-account is eli"), "{refused}");
    assert_eq!(send(&common, &env, ("lane-9", "r7"), &cmd, &[]), Err(None));
    assert!(!marker.exists());
}
