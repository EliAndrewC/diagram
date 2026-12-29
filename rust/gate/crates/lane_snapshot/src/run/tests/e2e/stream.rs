// The one stream test on real git. No description stands in for what it shows: a gate beside the review read as it runs and its
// fix-up's ref kept while it does, the lint head start made in a side worktree, held, then taken by git at the ref, an attempt its
// runner left adopted under the lane's tree's lock, and a late reply's two commits made one on the batch as carried. Two batches of
// one world. What the lane decides beside a running gate is tested on numbers and lines held in memory, under
// `rust/gate/crates/lane_batch/src/run/`:
// `stream/step/tests.rs`, `stream/tests.rs`, `fixup/head/step/tests.rs`, `fixup/late/tests.rs`, `orphan/tests.rs`,
// `fixup/unbriefed/tests.rs` and `fixup/tests/wake.rs`.

use super::super::super::fixup::{self, head, late};
use super::super::super::stream::{KNOB, WAKE_KNOB};
use super::*;

const NAME: &str = "refs/karo/batch/lane-1";
const NEXT: &str = "refs/karo/batch/lane-2";

// A crate of the tooling's (`fixup::head::WHOLE`).
const TOOL: &str = "rust/gate/crates/x";

// The gate's stand-in: where the common directory holds `stream-red` and the tree no `fixed.txt` (the file the fix-up adds), the
// red's Phase line written to the feature's event log as a check writes its own, then the gate goes on "running" - up to 10 s -
// until the lane's log holds batch `lane.jsonl`'s `fixup` line of this run (`seen` says whether it did, `early` or `late`); then,
// where `stream-out` stands, that printed as the gate's output and the gate running on until an `appended` wake; red. It asks git
// nothing, so that it runs as a child over a git in memory too.
fn paced_gate(common: &std::path::Path) -> String {
    let until = |what: &str| {
        format!("i=0; while [ $$i -lt 100 ] && ! tail -n +$$n \"$$c/karo-lane/lane.jsonl\" | grep -q '{what}'; do sleep 0.1; i=$$((i+1)); done; ")
    };
    [
        &format!("\t@c={}; ", common.display()),
        "if [ -f \"$$c/stream-red\" ] && [ ! -f fixed.txt ]; then n=$$(wc -l < \"$$c/karo-lane/lane.jsonl\"); ",
        "mkdir -p \"$$c/karo-events\"; now=$$(date -u +%Y-%m-%dT%H:%M:%S.%N | cut -c1-23)Z; ",
        "sed \"s|@TREE@|$$(pwd)|; s|@T@|$$now|g\" \"$$c/stream-red\" >> \"$$c/karo-events/$$SPECIFY_FEATURE.jsonl\"; ",
        &until("\"event\":\"fixup\""),
        "if [ $$i -lt 100 ]; then echo early; else echo late; fi > \"$$c/seen\"; ",
        "if [ -f \"$$c/stream-out\" ]; then cat \"$$c/stream-out\"; ",
        &until("\"appended\""),
        "fi; exit 1; fi\n",
    ]
    .concat()
}

// A red Phase line of `step` over the crate `lib` (`@T@` and `@TREE@` the stand-in's).
fn phase(step: &str) -> String {
    phase_of("lib", step)
}

// A red Phase line of `step` over the crate `dir`.
fn phase_of(dir: &str, step: &str) -> String {
    format!(
        "{{\"ev\":\"Phase\",\"src\":\"rust\",\"step\":\"{step}\",\"t0\":\"@T@\",\"t1\":\"@T@\",\"code\":101,\"clone\":\"@TREE@\",\"crates\":[\"{dir}\"]}}\n"
    )
}

// The lane's environment: the gate read every 0.1 s, each appended red's wake said at once (its hold at 0).
fn fast(key: &str) -> Option<String> {
    match key {
        KNOB => Some("0.1".to_owned()),
        WAKE_KNOB => Some("0".to_owned()),
        _ => None,
    }
}

fn seen(w: &World) -> String {
    let said = std::fs::read_to_string(w.common.join("seen"));
    said.unwrap().trim().to_owned()
}

