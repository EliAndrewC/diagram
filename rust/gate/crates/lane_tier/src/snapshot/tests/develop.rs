// A red that is develop's own (`red.rs`'s step 4): a crate's test red on `develop` alone too ejects no change and bisects none - it
// files one `develop` repair, a later snapshot's same red attaching to it, and the next snapshot is cut with every staging change.
// A crate's red that `develop` alone does not show is the change's own.

use super::*;

const PROBE: &str = "rust-test CRATE=crate_b KARO_RUST_FRESH=1";

// A world whose base holds `files` (`crate_b`'s own among them), every branch there.
fn world(tag: &str, files: &[&str]) -> World {
    let w = World::new(tag);
    for f in files {
        commit(&w.root, f, "x\n");
    }
    for r in [STAGING, DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, "HEAD"]);
    }
    w
}

// The red Phase line of `step` over `crates`, written now for a run in `tree`: the event log's one line.
fn red_line(w: &World, (step, crates): (&str, &[&str]), tree: &Path) {
    let at = karo_event_log::guards::event_log_hooks::now_stamp(std::time::SystemTime::now());
    let dir = w.common.join("karo-events");
    std::fs::create_dir_all(&dir).unwrap();
    let line = serde_json::json!({"ev": "Phase", "step": step, "code": 1, "t0": at, "t1": at,
        "clone": tree.to_string_lossy(), "crates": crates});
    std::fs::write(dir.join("_unassigned.jsonl"), format!("{line}\n")).unwrap();
}

// A make whose `rust-test` and the probe of `crate_b` are red wherever the tree holds `crate_b/broken.rs`, the snapshot's run writing
// `crate_b`'s red `test` Phase line as the record places it.
fn make(
    w: &World,
    (step, crates): (&str, &[&str]),
    tree: &Path,
    target: &str,
    attempt: &Path,
) -> i32 {
    let text = std::fs::read_to_string(attempt).unwrap_or_default();
    std::fs::write(attempt, format!("{text}ran {target}\n")).unwrap();
    let red = tree.join("crate_b/broken.rs").exists();
    if target == "rust-test" && red {
        red_line(w, (step, crates), tree);
    }
    i32::from((target == "rust-test" || target == PROBE) && red) * 2
}

fn stepped(w: &World) -> bool {
    stepped_as(w, "test")
}

// One step, the snapshot's red Phase line of `step`.
fn stepped_as(w: &World, step_name: &str) -> bool {
    stepped_over(w, step_name, &["crate_b"])
}

// One step, the snapshot's red Phase line of `step` over `crates`.
fn stepped_over(w: &World, step_name: &str, crates: &[&str]) -> bool {
    stepped_while(w, step_name, crates, &|| {})
}

// [`stepped_over`], `meanwhile` run once, as `develop` is probed: after the snapshot is cut, before its red is owed.
fn stepped_while(w: &World, step_name: &str, crates: &[&str], meanwhile: &dyn Fn()) -> bool {
    let checks = vec!["rust-test".to_owned()];
    let clock = || 100.0;
    let t = |c: &str| brought(&w.common, c);
    let probed = std::cell::Cell::new(false);
    let m = |tree: &Path, target: &str, attempt: &Path| {
        if target == PROBE && !probed.replace(true) {
            meanwhile();
        }
        make(w, (step_name, crates), tree, target, attempt)
    };
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &m,
        push: &|_: &Path, _: &str| Err("no push in this test".to_owned()),
        mirror: &|_: &Path| Ok(()),
        refresh: &|_: &Path| {},
        env: &|_: &str| None,
        second: None,
    };
    step(&tier, &mut None).unwrap()
}

