// THE ONE STREAM TEST KEPT END TO END (491 T07, plan D4). No description stands in for what it shows: a gate beside the review read
// as it runs and its fix-up's ref kept while it does, the lint head start made in a side worktree, held, then taken by git at the
// ref, an attempt its runner left adopted under the lane's tree's lock, and a late reply's two commits made one on the batch as
// carried. Two batches of one world.

use super::super::super::fixup::{self, head, late};
use super::*;

const NAME: &str = "refs/l7r/batch/lane-1";
const NEXT: &str = "refs/l7r/batch/lane-2";

// A process whose command line a gate lock reads as a live `make done` (`l7r_gate_tree::lock`'s `running_gate`): `/bin/sh` run as
// `<dir>/make -c <holder> done <lock> <log>` - killed and waited for when dropped, so a red test leaves none. The stand-in names
// ITSELF in `lock` once it runs as that make, and lives until the lane's log `log` holds a `gate-wait` line (the runner read it
// live), or 60 s. WHY (469 T08, 462 T646): it was given `sleep 3` to live and the test wrote its pid in the lock, so under load
// a runner that reached [`super::super::bring::gate_left`] past 3 s found it gone and waited for nothing - the test's one red of
// 16 whole-crate runs at 4 copies beside 8 busy loops (observed 2026-12-01, method: 462 T641's after loop).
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
        l7r_gate_lane_base::locks::within(60.0, read),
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
        paced_gate()
    );
    put(&w.clone, "Makefile", &rules);
    git(&w.clone, &["commit", "-qam", "the paced gate"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.reviewed();
    let by = l7r_lane::tiers::By {
        why: "491 T07's test",
        who: "test",
        utc: "2026-12-03T12:00:00Z",
    };
    l7r_lane::tiers::set(&w.clone, l7r_lane::tiers::LANE_DISPATCH, "runner", by).unwrap();
    let pool = w.dir.path().join("pool-t1");
    std::fs::create_dir_all(&pool).unwrap();
    let program = |name: &str, script: &str| {
        let at = w.dir.path().join(name);
        l7r_gate_core::write_executable(&at, script);
        at.to_string_lossy().into_owned()
    };
    let block = format!(
        "#!/bin/sh\necho 'BUILDER-BRIEF 461 T01 KIND=fixup JOBS=1 TREE={}'\n",
        pool.display()
    );
    let shell = program("shell", &block);
    let claude = program("claude", "#!/bin/sh\necho started\n");
    let env = move |k: &str| match k {
        l7r_gate_lane_dispatch::dispatch::builder::SHELL => Some(shell.clone()),
        l7r_gate_lane_dispatch::dispatch::PROGRAM => Some(claude.clone()),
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
    // the log unread once `settle` has written to it (lane-77's finding f125): the resume stops, no attempt run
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
