// A red whose one part is `develop`'s own and whose other is a change's (check-4203, 2026-12-26): `develop`'s part is filed as its one repair,
// the other is searched for alone, and no snapshot is run while a red known from the last stands on `staging`'s tip (`red.rs`'s step 4a,
// `red/tip.rs`'s `stands`).

use super::*;

const BROKEN: &str = "rust/crate_b/broken.rs";
const BAD: &str = "rust/crate_a/bad.rs";
const MENDED: &str = "rust/crate_a/fix.rs";

// A red crate of a tree: its directory, the step its Phase line names, and the output of its failing case, empty where it does not build.
pub(super) type RedCrate = (&'static str, &'static str, &'static str);

// `crate_b` red wherever the tree holds `BROKEN`, and `crate_a`, which does not build, wherever it holds `BAD` and not `MENDED`.
fn reds(tree: &Path) -> Vec<RedCrate> {
    let has = |f: &str| tree.join(f).exists();
    let mut out = Vec::new();
    if has(BROKEN) {
        out.push((
            "rust/crate_b",
            "test",
            "thread 'b' panicked at crate_b/lib.rs:1:1:\n",
        ));
    }
    if has(BAD) && !has(MENDED) {
        out.push(("rust/crate_a", "test", ""));
    }
    out
}

// A world whose `develop` and `staging` hold both crates, `crate_b` broken, and then a change to neither, `BAD`, and another to neither.
fn world(tag: &str) -> (World, String) {
    broken(World::new(tag))
}

// [`world`]'s commits on `w`.
fn broken(w: World) -> (World, String) {
    for f in ["rust/crate_a/lib.rs", "rust/crate_b/Cargo.toml", BROKEN] {
        commit(&w.root, f, "[package]\n");
    }
    for r in [STAGING, DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, "HEAD"]);
    }
    w.hand_in("one.txt");
    let bad = w.hand_in(BAD);
    w.hand_in("three.txt");
    (w, bad)
}

// One step whose runs are red as `reds` says of their tree, a crate's own run in that crate alone; `before` is told each target first.
pub(super) fn stepped(
    w: &World,
    reds: &dyn Fn(&Path) -> Vec<RedCrate>,
    before: &dyn Fn(&str),
) -> bool {
    let make = |tree: &Path, target: &str, attempt: &Path| {
        before(target);
        let mut red = reds(tree);
        if target != "rust-test" {
            red.retain(|(krate, ..)| target.contains(&format!("CRATE={krate} ")));
        }
        crates_red(w, tree, (target, attempt), &red)
    };
    stepped_by(w, &["rust-test"], &make)
}

// `target` run in `tree` with the crates `red`: their output to `attempt`, their Phase lines to the event log, and its exit.
pub(super) fn crates_red(
    w: &World,
    tree: &Path,
    (target, attempt): (&str, &Path),
    red: &[RedCrate],
) -> i32 {
    let mut text = std::fs::read_to_string(attempt).unwrap_or_default();
    text.push_str(&format!("ran {target}\n"));
    let events = w.common.join("karo-events");
    std::fs::create_dir_all(&events).unwrap();
    let log = events.join("_unassigned.jsonl");
    let mut phases = std::fs::read_to_string(&log).unwrap_or_default();
    for (krate, step, said) in red {
        let at = karo_event_log::guards::event_log_hooks::now_stamp(std::time::SystemTime::now());
        let line = serde_json::json!({"ev": "Phase", "step": step, "code": 1, "t0": at, "t1": at,
            "clone": tree.to_string_lossy(), "crates": [krate]});
        phases.push_str(&format!("{line}\n"));
        text.push_str(said);
    }
    std::fs::write(log, phases).unwrap();
    std::fs::write(attempt, text).unwrap();
    2 * i32::from(!red.is_empty())
}