// Develop is red alone in the snapshot's red unit: nothing is ejected or bisected, one `develop` repair is filed, and the next
// snapshot holds every staging change.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_red_develop_shows_alone_ejects_nothing_and_owes_one_repair() {
    let w = world(
        "check-develop-red",
        &["crate_b/lib.rs", "crate_b/broken.rs"],
    );
    let d = w.tip(DEVELOP);
    let one = w.hand_in("crate_b/t1.rs");
    assert!(stepped(&w));
    unasked(&w);
    let two = w.hand_in("crate_b/t2.rs");
    assert!(stepped(&w));
    // nothing ejected: staging keeps both changes, develop unmoved
    assert!(of(&w, "eject").is_empty(), "{:?}", of(&w, "eject"));
    assert!(holds(&w, &w.tip(STAGING), "crate_b/t1.rs"));
    assert!(holds(&w, &w.tip(STAGING), "crate_b/t2.rs"));
    assert_eq!(w.tip(DEVELOP), d);
    // the second snapshot is cut with every staging change
    let snaps = of(&w, "snapshot");
    assert_eq!(snaps.len(), 2, "{snaps:?}");
    assert_eq!(snaps[1]["changes"], serde_json::json!([one, two]));
    // ONE repair, develop's red, with no change of its own
    let repairs = crate::repairs::read(&w.common);
    assert_eq!(repairs.len(), 1, "{repairs:?}");
    assert_eq!(repairs[0]["why"], "develop");
    assert_eq!(repairs[0]["kind"], "integrate");
    assert_eq!(repairs[0]["units"], serde_json::json!(["crate_b test"]));
    assert_eq!(repairs[0]["ejected"], serde_json::json!([]));
    // crate_b probed red on develop alone, once a snapshot
    let probes = of(&w, "probe");
    assert_eq!(probes.len(), 2, "{probes:?}");
    assert!(probes
        .iter()
        .all(|p| p["code"] == 2 && p["crate"] == "crate_b" && p["develop"] == d.as_str()));
    assert!(probes[0]["attempt"]
        .as_str()
        .unwrap()
        .ends_with("check-1-develop.log"));
    // each probe is timed as a check is (the clock here stands still)
    assert!(probes.iter().all(|p| p["minutes"] == 0.0), "{probes:?}");
    // the queue offers it, held under main, briefed with its crate
    let open = karo_queue::builder_queue::repairs::open(&w.common);
    assert_eq!(open.len(), 1, "{open:?}");
    assert_eq!(
        (open[0].id.as_str(), open[0].why.as_str()),
        ("r1", "develop")
    );
    assert_eq!(open[0].crates(), ["crate_b"]);
    assert!(
        open[0].read().contains("the gate's output"),
        "{}",
        open[0].read()
    );
    // the owed lines say so: filed, then attached owing nothing
    let owed = of(&w, "owed");
    assert_eq!(owed.len(), 2, "{owed:?}");
    let said = |i: usize| owed[i]["line"].as_str().unwrap().to_owned();
    assert!(
        said(0).contains("develop's own red")
            && said(0).contains("nothing ejected")
            && said(0).contains("ONE repair r1"),
        "{}",
        said(0)
    );
    assert_eq!(owed[0]["repair"], "r1");
    assert!(said(1).contains("open repair r1"), "{}", said(1));
    assert_eq!(owed[1]["info"], true);
}

// `repair`'s hand-in of `commit`: the pool log's `done` line.
fn answered(w: &World, repair: &str, commit: &str) {
    let log = w.common.join(karo_text::names::POOL_LOG);
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    let line = serde_json::json!({"event": "done", "tree": "/x/b2", "detail": format!("main {repair}"), "commit": commit,
        "repair_of": repair, "base": "staged", "utc": karo_gate_core::record::repo::utc_now()});
    std::fs::write(&log, format!("{text}{line}\n")).unwrap();
}

// `crate_b/broken.rs` taken out on `staging`: the commit that mends develop's red.
fn mended(w: &World) -> String {
    w.hand_in("crate_b/mended.rs");
    let side = w.root.with_file_name("hand");
    git(&side, &["rm", "-q", "crate_b/broken.rs"]);
    git(&side, &["commit", "-qm", "develop's red mended"]);
    let sha = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &sha]);
    sha
}

// Develop's repair is handed in on `staging` after the snapshot was cut and before its red is owed. No repair is then open, so the
// red would file a second one for the same fault; it joins the repair handed in since, and the next snapshot, which holds it, is
// green.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_red_whose_develop_repair_was_handed_in_since_the_snapshot_joins_it() {
    let w = world(
        "check-develop-since",
        &["crate_b/lib.rs", "crate_b/broken.rs"],
    );
    w.hand_in("crate_b/t1.rs");
    assert!(stepped(&w));
    assert_eq!(crate::repairs::read(&w.common).len(), 1);
    unasked(&w);
    w.hand_in("crate_b/t2.rs");
    let meanwhile = || answered(&w, "r1", &mended(&w));
    assert!(stepped_while(&w, "test", &["crate_b"], &meanwhile));
    let repairs = crate::repairs::read(&w.common);
    assert_eq!(repairs.len(), 1, "{repairs:?}");
    let last = of(&w, "owed").pop().unwrap();
    assert_eq!(
        (&last["repair"], &last["info"]),
        (&Value::from("r1"), &Value::from(true))
    );
    let said = last["line"].as_str().unwrap();
    assert!(
        said.contains("repair r1") && said.contains("handed in on staging since this snapshot"),
        "{said}"
    );
    // the next snapshot judges it: green, develop on staging's tip
    assert!(stepped(&w));
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    assert_eq!(crate::repairs::read(&w.common).len(), 1);
}