// The reviewer's `reply` recorded for batch `id`, as `make tier-review DO=record` records it.
fn record(w: &World, id: &str, reply: &str) {
    let file = w.dir.path().join(format!("reply-{id}.md"));
    std::fs::write(&file, reply).unwrap();
    let said = karo_gate_lane_dispatch::review::cli(
        &["record", id, &file.to_string_lossy()],
        &w.common,
        &w.clone,
        "2026-12-01T03:00:00Z",
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
}

// The fix-up builder's one commit on batch `id`'s ref, adding `file`: its sha.
fn fix_up_in(w: &World, id: &str, file: &str) -> String {
    let name = format!("{}{id}", fixup::REF);
    let tree = w.dir.path().join(format!("fix-{id}-{file}"));
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, &name]);
    put(&tree, file, "fixed\n");
    git(&tree, &["add", "-A"]);
    git(
        &tree,
        &[
            "commit",
            "-qm",
            "the fix-up\n\nDecisions:\n- the lint mended",
        ],
    );
    let sha = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", &name, &sha]);
    sha
}

// A process whose command line a gate lock reads as a live `make done` (`karo_gate_tree::lock`'s `running_gate`): `/bin/sh` run as
// `<dir>/make -c <holder> done <lock> <log>` - killed and waited for when dropped, so a red test leaves none. The stand-in names
// itself in `lock` once it runs as that make, and lives until the lane's log `log` holds a `gate-wait` line (the runner read it
// live), or 60 s. A fixed few seconds would not do: under load the runner can reach `bring::gate_left` after they
// are over, find the holder gone and wait for nothing.
struct Gate(std::process::Child);

