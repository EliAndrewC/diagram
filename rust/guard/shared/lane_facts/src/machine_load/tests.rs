use karo_os::iso;

use super::{compared, moved, over, times, words, Load};

fn load(cpu: f64) -> Load {
    Load {
        cpu,
        ..Load::default()
    }
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch a sample outside the spans counted, a line without the reading taken for a quiet machine, and another file read.
#[test]
fn a_span_s_load_is_the_mean_of_its_own_samples() {
    let d = karo_os::testkit::dir("machine-load");
    let dir = d.join("karo-events/samples");
    std::fs::create_dir_all(dir.join("mem-samples.9.jsonl")).unwrap();
    let line = |at: &str, cpu: f64| {
        format!("{{\"utc\":\"2026-12-28T{at}Z\",\"load1\":9,\"own\":{{\"io_full\":[0,4.0,0],\"cpu_some\":[90,{cpu},0],\"mem_full\":[0,1.0,0]}},\"held\":[]}}\n")
    };
    let text = line("01:00:00", 80.0)
        + &line("02:00:00", 10.0)
        + &line("02:00:10", 20.0)
        + "{\"utc\":\"2026-12-28T02:00:20Z\",\"load1\":9}\n{\"utc\":\"no time at all, this\"}\ncut"
        + "\n"
        + &line("04:00:00", 30.0);
    std::fs::write(dir.join("mem-samples.jsonl"), text).unwrap();
    std::fs::write(dir.join("sampler.log"), line("02:00:05", 99.0)).unwrap();
    let at = |t: &str| iso::epoch(&format!("2026-12-28T{t}Z"));
    let one = (at("02:00:00"), at("03:00:00"));
    let got = over(&d, &[one]).unwrap();
    assert_eq!(
        got.kept(),
        serde_json::json!({"cpu": 15.0, "disk": 4.0, "memory": 1.0})
    );
    // two spans are read as one
    let both = over(&d, &[one, (at("04:00:00"), at("05:00:00"))]).unwrap();
    assert!((both.cpu - 20.0).abs() < 1e-9);
    assert_eq!(over(&d, &[(at("05:00:00"), at("06:00:00"))]), None);
    let said = super::beside(&d, (0.0, 1.0), one);
    assert!(said.contains("before: not on record; now: work waited for a processor 15.0%"));
    // written before the span began, so not opened
    assert_eq!(over(&d, &[(iso::now() + 1e6, iso::now() + 2e6)]), None);
    assert_eq!(over(&d.join("none"), &[one]), None);
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch the hour of 2026-12-28T03Z held against the one before it as though the machine had been alike.
#[test]
fn a_busier_machine_is_told_from_a_slower_step() {
    let (quiet, busy, near) = (load(2.1), load(48.5), load(3.0));
    let far = times(Some(&quiet), Some(&busy));
    assert!(far.is_some_and(|t| (t - 4.29).abs() < 0.01));
    assert_eq!(moved(far), Some(true));
    assert_eq!(moved(times(Some(&busy), Some(&quiet))), Some(false));
    assert_eq!(moved(times(Some(&quiet), Some(&near))), None);
    assert_eq!(moved(times(None, Some(&near))), None);
    assert!(compared(Some(&quiet), Some(&busy)).ends_with("takes 4.29 times as long now: a time that moved by about as much says nothing of a change."));
    assert!(compared(Some(&quiet), Some(&near)).ends_with("too near to matter."));
    let none = compared(None, Some(&near));
    assert!(
        none.starts_with(
            "The machine before: not on record; now: work waited for a processor 3.0% of the time"
        ) && none.ends_with("is not known.")
    );
    assert_eq!(words(None), "not on record");
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch a line with no speed counted as a processor standing still, and a speed told without saying that few samples hold it.
#[test]
fn a_span_s_mean_speed_is_said_beside_its_load() {
    let d = karo_os::testkit::dir("machine-load-speed");
    let dir = d.join("karo-events/samples");
    std::fs::create_dir_all(&dir).unwrap();
    let own = "\"own\":{\"cpu_some\":[0,10.0,0]}";
    let text = format!("{{\"utc\":\"2026-12-28T02:00:00Z\",{own}}}\n{{\"utc\":\"2026-12-28T03:00:00Z\",\"cpu_ghz\":0.7,{own}}}\n{{\"utc\":\"2026-12-28T03:00:10Z\",{own},\"cpu_ghz\":2.0}}\n");
    std::fs::write(dir.join("mem-samples.jsonl"), text).unwrap();
    let at = |t: &str| iso::epoch(&format!("2026-12-28T{t}Z"));
    let of = |from, to| over(&d, &[(at(from), at(to))]).unwrap();
    let all = of("03:00:00", "04:00:00");
    assert!(words(Some(&all)).ends_with("for memory 0.0%, at a mean processor speed of 1.35 GHz"));
    assert_eq!(all.kept()["ghz"], 1.35);
    let some = of("02:00:00", "04:00:00");
    assert!(words(Some(&some)).ends_with("speed of 1.35 GHz (by 2 of 3 samples)"));
    let none = of("02:00:00", "03:00:00");
    assert!(words(Some(&none)).ends_with("for memory 0.0%"));
    assert_eq!(none.kept().get("ghz"), None);
}
