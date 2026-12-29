// Work whose hand-in is already on origin/main, its box still open, is passed over and named as owed its tick - offered again, its
// builder would find it done - and so is a task built inside another's hand-in.

use super::*;

pub(super) use crate::testkit::git;

// An empty commit with `message`; its sha.
pub(super) fn commit(clone: &Path, message: &str) -> String {
    git(clone, &["add", "-A", "specs"]);
    git(clone, &["commit", "-q", "--allow-empty", "-m", message]);
    git(clone, &["rev-parse", "HEAD"])
}

pub(super) fn done(detail: &str, sha: &str) -> String {
    format!("{{\"utc\": \"2026-11-29T03:49:40Z\", \"event\": \"done\", \"tree\": \"/t\", \"detail\": \"{detail}\", \"commit\": \"{sha}\", \"handed_in\": true, \"base\": \"staged\"}}\n")
}

// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn the_2026_11_29_case_a_task_whose_hand_in_is_on_origin_main_is_passed_over_and_owed_its_tick() {
    let (_dir, clone) = world("on-main", &format!("461 all{WORDS}\n462 all{WORDS}\n"));
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/462-efficiency-backlog"), "- [ ] T533 disk\n- [ ] T301 disk\n- [ ] T550 [perf] faster, no line\n- [ ] T594 [bugfix] built, on main, its box open\n");
    let head = git(&clone, &["rev-parse", "HEAD"]);
    // T82's hand-in built T81 inside it, by the `Built here:` line that `make decide` holds
    let built = commit(
        &clone,
        "461 T82: a defect\n\nBuilt here: T81 - its policy\n",
    );
    let first = commit(&clone, "462 T550: its first half");
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    // T550's last hand-in is not on main: it is still offered
    let second = commit(&clone, "462 T550: its second half");
    put(
        &clone.join(".git/builder-pool.log"),
        &[
            done("462 T594", &head),
            done("461 T82", &built),
            done("462 T550", &first),
            done("462 T550", &second),
        ]
        .concat(),
    );
    let r = ranked(&clone, "");
    let offered = names(&r.work);
    for gone in ["462 T594", "461 T81", "461 T82"] {
        assert!(
            !offered.contains(&gone.to_owned()),
            "{gone} offered: {offered:?}"
        );
    }
    assert!(offered.contains(&"462 T550".to_owned()), "{offered:?}");
}

// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn the_tasks_owed_their_tick_are_named_with_the_form_read() {
    let (_dir, clone) = world("owed", &format!("461 all{WORDS}\n"));
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/462-efficiency-backlog"),
        "- [ ] T550 [perf] faster\n- [ ] T594 [bugfix] built, on main\n",
    );
    let x = git(&clone, &["rev-parse", "HEAD"]);
    let a = commit(
        &clone,
        "461 T82: a defect\n\nBuilt here: T81 - its policy\n",
    );
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let gone = "fedcba9876543210fedcba9876543210fedcba98";
    put(
        &clone.join(".git/builder-pool.log"),
        &[
            done("462 T594", &x),
            done("461 T82", &a),
            done("462 T550", gone),
            done("777 T1", &x),
        ]
        .concat(),
    );
    let r = ranked(&clone, "");
    let said: Vec<String> = r
        .owed
        .iter()
        .map(|o| format!("{}: {}", o.name(), o.why()))
        .collect();
    let short = |s: &str| s[..10].to_owned();
    assert_eq!(
        said,
        [
            format!(
                "461 T81: built inside 461 T82's hand-in {} (Built here: T81), on origin/main",
                short(&a)
            ),
            format!("461 T82: its done line's {} is on origin/main", short(&a)),
            format!("462 T594: its done line's {} is on origin/main", short(&x)),
        ]
    );
    // a commit the clone lacks (T550's) is never on main; no origin/main: nothing is owed and the work is offered
    git(&clone, &["update-ref", "-d", "refs/remotes/origin/main"]);
    let r = ranked(&clone, "");
    assert!(r.owed.is_empty());
    assert!(names(&r.work).contains(&"462 T594".to_owned()));
}

// The `Built here:` form of a task built inside another's hand-in, read from a commit's own words; a mention is none.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_hand_in_s_message_names_a_task_built_inside_it_by_its_built_here_line_and_a_mention_by_none() {
    let t = |key: &str, m: &str| -> Vec<String> {
        super::super::on_main::inside(key, m)
            .into_iter()
            .map(|(k, t, f)| format!("{k} {t} [{f}]"))
            .collect()
    };
    assert_eq!(
        t("464", "464 T24, T23: audit entries\n\nBuilt here: T23 - rust/guard/shared/lane/src/tiers.rs module doc restated\n"),
        ["464 T23 [Built here: T23]"]
    );
    assert_eq!(
        t("464", "Built here: T7, and T8; - two\n"),
        ["464 T7 [Built here: T7]", "464 T8 [Built here: T8]"]
    );
    assert!(t("464", "closes the box; T38 named here, not ticked\n").is_empty());
}

