// A feature held to its price: told once on course, stopped once past one and a half times it, let go once a new price stands.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{put, tasks};
use karo_lane::pool_hold::{self, came_of};
use serde_json::{json, Value};

use super::{cli, one, price, sweep, LIFTED, STOPPED, TOLD};
use crate::dispatch::run::restart::At;
use crate::dispatch::run::tests::moves_named;
use crate::dispatch::stand::{repo, unread, Stand};

const PRICE: &str = "**Price**: 3 to 5 points, told 2026-12-29T01:00Z\n";

// A repository whose feature 532 has the price [`PRICE`] and the open tasks T03 to T06, T06 one of its successor 540, with one standalone task
// come of it and one not.
fn priced(tag: &str) -> (Stand, PathBuf, PathBuf) {
    let (stand, common) = repo(tag);
    let clone = crate::git::pool_tree(&common);
    let f = "specs/open/features/532-x";
    tasks(&clone, f, &["T03 a", "T04 b", "T05 c"]);
    put(&clone, &format!("{f}/plan.md"), PRICE);
    put(&clone, &format!("{f}/spec.md"), "**Successors**: 540\n");
    tasks(&clone, "specs/open/features/540-y", &["T06 d"]);
    tasks(
        &clone,
        "specs/open/standalone-tasks",
        &["S7 come of it", "S8 not"],
    );
    let of = ["532 T03".to_owned()];
    came_of::record(&common, "standalone S7", &of).unwrap();
    (stand, common, clone)
}

// The log: the week at 50 as the price was told and at `percent` now, two tasks of the feature done, no other work.
fn spent(common: &Path, percent: u64) {
    let week = |utc: &str, n: u64| json!({"utc": utc, "read": utc, "percent": n, "resets": "2027-01-04T04:00:00Z", "account": {"name": "Eli"}});
    let task = |id: &str| json!({"utc": "2026-12-29T02:00:00Z", "feature": "532", "tasks": [id], "parts": [{"model": "claude-opus-5-5", "tokens": {"fresh": 10}}]});
    let rows = [
        week("2026-12-29T00:59:00Z", 50),
        task("T01"),
        task("T02"),
        week("2026-12-29T02:30:00Z", percent),
    ];
    let text: String = rows.iter().map(|r| format!("{r}\n")).collect();
    put(common, "karo-events/usage/usage.jsonl", &text);
}

fn swept(common: &Path, now: &str) -> Vec<Value> {
    sweep(At {
        common,
        env: &|_| None,
        now,
    })
}

fn held(common: &Path) -> Vec<String> {
    pool_hold::read(common)
        .into_iter()
        .map(|h| h.name)
        .collect()
}

// Would catch: the lower end of a range held to, or a raise that starts the count anew.
// Asserts WORK_PRICED_BEFORE_START.new_price_is_told.
#[test]
fn a_price_is_its_last_lines_counted_from_the_first() {
    let day = karo_os::iso::epoch("2026-12-28T00:00:00Z");
    assert_eq!(one(" 4 points, told 2026-12-28."), Some((4.0, day)));
    assert_eq!(one(" 4 points"), None);
    assert_eq!(one(" some points, told 2026-12-28"), None);
    assert_eq!(price("no price\n**Price**: not said yet\n"), None);
    let raised =
        price("**Price**: 3-5 points, told 2026-12-28\n\n**Price**: 7.5 points, told 2026-12-29\n");
    let raised = raised.unwrap();
    assert_eq!((raised.points, raised.told), (7.5, day));
}

