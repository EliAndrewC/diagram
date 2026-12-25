// The lines and waits of the sampler's rule are settings of the record: a set one steps the count at the next sample.

use serde_json::{json, Value};

use super::super::{decide_rule, Adjuster, Deciding, Lines, Owed};
use super::{busy, calm, hist};
use crate::measure::sampler::tests::record::{recorded, write};

// Every setting of the rule at a value that is not its default.
fn set() -> Value {
    let state = |v: &str| json!({"state": v, "why": "w", "who": "t", "utc": "u"});
    json!({
        "other-cpu-cores": state("2.5"), "other-quiet-s": state("60"), "step-gap-s": state("120"),
        "host-io-up-s": state("900"), "host-io-up-pct": state("3.5"),
        "host-io-down-pct": state("7"), "host-io-down-s": state("30"),
    })
}

// The knobs' list as the repository tracks it, which a test's repository has none of.
fn list(clone: &std::path::Path) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let to = clone.join("docs/settings/knobs.json");
    std::fs::copy(root.join("docs/settings/knobs.json"), to).unwrap();
}

// Would catch a default moved in the list or in the code alone, and a line still read from its constant.
// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn each_line_is_its_row_s_default_until_it_is_set_and_an_unread_record_is_the_default() {
    let (t, common) = recorded("adjust-lines", &json!({}));
    list(t.path());
    assert_eq!(Lines::of(&common), Lines::UNSET);
    let state = |name: &str| l7r_lane_facts::knobs::value(t.path(), name).unwrap();
    let quiet = ["other-quiet-s", "step-gap-s", "host-io-up-s"].map(state);
    assert_eq!(quiet, ["300", "300", "600"]);
    write(t.path(), &set().to_string());
    let want = Lines {
        other_cores: 2.5,
        down_pct: 7.0,
        down_s: 30,
        up_pct: 3.5,
        up_s: 900,
        quiet_s: 60,
        gap_s: 120,
    };
    assert_eq!(Lines::of(&common), want);
    assert_eq!((want.longest(), Lines::UNSET.longest()), (900, 600));
    write(t.path(), "{");
    assert_eq!(Lines::of(&common), Lines::UNSET);
}

// Would catch a rule that reads the constant: the container at 2.4 cores that held the count down on 2026-12-21 stays under a line
// set at 2.5, from the next sample on.
// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn a_line_set_is_read_at_the_next_sample() {
    let (t, common) = recorded("adjust-lines-next", &json!({}));
    list(t.path());
    let mut row =
        json!({"host": {"io_full": [0.0, 0.0, 1.0]}, "others": [{"id": "a", "cpu_cores": 2.4}]});
    let at = 1_795_694_400;
    let mut under = Adjuster::new();
    write(t.path(), &set().to_string());
    assert_eq!(under.after(&common, &mut row, at, 4, 10), None);
    write(t.path(), "{}");
    let said = under.after(&common, &mut row, at + 10, 4, 10).unwrap();
    assert!(said.contains("builders 4 -> 3") && said.contains("2.40 cores (over 2)"));
}

// The gap, the quiet wait and the host's two lines are the set ones in the rule and in its words.
// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn the_rule_waits_and_speaks_by_the_lines_it_is_given() {
    let lines = Lines {
        quiet_s: 60,
        gap_s: 120,
        down_pct: 0.5,
        down_s: 60,
        ..Lines::UNSET
    };
    let by = |lines| Deciding {
        lines,
        ..Deciding::ALL
    };
    let ask = |h: &[_], last, deciding| {
        decide_rule(h, 3, 4, last, 10, Owed::default(), deciding).map(|s| s.why)
    };
    // over a host line of 0.5% for one minute: down
    let said = ask(&hist(10_000, 600, calm), None, by(lines)).unwrap();
    assert_eq!(said, "host io full avg300 over 0.5% for 1 min (1.0% now)");
    // busy until 100 s ago: up at a quiet wait of a minute, not at the default's five
    let quiet = Lines {
        quiet_s: 60,
        gap_s: 120,
        ..Lines::UNSET
    };
    let was = hist(
        10_000,
        600,
        |at| if at < 9_900 { busy(at) } else { calm(at) },
    );
    let up = ask(&was, None, by(quiet)).unwrap();
    assert!(up.starts_with("no other container busy for 1 min"), "{up}");
    assert_eq!(ask(&was, None, Deciding::ALL), None);
    // the last step 130 s ago: past a gap of two minutes, inside the default's
    let last = Some(super::super::Last {
        at: 9_870,
        up: false,
    });
    assert!(ask(&was, last, by(quiet)).is_some());
    let calm_long = hist(10_000, 600, calm);
    assert_eq!(ask(&calm_long, last, Deciding::ALL), None);
}
