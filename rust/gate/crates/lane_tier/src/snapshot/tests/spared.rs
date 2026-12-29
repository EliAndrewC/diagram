// A suite's red standing before its placed change (`red/named.rs`). `hooks-changed` runs a suite only where its hook changed, so a
// red that an earlier documents change caused first shows at a later change of the hook, and the record places it there. The prefix
// before the hook's change therefore runs the suite by name: red there too, the hook's change is spared and the bisection charges
// the documents change; and where the red stands on `develop` itself, nothing is ejected and develop's one repair is owed.

use super::*;
use std::fmt::Write as _;

const HOOK: &str = "scripts/sync-with-main.sh";
const STALE: &str = "docs/lists/stale-list.txt";

// `hooks-changed` as the Makefile runs it: the suite runs where its hook differs from `develop` or `HOOKS_NAMED` names it, and is red
// wherever the tree holds the stale list.
fn run(tree: &Path, target: &str, attempt: &Path) -> i32 {
    let mut text = std::fs::read_to_string(attempt).unwrap_or_default();
    let _ = writeln!(text, "ran {target}");
    let named = target.split_whitespace().any(|w| {
        w.strip_prefix("HOOKS_NAMED=")
            .is_some_and(|n| n.split(',').any(|g| g == "sync-with-main.sh"))
    });
    let changed = !git(tree, &["diff", "--name-only", DEVELOP, "HEAD", "--", HOOK]).is_empty();
    let mut code = 0;
    if target.starts_with("hooks-changed") && (named || changed) && tree.join(STALE).exists() {
        text.push_str("\u{1b}[1mHOOK TESTS FAILED: sync-with-main.sh (whole log kept: /x)\u{1b}[0m\n  FAIL  the list is current\n");
        code = 2;
    }
    std::fs::write(attempt, text).unwrap();
    code
}

fn stepped(w: &World) -> bool {
    stepped_with(w, &|c| brought(&w.common, c)).unwrap()
}

// [`stepped`], the tree of each commit brought by `t`.
fn stepped_with(w: &World, t: &dyn Fn(&str) -> Result<PathBuf, String>) -> Result<bool, String> {
    let checks = vec!["rust-changed".to_owned(), "hooks-changed".to_owned()];
    let clock = || 100.0;
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s: 0.0,
        checks: &checks,
        tree: t,
        make: &run,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &|_: &Path| {},
        env: &no_env,
        second: None,
    };
    step(&tier, &mut None)
}

// The targets each prefix run before a placed change asked: its attempt file's `ran` lines.
fn ran_before(w: &World) -> Vec<String> {
    let spared = of(w, "spared");
    let attempt = spared[0]["attempt"].as_str().unwrap();
    std::fs::read_to_string(attempt)
        .unwrap()
        .lines()
        .filter_map(|l| l.strip_prefix("ran ").map(str::to_owned))
        .collect()
}

// Asserts RED_BATCH_SEARCH.red_suite_run_on_prefix.
#[test]
fn a_suite_red_before_the_hook_s_change_charges_the_change_that_broke_it() {
    let w = World::new("check-spared");
    let stale = w.hand_in(STALE);
    let hook = w.hand_in(HOOK);
    stepped(&w);
    // the record placed the red on the hook's change; the prefix before it, the suite run by name, is red too
    let spared = of(&w, "spared");
    assert_eq!(spared.len(), 1, "{spared:?}");
    assert_eq!(spared[0]["change"], hook.as_str());
    assert_eq!(spared[0]["k"], 1);
    assert_eq!(
        spared[0]["units"],
        serde_json::json!(["hooks sync-with-main.sh"])
    );
    // that run asked the hook checks alone, the red suite by name
    assert_eq!(
        ran_before(&w),
        ["hooks-changed HOOKS_NAMED=sync-with-main.sh"]
    );
    let before = lines(&w.common)
        .into_iter()
        .find(|l| l["event"] == "run" && l["before"] == true)
        .unwrap();
    assert_eq!(before["code"], 2);
    assert_eq!(before["alone"], false);
    // the documents change that broke the suite is ejected, the hook's change kept
    let ejected: Vec<String> = of(&w, "eject")
        .iter()
        .filter_map(|l| l["change"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(ejected, [stale.clone()], "{:?}", of(&w, "eject"));
    assert!(!ejected.contains(&hook));
}

// Asserts RED_BATCH_SEARCH.red_suite_run_on_prefix.
#[test]
fn a_suite_red_the_prefix_before_does_not_show_charges_the_hook_s_change_as_before() {
    let w = World::new("check-not-spared");
    w.hand_in("specs/fine.md");
    w.hand_in(HOOK);
    // the stale list arrives in the hook's own change: the prefix before it is green
    let side = w.root.with_file_name("hand");
    commit(&side, STALE, "x\n");
    git(&side, &["reset", "-q", "--soft", "HEAD~1"]);
    git(
        &side,
        &["commit", "-q", "--amend", "-m", "the hook and its list"],
    );
    let hook = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &hook]);
    stepped(&w);
    assert!(of(&w, "spared").is_empty(), "{:?}", of(&w, "spared"));
    let ejected: Vec<String> = of(&w, "eject")
        .iter()
        .filter_map(|l| l["change"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(ejected, [hook], "{:?}", of(&w, "eject"));
    // the prefix before it ran, green
    let before = lines(&w.common)
        .into_iter()
        .find(|l| l["event"] == "run" && l["before"] == true)
        .unwrap();
    assert_eq!(before["code"], 0);
}

// Asserts RED_BATCH_SEARCH.red_suite_run_on_prefix.
#[test]
fn a_suite_red_standing_on_develop_ejects_nothing_and_owes_develop_s_repair() {
    let w = World::new("check-spared-develop");
    commit(&w.root, STALE, "x\n");
    for r in [STAGING, DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, "HEAD"]);
    }
    let d = w.tip(DEVELOP);
    let hook = w.hand_in(HOOK);
    stepped(&w);
    assert!(of(&w, "eject").is_empty(), "{:?}", of(&w, "eject"));
    assert_eq!(w.tip(STAGING), hook);
    assert_eq!(w.tip(DEVELOP), d);
    assert_eq!(of(&w, "spared")[0]["k"], 0);
    let repairs = crate::repairs::read(&w.common);
    assert_eq!(repairs.len(), 1, "{repairs:?}");
    assert_eq!(repairs[0]["why"], "develop");
    assert_eq!(
        repairs[0]["units"],
        serde_json::json!(["hooks sync-with-main.sh"])
    );
    let owed = of(&w, "owed");
    assert!(
        owed[0]["line"]
            .as_str()
            .is_some_and(|l| l.contains("-p0-before.log")),
        "{owed:?}"
    );
}