// A bare `S123` is the standalone task, as `standalone:S123` is: no feature has an `S` id. It would catch a feature's hand-in reading one
// as its own, its tick then refused for want of a plan section (503 T72 with S1383), and its box, still open once landed, owed no tick.
// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_bare_standalone_id_is_the_standalone_task_whatever_feature_hands_it_in() {
    use super::super::on_main::inside;
    let got = inside(
        "503",
        "Built here: S1383 and T7\nBuilt here: standalone:S9\n",
    );
    let got: Vec<String> = got.iter().map(|(k, t, _)| format!("{k} {t}")).collect();
    assert_eq!(got, ["standalone S1383", "503 T7", "standalone S9"]);
    // one feature's `done` line, then one that spans two
    for (tag, rest) in [
        (
            "alone",
            "503 T72\", \"also\": [\"S1383\"], \"handed_in\": true",
        ),
        (
            "spans",
            "503 503:T72,481:T05\", \"also\": [\"S1383\"], \"repair_of\": \"r1\"",
        ),
    ] {
        let (_dir, clone) = world(
            &format!("bare-standalone-{tag}"),
            &format!("503 all{WORDS}\n"),
        );
        let done = commit(&clone, "503 T72: the work\n\nBuilt here: S1383 - its fix\n");
        git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        let line = format!("{{\"utc\": \"2026-12-25T19:36:53Z\", \"event\": \"done\", \"tree\": \"/t\", \"commit\": \"{done}\", \"detail\": \"{rest}}}\n");
        put(&clone.join(".git/builder-pool.log"), &line);
        let open_of = |k: &str| match k {
            "standalone" => vec!["S1383".to_owned()],
            _ => Vec::new(),
        };
        let owed =
            crate::builder_queue::policy::on_main::read(&clone, &clone.join(".git"), &open_of);
        let got: Vec<String> = owed.iter().map(super::super::on_main::Owed::name).collect();
        assert_eq!(got, ["standalone S1383"], "{tag}");
    }
}

// A hand-in's prose that QUOTES "closes ..." names nothing built, as in the message below. Only the tools' own form, a `Built
// here:` line, is read.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn prose_quoting_closes_or_and_names_no_task_built_inside_the_hand_in() {
    let t = |m: &str| super::super::on_main::inside("468", m);
    let c8542339d0 = "468 T112: f182 answered - 472 T36's line names its own hand-in 7a1b3f3593 as what built it\n\nDecisions:\n- Restated the record (constitution XIV), not the code: a note on T36's line, so a reader of the fix-up's 'closes 472 T36's warning' finds where the box is closed.\n";
    assert!(t(c8542339d0).is_empty());
    assert!(t("464 T45: lane-13's fix-up carried; closes 464 T38 (the same lint)\n").is_empty());
    assert!(t("Closes T9.\n464 T20 (and T32's fix): a red tier review\n").is_empty());
    assert_eq!(t("x\n\nBuilt here: T5 - the half\n").len(), 1);
}

// Would catch: git asked where the hand-in of every finished task of an open feature stands, over 2,000 of them on 2026-12-28, or one that
// built an open task inside another's hand-in left out.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn git_is_asked_where_the_hand_ins_of_open_tasks_stand_and_no_others() {
    let (_dir, clone) = world("asked-place", &format!("462 all{WORDS}\n"));
    let own = commit(&clone, "462 T1: its own");
    let finished = commit(&clone, "462 T2: finished");
    let around = commit(&clone, "462 T3: finished\n\nBuilt here: T4 - beside it\n");
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let log = [
        done("462 T1", &own),
        done("462 T2", &finished),
        done("462 T3", &around),
    ];
    put(&clone.join(".git/builder-pool.log"), &log.concat());
    let open_of = |k: &str| match k {
        "462" => vec!["T1".to_owned(), "T4".to_owned()],
        _ => Vec::new(),
    };
    let walked = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let seen = std::rc::Rc::clone(&walked);
    let answers = std::rc::Rc::new(move |cmd: &std::process::Command, _: &str| {
        let args: Vec<_> = cmd.get_args().map(|a| a.to_string_lossy()).collect();
        if args.iter().any(|a| a == "rev-list") {
            seen.borrow_mut()
                .extend(args.iter().map(ToString::to_string));
        }
        None
    });
    let before = karo_os::spawn::answering(Some(answers));
    let owed = crate::builder_queue::policy::on_main::read(&clone, &clone.join(".git"), &open_of);
    karo_os::spawn::answering(before);
    let got: Vec<String> = owed.iter().map(super::super::on_main::Owed::name).collect();
    assert_eq!(got, ["462 T1", "462 T4"]);
    let asked = |c: &String| walked.borrow().contains(c);
    assert_eq!(
        (asked(&own), asked(&finished), asked(&around)),
        (true, false, true)
    );
}

// A hand-in ejected from staging by a revert, both of them then on origin/main, is not on main for this rule: its task is offered,
// not owed its tick.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn an_ejected_hand_in_reverted_onto_origin_main_is_not_owed_its_tick() {
    let (_dir, clone) = world("ejected", &format!("462 all{WORDS}\n"));
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/462-efficiency-backlog"),
        "- [ ] T570 [bugfix] handed in, ejected by a revert\n",
    );
    let failed = commit(&clone, "462 T570: the hand-in the lane ejected");
    let revert = commit(&clone, "Revert \"462 T570\"");
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    put(
        &clone.join(".git/builder-pool.log"),
        &done("462 T570", &failed),
    );
    let lane = clone.join(".git/karo-lane/lane.jsonl");
    let log = [
        std::fs::read_to_string(&lane).unwrap(),
        format!("{{\"event\": \"revert\", \"branch\": \"refs/heads/staging\", \"reverted\": \"{failed}\", \"to\": \"{revert}\", \"with\": []}}\n"),
        format!("{{\"event\": \"eject\", \"batch\": \"check-32\", \"change\": \"{failed}\", \"repair\": \"r31\", \"revert\": \"{revert}\"}}\n"),
        format!("{{\"event\": \"snapshot\", \"tier\": \"check\", \"id\": \"check-33\", \"changes\": [\"{failed}\", \"{revert}\"]}}\n"),
    ]
    .concat();
    put(&lane, &log);
    let r = ranked(&clone, "");
    assert!(r.owed.is_empty(), "{:?}", r.owed);
    let offered = names(&r.work);
    assert!(offered.contains(&"462 T570".to_owned()), "{offered:?}");
}