// One step whose `checks` are run by `make`.
pub(super) fn stepped_by(
    w: &World,
    checks: &[&str],
    make: &dyn Fn(&Path, &str, &Path) -> i32,
) -> bool {
    let checks: Vec<String> = checks.iter().map(|c| (*c).to_owned()).collect();
    let t = |c: &str| brought(&w.common, c);
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    step(&tier, &mut None).unwrap()
}

// `file` taken out on `staging`.
pub(super) fn removed(w: &World, file: &str) -> String {
    let side = w.root.with_file_name("hand");
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    git(&side, &["rm", "-q", file]);
    git(&side, &["commit", "-qm", "taken out"]);
    let sha = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &sha]);
    sha
}

pub(super) fn repairs(w: &World) -> Vec<(Value, Value)> {
    let read = crate::repairs::read(&w.common);
    read.iter()
        .map(|r| (r["why"].clone(), r["units"].clone()))
        .collect()
}

// `develop`'s red has its repair, the other crate's change is found by that crate's runs alone and ejected, `develop` stays, and no snapshot
// follows until `develop`'s red is mended on the tip: a later commit has it asked there, specs alone do not.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first, RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again.
#[test]
fn the_part_develop_does_not_show_is_searched_for_and_no_snapshot_is_run_over_the_rest() {
    let (w, bad) = world("check-part");
    let d = w.tip(DEVELOP);
    assert!(stepped(&w, &reds, &|_| {}));
    let ejects = of(&w, "eject");
    assert_eq!(ejects.len(), 1, "{ejects:?}");
    assert_eq!(ejects[0]["change"], bad.as_str());
    let of_units = |why: &str, units: &[&str]| (Value::from(why), serde_json::json!(units));
    assert_eq!(
        repairs(&w),
        [
            of_units(
                "develop",
                &["rust/crate_b test", "rust/crate_b/lib.rs test"]
            ),
            of_units("red", &["rust/crate_a test"])
        ]
    );
    let prefixes = prefix_runs(&w, "check-1");
    assert!(!prefixes.is_empty());
    let own = "rust-test CRATE=rust/crate_a KARO_RUST_FRESH=1";
    let runs = of(&w, "run");
    let asked = runs.iter().filter(|l| !l["prefix"].is_null());
    assert!(asked
        .flat_map(|l| l["checks"].as_array().unwrap())
        .all(|c| c["target"] == own));
    assert_eq!(w.tip(DEVELOP), d, "a part's green moves no develop");

    // staging moved by the ejection: asked there, still red, no snapshot, the wait said once
    for file in ["four.txt", "specs/x.md", "specs/y.md"] {
        w.hand_in(file);
        assert!(!stepped(&w, &reds, &|_| {}), "{file}");
    }
    assert_eq!(of(&w, "snapshot").len(), 1);
    assert_eq!(of(&w, "recheck").len(), 2, "{:?}", of(&w, "recheck"));
    let holds = of(&w, "owed");
    let holds = holds.iter().filter(|l| l["holds"] == "r1");
    assert_eq!(holds.count(), 1);

    removed(&w, BROKEN);
    assert!(stepped(&w, &reds, &|_| {}));
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    assert_eq!(of(&w, "snapshot").len(), 2);
}

