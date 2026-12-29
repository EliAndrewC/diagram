use serde_json::{json, Value};

use super::super::tests::{records, trigger, world, HOUR, T0};
use super::super::{form, Stands};
use super::{clocked, owed, weighed};
use karo_lane_facts::watch_filing::waiting;

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch a time read as a count, a count of long waits' hours read as a time, and a figure's own word passed over.
#[test]
fn a_figure_is_a_clock_time_by_its_word_or_by_its_words() {
    let tool = |figure: &str| json!({"target": "t", "figure": figure});
    let hand = |by: &str| json!({ "by_hand": by });
    let yes = [
        tool("median task[^\\n]*([0-9.]+) min"),
        tool("[\\s\\S]*moved-s ([0-9.]+)"),
        hand("mean seconds of the step"),
        hand("the longest, 9.1 s before"),
        hand("processor seconds of the check"),
    ];
    for f in yes {
        assert!(clocked("works", &f), "{f}");
        assert!(!clocked("used", &f), "{f}");
    }
    let no = [
        tool("TAKEN ([0-9]+)"),
        hand("refusals over the last 7 days"),
    ];
    for f in no {
        assert!(!clocked("works", &f), "{f}");
    }
    let mut said = tool("SLOWEST ([0-9.]+)");
    said["clock"] = json!(true);
    assert!(clocked("works", &said) && clocked("used", &said));
    let mut denied = hand("calls over 900 s, counted");
    denied["clock"] = json!(false);
    assert!(!clocked("works", &denied));
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch a far miss let off for a little load, a miss on a busier machine charged to the change, a pass on a quieter one credited to it, a miss that the load speaks against
// let off, and ongoing damage or the last look's miss kept quiet.
#[test]
fn a_time_the_load_could_have_moved_is_neither_a_miss_nor_a_pass() {
    use Stands::{CannotTell, Damage, Good, Missed, Unread};
    let (above, below) = (json!({"above": 3}), json!({"below": 3}));
    let (busy, quiet, near) = (Some(2.0), Some(0.5), Some(1.05));
    let rows = [
        // 5 on a machine that makes 2.5 of it, and 2 on one that makes 4 of it, against 3
        (Missed, &above, 1, busy, 5.0, CannotTell),
        (Good, &above, 1, quiet, 2.0, CannotTell),
        (Missed, &above, 1, quiet, 5.0, Missed),
        (Good, &above, 1, busy, 2.0, Good),
        (Missed, &below, 2, quiet, 2.0, CannotTell),
        (Good, &below, 2, busy, 5.0, CannotTell),
        // so far past its line, or within it, that the load cannot have put it there
        (Missed, &above, 1, busy, 30.0, Missed),
        (Good, &above, 1, quiet, 0.3, Good),
        (Missed, &below, 1, quiet, 0.3, Missed),
        (Good, &below, 1, busy, 30.0, Good),
        // a slowdown past which no time put right is trusted
        (Missed, &above, 1, Some(4.0), 30.0, CannotTell),
        (Good, &above, 1, Some(0.25), 0.3, CannotTell),
        (Missed, &above, 3, busy, 5.0, Missed),
        (Good, &above, 3, quiet, 2.0, CannotTell),
        (Damage, &above, 1, busy, 6.0, Damage),
        (Unread, &above, 1, busy, 0.0, Unread),
        (Missed, &above, 1, near, 3.1, Missed),
        // a load a little up moves a miss that stands near its line
        (Missed, &above, 1, Some(1.15), 4.0, CannotTell),
        (Missed, &above, 1, Some(1.15), 5.0, Missed),
        (Missed, &above, 1, None, 3.1, Missed),
    ];
    for (how, f, n, times, x, want) in rows {
        let got = weighed(how, f, n, times, x);
        assert_eq!(got, want, "{how:?} {f} {n} {times:?} {x}");
    }
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch a hand-in let through with a time nobody said was one, and one asked again once it was said.
#[test]
fn a_time_not_said_to_be_one_is_asked_at_the_hand_in() {
    let mut t = trigger("T1");
    assert_eq!(owed(&t), None);
    t["figures"]["unbroken"] = json!({"by_hand": "seconds of the check"});
    let asked = owed(&t).unwrap();
    assert!(asked
        .starts_with("on its figure `unbroken`, which reads as a clock time, `\"clock\": true`"));
    for said in [true, false] {
        t["figures"]["unbroken"]["clock"] = json!(said);
        assert_eq!((owed(&t), form(&t, false)), (None, None));
    }
    t["figures"]["unbroken"]["clock"] = json!("yes");
    assert!(form(&t, false).is_some_and(|w| w.starts_with("figures.unbroken: clock true")));
}

// The samples of `hours` from the start, each with its processor stall, kept in the clone at `dir`.
fn sampled(dir: &std::path::Path, hours: &[(f64, f64)]) {
    let at = dir.join(".git/karo-events/samples");
    std::fs::create_dir_all(&at).unwrap();
    let line = |(h, cpu): &(f64, f64)| {
        let utc = super::super::take::utc(T0 + h * HOUR);
        format!("{{\"utc\":\"{utc}\",\"own\":{{\"cpu_some\":[0,{cpu},0]}}}}\n")
    };
    std::fs::write(
        at.join("mem-samples.jsonl"),
        hours.iter().map(line).collect::<String>(),
    )
    .unwrap();
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch a look that filed a miss which the load made, one that kept no load beside the time, and the load of the wrong hours.
#[test]
fn a_look_keeps_the_load_beside_a_time_and_files_no_miss_of_the_load_s() {
    let mut t = trigger("T1");
    t["figures"]["works"]["clock"] = json!(true);
    t["figures"]["works"]["ongoing"] = Value::Null;
    let dir = world("looks-clock", &[t]);
    sampled(
        &dir,
        &[(-2.0, 6.0), (2.0, 36.0), (-90.0, 36.0), (30.0, 36.0)],
    );
    let look = |hours: f64| {
        super::super::tests::at(&dir, hours, "N 5").unwrap();
        records(&dir).pop().unwrap()["figures"].clone()
    };
    let first = look(3.0);
    assert_eq!(first["works"]["stands"], "cannottell");
    assert_eq!(first["works"]["load"]["before"]["cpu"], 6.0);
    assert_eq!(first["works"]["load"]["now"]["cpu"], 36.0);
    assert_eq!(first["works"]["load"]["times"], 2.67);
    assert!(first["used"]["load"].is_null());
    assert!(waiting(&dir.join(".git")).is_empty());
    // as busy before as since: the miss is the change's, and its task names the load
    sampled(&dir, &[(-2.0, 30.0), (2.0, 32.0)]);
    let mut held = std::fs::read_to_string(dir.join(".git/karo-events/samples/mem-samples.jsonl"));
    held = held.map(|t| t.replace("\"own\"", "\"cpu_ghz\":0.7,\"own\""));
    std::fs::write(
        dir.join(".git/karo-events/samples/mem-samples.jsonl"),
        held.unwrap(),
    )
    .unwrap();
    let second = look(72.0);
    assert_eq!(second["works"]["stands"], "missed");
    assert_eq!(second["works"]["load"]["now"]["ghz"], 0.7);
    let filed = waiting(&dir.join(".git"));
    let note = &filed[0].note;
    let load = ". The machine before: work waited for a processor 30.0% of the time";
    assert!(note.contains(load), "{note}");
    let count = super::super::take::counted(&dir).stdout;
    let want = " CLOCKED 2 UNTOLD 1 LOADLESS 0 SPEEDLESS 1 ";
    assert!(count.contains(want), "{count}");
}