// Under the staged tiers a task whose last hand-in is on `staging` or `develop` but not origin/main is passed over. A box ticks
// inside its hand-in and no promotion ticks one, so one on `develop`, its box left open, is owed its TICK, whether
// or not `staging` (which holds `develop`) holds it too; one on `staging` alone is listed apart, owed its promotion.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn the_2026_11_30_case_a_hand_in_on_develop_is_owed_its_tick_and_one_on_staging_alone_its_promotion(
) {
    let (_dir, clone) = world("staged", &format!("461 all{WORDS}\n462 all{WORDS}\n"));
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/462-efficiency-backlog"), "- [ ] T582 [bugfix] on develop\n- [ ] T604 [bugfix] on staging\n- [ ] T611 [bugfix] on main\n- [ ] T700 [bugfix] in no branch\n");
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/461-landing-lane"), "- [ ] T207 [bugfix] on develop\n- [ ] T210 [bugfix] built inside T207\n- [ ] T300 [bugfix] real work\n");
    git(&clone, &["add", "-A"]);
    let main = commit(&clone, "462 T611: landed");
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let develop = commit(
        &clone,
        "461 T207: on develop\n\nBuilt here: T210 - beside it\n",
    );
    let second = commit(&clone, "462 T582: on develop");
    git(&clone, &["update-ref", "refs/heads/develop", "HEAD"]);
    let staging = commit(&clone, "462 T604: on staging only");
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    let nowhere = commit(&clone, "462 T700: handed in nowhere yet");
    git(&clone, &["update-ref", "refs/heads/staging", &staging]);
    put(
        &clone.join(".git/builder-pool.log"),
        &[
            done("462 T611", &main),
            done("461 T207", &develop),
            done("462 T582", &second),
            done("462 T604", &staging),
            done("462 T700", &nowhere),
        ]
        .concat(),
    );
    let (r, asks) = crate::testkit::branch_asks(|| ranked(&clone, ""));
    // Would catch: a reader of the ranking that asks git for itself where a branch stands, as this one did
    for branch in ["refs/heads/staging", "refs/heads/develop"] {
        let times = asks.iter().filter(|a| *a == branch).count();
        assert_eq!(times, 1, "{asks:?}");
    }
    let offered = names(&r.work);
    for gone in ["461 T207", "461 T210", "462 T582", "462 T604", "462 T611"] {
        assert!(
            !offered.contains(&gone.to_owned()),
            "{gone} offered: {offered:?}"
        );
    }
    for kept in ["461 T300", "462 T700"] {
        assert!(offered.contains(&kept.to_owned()), "{kept}: {offered:?}");
    }
    let said: Vec<String> = r
        .owed
        .iter()
        .map(|o| format!("{} {}: {}", o.promotion(), o.name(), o.why()))
        .collect();
    let short = |s: &str| s[..10].to_owned();
    assert_eq!(
        said,
        [
            format!(
                "false 461 T207: its done line's {} is on develop",
                short(&develop)
            ),
            format!(
                "false 461 T210: built inside 461 T207's hand-in {} (Built here: T210), on develop",
                short(&develop)
            ),
            format!(
                "false 462 T582: its done line's {} is on develop",
                short(&second)
            ),
            format!(
                "true 462 T604: its done line's {} is on staging, not yet on develop",
                short(&staging)
            ),
            format!(
                "false 462 T611: its done line's {} is on origin/main",
                short(&main)
            ),
        ]
    );
    // develop ahead of a staging that lacks it (staging reset): the hand-in is on develop all the same
    git(&clone, &["update-ref", "refs/heads/staging", &main]);
    let r = ranked(&clone, "");
    let on: Vec<String> = r
        .owed
        .iter()
        .map(|o| format!("{}: {}", o.name(), o.why()))
        .collect();
    assert!(
        on.contains(&format!(
            "462 T582: its done line's {} is on develop",
            short(&second)
        )),
        "{on:?}"
    );
    assert!(names(&r.work).contains(&"462 T604".to_owned()));
}

// A repair spanning features (`462 T621,464:T82`) is 464 T82's last hand-in, so its landing on main owes 464's T82 its tick, keyed
// `(464, T82)` - not `(462, 464:T82)`, which would leave the ejected 464 T82 hand-in last.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_spanning_repair_on_main_owes_the_other_feature_s_task_its_tick() {
    use karo_lane::lane_log::HandIn;
    let h = |feature: &str, tasks: &[&str], commit: &str| HandIn {
        feature: feature.into(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        commit: commit.into(),
        at: String::new(),
        repair_of: None,
        build_half: false,
    };
    let hand_ins = [
        h("464", &["T82"], "a1"),
        h("462", &["T621", "464:T82"], "b2"),
    ];
    let open: BTreeMap<String, Vec<String>> = [
        ("462".to_owned(), vec!["T621".to_owned()]),
        ("464".to_owned(), vec!["T82".to_owned()]),
    ]
    .into();
    let at: BTreeMap<String, super::super::on_main::At> =
        [("b2".to_owned(), super::super::on_main::At::Main)].into();
    let owed = super::super::on_main::owed(
        &hand_ins,
        &open,
        &BTreeMap::new(),
        &at,
        &BTreeMap::new(),
        &BTreeMap::new(),
    );
    let named: Vec<String> = owed
        .iter()
        .map(|o| format!("{} {} {}", o.key, o.task, o.commit))
        .collect();
    assert_eq!(named, ["462 T621 b2", "464 T82 b2"]);
    // a message's `Built here:` names no task the hand-in hands in itself, by its own feature
    let messages: BTreeMap<String, String> =
        [("b2".to_owned(), "462 T621\n\nBuilt here: T621\n".to_owned())].into();
    let owed = super::super::on_main::owed(
        &hand_ins,
        &open,
        &messages,
        &at,
        &BTreeMap::new(),
        &BTreeMap::new(),
    );
    assert!(owed.iter().all(|o| o.inside.is_none()), "{owed:?}");
}

