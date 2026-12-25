// The memory limit lowered while work runs: one builder fewer at once, a further one each gap while the use is over the lowered
// limit's margin, each given back on its own reading, and the change said once to the coordinating session.

use serde_json::{json, Value};

use super::super::limit::{tell, Limit, WHY};
use super::super::{decide_owed, Adjuster, Lines, Owed, Reason, Seen, MEM_UP_S, STEP_GAP_S};
use l7r_lane::builder_auto;

const GIB: u64 = 1 << 30;
const AT: u64 = 1_797_600_000;

// A sample of a calm host: the container's own limit `own`, its slice's `slice` (none: `host-diag` failed), `used` in use, GiB.
fn row(own: u64, slice: Option<u64>, used: u64) -> Value {
    let mut r = json!({"host": {"io_full": [0.0, 0.0, 0.5]}, "others": [], "max": own * GIB,
        "mem_use": {"used": used * GIB, "max": own * GIB, "from": "own"}});
    if let Some(s) = slice {
        r["shared"] = json!({"max": s * GIB, "used": used * GIB});
    }
    r
}

fn owed_lines(common: &std::path::Path) -> Vec<Value> {
    std::fs::read_to_string(common.join("l7r-lane/lane.jsonl"))
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .filter(|l| l["event"] == "owed")
        .collect()
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
// Asserts COMPILER_PLACES_SHARED.limit_lowers_places.
#[test]
fn a_lowered_limit_steps_down_at_once_and_a_raised_one_steps_back_each_said_once() {
    let dir = l7r_base::tempdir::TempDir::new("adjust-limit");
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    let count = || builder_auto::record(&common).map_or(6, |r| r["count"].as_u64().unwrap());
    let mut a = Adjuster::new();
    let mut at = AT;
    let mut go = |own: u64, slice: Option<u64>, used: u64| {
        at += 10;
        let mut r = row(own, slice, used);
        (a.after(&common, &mut r, at, 6, 10), r["limit"].as_u64())
    };
    assert_eq!(go(10, Some(10), 4), (None, Some(10 * GIB)));
    // the host's meeting mode lowers the SLICE; the container's own memory.max still says 10
    let (said, limit) = go(10, Some(8), 4);
    assert_eq!((limit, count()), (Some(8 * GIB), 5));
    let said = said.unwrap();
    assert!(said.contains("lane: the memory limit changed, 10.00 to 8.00 GiB: builders 6 to 5; wide build slots 2 to 1, compiler tokens 8 to 4."), "{said}");
    assert!(said.contains("builders 6 -> 5 (ceiling 6): memory limit lowered to 8.00 GiB: 4.00 in use against its margin of 5.00"), "{said}");
    // a failed host reading is no raised limit; a use under the margin steps nothing further, whatever the calm
    for _ in 0..200 {
        assert_eq!(go(10, None, 4), (None, Some(8 * GIB)));
    }
    assert_eq!(count(), 5);
    // the limit whole again: said at once, and the step given back once it has been so for its window
    assert!(go(10, Some(10), 4).0.unwrap().contains("8.00 to 10.00 GiB: builders at 5 of 6, stepped back up in one step once the limit has been whole for 10 min; wide build slots 1 to 2, compiler tokens 4 to 8."));
    for _ in 0..MEM_UP_S / 10 - 1 {
        assert_eq!(go(10, Some(10), 4).0, None);
    }
    assert!(go(10, Some(10), 4).0.unwrap().contains("builders 5 -> 6"));
    assert_eq!(count(), 6);
    let owed = owed_lines(&common);
    assert_eq!(owed.len(), 2);
    assert_eq!(
        (&owed[0]["why"], &owed[0]["to"], &owed[0]["builders"]),
        (&json!(WHY), &json!(8 * GIB), &json!([6, 5]))
    );
    // the wait wakes on it and the prompt shows it
    assert!(l7r_lane::lane_wake::owes(&common));
}

// A sample at `at` under a `limit` with `used` in use, GiB.
fn tight(at: u64, used: u64, limit: u64) -> Seen {
    Seen {
        mem: Some((used * GIB, limit * GIB)),
        ..super::calm(at)
    }
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
// Asserts COMPILER_PLACES_SHARED.limit_lowers_places.
#[test]
fn a_further_step_waits_its_gap_and_the_margin_and_comes_back_on_its_own_reading() {
    let h = |used: u64| super::hist(10_000, 2000, |at| tight(at, used, 8));
    let mem = |n| Owed::of(Reason::Mem, n);
    // the first step waits on no gap, never goes under the floor
    let one = decide_owed(&h(4), 6, 6, Some(9_990), 10, Owed::default()).unwrap();
    assert_eq!((one.to, one.owed), (5, mem(1)));
    let just = super::hist(10_000, 30, |at| tight(at, 4, 8));
    assert_eq!(decide_owed(&just, 2, 6, None, 10, Owed::default()), None);
    // over the margin (5 GiB): a further one, its gap waited
    assert_eq!(decide_owed(&h(6), 5, 6, Some(9_990), 10, mem(1)), None);
    let two = decide_owed(&h(6), 5, 6, Some(10_000 - STEP_GAP_S), 10, mem(1)).unwrap();
    assert_eq!((two.to, two.owed), (4, mem(2)));
    // under it for its window: the further one back, the first kept while the limit is lowered
    let up = decide_owed(&h(4), 4, 6, None, 10, mem(2)).unwrap();
    assert_eq!((up.to, up.owed), (5, mem(1)));
    assert!(
        up.why.starts_with(
            "a memory step given back: memory in use within the lowered limit's margin for 10 min"
        ),
        "{}",
        up.why
    );
    assert_eq!(decide_owed(&h(4), 5, 6, None, 10, mem(1)), None);
    let lately = super::hist(10_000, 2000, |at| {
        tight(at, if at < 10_000 - MEM_UP_S / 2 { 6 } else { 4 }, 8)
    });
    assert_eq!(decide_owed(&lately, 4, 6, None, 10, mem(2)), None);
    // at the whole limit a use over 7 GiB steps nothing
    let whole = super::hist(10_000, 2000, |at| tight(at, 9, 10));
    assert_eq!(decide_owed(&whole, 6, 6, None, 10, Owed::default()), None);
}

// Asserts COMPILER_PLACES_SHARED.limit_lowers_places.
#[test]
fn a_limit_changed_while_no_sampler_ran_is_said_by_the_next() {
    let dir = l7r_base::tempdir::TempDir::new("adjust-limit-seed");
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    let file = dir.join("mem-samples.jsonl");
    let mut old = row(10, Some(10), 4);
    old["utc"] = json!(super::super::super::utc(AT - 9 * 3600));
    std::fs::write(&file, format!("{old}\n")).unwrap();
    let mut a = Adjuster::seeded(&file, AT, 10, &Lines::UNSET);
    assert!(a.hist.is_empty());
    // two builders, the floor: nothing to step, and said so
    let said = a.after(&common, &mut row(8, None, 4), AT, 2, 10).unwrap();
    assert!(
        said.contains("10.00 to 8.00 GiB: builders stay at 2;"),
        "{said}"
    );
}

// Asserts COMPILER_PLACES_SHARED.limit_lowers_places.
#[test]
fn a_change_is_told_only_where_both_limits_are_known() {
    let dir = l7r_base::tempdir::TempDir::new("adjust-limit-tell");
    let ten = Some(10 * GIB);
    let told = |was, now, n| tell(dir.path(), AT, (was, now), n, (0, 300));
    assert_eq!(told(None, ten, (6, 6, 6)), None);
    assert_eq!(told(ten, None, (6, 6, 6)), None);
    assert_eq!(told(ten, ten, (6, 6, 6)), None);
    // raised, the gap still running
    let said = told(Some(8 * GIB), ten, (4, 4, 6)).unwrap();
    assert!(
        said.contains("builders at 4 of 6, stepped back up in one step once the limit has been whole for 10 min;"),
        "{said}"
    );
    let said = tell(dir.path(), AT, (Some(8 * GIB), ten), (4, 4, 6), (1, 300)).unwrap();
    assert!(
        said.contains("stepped back up 1 at a time, 5 min apart, once the limit has"),
        "{said}"
    );
    // a log that cannot be written is named
    std::fs::write(dir.join("file"), "").unwrap();
    let lost = tell(
        &dir.join("file"),
        AT,
        (Some(8 * GIB), ten),
        (6, 6, 6),
        (0, 300),
    )
    .unwrap();
    assert!(
        lost.contains("builders stay at 6;") && lost.contains("(the lane's log: "),
        "{lost}"
    );
    // no limit anywhere puts none on the row
    let mut bare = json!({});
    Limit::default().put(&mut bare);
    assert_eq!(bare, json!({}));
}