// Would catch: the session told late, told again at each look, or not at all; work held while the feature is only on course.
// Asserts WORK_PRICED_BEFORE_START.told_on_course, WORK_PRICED_BEFORE_START.spend_beside_share.
#[test]
fn a_feature_on_course_to_pass_its_price_is_told_once_before_it_does() {
    let (_stand, common, _) = priced("priced-course");
    // no reading since: nothing is known, so nothing is said
    assert!(swept(&common, "2026-12-29T01:30:00Z").is_empty());
    assert!(cli(&common, "2026-12-29T01:30:00Z")
        .stdout
        .contains("its spend is unknown"));
    // one point: too few to read a course from
    spent(&common, 51);
    assert!(swept(&common, "2026-12-29T03:00:00Z").is_empty());
    let early = cli(&common, "2026-12-29T03:00:00Z").stdout;
    let held_2 = early.contains("within its price") && early.contains("too little");
    assert!(held_2, "{early}");
    // Catches a share of the tokens that rests on another model's price and does not say so
    let log = common.join("karo-events/usage/usage.jsonl");
    let new = std::fs::read_to_string(&log).unwrap();
    std::fs::write(&log, new.replace("claude-opus-5-5", "claude-opus-5-7")).unwrap();
    let named = "; no price is known for claude-opus-5-7: priced as claude-opus-5-6";
    let told = cli(&common, "2026-12-29T03:00:00Z").stdout;
    assert!(told.contains(named) && !early.contains(named), "{told}");
    // 2 points for 2 of 7 tasks heads for 7
    spent(&common, 52);
    // fails with: no quarter of an hour passed
    assert!(swept(&common, "2026-12-29T03:05:00Z").is_empty());
    assert_eq!(swept(&common, "2026-12-29T03:20:00Z").len(), 2);
    let said = unread(&common).join("\n");
    let held_3 = said.contains("2 of its 7 known tasks done (29%), heading for 7");
    assert!(held_3, "{said}");
    assert!(said.contains("Tell the GM"), "{said}");
    assert!(swept(&common, "2026-12-29T03:40:00Z").is_empty());
    assert_eq!(moves_named(&common, TOLD).len(), 1);
    assert!(held(&common).is_empty());
    assert!(cli(&common, "2026-12-29T03:40:00Z")
        .stdout
        .contains("ON COURSE"));
    // past the price, of which the session was told before
    spent(&common, 56);
    let past = cli(&common, "2026-12-29T03:40:00Z").stdout;
    let held_4 = past.contains("ON COURSE") && past.ends_with("NUMBER 0 WORK 1\n");
    assert!(held_4, "{past}");
}

// Would catch: more of the feature handed out past the stop, its follow-ups left free, unrelated work or a builder's own held with it, a hold
// the session took off set again, or one left standing under a new price.
// Asserts WORK_PRICED_BEFORE_START.stop_past_price, WORK_PRICED_BEFORE_START.new_price_is_told.
#[test]
fn a_feature_far_past_its_price_is_held_until_a_new_price_stands() {
    let (_stand, common, clone) = priced("priced-stop");
    spent(&common, 58);
    assert_eq!(swept(&common, "2026-12-29T03:00:00Z").len(), 2);
    assert_eq!(held(&common), ["532", "540", "standalone S7"]);
    assert!(pool_hold::read_at_work(&common).is_empty());
    let said = unread(&common).join("\n");
    let held_2 = said.contains("feature 532 is past its price: 8.0 points spent");
    assert!(held_2, "{said}");
    // first told of it once it was past: a miss
    let stopped = cli(&common, "2026-12-29T03:00:00Z").stdout;
    let held_3 = stopped.contains("STOPPED") && stopped.ends_with("NUMBER 1 WORK 1\n");
    assert!(held_3, "{stopped}");
    // one the session let go stays free, and one filed since is held, waking no one
    let let_go = ["standalone S7".to_owned()];
    assert_eq!(pool_hold::clear(&common, &let_go), let_go);
    assert!(swept(&common, "2026-12-29T03:20:00Z").is_empty());
    came_of::record(&common, "standalone S8", &let_go).unwrap();
    let more = swept(&common, "2026-12-29T03:40:00Z");
    assert_eq!(more[0]["info"], true, "{more:?}");
    assert_eq!(held(&common), ["532", "540", "standalone S8"]);
    assert_eq!(moves_named(&common, STOPPED).len(), 2);
    // the reckoned points fall as other work is handed in: the stop stands until there is a new price
    spent(&common, 51);
    assert!(swept(&common, "2026-12-29T03:55:00Z").is_empty());
    assert_eq!(held(&common), ["532", "540", "standalone S8"]);
    assert!(cli(&common, "2026-12-29T03:55:00Z")
        .stdout
        .contains("STOPPED"));
    // with every box ticked for a while too
    let homes = ["features/532-x/tasks", "features/540-y", "standalone-tasks"];
    let homes = homes.map(|h| clone.join("specs/open").join(h));
    let aside = |n: usize| clone.join(format!("aside{n}"));
    for (n, h) in homes.iter().enumerate() {
        std::fs::rename(h, aside(n)).unwrap();
    }
    assert!(swept(&common, "2026-12-29T04:00:00Z").is_empty());
    let none_open = cli(&common, "2026-12-29T04:00:00Z").stdout;
    assert!(none_open.contains("2 of its 2 known tasks"), "{none_open}");
    assert_eq!(held(&common), ["532", "540", "standalone S8"]);
    for (n, h) in homes.iter().enumerate() {
        std::fs::rename(aside(n), h).unwrap();
    }
    spent(&common, 58);
    // a new price passed one and a half times already stops it again, said anew
    let low = format!("{PRICE}**Price**: 5 points, told 2026-12-29T03:56Z\n");
    put(&clone, "specs/open/features/532-x/plan.md", &low);
    assert!(cli(&common, "2026-12-29T04:00:00Z")
        .stdout
        .contains("PAST THE STOP"));
    assert_eq!(swept(&common, "2026-12-29T04:20:00Z").len(), 4);
    assert_eq!(
        held(&common),
        ["532", "540", "standalone S7", "standalone S8"]
    );
    // the GM's new price, for the whole
    let raised = format!("{PRICE}**Price**: 40 points, told 2026-12-29T03:50Z\n");
    put(&clone, "specs/open/features/532-x/plan.md", &raised);
    assert_eq!(swept(&common, "2026-12-29T04:40:00Z").len(), 2);
    assert!(held(&common).is_empty());
    assert_eq!(moves_named(&common, LIFTED).len(), 2);
}