// A hand-in on staging with an `eject` line whose revert could not be made stands, and `make repair-moot` answers that line's
// repair moot. So a moot answers its eject: the hand-in is not read as ejected, and its built task is not offered again.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn the_2026_12_02_case_a_hand_in_whose_eject_was_answered_moot_is_owed_its_promotion() {
    let (_dir, clone) = world("mooted", &format!("462 all{WORDS}\n"));
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/462-efficiency-backlog"), "- [ ] T702 [bugfix] on staging, its eject answered moot\n- [ ] T703 [bugfix] on staging, ejected, not moot\n");
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let mooted = commit(&clone, "462 T702: on staging");
    let ejected = commit(&clone, "462 T703: on staging");
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    let moot = format!("{{\"utc\": \"2026-12-02T11:48:47Z\", \"event\": \"moot\", \"repair_of\": \"r142\", \"moot\": \"its reds were fixed in r141\", \"detail\": \"462 T702\", \"changes\": [\"{mooted}\"], \"handed\": [\"462 T702\"]}}\n");
    put(
        &clone.join(".git/builder-pool.log"),
        &[done("462 T702", &mooted), done("462 T703", &ejected), moot].concat(),
    );
    let lane = clone.join(".git/karo-lane/lane.jsonl");
    let log = [
        std::fs::read_to_string(&lane).unwrap(),
        format!("{{\"event\": \"eject\", \"batch\": \"check-668\", \"change\": \"{mooted}\", \"repair\": \"r142\", \"why\": \"revert\"}}\n"),
        format!("{{\"event\": \"eject\", \"batch\": \"check-668\", \"change\": \"{ejected}\", \"repair\": \"r143\", \"why\": \"revert\"}}\n"),
    ]
    .concat();
    put(&lane, &log);
    let r = ranked(&clone, "");
    let offered = names(&r.work);
    assert!(!offered.contains(&"462 T702".to_owned()), "{offered:?}");
    assert!(offered.contains(&"462 T703".to_owned()), "{offered:?}");
    let owed: Vec<String> = r
        .owed
        .iter()
        .map(|o| format!("{} {:?}", o.name(), o.at))
        .collect();
    assert_eq!(owed, ["462 T702 Staging"]);
}

// A moot answers its batch's `landed` list too: an ejection is written twice, as an `eject` line and in the `"ejected"` list of its
// batch's `landed` line. Where the revert was never made and the repair was answered moot, the change reached origin/main, and
// reading either as an ejection would offer built work again. A change ejected beside it, not moot, stays ejected.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn the_2026_12_05_case_a_moot_answers_its_batch_s_landed_ejected_list_too() {
    let (_dir, clone) = world("mooted-landed", &format!("462 all{WORDS}\n"));
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/462-efficiency-backlog"), "- [ ] T149 [bugfix] on main, its eject answered moot\n- [ ] T150 [bugfix] ejected beside it, not moot\n");
    let mooted = commit(&clone, "462 T149: on main, unreverted");
    let ejected = commit(&clone, "462 T150: ejected beside it");
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let moot = format!("{{\"utc\": \"2026-12-05T05:15:58Z\", \"event\": \"moot\", \"repair_of\": \"r228\", \"moot\": \"already built - unreverted on main\", \"detail\": \"462 T149\", \"changes\": [\"{mooted}\"], \"handed\": [\"462 T149\"]}}\n");
    put(
        &clone.join(".git/builder-pool.log"),
        &[done("462 T149", &mooted), done("462 T150", &ejected), moot].concat(),
    );
    let lane = clone.join(".git/karo-lane/lane.jsonl");
    let log = [
        std::fs::read_to_string(&lane).unwrap(),
        format!("{{\"event\": \"eject\", \"batch\": \"lane-171\", \"change\": \"{mooted}\", \"repair\": \"r228\", \"why\": \"revert\"}}\n"),
        format!("{{\"event\": \"eject\", \"batch\": \"lane-171\", \"change\": \"{ejected}\", \"repair\": \"r227\", \"why\": \"revert\"}}\n"),
        format!("{{\"event\": \"landed\", \"batch\": \"lane-171\", \"landed\": [], \"ejected\": [\"{ejected}\", \"{mooted}\"]}}\n"),
    ]
    .concat();
    put(&lane, &log);
    let r = ranked(&clone, "");
    let offered = names(&r.work);
    assert!(!offered.contains(&"462 T149".to_owned()), "{offered:?}");
    assert!(offered.contains(&"462 T150".to_owned()), "{offered:?}");
    let owed: Vec<String> = r
        .owed
        .iter()
        .map(|o| format!("{} {:?}", o.name(), o.at))
        .collect();
    assert_eq!(owed, ["462 T149 Main"]);
}

// THE ONE READER over the clone's own logs gives the same owed list as the ranking's: the ranking reads the logs once and asks
// `read_from`, the escalation guard's deferral rule asks `read`.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn the_one_reader_reads_the_pool_s_log_itself_as_the_ranking_does() {
    let (_dir, clone) = world("owed-read", &format!("462 all{WORDS}\n"));
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/462-efficiency-backlog"),
        "- [ ] T594 [bugfix] built, on main\n",
    );
    let x = git(&clone, &["rev-parse", "HEAD"]);
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    put(&clone.join(".git/builder-pool.log"), &done("462 T594", &x));
    let open_of = |k: &str| -> Vec<String> {
        if k == "462" {
            vec!["T594".to_owned()]
        } else {
            Vec::new()
        }
    };
    let owed = crate::builder_queue::policy::on_main::read(&clone, &clone.join(".git"), &open_of);
    let named: Vec<String> = owed
        .iter()
        .map(crate::builder_queue::policy::on_main::Owed::name)
        .collect();
    assert_eq!(
        named,
        ranked(&clone, "")
            .owed
            .iter()
            .map(crate::builder_queue::policy::on_main::Owed::name)
            .collect::<Vec<_>>()
    );
    assert_eq!(named, ["462 T594"]);
}