// CHECK-4441 REPLAYED: the change of the part `develop` does not show cannot be reverted, so its repair is asked on the tip. Its units are a
// crate's, for which `make` has nothing to do and passes: taken for checks, they close the repair with nothing tested.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_part_s_repair_is_asked_by_its_crate_s_tests_and_stays_open_while_they_are_red() {
    let w = World::new("check-part-on-top");
    let recipes = "check-tier:\n\t@:\ntest:\n\t@:\n";
    std::fs::write(w.root.join("Makefile"), recipes).unwrap();
    git(&w.root, &["add", "Makefile"]);
    git(&w.root, &["commit", "-qm", "the recipes"]);
    let (w, bad) = broken(w);
    // its revert would touch a file it never changed
    w.on_staging(
        &[(BAD, Some("again\n")), ("swept.txt", Some("x\n"))],
        "a sweep",
    );
    assert!(stepped(&w, &reds, &|_| {}));
    let ejects = of(&w, "eject");
    assert_eq!(ejects.len(), 1, "{ejects:?}");
    assert_eq!(
        (&ejects[0]["change"], &ejects[0]["on_top"]),
        (&bad.as_str().into(), &true.into())
    );
    let repair = ejects[0]["repair"].as_str().unwrap();
    let asked = of(&w, "recheck");
    let asked = asked.iter().rfind(|l| l["repair"] == repair).unwrap();
    assert_eq!(
        (&asked["code"], &asked["checks"][0]["target"]),
        (
            &2.into(),
            &"rust-test CRATE=rust/crate_a KARO_RUST_FRESH=1".into()
        )
    );
    let open = karo_queue::builder_queue::repairs::open(&w.common);
    assert!(open.iter().any(|r| r.id == repair), "{open:?}");
}

// The other part mended on `staging` while `develop` was asked: nothing is ejected, and that green is no answer to `develop`'s part.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_part_mended_on_staging_ends_its_search() {
    let (w, _) = world("check-part-mended");
    let once = std::cell::Cell::new(false);
    let mend = |target: &str| {
        if target != "rust-test" && !once.replace(true) {
            w.hand_in(MENDED);
        }
    };
    assert!(stepped(&w, &reds, &mend));
    assert!(of(&w, "eject").is_empty());
    assert_eq!(repairs(&w).len(), 1);
    let green = of(&w, "recheck").pop().unwrap();
    assert_eq!((&green["code"], &green["part"]), (&0.into(), &true.into()));
    let said = of(&w, "owed").pop().unwrap();
    let said = said["line"].as_str().unwrap();
    assert!(
        said.contains("is red in rust/crate_a test - mended since"),
        "{said}"
    );
    assert!(!stepped(&w, &reds, &|_| {}));
    assert_eq!(of(&w, "snapshot").len(), 1);
}

// Both parts in one crate: a change breaks another file's test of the crate `develop` is red in. The runs are red in both, and are read by
// the part's own case.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_part_in_the_crate_develop_is_red_in_is_told_by_its_own_case() {
    const A: &str = "thread 'a' panicked at crate_b/src/a.rs:1:1:\n\n";
    const BOTH: &str = "thread 'a' panicked at crate_b/src/a.rs:1:1:\n\nthread 'c' panicked at crate_b/src/c.rs:1:1:\n\n";
    let one_crate = |tree: &Path| {
        let bad = tree.join(BAD).exists() && !tree.join(MENDED).exists();
        vec![("rust/crate_b", "test", if bad { BOTH } else { A })]
    };
    let made = |tag: &str| {
        let w = World::new(tag);
        for f in [
            "rust/crate_b/Cargo.toml",
            "rust/crate_b/src/a.rs",
            "rust/crate_b/src/c.rs",
        ] {
            commit(&w.root, f, "[package]\n");
        }
        for r in [STAGING, DEVELOP, MAIN] {
            git(&w.root, &["update-ref", r, "HEAD"]);
        }
        w.hand_in("one.txt");
        let bad = w.hand_in(BAD);
        w.hand_in("three.txt");
        (w, bad)
    };
    let (w, bad) = made("check-part-crate");
    assert!(stepped(&w, &one_crate, &|_| {}));
    let ejects = of(&w, "eject");
    assert_eq!(ejects.len(), 1, "{ejects:?}");
    assert_eq!(ejects[0]["change"], bad.as_str());
    // mended on the tip, though the crate is still red there in develop's case
    let (w, _) = made("check-part-crate-mended");
    let once = std::cell::Cell::new(false);
    let mend = |target: &str| {
        if target != "rust-test" && !once.replace(true) {
            w.hand_in("rust/crate_b/src/d.rs");
            w.hand_in(MENDED);
        }
    };
    assert!(stepped(&w, &one_crate, &mend));
    assert!(of(&w, "eject").is_empty(), "{:?}", of(&w, "eject"));
}

