// The settings that differ between the coordinator's tree's record and `staging`'s: made here, made there, and the cases said by nothing.

use l7r_gate_core::ci::fixtures::{git, put, settings_moved};
use l7r_gate_task_tree::told::repo;

use super::{said, RECORD, STAGING};

fn record(pairs: &[(&str, &str)]) -> String {
    let all: serde_json::Map<String, serde_json::Value> = pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), serde_json::json!({ "state": v })))
        .collect();
    serde_json::Value::Object(all).to_string()
}

// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn a_setting_that_differs_from_staging_s_is_named_with_the_command_that_ends_it() {
    let dir = repo("tiers-off-staging");
    let common = dir.path().join(".git");
    let tree = l7r_gate_core::ci::layout_world::coordinator_tree(dir.path());
    let commit = |text: &str| {
        put(&tree, RECORD, text);
        git(&tree, &["add", "-A"]);
        git(&tree, &["commit", "-qm", "the record"]);
        git(&tree, &["rev-parse", "HEAD"]).trim().to_owned()
    };
    let nine = [("hand-in-base", "staged"), ("research-trees", "9")];
    let base = commit(&record(&nine));
    // no staging to compare with, then one that agrees
    assert_eq!(said(&common), "");
    git(&tree, &["update-ref", STAGING, &base]);
    assert_eq!(said(&common), "");
    // written here and not committed, then committed
    let one = record(&[("hand-in-base", "staged"), ("research-trees", "1")]);
    put(&tree, RECORD, &one);
    let here = "tiers: research-trees is 1 here and 9 on staging - the next checkout of staging here drops it; to file it, in ";
    let got = said(&common);
    assert!(got.starts_with(here), "{got}");
    let by_hand = format!(": make file-staged MSG=\"<why>\" FILES=\"{RECORD}\"\n");
    assert!(got.ends_with(&by_hand), "{got}");
    let made = commit(&one);
    let got = said(&common);
    assert!(got.starts_with(here), "{got}");
    assert!(got.ends_with(": make file-staged COMMITTED=1\n"), "{got}");
    // the other way about: on staging, this tree still where it left it
    git(&tree, &["update-ref", STAGING, &made]);
    git(&tree, &["checkout", "-q", "--detach", &base]);
    let got = said(&common);
    let there = "tiers: research-trees is 9 here and 1 on staging - set on staging since this tree left it; to take it, in ";
    assert!(got.starts_with(there), "{got}");
    let take = ": git checkout --detach refs/heads/staging\n";
    assert!(got.ends_with(take), "{got}");
    // changed on both sides, it is the one here that is at risk
    let five = record(&[("hand-in-base", "staged"), ("research-trees", "5")]);
    put(&tree, RECORD, &five);
    let got = said(&common);
    let both =
        "research-trees is 5 here and 1 on staging - the next checkout of staging here drops it";
    assert!(got.contains(both), "{got}");
    // one with no entry there is at its default there
    let more = record(&[&nine[..], &[("builders", "5")]].concat());
    put(&tree, RECORD, &more);
    let got = said(&common);
    let default = "builders is 5 here and its default on staging";
    assert!(got.contains(default), "{got}");
    // off staged nothing is compared
    put(&tree, RECORD, &record(&[("hand-in-base", "origin")]));
    assert_eq!(said(&common), "");
}

// With the settings' folder moved here and not yet on `staging`, each side is read by the name it holds, and a record changed since
// HEAD is seen as changed: git finds no difference by the old path, which would name the command that files nothing.
// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn a_setting_that_differs_is_named_once_its_folder_has_moved() {
    let dir = repo("tiers-off-staging-moved");
    let common = dir.path().join(".git");
    let tree = l7r_gate_core::ci::layout_world::coordinator_tree(dir.path());
    let save = || {
        git(&tree, &["add", "-A"]);
        git(&tree, &["commit", "-qm", "c"]);
    };
    let of = |n: &str| record(&[("hand-in-base", "staged"), ("research-trees", n)]);
    put(&tree, RECORD, &of("9"));
    save();
    git(&tree, &["update-ref", STAGING, "HEAD"]);
    settings_moved(&tree);
    save();
    assert_eq!(said(&common), "");
    put(&tree, RECORD, &of("1"));
    let got = said(&common);
    let here = "tiers: research-trees is 1 here and 9 on staging";
    assert!(got.starts_with(here), "{got}");
    let by_hand = ": make file-staged MSG=\"<why>\" FILES=\".settings/switches.json\"\n";
    assert!(got.ends_with(by_hand), "{got}");
}