// A measurement's hand-in on main completes only what its `Completes:` line names and no `Leaves open:` line does - the reading the
// lane's owed tick takes, so `make builder-next` names no left-open task as owed its tick. A task built inside it is read the same
// way; a fix's message (neither line) completes every task.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_measurement_s_left_open_task_on_main_is_not_owed_its_tick() {
    use super::super::on_main::{owed, At};
    use karo_lane::lane_log::HandIn;
    let h = |tasks: &[&str], commit: &str| HandIn {
        feature: "461".into(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        commit: commit.into(),
        at: String::new(),
        repair_of: None,
        build_half: false,
    };
    let hand_ins = [h(&["T92", "T148"], "m1"), h(&["T30"], "f1")];
    let ids = |t: &[&str]| t.iter().map(|t| (*t).to_owned()).collect::<Vec<_>>();
    let open: BTreeMap<String, Vec<String>> = [(
        "461".to_owned(),
        // T148's rest T206 is open (a rest closed would make T148 owed)
        ids(&["T92", "T148", "T150", "T30", "T31", "T206"]),
    )]
    .into();
    let messages: BTreeMap<String, String> = [
        (
            "m1".to_owned(),
            "461 T92,T148: read\n\nCompletes: T92\nLeaves open: T148 (ARISEN) -> T206\nBuilt here: T150\n".to_owned(),
        ),
        ("f1".to_owned(), "461 T30: fixed\n\nBuilt here: T31\n".to_owned()),
    ]
    .into();
    let at: BTreeMap<String, At> =
        [("m1".to_owned(), At::Main), ("f1".to_owned(), At::Main)].into();
    let named: Vec<String> = owed(
        &hand_ins,
        &open,
        &messages,
        &at,
        &BTreeMap::new(),
        &BTreeMap::new(),
    )
    .iter()
    .map(|o| format!("{} {}", o.task, o.commit))
    .collect();
    assert_eq!(named, ["T92 m1", "T30 f1", "T31 f1"]);
}

// A spanning hand-in (462 T5,464:T5) whose message completes `T5` owes 462's T5 its tick, not 464's: a bare id of its message is
// its own feature's.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_spanning_hand_in_s_bare_completes_id_owes_its_own_feature_s_task_alone() {
    use super::super::on_main::{owed, At};
    let hand_ins = [karo_lane::lane_log::HandIn {
        feature: "462".into(),
        tasks: vec!["T5".into(), "464:T5".into()],
        commit: "s1".into(),
        at: String::new(),
        repair_of: None,
        build_half: false,
    }];
    let five = || vec!["T5".to_owned()];
    let open: BTreeMap<String, Vec<String>> =
        // 464 T5's rest 464:T9 is open (a rest closed would make 464 T5 owed)
        [("462".to_owned(), five()), ("464".to_owned(), vec!["T5".to_owned(), "T9".to_owned()])].into();
    let messages: BTreeMap<String, String> = [(
        "s1".to_owned(),
        "462 T5,464:T5: read\n\nCompletes: T5\nLeaves open: 464:T5 -> 464:T9".to_owned(),
    )]
    .into();
    let at: BTreeMap<String, At> = [("s1".to_owned(), At::Main)].into();
    let named: Vec<String> = owed(
        &hand_ins,
        &open,
        &messages,
        &at,
        &BTreeMap::new(),
        &BTreeMap::new(),
    )
    .iter()
    .map(|o| format!("{} {}", o.key, o.task))
    .collect();
    assert_eq!(named, ["462 T5"]);
}

// A late note's box `T<n><letter>` (`tick/late.rs`) is a task to each reader of an id - the ranking's (its open boxes, so `make
// builder-next` ranks it), a `Built here:` line's and a `Completes:` line's. Two letters, or a capital, are none.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_late_note_s_lettered_box_is_a_task_to_the_queue_built_here_and_completes() {
    use karo_text::py_text::is_task;
    assert!(is_task("T07a") && is_task("T7"));
    assert!(!is_task("T07ab") && !is_task("T07A") && !is_task("Ta") && !is_task("T"));
    let t = |m: &str| -> Vec<String> {
        super::super::on_main::inside("481", m)
            .into_iter()
            .map(|(k, t, f)| format!("{k} {t} [{f}]"))
            .collect()
    };
    assert_eq!(
        t("Built here: T07a - the late note's box\n"),
        ["481 T07a [Built here: T07a]"]
    );
    assert_eq!(
        t("Built here: T07a's and T8, - two\n"),
        ["481 T07a [Built here: T07a]", "481 T8 [Built here: T8]"]
    );
    assert!(t("Built here: T07ab - none\n").is_empty());
    assert_eq!(
        super::super::completes::ids("Completes: T07a, 481:T07b, T07ab"),
        ["T07a", "T07b"]
    );
}

