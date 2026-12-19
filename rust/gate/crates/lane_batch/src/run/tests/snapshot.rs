// THE DEVELOP-TO-MAIN TIER'S SNAPSHOT BATCH end to end (feature 464 T01; 461 plan D22 steps 1 to 3 and its hold rule): under the
// staged setting `develop`'s tip frozen as one batch, its candidate gated and pushed, main taken into `staging` after; the hand-ins
// made at `origin` landed first as an `origin` batch; a first-pass hold holding out its changes and those built on them (468 T176),
// or ending the batch with one `owed` line a hold where it holds them all, rechecked after `HOLD_RECHECK_S` and filed as one `integrate` entry past `HOLD_WAIT_S`; a red on a
// lone change ejected (464 T02; its other reds in `lane_tier/src/snapshot/red.rs`).

use super::*;
use crate::lines::MODE;

// Batch 461-5 attempt 3's hold row, its held task `@T@`.
const HOLD: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  held by T09 [bugfix] a test that never ends  <- started (make task-start), its edit of f/@T@.txt in this push: land it with make land F=461 T=T09 - and @T@ cannot land beside it (451 T101): @T@ was never started in this clone (make task-start F=461 T=@T@) - land them together (make land F=461 T=\"@T@ T09\")
make: *** [Makefile:662: land] Error 2
";

// The disk floor's refusal as a stand-in step: with a counter file `<name>` in the common directory, each run takes one off it, and
// the run that finds it at 0 is refused as `make land` refuses one below the floor.
fn floor_lines(name: &str) -> String {
    format!(
        "\t{}\n",
        r#"@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f "$$c/@NAME@" ]; then n=$$(cat "$$c/@NAME@"); echo $$((n-1)) > "$$c/@NAME@"; if [ "$$n" -eq 0 ]; then echo "REFUSED: 2.7 GB free on the build cache's disk, below the 15.0 GB floor (L7R_DISK_FLOOR_GB, a GUESS knob; 451 T158)." >&2; exit 1; fi; fi"#
            .replace("@NAME@", name)
    )
}

impl World {
    // The staged setting: the clone's record's `hand-in-base` `staged`, and `staging` and `develop` made at `origin/main` - its
    // `review-tier` `builder`, so no tier review is asked (464 T09's are `lane_tier/src/snapshot/review.rs`, [`Self::reviewed`]).
    fn staged(&self) {
        self.switches(
            r#"{"hand-in-base": {"state": "staged"}, "review-tier": {"state": "builder"}}"#,
        );
    }

    // The staged setting with `review-tier` at its default, `develop-to-main`: the snapshot batch asks its tier review (464 T09).
    pub(super) fn reviewed(&self) {
        self.switches(r#"{"hand-in-base": {"state": "staged"}}"#);
    }

    fn switches(&self, record: &str) {
        put(&self.clone, "docs/settings/switches.json", record);
        let main = git(&self.clone, &["rev-parse", "origin/main"]);
        git(&self.clone, &["update-ref", "refs/heads/staging", &main]);
        git(&self.clone, &["update-ref", "refs/heads/develop", &main]);
    }

    // A staged hand-in of `task` that has passed the correctness tier: committed on `develop`'s tip, `staging` and `develop`
    // moved to it, kept under its done ref and on the pool's log with `"base": "staged"`.
    pub(super) fn on_develop(&self, task: &str, file: &str, text: &str) -> String {
        self.on_develop_all(task, &[(file, text)])
    }

    // [`Self::on_develop`] of a hand-in that writes each of `files` (its path, its text) in its one commit.
    fn on_develop_all(&self, task: &str, files: &[(&str, &str)]) -> String {
        let tree = self.dir.path().join(format!("s-{task}-{}", files[0].0));
        let tip = git(&self.clone, &["rev-parse", "refs/heads/develop"]);
        git(
            &self.clone,
            &[
                "worktree",
                "add",
                "-q",
                "--detach",
                &tree.to_string_lossy(),
                &tip,
            ],
        );
        for (file, text) in files {
            put(&tree, file, text);
        }
        git(&tree, &["add", "-A"]);
        git(&tree, &["commit", "-qm", &format!("461 {task}: work")]);
        let sha = git(&tree, &["rev-parse", "HEAD"]);
        for b in ["refs/heads/staging", "refs/heads/develop"] {
            git(&self.clone, &["update-ref", b, &sha]);
        }
        // a change of two features (`T01,462:T02`, 464 T129) kept under a ref a task, each under its own feature's
        for t in task.split(',') {
            let (f, t) = l7r_base::names::own("461", t);
            git(
                &self.clone,
                &["update-ref", &format!("refs/l7r/done/{f}-{t}"), &sha],
            );
        }
        let line = json!({"utc": "2026-11-29T00:00:01Z", "event": "done", "handed_in": true, "base": "staged", "detail": format!("461 {task}"), "commit": sha});
        let log = self.common.join(l7r_base::names::POOL_LOG);
        let mut text = std::fs::read_to_string(&log).unwrap_or_default();
        let _ = writeln!(text, "{line}");
        std::fs::write(&log, text).unwrap();
        sha
    }

    fn held(&self, task: &str) {
        std::fs::write(
            self.common.join(format!("refuse-{task}")),
            HOLD.replace("@T@", task),
        )
        .unwrap();
    }

    fn owed(&self) -> Vec<String> {
        self.lane()
            .iter()
            .filter(|x| x["event"] == "owed")
            .map(|x| x["line"].as_str().unwrap().to_owned())
            .collect()
    }

    // Whether `branch` holds `origin/main` as fetched.
    fn holds_main(&self, branch: &str) -> bool {
        git(&self.clone, &["fetch", "-q", "origin"]);
        let base = git(&self.clone, &["merge-base", "origin/main", branch]);
        base == git(&self.clone, &["rev-parse", "origin/main"])
    }

    // A coordinator's filing on `develop`: `file` written in one commit there, `staging` and `develop` moved to it, no hand-in.
    fn filing(&self, file: &str, text: &str) -> String {
        let tree = self
            .dir
            .path()
            .join(format!("f-{}", file.replace('/', "-")));
        let tip = git(&self.clone, &["rev-parse", "refs/heads/develop"]);
        git(
            &self.clone,
            &[
                "worktree",
                "add",
                "-q",
                "--detach",
                &tree.to_string_lossy(),
                &tip,
            ],
        );
        put(&tree, file, text);
        git(&tree, &["add", "-A"]);
        git(&tree, &["commit", "-qm", "file-staged: a filing"]);
        let sha = git(&tree, &["rev-parse", "HEAD"]);
        for b in ["refs/heads/staging", "refs/heads/develop"] {
            git(&self.clone, &["update-ref", b, &sha]);
        }
        sha
    }

    // The session's fix on `develop`: `file` removed in one filing commit, `staging` and `develop` moved to it.
    fn removed_on_develop(&self, file: &str) -> String {
        let tree = self.dir.path().join("fix-on-develop");
        let tip = git(&self.clone, &["rev-parse", "refs/heads/develop"]);
        let at = tree.to_string_lossy().into_owned();
        git(
            &self.clone,
            &["worktree", "add", "-q", "--detach", &at, &tip],
        );
        git(&tree, &["rm", "-q", file]);
        git(&tree, &["commit", "-qm", "file-staged: the part removed"]);
        let sha = git(&tree, &["rev-parse", "HEAD"]);
        for b in ["refs/heads/staging", "refs/heads/develop"] {
            git(&self.clone, &["update-ref", b, &sha]);
        }
        sha
    }

    // The correctness tier's `moved` line (`crate::snapshot`'s step 4): `develop` moved to `to` after a green run of `ran`, `prefix`
    // where the move was a bisection's prefix (`red.rs`).
    fn tier_moved(&self, ran: &str, to: &str, prefix: bool) {
        let mut v =
            json!({"tier": crate::tier::TIER, "id": "check-1", "snapshot": ran, "from": "x"});
        if prefix {
            v["prefix"] = json!(1);
            v["ran"] = json!(ran);
            v["to"] = json!(to);
        } else if to != ran {
            v["to"] = json!(to);
        }
        log::append(&self.common, "2026-12-05T00:00:00Z", "moved", &v).unwrap();
    }
}

fn lane_at<'a>(w: &'a World, now: &'a dyn Fn() -> f64) -> Lane<'a> {
    Lane {
        common: &w.common,
        now,
        env: &quiet_env,
        moved: unmoved(),
    }
}

#[test]
fn develop_is_frozen_as_one_batch_its_candidate_landed_main_taken_into_staging_and_the_refs_deleted(
) {
    let w = world("lane-snapshot-green");
    w.staged();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let lines = w.lane();
    assert_eq!(lines[0]["event"], "batch");
    assert_eq!(lines[0]["mode"], MODE);
    assert_eq!(lines[0]["snapshot"], json!(two));
    assert_eq!(lines[0]["changes"], json!([one, two]));
    // no carry: the candidate holds every change
    assert!(
        !w.events().contains(&"carry".to_owned()),
        "{:?}",
        w.events()
    );
    let landed = lines.iter().find(|x| x["event"] == "landed").unwrap();
    assert_eq!(landed["landed"], json!([one, two]));
    assert_eq!(
        w.owed(),
        ["lane: batch lane-1 landed - 461 T01 T02 (2 change(s), 1 run(s), 0 minutes)"]
    );
    // 468 T129: a landed batch owes the session nothing - kept for the next wake's summary, never a wake of its own
    let said = w
        .lane()
        .into_iter()
        .rfind(|x| x["event"] == "owed")
        .unwrap();
    assert_eq!(said["info"], true, "{said}");
    let run = lines.iter().find(|x| x["event"] == "run").unwrap();
    let attempt = std::fs::read_to_string(run["attempt"].as_str().unwrap()).unwrap();
    assert!(attempt.contains("land F=461 T=T01 T02 "), "{attempt}");
    assert_eq!(w.origin_holds("a.txt"), "a");
    assert_eq!(w.origin_holds("b.txt"), "b");
    assert!(w
        .origin_holds("specs/461-x/tasks.md")
        .starts_with("- [ ] T01 one\n- [ ] T02 two\n- [ ] T03"));
    // staging holds main: the landing ticks nothing (TASK_TICK_BRANCH.landing_ticks_nothing), so main gains no commit of its own
    // past the candidate and there is nothing to take; the done refs and the candidate's ref gone
    assert!(w.holds_main("refs/heads/staging"));
    assert!(!w.events().contains(&"take-main".to_owned()));
    assert_eq!(w.refs(), "");
    assert_eq!(
        git(
            &w.clone,
            &["for-each-ref", "--format=%(refname)", "refs/l7r/batch/"]
        ),
        ""
    );
    // nothing new on develop: no batch
    let before = w.lane().len();
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.lane().len(), before);
    // the next hand-in to reach develop is the next snapshot's alone
    let three = w.on_develop("T03", "c.txt", "c\n");
    assert_eq!(step(&l), Ok(true));
    let b = log::batches(&w.lane()).pop().unwrap();
    assert_eq!(b.id, "lane-2");
    assert_eq!(b.changes, [three]);
    assert_eq!(w.origin_holds("c.txt"), "c");
}

#[test]
fn a_hand_in_made_at_origin_lands_first_as_an_origin_batch_and_the_snapshot_is_merged_onto_the_main_it_moved(
) {
    let w = world("lane-snapshot-origin-first");
    w.staged();
    let staged = w.on_develop("T02", "b.txt", "b\n");
    // a hand-in made before the switch: its done line names no base
    let origin = w.hand_in("461", "T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let first = log::batches(&w.lane()).pop().unwrap();
    assert_eq!(first.changes, [origin.clone()]);
    assert!(first.lines[0].get("mode").is_none());
    assert_eq!(w.origin_holds("a.txt"), "a");
    // develop does not hold main now: the candidate is a merge
    assert_eq!(step(&l), Ok(true));
    let second = log::batches(&w.lane()).pop().unwrap();
    assert_eq!(second.lines[0]["mode"], MODE);
    assert_eq!(second.changes, [staged]);
    assert_eq!(w.origin_holds("a.txt"), "a");
    assert_eq!(w.origin_holds("b.txt"), "b");
    assert!(w
        .origin_holds("specs/461-x/tasks.md")
        .starts_with("- [ ] T01 one\n- [ ] T02 two\n"));
    assert!(w.holds_main("refs/heads/staging"));
}

// A TASK'S HOLD HOLDS OUT ONLY ITS CHANGE AND THOSE BUILT ON IT (468 T176): the rest lands in the same run, the changes after it in
// develop's chain too - where until T176 the batch was cut at the held change and every later change waited with it (lane-125 to
// lane-127, 2026-12-03, cut at 474 T50's hold); the batch's end says the hold and its command once.
#[test]
fn a_task_s_hold_holds_out_its_change_and_those_built_on_it_and_the_rest_lands() {
    let w = world("lane-snapshot-cut");
    w.staged();
    let one = w.on_develop("T01", "f/T01.txt", "1\n");
    let two = w.on_develop("T02", "f/T02.txt", "2\n");
    // T03 is built on T02: it edits the file T02 made
    let three = w.on_develop("T03", "f/T02.txt", "2 and 3\n");
    let four = w.on_develop("T04", "f/T04.txt", "4\n");
    w.held("T02");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert!(
        !w.events().contains(&"snapshot".to_owned()),
        "{:?}",
        w.lane()
    );
    let out: Vec<Value> = w
        .lane()
        .into_iter()
        .filter(|x| x["event"] == "held-out")
        .collect();
    assert_eq!(out.len(), 1, "{:?}", w.lane());
    assert_eq!(out[0]["held"], json!([two]));
    assert_eq!(out[0]["built_on"], json!([three]));
    let landed = w
        .lane()
        .into_iter()
        .find(|x| x["event"] == "landed")
        .unwrap();
    assert_eq!(landed["landed"], json!([one, four]));
    assert_eq!(w.origin_holds("f/T01.txt"), "1");
    assert_eq!(w.origin_holds("f/T04.txt"), "4");
    git(&w.clone, &["fetch", "-q", "origin"]);
    assert!(!git(&w.clone, &["ls-tree", "--name-only", "-r", "origin/main"]).contains("f/T02.txt"));
    assert!(repairs::read(&w.common).is_empty());
    assert!(!w.events().contains(&"eject".to_owned()));
    // ONE owed line says the held changes, the hold's row and its command
    let owed = w.owed();
    let said: Vec<&String> = owed.iter().filter(|x| x.contains("held out")).collect();
    assert_eq!(said.len(), 1, "{owed:?}");
    assert!(
        said[0].contains("landed with 461 T02 T03 held out"),
        "{owed:?}"
    );
    assert!(said[0].contains("make land F=461 T=\"T02"), "{owed:?}");
}

// A red on a lone change, placed on none: its bisection runs no prefix (the one change is the red) but the base alone, green (477 T30,
// `red::base_red`), and the change is ejected by a
// revert on the candidate and on `staging` - the batch ends, nothing landed, the runner going on (464 T02, in place of T01's stop).
#[test]
fn a_red_lone_change_is_ejected_with_no_prefix_run_and_the_batch_ends_nothing_landed() {
    let w = world("lane-snapshot-red");
    // the gate (`make done`) green on the base, which a red of the first change asks alone (477 T30)
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    put(&w.clone, "Makefile", &format!("{makefile}done:\n\t@true\n"));
    git(&w.clone, &["commit", "-qam", "the gate's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.staged();
    let one = w.on_develop("T01", "a.txt", "a\n");
    std::fs::write(w.common.join("red"), "").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let runs = w.lane().iter().filter(|x| x["event"] == "run").count();
    // its red run, then the base gated alone and green
    assert_eq!(runs, 2);
    let landed = w
        .lane()
        .into_iter()
        .find(|x| x["event"] == "landed")
        .unwrap();
    assert_eq!(landed["landed"], json!([]));
    assert_eq!(landed["ejected"], json!([one]));
    assert!(log::batches(&w.lane()).pop().is_some_and(|b| !b.open()));
    // 477 T644: develop holds the change, so it is fixed on top - staging still holds its code, nothing reverted
    assert_eq!(repairs::read(&w.common)[0]["why"], "on-top");
    assert!(git(
        &w.clone,
        &["ls-tree", "--name-only", "-r", "refs/heads/staging"]
    )
    .contains("a.txt"));
}

// A runner whose tree's tool moved forms no snapshot batch either (461 T153 under the staged setting): no `batch` line, the move
// handed to the loop.
#[test]
fn a_runner_whose_tree_s_tool_moved_forms_no_snapshot_batch() {
    let w = super::outrun::stamped(
        "lane-snapshot-outrun",
        r#"{"commit": "bbbbbbbbbbbb2222", "dirty": {}}"#,
    );
    w.staged();
    w.on_develop("T01", "a.txt", "a\n");
    let moved = std::cell::RefCell::new(None);
    let l = Lane {
        common: &w.common,
        now: &now,
        env: &super::outrun::old,
        moved: &moved,
    };
    assert_eq!(step(&l), Ok(false));
    // 477 T314: the decline said
    assert_eq!(
        w.events(),
        ["rebuild", "rebuilt", "declines"],
        "{:?}",
        w.lane()
    );
    assert!(moved.take().is_some());
}

// Batch 461-10 attempt 2's red (`l7r-lane/attempts/461-10-2.log`, 2026-11-28), cut, its colors kept: one suite, its whole log kept,
// and the gate's line naming `hooks-test` alone.
const RED: &str = "\n\u{1b}[1m== hooks-test ==\u{1b}[0m\n\n\u{1b}[1mHOOK TESTS FAILED: l7r-guard.sh (whole log kept: /c/.git/l7r-hooks-failed/20261128T165122.521371593Z-l7r-guard.sh-p4096908.log)\u{1b}[0m\n  FAIL: slow: one build tried: wanted [1], got [0]\n  118 passed, 1 failed\n\n\u{1b}[1mhooks-test FAILED: l7r-guard.sh\u{1b}[0m\n\nverification-state: failed-gate (done) recorded\n\n\u{1b}[1mGATE FAILED: hooks-test\u{1b}[0m (every phase ran - fix them together, then re-run once)\nland: make done is red - nothing landed; fix it and run make land again\n";

// The suites' stand-in, as the lane runs `make hooks-test` in its tree: green.
const SUITES: &str = "hooks-test:\n\t@echo 'hooks-test: 1 guard suites green, 63 unchanged since they last went green (hooks area stamped)'\n";

// A world whose `origin/main` holds the suites' stand-in.
fn suites(tag: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    put(&w.clone, "Makefile", &(makefile + SUITES));
    git(&w.clone, &["commit", "-qam", "the suites' stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w
}

// The landing red with `text` at the first attempt alone.
fn red_once(w: &World, text: &str) {
    std::fs::write(w.common.join("refuse"), text).unwrap();
    std::fs::write(w.common.join("refuse-once"), "").unwrap();
}

// A snapshot batch red only in `hooks-test`: its suite run again alone, green, filed flaky, and the same snapshot run again and
// landed (461 T125's rule under the staged setting).
#[test]
fn a_snapshot_batch_red_only_in_a_flaky_suite_runs_again_and_lands() {
    let w = suites("lane-snapshot-flaky");
    w.staged();
    w.on_develop("T01", "a.txt", "a\n");
    red_once(&w, RED);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let events = w.events();
    assert!(events.contains(&"flaky".to_owned()), "{events:?}");
    assert!(events.contains(&"landed".to_owned()), "{events:?}");
    assert!(w.lane().iter().all(|x| x["event"] != "eject"));
}

// The ledger row's refusal before the push met by a snapshot batch (461 T117): its candidate formed again on `origin/main` taken
// anew and run once more, and landed - nothing ejected.
#[test]
fn a_snapshot_batch_refused_once_on_its_ledger_row_before_the_push_runs_again_and_lands() {
    let w = world("lane-snapshot-ticks");
    w.staged();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let ticks = "gate green (the whole suite and every pool map)
land: refused before the push - nothing pushed: review passes with no ledger row - make ledger-owed WRITE=\"<where you recorded what you did>\"
";
    std::fs::write(w.common.join("refuse"), ticks).unwrap();
    std::fs::write(w.common.join("refuse-once"), "").unwrap();
    assert_eq!(step(&lane_of(&w)), Ok(true));
    let events = w.events();
    assert_eq!(
        events.iter().filter(|e| *e == "again").count(),
        1,
        "{events:?}"
    );
    assert_eq!(
        events.iter().filter(|e| *e == "run").count(),
        2,
        "{events:?}"
    );
    let landed = w
        .lane()
        .into_iter()
        .find(|x| x["event"] == "landed")
        .unwrap();
    assert_eq!(landed["landed"], json!([one]));
    assert!(w.lane().iter().all(|x| x["event"] != "eject"));
}

// A world's mirror stand-in (463 T052), committed and on `origin/main` so every tree has it: `scripts/sync-with-main.sh` writing
// the tree it ran in to `<common>/mirrored-in`.
fn mirror_recorded(w: &World) {
    put(
        &w.clone,
        "scripts/sync-with-main.sh",
        "#!/bin/sh\npwd -P > \"$(git rev-parse --git-common-dir)/mirrored-in\"\n",
    );
    std::process::Command::new("chmod")
        .arg("+x")
        .arg(w.clone.join("scripts/sync-with-main.sh"))
        .status()
        .unwrap();
    git(&w.clone, &["add", "-A", "scripts"]);
    git(&w.clone, &["commit", "-qm", "the mirror's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
}

// The tree the mirror stand-in last ran in.
fn mirrored_in(w: &World) -> PathBuf {
    PathBuf::from(
        std::fs::read_to_string(w.common.join("mirrored-in"))
            .unwrap()
            .trim(),
    )
}

mod asked;
mod held_out;
mod red;
mod review;

// 463 T052, the develop branch layout: `develop`'s tip read, frozen and landed with the coordinator's tree, a
// linked worktree, as the resolver names it and the staged setting read from its record there - today's behavior.
#[test]
fn develop_is_frozen_and_landed_from_the_coordinator_s_tree() {
    let w = world("lane-snapshot-layout");
    w.staged();
    let coordinator = w.clone.clone();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true), "{:?}", w.lane());
    let lines = w.lane();
    assert_eq!(lines[0]["mode"], MODE);
    assert_eq!(lines[0]["snapshot"], json!(one));
    let landed = lines.iter().find(|x| x["event"] == "landed").unwrap();
    assert_eq!(landed["landed"], json!([one]));
    assert_eq!(
        git(&coordinator, &["rev-parse", "origin/main"]),
        git(&w.clone, &["rev-parse", "origin/main"])
    );
    assert_eq!(w.origin_holds("a.txt"), "a");
    assert_eq!(step(&l), Ok(false));
}