// A repair whose hand-in the red snapshot holds mended nothing, and one `staging` does not hold, or ejected since, will reach no
// next snapshot: each leaves the red a repair of its own.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_develop_repair_the_snapshot_holds_or_staging_lacks_joins_no_red() {
    let held = world(
        "check-develop-held",
        &["crate_b/lib.rs", "crate_b/broken.rs"],
    );
    held.hand_in("crate_b/t1.rs");
    assert!(stepped(&held));
    answered(&held, "r1", &held.hand_in("crate_b/t2.rs"));
    assert!(stepped(&held));
    assert_eq!(crate::repairs::read(&held.common).len(), 2);

    let lacks = world(
        "check-develop-lacks",
        &["crate_b/lib.rs", "crate_b/broken.rs"],
    );
    lacks.hand_in("crate_b/t1.rs");
    assert!(stepped(&lacks));
    unasked(&lacks);
    lacks.hand_in("crate_b/t2.rs");
    let gone = || answered(&lacks, "r1", &"f".repeat(40));
    assert!(stepped_while(&lacks, "test", &["crate_b"], &gone));
    assert_eq!(crate::repairs::read(&lacks.common).len(), 2);

    let out = world(
        "check-develop-ejected",
        &["crate_b/lib.rs", "crate_b/broken.rs"],
    );
    out.hand_in("crate_b/t1.rs");
    assert!(stepped(&out));
    unasked(&out);
    out.hand_in("crate_b/t2.rs");
    let ejected = || {
        let sha = out.hand_in("crate_b/t3.rs");
        answered(&out, "r1", &sha);
        let fields =
            serde_json::json!({"batch": "check-2", "change": sha, "repair": "r9", "why": "red"});
        let now = karo_gate_core::record::repo::utc_now();
        crate::log::append(&out.common, &now, "eject", &fields).unwrap();
    };
    assert!(stepped_while(&out, "test", &["crate_b"], &ejected));
    assert_eq!(crate::repairs::read(&out.common).len(), 2);
}

// A red no change's files place, which is bisected otherwise, is probed on develop first: red there, nothing is bisected.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_red_develop_shows_alone_is_not_bisected() {
    let w = world(
        "check-develop-unplaced",
        &["crate_b/lib.rs", "crate_b/broken.rs"],
    );
    w.hand_in("crate_c/t1.rs");
    w.hand_in("crate_c/t2.rs");
    assert!(stepped(&w));
    assert!(of(&w, "eject").is_empty(), "{:?}", of(&w, "eject"));
    assert!(of(&w, "run").iter().all(|l| l["prefix"].is_null()));
    assert_eq!(of(&w, "probe").len(), 1);
    assert_eq!(crate::repairs::read(&w.common)[0]["why"], "develop");
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_red_develop_does_not_show_alone_is_the_change_s_own() {
    let w = world("check-develop-green", &["crate_b/lib.rs"]);
    let bad = w.hand_in("crate_b/broken.rs");
    assert!(stepped(&w));
    let ejects = of(&w, "eject");
    assert_eq!(ejects[0]["change"], bad.as_str());
    assert_eq!(ejects[0]["why"], "red");
    assert_eq!(of(&w, "probe")[0]["code"], 0);
    assert_eq!(crate::repairs::read(&w.common)[0]["why"], "red");
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_crate_develop_does_not_hold_is_probed_green_without_a_run() {
    let w = world("check-develop-new", &[]);
    let bad = w.hand_in("crate_b/broken.rs");
    assert!(stepped(&w));
    assert_eq!(of(&w, "eject")[0]["change"], bad.as_str());
    assert_eq!(of(&w, "eject")[0]["why"], "red");
    assert_eq!(of(&w, "probe")[0]["code"], 0);
}

// A crate that does not build on `develop` either: the change that edited it is not ejected. It stands here rather than a red `lint`, which
// is only reported and never reaches the attribution.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_red_build_develop_shows_too_ejects_nothing() {
    let w = world(
        "check-develop-build",
        &["crate_b/lib.rs", "crate_b/broken.rs"],
    );
    w.hand_in("crate_b/t1.rs");
    stepped_as(&w, "build");
    assert!(of(&w, "eject").is_empty(), "{:?}", of(&w, "eject"));
    assert_eq!(of(&w, "probe")[0]["code"], 2);
    let repairs = crate::repairs::read(&w.common);
    assert_eq!(repairs.len(), 1, "{repairs:?}");
    assert_eq!(repairs[0]["why"], "develop");
    assert_eq!(repairs[0]["units"], serde_json::json!(["crate_b build"]));
}