// A batch fix-up's `done` line (`repair_of`, no `handed_in`) is no hand-in, but its message's `Built here:` lines are read as any
// hand-in's - the task it built is owed its tick on main, named by its repair. The fix-up's own tasks stay their own hand-ins'.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_fix_up_s_built_here_line_is_read_though_its_done_line_is_no_hand_in() {
    let (_dir, clone) = world("fix-up-built", &format!("477 all{WORDS}\n"));
    let own = commit(&clone, "477 T121: the task\n");
    let fix = commit(
        &clone,
        "fix-up of lane-283\n\nBuilt here: T22 - the wording\n",
    );
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let fix_up = format!("{{\"utc\": \"u2\", \"event\": \"done\", \"tree\": \"/t\", \"detail\": \"477 477:T121\", \"commit\": \"{fix}\", \"repair_of\": \"r342\"}}\n");
    put(
        &clone.join(".git/builder-pool.log"),
        &format!("{}{fix_up}", done("477 T121", &own)),
    );
    let open_of = |k: &str| -> Vec<String> {
        if k == "477" {
            vec!["T121".to_owned(), "T22".to_owned()]
        } else {
            Vec::new()
        }
    };
    let owed = crate::builder_queue::policy::on_main::read(&clone, &clone.join(".git"), &open_of);
    let got: Vec<(String, String)> = owed.iter().map(|o| (o.name(), o.commit.clone())).collect();
    assert_eq!(
        got,
        [
            ("477 T121".to_owned(), own),
            ("477 T22".to_owned(), fix.clone())
        ]
    );
    let short = &fix[..10];
    assert_eq!(
        owed[1].why(),
        format!("built inside 477 fix-up r342's hand-in {short} (Built here: T22), on origin/main")
    );
}

// A fix-up's `done` line spans features - here 477's tasks and `481:T05` - so its `Built here:` ids are read under their own
// feature: `481:T22` is 481's T22 (not 477's, whose T22 is open and unbuilt), and a bare id is read under the one feature of the
// line whose open box has it - none where two do.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_fix_up_spanning_features_reads_481_t22_under_481_and_a_bare_id_only_where_one_feature_has_it()
{
    use super::super::on_main::{inside, task_at};
    let (_dir, clone) = world("fix-up-spans", &format!("477 all{WORDS}\n"));
    let fix = commit(
        &clone,
        "fix-up of lane-283\n\nBuilt here: 481:T22 - the wording\nBuilt here: T09 - 481's alone\nBuilt here: T30 - both open\nBuilt here: T40 - 477's alone\n",
    );
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let r342 = "477 477:T121,477:T106,477:T128,477:T126,477:T127,477:T131,477:T129,477:T133,477:T132,477:T134,477:T130,481:T05,477:T135";
    let line = format!("{{\"utc\": \"2026-12-07T19:36:53Z\", \"event\": \"done\", \"tree\": \"/t\", \"detail\": \"{r342}\", \"commit\": \"{fix}\", \"repair_of\": \"r342\"}}\n");
    put(&clone.join(".git/builder-pool.log"), &line);
    let open_of = |k: &str| -> Vec<String> {
        let ids: &[&str] = match k {
            "477" => &["T22", "T30", "T40"],
            "481" => &["T09", "T22", "T30"],
            _ => &[],
        };
        ids.iter().map(|t| (*t).to_owned()).collect()
    };
    let owed = crate::builder_queue::policy::on_main::read(&clone, &clone.join(".git"), &open_of);
    let got: Vec<String> = owed.iter().map(super::super::on_main::Owed::name).collect();
    assert_eq!(got, ["477 T40", "481 T09", "481 T22"]);
    let short = &fix[..10];
    assert_eq!(
        owed[2].why(),
        format!(
            "built inside 477 fix-up r342's hand-in {short} (Built here: 481:T22), on origin/main"
        )
    );
    // the reading of one word: another feature's id, its marks after it; a feature that is no digits names none
    assert_eq!(
        task_at("481:T22's"),
        Some((Some("481".to_owned()), "T22".to_owned()))
    );
    assert_eq!(task_at("T23:"), Some((None, "T23".to_owned())));
    assert_eq!(task_at("x1:T5"), None);
    assert_eq!(
        inside("477", "Built here: 481:T22 and T7\n"),
        [
            (
                "481".to_owned(),
                "T22".to_owned(),
                "Built here: 481:T22".to_owned()
            ),
            (
                "477".to_owned(),
                "T7".to_owned(),
                "Built here: T7".to_owned()
            )
        ]
    );
    // the leading feature with no open box: the fix-up is read for 481's; a done line with no commit names no feature
    put(
        &clone.join(".git/builder-pool.log"),
        &format!("{{\"event\": \"done\", \"detail\": \"477 T1\"}}\n{line}"),
    );
    let only_481 = |k: &str| if k == "481" { open_of(k) } else { Vec::new() };
    let owed = crate::builder_queue::policy::on_main::read(&clone, &clone.join(".git"), &only_481);
    let got: Vec<String> = owed.iter().map(super::super::on_main::Owed::name).collect();
    assert_eq!(got, ["481 T09", "481 T22", "481 T30"]);
}

// A bare `Built here: T40` of a fix-up spanning 477 and 481 is ambiguous where both features have a T40 at all, open or ticked
// (tasks.md and tasks-done.md as origin/main or staging holds them): nothing is owed. Read among the open boxes alone, it would
// become 477's once 481's T40 is ticked, and the lane's owed tick (`owed_tick.rs`) would tick an unbuilt task. Where only one
// feature has it, ticked, it is that one's, and nothing is owed either.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_spanning_fix_up_s_bare_id_ticked_in_one_feature_and_open_in_another_owes_nothing() {
    let (_dir, clone) = world("fix-up-ticked", &format!("477 all{WORDS}\n"));
    put(
        &clone.join("specs/open/features/481-x/tasks-done.md"),
        "# Done\n\n- [x] T40 built by the fix-up, ticked by hand\n- [x] T41 built by the fix-up\n",
    );
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/477-lane-builder-followups"),
        "- [ ] T40 open, unbuilt\n- [ ] T42 open, built by the fix-up\n",
    );
    git(&clone, &["add", "specs"]);
    let fix = commit(
        &clone,
        "fix-up of lane-24\n\nBuilt here: T40 - 481's\nBuilt here: T41 - 481's alone, ticked\nBuilt here: T42 - 477's alone\n",
    );
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let line = format!("{{\"utc\": \"u\", \"event\": \"done\", \"tree\": \"/t\", \"detail\": \"477 477:T121,481:T05\", \"commit\": \"{fix}\", \"repair_of\": \"r9\"}}\n");
    put(&clone.join(".git/builder-pool.log"), &line);
    let open_of = |k: &str| -> Vec<String> {
        if k == "477" {
            vec!["T40".to_owned(), "T42".to_owned()]
        } else {
            Vec::new()
        }
    };
    let owed = crate::builder_queue::policy::on_main::read(&clone, &clone.join(".git"), &open_of);
    let got: Vec<String> = owed.iter().map(super::super::on_main::Owed::name).collect();
    assert_eq!(got, ["477 T42"]);
}