// A part no crate's or suite's run answers is said to be left, and nothing is ejected for it.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_part_no_short_run_answers_is_said_to_be_left() {
    let (w, _) = world("check-part-unasked");
    let documented = |tree: &Path| {
        let mut out = reds(tree);
        for r in &mut out {
            if r.0 == "rust/crate_a" {
                r.1 = "format";
            }
        }
        out
    };
    assert!(stepped(&w, &documented, &|_| {}));
    assert!(of(&w, "eject").is_empty());
    assert!(prefix_runs(&w, "check-1").is_empty());
    let said = of(&w, "owed");
    let left = said.iter().filter(|l| {
        let line = l["line"].as_str().unwrap();
        line.contains("is red in rust/crate_a format too, which develop does not show")
    });
    assert_eq!(left.map(|l| &l["info"]).collect::<Vec<_>>(), [true]);
    // develop's part passes on the tip and its repair is closed: the part that was left is not answered by that
    let green = serde_json::json!({"id": "check-1", "snapshot": of(&w, "snapshot")[0]["snapshot"], "repair": "r1", "code": 0});
    crate::tier::line(&w.common, "recheck", &green).unwrap();
    let (own, ends) = (lines(&w.common), (w.tip(DEVELOP), w.tip(STAGING)));
    let red = |own: &[Value]| {
        super::super::red::held::unanswered(&w.common, &w.root, own, (&ends.0, &ends.1)).is_some()
    };
    assert!(red(&own));
    // answered where nothing was left
    let whole: Vec<Value> = own.into_iter().filter(|l| l["left"].is_null()).collect();
    assert!(!red(&whole));
}

// A part that is a hook suite's, red on another case in each run: its search stops, `develop` stays, and the part is said to be left.
// Asserts RED_CHARGED_TO_ITS_CAUSE.moving_suite_red_run_again.
#[test]
fn a_part_whose_suite_strays_is_said_to_be_left() {
    let (w, _) = world("check-part-stray");
    let d = w.tip(DEVELOP);
    let make = |tree: &Path, target: &str, attempt: &Path| {
        if target == "rust-test" {
            let at =
                karo_event_log::guards::event_log_hooks::now_stamp(std::time::SystemTime::now());
            let line = serde_json::json!({"ev": "Phase", "step": "test", "code": 1, "t0": at, "t1": at,
                "clone": tree.to_string_lossy(), "crates": ["rust/crate_b"]});
            let dir = w.common.join("karo-events");
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("_unassigned.jsonl"), format!("{line}\n")).unwrap();
        }
        if target.starts_with("hooks-test") {
            let case = if target == "hooks-test" {
                "case 1"
            } else {
                "case 12"
            };
            let mut text = std::fs::read_to_string(attempt).unwrap_or_default();
            text.push_str(&format!(
                "HOOK TESTS FAILED: karo-gate.sh.1 (whole log kept: /x)\n  FAIL  {case}\n"
            ));
            std::fs::write(attempt, text).unwrap();
        }
        2
    };
    assert!(stepped_by(&w, &["rust-test", "hooks-test"], &make));
    assert!(of(&w, "eject").is_empty() && of(&w, "rerun").is_empty());
    assert_eq!(prefix_runs(&w, "check-1").len(), 1);
    assert_eq!(w.tip(DEVELOP), d);
    let said = of(&w, "owed").pop().unwrap();
    let line = said["line"].as_str().unwrap();
    assert!(
        line.contains("is red in hooks karo-gate.sh too, which develop does not show"),
        "{line}"
    );
}