// Asserts WORK_PRICED_BEFORE_START.price_told_first.
#[test]
fn a_feature_with_no_price_is_named_and_a_closed_one_with_nothing_open_left_out() {
    let (_stand, common) = repo("priced-none");
    let now = "2026-12-29T03:00:00Z";
    assert_eq!(cli(&common, now).code, 1);
    let clone = crate::git::pool_tree(&common);
    put(&clone, "specs/closed/features/532-x/plan.md", PRICE);
    tasks(&clone, "specs/open/features/540-y", &["T06 d"]);
    let said = cli(&common, now);
    assert_eq!(said.code, 0);
    assert!(
        said.stdout.contains("No feature that is open"),
        "{}",
        said.stdout
    );
    assert!(
        said.stdout.contains("Open with no price: 540."),
        "{}",
        said.stdout
    );
}

// Would catch: a feature worked with its price forgotten, of which nobody hears; one nobody works, or a second word, waking the session.
// Asserts WORK_PRICED_BEFORE_START.price_told_first.
#[test]
fn a_feature_worked_with_no_price_is_said_once() {
    use karo_text::builder_pool::{self, Tree};
    let (_stand, common, clone) = priced("priced-wanted");
    put(&clone, "specs/open/features/532-x/plan.md", "no price\n");
    assert!(swept(&common, "2026-12-29T03:00:00Z").is_empty());
    let mut trees = builder_pool::read_all(&common);
    trees.push(Tree {
        tree: clone.join("b1"),
        feature: "532".to_owned(),
        tasks: vec!["T03".to_owned()],
        since: "2026-12-29T03:00:00Z".to_owned(),
    });
    builder_pool::write(&common, &trees).unwrap();
    assert_eq!(swept(&common, "2026-12-29T03:20:00Z").len(), 2);
    let said = unread(&common).join("\n");
    let held = said.contains("feature 532 is being worked with no price told");
    assert!(held, "{said}");
    assert!(swept(&common, "2026-12-29T03:40:00Z").is_empty());
    assert_eq!(moves_named(&common, super::BARE).len(), 1);
}