// A task whose last hand-in, on a branch, leaves it open with its rest filed as a task still open (`Leaves open: T250 -> T254`)
// waits on that task: a brief of it would build the rest's work again. Its rest ticked, it is owed its tick or
// promotion. A hand-in on no branch yet (not on staging) holds nothing.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn the_2026_12_09_case_a_task_left_open_with_its_rest_filed_waits_on_that_rest() {
    let (_dir, clone) = world("left-open", &format!("461 all{WORDS}\n462 all{WORDS}\n"));
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/462-efficiency-backlog"), "- [ ] T250 [bugfix] its LANDING= half built\n- [ ] T254 [bugfix] its hand-in half\n- [ ] T122 [bugfix] readers\n- [x] T246 [bugfix] the rest, built\n- [ ] T260 [bugfix] its ARISEN form\n- [ ] T262 [bugfix] its rest\n- [ ] T270 [bugfix] on no branch\n- [ ] T271 [bugfix] its rest\n- [ ] T272 [bugfix] its rest filed in 461\n");
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let left = commit(
        &clone,
        "462 T250: LANDING=\n\nCompletes: T250\nLeaves open: T250 -> T254\n",
    );
    let rest_done = commit(&clone, "462 T122: readers\n\nLeaves open: T122 -> T246\n");
    // a rest filed in 461, a feature no hand-in of the log names, is read from 461's own boxes
    let across = commit(&clone, "462 T272: part\n\nLeaves open: T272 -> 461:T82\n");
    let queued = commit(
        &clone,
        "462 T260: part\n\nLeaves open: T260 (ARISEN) -> T262\n",
    );
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    let nowhere = commit(&clone, "462 T270: part\n\nLeaves open: T270 -> T271\n");
    git(&clone, &["update-ref", "refs/heads/staging", &queued]);
    put(
        &clone.join(".git/builder-pool.log"),
        &[
            done("462 T250", &left),
            done("462 T122", &rest_done),
            done("462 T272", &across),
            done("462 T260", &queued),
            done("462 T270", &nowhere),
        ]
        .concat(),
    );
    let r = ranked(&clone, "");
    let offered = names(&r.work);
    // T122, its rest T246 ticked, is done - owed its promotion (its hand-in on staging alone), not offered
    for gone in ["462 T250", "462 T260", "462 T272", "462 T122"] {
        assert!(
            !offered.contains(&gone.to_owned()),
            "{gone} offered: {offered:?}"
        );
    }
    let owed: Vec<String> = r
        .owed
        .iter()
        .map(|o| format!("{} {}", o.name(), o.promotion()))
        .collect();
    assert_eq!(owed, ["462 T122 true"]);
    for kept in ["462 T254", "462 T262", "462 T270", "462 T271"] {
        assert!(offered.contains(&kept.to_owned()), "{kept}: {offered:?}");
    }
    let why = |n: &str| r.passed.iter().find(|p| p.name == n).map(|p| p.why.clone());
    assert_eq!(
        why("462 T250").as_deref(),
        Some(
            format!(
                "its hand-in {} says Leaves open: T250 -> T254, so it waits on T254",
                &left[..10]
            )
            .as_str()
        )
    );
    assert!(why("462 T260").is_some_and(|w| w.contains("waits on T262")));
    assert!(why("462 T272").is_some_and(|w| w.contains("waits on 461:T82")));
}

// A `Leaves open:` line's ids keep their own feature, a bare one the hand-in's. A rest filed in another feature (`-> 461:T254`) is
// that feature's task: 462 T250, its rest 461's T254 closed, waits on nothing, though 462 has an unrelated T254 open; 462 T260
// waits on 461 T262, open in 461 alone. A spanning hand-in's bare `T281` is 462's, so 464 T281 waits on nothing.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_rest_filed_in_another_feature_is_looked_up_in_that_feature() {
    use super::super::on_main::{left, At};
    use karo_lane::lane_log::HandIn;
    let v = |t: &[&str]| t.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let hand_in = |tasks: &[&str], commit: &str| HandIn {
        feature: "462".to_owned(),
        tasks: v(tasks),
        commit: commit.to_owned(),
        at: String::new(),
        repair_of: None,
        build_half: false,
    };
    let hand_ins = [
        hand_in(&["T250"], "c250"),
        hand_in(&["T260"], "c260"),
        hand_in(&["T281", "464:T281"], "c281"),
        hand_in(&["T290"], "c290"),
    ];
    let open: BTreeMap<String, Vec<String>> = [
        ("462", v(&["T250", "T254", "T260", "T281", "T282", "T290"])),
        ("461", v(&["T262", "T291"])),
        ("464", v(&["T281", "T282"])),
    ]
    .into_iter()
    .map(|(k, ids)| (k.to_owned(), ids))
    .collect();
    let messages: BTreeMap<String, String> = [
        ("c250", "Leaves open: T250 -> 461:T254"),
        ("c260", "Leaves open: T260 -> 461:T262"),
        ("c281", "Leaves open: T281 -> T282"),
        ("c290", "Leaves open: 462:T290 -> 461:T291, T254"),
    ]
    .into_iter()
    .map(|(c, m)| (c.to_owned(), m.to_owned()))
    .collect();
    let at: BTreeMap<String, At> = ["c250", "c260", "c281", "c290"]
        .into_iter()
        .map(|c| (c.to_owned(), At::Staging))
        .collect();
    let got: Vec<(String, Vec<String>)> = left(&hand_ins, &open, &messages, &at)
        .into_iter()
        .map(|l| (l.name(), l.rest))
        .collect();
    assert_eq!(
        got,
        [
            ("462 T260".to_owned(), v(&["461:T262"])),
            ("462 T281".to_owned(), v(&["T282"])),
            ("462 T290".to_owned(), v(&["461:T291", "T254"])),
        ]
    );
}