// A builder at work on `develop`'s repair, its turn held: a mend on the tip lets the snapshots go on, and the repair is left to its builder.
// Asserts RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again.
#[test]
fn a_mend_beside_the_repair_s_builder_lets_the_snapshots_go_on() {
    // the turn is a real lock, held by this test
    let (w, _) = broken(World::locked("check-part-worked"));
    assert!(stepped(&w, &reds, &|_| {}));
    let turn = crate::dispatch::run::one_path::turn(&w.common, "r1", 0.0);
    assert!(turn.is_some());
    removed(&w, BROKEN);
    assert!(stepped(&w, &reds, &|_| {}));
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    let open = karo_queue::builder_queue::repairs::open(&w.common);
    assert!(open.iter().any(|r| r.id == "r1"), "{open:?}");
}

// `develop`'s part is mended by a `[blocking]` hand-in that came while the snapshot ran: that part is left to the snapshot that holds the
// mend, no repair filed, and the other part's change is found and ejected all the same.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_part_beside_one_a_later_blocking_hand_in_mends_is_searched_for() {
    let (w, bad) = world("check-part-beyond");
    let cured = |tree: &Path| {
        let mut out = reds(tree);
        out.retain(|r| r.0 == "rust/crate_a" || !tree.join("uses.txt").exists());
        out
    };
    let once = std::cell::Cell::new(false);
    let cure = |_: &str| {
        if !once.replace(true) {
            super::cures::cure(&w, &[], &[]);
        }
    };
    assert!(stepped(&w, &cured, &cure));
    let ejects = of(&w, "eject");
    assert_eq!(ejects.len(), 1, "{ejects:?}");
    assert_eq!(ejects[0]["change"], bad.as_str());
    let said = of(&w, "owed");
    let ended = said.iter().filter_map(|l| l["line"].as_str());
    let ended: Vec<&str> = ended.filter(|l| l.contains("and so is develop")).collect();
    assert_eq!(ended.len(), 1, "{said:?}");
    assert!(!ended[0].contains("crate_a"), "{ended:?}");
    assert!(repairs(&w).iter().all(|(why, _)| why != "develop"));
    stepped(&w, &cured, &|_| {});
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
}

// Two suites red, both placed on the change of their hooks and both red before it: one on `develop` too, whose repair is filed, and one from
// an earlier change of the chain, which is searched for and ejected.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_spared_suite_develop_does_not_show_is_searched_for_beside_one_it_does() {
    const SUITES: [(&str, &str); 2] = [("one.sh", "docs/one.txt"), ("two.sh", "docs/two.txt")];
    let w = World::new("check-part-suites");
    commit(&w.root, SUITES[0].1, "x\n");
    for r in [STAGING, DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, "HEAD"]);
    }
    w.hand_in("three.txt");
    let bad = w.hand_in(SUITES[1].1);
    let hooks = SUITES.map(|(s, _)| format!("scripts/{s}"));
    let files = [
        (hooks[0].as_str(), "#!/bin/sh\n"),
        (hooks[1].as_str(), "#!/bin/sh\n"),
    ];
    let hook = super::waits::hand(&w, "T09", &files, &[]);
    let make = |tree: &Path, target: &str, attempt: &Path| {
        let mut text = std::fs::read_to_string(attempt).unwrap_or_default();
        let mut code = 0;
        for (suite, stale) in SUITES {
            let asked = target.contains(suite) || tree.join("scripts").join(suite).exists();
            if asked && tree.join(stale).exists() {
                text.push_str(&format!(
                    "HOOK TESTS FAILED: {suite} (whole log kept: /x)\n  FAIL  the list of {suite}\n"
                ));
                code = 2;
            }
        }
        std::fs::write(attempt, text).unwrap();
        code
    };
    assert!(stepped_by(&w, &["hooks-changed"], &make));
    let ejects = of(&w, "eject");
    assert_eq!(ejects.len(), 1, "{ejects:?}");
    assert_eq!(ejects[0]["change"], bad.as_str(), "never the hooks' {hook}");
    let develop = repairs(&w);
    assert_eq!(
        develop[0],
        ("develop".into(), serde_json::json!(["hooks one.sh"]))
    );
}