impl Drop for Gate {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn fake_gate(w: &World, lock: &std::path::Path) -> Gate {
    let make = w.dir.path().join("bin").join("make");
    std::fs::create_dir_all(make.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink("/bin/sh", &make).unwrap();
    let holder = r#"echo "{\"pid\": $$, \"t\": 0}" > "$1.tmp" && mv "$1.tmp" "$1"; i=0; while ! grep -q '"event":"gate-wait"' "$2" 2>/dev/null && [ $i -lt 600 ]; do sleep 0.1; i=$((i+1)); done"#;
    let gate = std::process::Command::new(&make)
        .args(["-c", holder, "done"])
        .arg(lock)
        .arg(log::path(&w.common))
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(Gate)
        .unwrap();
    let pid = u64::from(gate.0.id());
    let read = || {
        std::fs::read_to_string(lock)
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .is_some_and(|v| v["pid"] == pid)
    };
    assert!(
        karo_gate_lane_base::locks::within(60.0, read),
        "the stand-in gate never named itself in {}",
        lock.display()
    );
    gate
}

// A pid no process holds: a `true` run and waited for.
fn dead_pid() -> u32 {
    let mut child = std::process::Command::new("true").spawn().unwrap();
    child.wait().unwrap();
    child.id()
}

// The world at the knob `lane-dispatch` `runner`, its `make done` the paced gate and its `make lint-fix` a line appended to the
// crate's `a.txt`; a brief's stand-in and a `claude` that only echoes, as the lane's environment.
fn reviewed_world() -> (World, impl Fn(&str) -> Option<String>) {
    let w = world("lane-stream-e2e");
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let rules = format!(
        "{makefile}done:\n{}lint-fix:\n\t@printf 'linted\\n' >> $(CRATE)/a.txt\n",
        paced_gate(&w.common)
    );
    put(&w.clone, "Makefile", &rules);
    git(&w.clone, &["commit", "-qam", "the paced gate"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.reviewed();
    let by = karo_lane::tiers::By {
        why: "491 T07's test",
        who: "test",
        utc: "2026-12-03T12:00:00Z",
    };
    karo_lane::tiers::set(&w.clone, karo_lane::tiers::LANE_DISPATCH, "runner", by).unwrap();
    let pool = w.dir.path().join("pool-t1");
    std::fs::create_dir_all(&pool).unwrap();
    let program = |name: &str, script: &str| {
        let at = w.dir.path().join(name);
        karo_gate_core::write_executable(&at, script);
        at.to_string_lossy().into_owned()
    };
    let block = format!(
        "#!/bin/sh\necho 'BUILDER-BRIEF 461 T01 KIND=fixup JOBS=1 TREE={}'\n",
        pool.display()
    );
    let shell = program("shell", &block);
    let claude = program("claude", "#!/bin/sh\necho started\n");
    let env = move |k: &str| match k {
        karo_gate_lane_dispatch::dispatch::builder::SHELL => Some(shell.clone()),
        karo_gate_lane_dispatch::dispatch::PROGRAM => Some(claude.clone()),
        _ => fast(k),
    };
    (w, env)
}

// The lane's log cut before its last line, that gate's `beside` line, as a runner `by` killed mid-gate leaves it: the line cut.
fn killed_mid_gate(w: &World, by: u32) -> Value {
    let mut lines = w.lane();
    let beside = lines.pop().unwrap();
    assert_eq!(beside["event"], "beside");
    let start = json!({"utc": "2026-12-16T14:16:00Z", "event": "start", "pid": by, "why": "make lane-start"});
    lines.insert(0, start);
    let kept: String = lines.iter().map(|x| x.to_string() + "\n").collect();
    std::fs::write(log::path(&w.common), kept).unwrap();
    beside
}

// The first batch: its tooling lint owed while the gate beside the review runs, its head start held, the gate's end adopted from a
// killed runner, and the head start the fix-up's one commit once the reply is clear.
fn held_adopted_and_taken(w: &World, l: &Lane) {
    std::fs::write(w.common.join("stream-red"), phase_of(TOOL, "lint")).unwrap();
    let one = w.on_develop("T01", &format!("{TOOL}/a.txt"), "a\n");
    assert_eq!(step(l), Ok(true));
    assert_eq!(seen(w), "early");
    assert_eq!(
        w.events(),
        ["batch", "owed", "move", "fixup", "linted", "owed", "beside"]
    );
    // the gate's own lines, after the review's dispatch
    let lines = w.lane()[1..].to_vec();
    let base = git(&w.clone, &["rev-parse", NAME]);
    assert_eq!(
        (&lines[2]["base"], &lines[2]["early"]),
        (&json!(base), &json!(true))
    );
    assert_eq!(
        (&lines[3]["held"], &lines[4]["deferred"]),
        (&json!(true), &json!(true))
    );
    assert!(["attempt", "t0"].iter().all(|k| lines[2][k] == lines[5][k]));
    let sha = lines[3]["commit"].as_str().unwrap();
    assert_eq!(git(&w.clone, &["rev-parse", &format!("{sha}^")]), base);
    assert_eq!(
        git(&w.clone, &["show", &format!("{sha}:{TOOL}/a.txt")]),
        "a\nlinted"
    );
    assert!(!w.land().with_file_name(head::SIDE).exists());
    // its runner killed mid-gate, that gate still holding the tree: the next runner's resume leaves it until it ends
    let by = dead_pid();
    let cut = killed_mid_gate(w, by);
    let attempt = cut["attempt"].as_str().unwrap();
    let whole = std::fs::read_to_string(attempt).unwrap();
    std::fs::write(attempt, "the gate's first lines\n").unwrap();
    let dir = git(&w.land(), &["rev-parse", "--absolute-git-dir"]);
    let gate = fake_gate(w, &std::path::Path::new(&dir).join("gate.lock"));
    let b = open(w);
    let before = w.lane().len();
    assert_eq!(resume(l, &b, &b.changes), Ok(()));
    assert_eq!(w.lane().len(), before);
    drop(gate);
    std::fs::write(attempt, whole).unwrap();
    assert_eq!(resume(l, &b, &b.changes), Ok(()));
    let end = w.lane().pop().unwrap();
    assert_eq!((&end["adopted"], &end["done"]), (&json!(by), &json!(2)));
    assert_eq!(end["head"], cut["head"]);
    // the reply not in: still held, no builder; clear, the head start taken and landed
    assert_eq!(step(l), Ok(false));
    assert_eq!(git(&w.clone, &["rev-parse", NAME]), base);
    std::fs::remove_file(w.common.join("stream-red")).unwrap();
    record(w, "lane-1", "read it.\nVERDICT: CLEAR\n");
    assert_eq!(step(l), Ok(true));
    let lines = w.lane();
    assert!(lines
        .iter()
        .any(|x| x["event"] == "linted" && x["fixup"] == NAME && x["commit"] == sha));
    assert!(
        lines
            .iter()
            .all(|x| x["move"] != "dispatch" || x["repair"].is_null()),
        "{lines:?}"
    );
    assert!(lines
        .iter()
        .any(|x| x["event"] == "landed" && x["landed"] == json!([one])));
    assert_eq!(w.origin_holds(&format!("{TOOL}/a.txt")), "a\nlinted");
}

// The second: a lint outside the tooling starts the runner's builder at the early red and a coverage red joins it while the gate
// runs; its commit arrives before a red reply, which owes it again, and the two commits are taken as one.
fn joined_owed_again_and_made_one(w: &World, l: &Lane) {
    std::fs::write(w.common.join("stream-red"), phase("lint")).unwrap();
    std::fs::write(
        w.common.join("stream-out"),
        "lib/a.txt - lines no test reaches: 3\n",
    )
    .unwrap();
    let two = w.on_develop("T02", "lib/a.txt", "a\n");
    let from = w.lane().len();
    assert_eq!(step(l), Ok(true));
    // each dispatch's `move` left out: whether the later red's wake starts the stand-in builder again hangs on when it ended
    // (`fixup/tests/wake.rs`)
    let mut lines = w.lane()[from..].to_vec();
    assert!(lines
        .iter()
        .any(|x| x["move"] == "dispatch" && x["repair"] == "r2"));
    lines.retain(|x| x["event"] != "move");
    let events: Vec<&Value> = lines.iter().map(|x| &x["event"]).collect();
    assert_eq!(
        events,
        ["batch", "owed", "fixup", "linted", "owed", "owed", "beside"]
    );
    assert!(lines[3].get("held").is_none());
    let said = lines[4]["line"].as_str().unwrap();
    assert!(said.contains("git cherry-pick -n"), "{said}");
    assert_eq!(lines[5]["appended"], json!(["lib/a.txt cover-run"]));
    let base = lines[2]["base"].as_str().unwrap().to_owned();
    let first = fix_up_in(w, "lane-2", "fixed.txt");
    assert_eq!(step(l), Ok(false));
    let finding = format!(
        "FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n",
        &two[..10]
    );
    record(w, "lane-2", &finding);
    // the log unread once `settle` has written to it: the resume stops, no attempt run
    let b = open(w);
    let from = w.lane().len();
    let file = log::path(&w.common);
    let mut bytes = std::fs::read(&file).unwrap();
    bytes.extend_from_slice(b"\xff\n");
    std::fs::write(&file, bytes).unwrap();
    assert_eq!(resume(l, &b, &b.changes), Ok(()));
    let mut bytes = std::fs::read(&file).unwrap();
    bytes.retain(|&c| c != 0xff);
    std::fs::write(&file, bytes).unwrap();
    assert_eq!(w.events()[from..], ["fixup", "owed"]);
    let again = &w.lane()[from];
    assert_eq!(
        (&again["base"], &again[late::AGAIN]),
        (&json!(first), &json!(base))
    );
    // the second commit on the first: one commit on the batch as carried, its check asked of both
    fix_up_in(w, "lane-2", "found.txt");
    assert_eq!(step(l), Ok(true));
    let lines = w.lane();
    let own = |x: &&Value| x["event"] == "owed" && x["fixup"].is_string();
    let check = lines.iter().rev().find(own).unwrap();
    let one = check["fixup"].as_str().unwrap();
    assert_eq!(git(&w.clone, &["rev-parse", &format!("{one}^")]), base);
    assert_eq!(git(&w.clone, &["rev-parse", NEXT]), one);
    let files = git(&w.clone, &["ls-tree", "--name-only", one]);
    assert!(
        files.contains("fixed.txt") && files.contains("found.txt"),
        "{files}"
    );
}

#[test]
fn a_gate_read_as_it_runs_owes_its_fix_up_holds_its_head_start_and_makes_a_late_reply_s_two_commits_one(
) {
    let (w, env) = reviewed_world();
    let l = Lane {
        env: &env,
        ..lane_of(&w)
    };
    held_adopted_and_taken(&w, &l);
    assert!(git(&w.clone, &["for-each-ref", fixup::REF]).is_empty());
    joined_owed_again_and_made_one(&w, &l);
}