// A red `test` line over two crates: each probed on develop alone, in one tree brought once.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_red_over_two_crates_probes_each_in_one_tree() {
    let w = world(
        "check-develop-two",
        &["crate_a/lib.rs", "crate_b/lib.rs", "crate_b/broken.rs"],
    );
    w.hand_in("crate_b/t1.rs");
    assert!(stepped_over(&w, "test", &["crate_b", "crate_a"]));
    // the first snapshot's probes alone: the one after its ejection, still red over develop's crate_b, is probed too
    let crates: Vec<Value> = of(&w, "probe")
        .iter()
        .filter(|p| p["id"] == "check-1")
        .map(|p| p["crate"].clone())
        .collect();
    assert_eq!(crates, ["crate_b", "crate_a"]);
}

// Develop red in another test of the snapshot's red crate, one a change of the snapshot cures, is not the snapshot's red: no
// `develop` repair, the bisection run, and the change that broke the snapshot's test ejected.
// Asserts RED_CHARGED_TO_ITS_CAUSE.cured_red_passed_over.
#[test]
fn a_develop_red_in_another_test_of_the_crate_is_not_the_snapshot_s_red() {
    let w = world("check-develop-another", &["rust/crate_b/lib.rs"]);
    w.hand_in("rust/crate_b/cure.rs");
    let bad = w.hand_in("rust/crate_b/bad.rs");
    let make = |tree: &Path, target: &str, attempt: &Path| {
        let has = |f: &str| tree.join("rust/crate_b").join(f).exists();
        let test = match (has("cure.rs"), has("bad.rs")) {
            (false, _) => "develop_s",
            (true, true) => "the_snapshot_s",
            _ => return 0,
        };
        if target == "rust-test" {
            red_line(&w, ("test", &["rust/crate_b"]), tree);
        }
        let text = std::fs::read_to_string(attempt).unwrap_or_default();
        let said = format!("{text}thread '{test}' panicked at crate_b/x.rs:1:1:\n");
        std::fs::write(attempt, said).unwrap();
        2
    };
    let checks = vec!["rust-test".to_owned()];
    let t = |c: &str| brought(&w.common, c);
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    step(&tier, &mut None).unwrap();
    let probes = of(&w, "probe");
    assert_eq!(probes[0]["code"], 2, "{probes:?}");
    let ejected = of(&w, "eject");
    assert_eq!(ejected.len(), 1, "{ejected:?}");
    assert_eq!(ejected[0]["change"], bad.as_str());
    let repairs = crate::repairs::read(&w.common);
    assert!(repairs.iter().all(|r| r["why"] != "develop"), "{repairs:?}");
}

// `develop` is red in a test whose cause is outside the tree (the host's process table, say), while its crate's kept green stands,
// so any run but a fresh one says green. The probe is fresh: develop's one repair is owed, nothing bisected or ejected. Asked of
// the kept green it would find `develop` green and blame a change of the batch.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_afresh.
#[test]
fn a_develop_red_a_kept_green_hides_is_found_by_the_fresh_probe() {
    let w = world("check-develop-kept", &["crate_b/lib.rs"]);
    w.hand_in("crate_b/t1.rs");
    let make = |tree: &Path, target: &str, _: &Path| {
        if target == "rust-test" {
            red_line(&w, ("test", &["crate_b"]), tree);
            return 2;
        }
        i32::from(
            target
                .split_whitespace()
                .any(|word| word == "KARO_RUST_FRESH=1"),
        ) * 2
    };
    let checks = vec!["rust-test".to_owned()];
    let t = |c: &str| brought(&w.common, c);
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    step(&tier, &mut None).unwrap();
    assert_eq!(of(&w, "probe")[0]["code"], 2);
    assert!(of(&w, "eject").is_empty(), "{:?}", of(&w, "eject"));
    assert!(of(&w, "run").iter().all(|l| l["prefix"].is_null()));
    assert_eq!(crate::repairs::read(&w.common)[0]["why"], "develop");
}