// A task its placed hand-in leaves open is owed its tick once every rest it names is closed (ticked or withdrawn), as one its
// message completes: the lane's owed tick then makes it, where the box would otherwise stay open for good. Its neighbors: a rest
// still open waits, a rest itself left open in turn holds its task until it ticks (one step later), a hand-in on no branch holds
// nothing, a second `Leaves open:` line naming no rest keeps it open, and a hand-in on staging alone is owed its promotion.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn the_2026_12_09_case_a_task_left_open_is_owed_its_tick_once_its_rest_is_closed() {
    use super::super::on_main::{owed, At};
    let v = |t: &[&str]| t.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let cases: [(&str, &str, Option<At>); 11] = [
        (
            "T01",
            "477 T01: not measurable\n\nLeaves open: T01 -> T270\n",
            Some(At::Main),
        ),
        ("T02", "Leaves open: T02 -> T03", Some(At::Main)),
        ("T04", "Leaves open: T04 -> T05", Some(At::Main)),
        ("T05", "Leaves open: T05 -> T06", Some(At::Main)),
        ("T07", "Leaves open: T07 -> T08", Some(At::Main)),
        (
            "T08",
            "Completes: T30\nLeaves open: T08 -> T09",
            Some(At::Develop),
        ),
        ("T10", "Leaves open: T10 -> T11", None),
        ("T12", "Leaves open: T12 -> 461:T13", Some(At::Staging)),
        (
            "T14",
            "Leaves open: T14 -> T15\nLeaves open: T14 (its rerun)",
            Some(At::Main),
        ),
        ("T17", "Leaves open: T17 -> T18, T19", Some(At::Main)),
        ("T21", "Leaves open: T21 -> T22, T23", Some(At::Main)),
    ];
    let hand_ins: Vec<karo_lane::lane_log::HandIn> = cases
        .iter()
        .map(|(t, _, _)| karo_lane::lane_log::HandIn {
            feature: "477".into(),
            tasks: v(&[t]),
            commit: format!("c{t}"),
            at: String::new(),
            repair_of: None,
            build_half: false,
        })
        .collect();
    let messages: BTreeMap<String, String> = cases
        .iter()
        .map(|(t, m, _)| (format!("c{t}"), (*m).to_owned()))
        .collect();
    let at: BTreeMap<String, At> = cases
        .iter()
        .filter_map(|(t, _, a)| Some((format!("c{t}"), (*a)?)))
        .collect();
    let open: BTreeMap<String, Vec<String>> = [
        (
            "477".to_owned(),
            v(&[
                "T01", "T02", "T03", "T04", "T05", "T06", "T07", "T08", "T10", "T12", "T14", "T17",
                "T19", "T21",
            ]),
        ),
        ("461".to_owned(), v(&["T20"])),
    ]
    .into();
    let none = BTreeMap::new();
    let said: Vec<String> = owed(&hand_ins, &open, &messages, &at, &none, &none)
        .iter()
        .map(|o| format!("{} {:?}: {}", o.name(), o.at, o.why()))
        .collect();
    assert_eq!(
        said,
        [
            "477 T01 Main: its done line's cT01 is on origin/main, and its rest T270 is closed (Leaves open: T01 -> T270)",
            "477 T08 Develop: its done line's cT08 is on develop, and its rest T09 is closed (Leaves open: T08 -> T09)",
            "477 T12 Staging: its done line's cT12 is on staging, not yet on develop, and its rest 461:T13 is closed (Leaves open: T12 -> 461:T13)",
            "477 T21 Main: its done line's cT21 is on origin/main, and its rests T22, T23 are closed (Leaves open: T21 -> T22, T23)",
        ]
    );
}

// A box open in tasks.md whose id tasks-done.md holds ticked - a merge can put one back beside its archived tick - is settled: no
// tick is owed it, though its hand-in is on main.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn an_open_box_whose_id_is_archived_ticked_is_owed_no_tick() {
    let (_dir, clone) = world("owed-archived", &format!("462 all{WORDS}\n"));
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/462-efficiency-backlog"),
        "- [ ] T594 [bugfix] built, on main, archived\n- [ ] T595 [bugfix] built, on main\n",
    );
    put(
        &clone.join("specs/open/features/462-efficiency-backlog/tasks-done.md"),
        "# archived\n\n- [x] T594 [bugfix] built, on main, archived\n      verify: DONE. ticked\n",
    );
    let x = commit(&clone, "462 T594: built");
    let y = commit(&clone, "462 T595: built");
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    put(
        &clone.join(".git/builder-pool.log"),
        &[done("462 T594", &x), done("462 T595", &y)].concat(),
    );
    let owed: Vec<String> = ranked(&clone, "")
        .owed
        .iter()
        .map(crate::builder_queue::policy::on_main::Owed::name)
        .collect();
    assert_eq!(owed, ["462 T595"]);
}