// Asserts RED_BATCH_SEARCH.red_suite_run_on_prefix.
#[test]
fn a_spared_suite_red_on_develop_too_charges_no_change_of_the_chain() {
    let w = World::new("check-spared-develop-too");
    commit(&w.root, STALE, "x\n");
    for r in [STAGING, DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, "HEAD"]);
    }
    w.hand_in("specs/fine.md");
    let hook = w.hand_in(HOOK);
    stepped(&w);
    // spared at the prefix before the hook's change, then found on develop: the documents change before it is not charged
    assert_eq!(of(&w, "spared")[0]["k"], 1);
    assert!(of(&w, "eject").is_empty(), "{:?}", of(&w, "eject"));
    assert_eq!(w.tip(STAGING), hook);
    let befores: Vec<Value> = lines(&w.common)
        .into_iter()
        .filter(|l| l["event"] == "run" && l["before"] == true)
        .collect();
    assert_eq!(befores.len(), 2, "{befores:?}");
    assert_eq!(befores[1]["k"], 0);
    assert_eq!(crate::repairs::read(&w.common)[0]["why"], "develop");
}

// The run before a placed change that a fix handed in meanwhile answers spares nothing, the record's charge standing; one whose tree
// cannot be brought is the step's error.
// Asserts RED_BATCH_SEARCH.red_suite_run_on_prefix.
#[test]
fn a_prefix_before_mended_meanwhile_spares_nothing_and_one_with_no_tree_is_an_error() {
    let w = World::new("check-spared-mended");
    let stale = w.hand_in(STALE);
    let hook = w.hand_in(HOOK);
    let mended = |c: &str| {
        // the prefix before the hook's change is asked for: the red's fix is handed in as it is
        if c == stale && w.tip(STAGING) == hook {
            let sha = w.hand_in("fix.txt");
            let side = w.root.with_file_name("hand");
            git(
                &side,
                &[
                    "commit",
                    "-q",
                    "--amend",
                    "-m",
                    "77 T74: check-1's red mended",
                ],
            );
            let fix = git(&side, &["rev-parse", "HEAD"]);
            assert_ne!(sha, fix);
            git(&w.root, &["update-ref", STAGING, &fix]);
            let done = serde_json::json!({"utc": karo_gate_core::record::repo::utc_now(), "event": "done", "detail": "77 T74",
                "commit": fix, "handed_in": true});
            let log = w.common.join(karo_text::names::POOL_LOG);
            std::fs::write(log, format!("{done}\n")).unwrap();
        }
        brought(&w.common, c)
    };
    stepped_with(&w, &mended).unwrap();
    assert_ne!(w.tip(STAGING), hook);
    assert!(of(&w, "spared").is_empty(), "{:?}", of(&w, "spared"));

    let w = World::new("check-spared-no-tree");
    let stale = w.hand_in(STALE);
    w.hand_in(HOOK);
    let lost = |c: &str| {
        if c == stale {
            Err("no tree to bring".to_owned())
        } else {
            brought(&w.common, c)
        }
    };
    assert_eq!(stepped_with(&w, &lost), Err("no tree to bring".to_owned()));
}