// One step over a snapshot whose change edits `crate_b/src/x.rs`, a test of that file red in the snapshot: `said` gives each tree's
// failing tests (none: green), each a name and its file, by whether the tree holds the change. The change.
fn a_test_s_file(
    tag: &str,
    said: &dyn Fn(bool) -> Vec<(&'static str, &'static str)>,
) -> (World, String) {
    let w = world(tag, &["rust/crate_b/lib.rs"]);
    let change = w.hand_in("rust/crate_b/src/x.rs");
    let make = |tree: &Path, target: &str, attempt: &Path| {
        let has = tree.join("rust/crate_b/src/x.rs").exists();
        let reds = said(has);
        if reds.is_empty() {
            return 0;
        }
        if target == "rust-test" {
            red_line(&w, ("test", &["rust/crate_b"]), tree);
        }
        let mut text = std::fs::read_to_string(attempt).unwrap_or_default();
        for (test, file) in reds {
            text.push_str(&format!("thread '{test}' panicked at crate_b/src/{file}:1:1:\nsee rust/crate_b/src/x.rs\n\n"));
        }
        std::fs::write(attempt, text).unwrap();
        2
    };
    let checks = vec!["rust-test".to_owned()];
    let t = |c: &str| brought(&w.common, c);
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    step(&tier, &mut None).unwrap();
    (w, change)
}

// The record charges a failing test's file in place of its crate: the change that edited the file is not ejected for a test `develop`
// fails too, nor for the path the test's message names.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_test_s_file_develop_fails_too_ejects_no_change_that_edited_it() {
    let (w, _) = a_test_s_file("check-develop-file", &|_| vec![("holds", "x.rs")]);
    assert_eq!(of(&w, "attribute")[0]["how"], "record");
    assert!(of(&w, "eject").is_empty(), "{:?}", of(&w, "eject"));
    let repairs = crate::repairs::read(&w.common);
    assert_eq!(repairs.len(), 1, "{repairs:?}");
    assert_eq!(repairs[0]["why"], "develop");
}

// `develop` red in the crate, in another file's test alone: the failing test's file is the change's.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_test_s_file_develop_passes_is_charged_though_its_crate_is_red_there() {
    let (w, change) = a_test_s_file("check-develop-file-else", &|has| {
        let mut reds = vec![("other", "y.rs")];
        reds.extend(has.then_some(("holds", "x.rs")));
        reds
    });
    let ejected = of(&w, "eject");
    assert_eq!(ejected.len(), 1, "{ejected:?}");
    assert_eq!(ejected[0]["change"], change.as_str());
    let repairs = crate::repairs::read(&w.common);
    let red = repairs.iter().find(|r| r["why"] == "red").unwrap();
    let units = red["units"].to_string();
    assert!(units.contains("src/x.rs test"), "{units}");
}

// A `build` red in the snapshot, `develop`'s crate red in a test that ran: the crate builds there, and the change is ejected.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_red_build_of_a_crate_develop_builds_is_the_change_s() {
    let w = world("check-develop-builds", &["rust/crate_b/lib.rs"]);
    let change = w.hand_in("rust/crate_b/t1.rs");
    let make = |tree: &Path, target: &str, attempt: &Path| {
        let text = std::fs::read_to_string(attempt).unwrap_or_default();
        if target == "rust-test" {
            if !tree.join("rust/crate_b/t1.rs").exists() {
                return 0;
            }
            red_line(&w, ("build", &["rust/crate_b"]), tree);
        } else {
            let said = format!("{text}thread 't' panicked at crate_b/lib.rs:1:1:\n");
            std::fs::write(attempt, said).unwrap();
        }
        2
    };
    let checks = vec!["rust-test".to_owned()];
    let t = |c: &str| brought(&w.common, c);
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    step(&tier, &mut None).unwrap();
    assert_eq!(of(&w, "probe")[0]["code"], 2);
    assert_eq!(of(&w, "eject")[0]["change"], change.as_str());
}
