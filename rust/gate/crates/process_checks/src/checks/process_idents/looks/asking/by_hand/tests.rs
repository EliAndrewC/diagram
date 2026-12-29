use karo_lane_facts::watch_filing::waiting as left;

use super::super::super::take::{counted as count_line, take};
use super::super::super::tests::{records, trigger, world};
use super::super::tests::Clone;
use super::*;
use crate::checks::tests::git;

// A trigger of `task` whose three figures are left to a person, `works` marked as ongoing damage where `ongoing`.
fn by_hand(task: &str, ongoing: bool) -> Value {
    let mut t = trigger(task);
    for name in FIGURES {
        t["figures"][name] = json!({"by_hand": format!("the session: count {name}")});
    }
    t["figures"]["works"]["ongoing"] = json!(ongoing);
    t
}

// The clone with a look taken at `hours` at each change of `all`.
fn looked(tag: &str, all: &[Value], hours: f64) -> Clone {
    let mut c = Clone::new(tag);
    c.dir = world(tag, all);
    c.pass(hours, &take).unwrap();
    c
}

fn read_page(c: &Clone) -> String {
    let lane = karo_text::names::lane_dir(&c.common());
    std::fs::read_to_string(lane.join("looks-read.md")).unwrap()
}

fn answer(task: &str, figure: &str, stands: &str, value: &Value) -> String {
    json!({"task": task, "rule": "SOME_RULE.one", "figure": figure, "stands": stands, "value": value, "how": "grep -c x\nin the log"})
        .to_string()
}

fn stands(r: &Value) -> Vec<String> {
    FIGURES
        .iter()
        .map(|n| words(&r["figures"][n], "stands").to_owned())
        .collect()
}

// Would catch a figure left to a person that nobody is given, a miss that files nothing, one filed twice by a pass cut short, a use count
// judged before its look, a figure the agent passed over left as if it were good, and an agent not told where the figure's words are defined
// or that a time in them, the last 7 days say, never reaches back past the landing.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn a_figure_left_to_a_person_is_read_and_its_miss_is_filed() {
    let c = looked(
        "by-hand-read",
        &[by_hand("T1", true), by_hand("T2", false)],
        72.0,
    );
    let said = c.pass(72.1, &pass).unwrap();
    assert!(said.contains("2 change(s) whose figures an agent is to read"));
    let page = read_page(&c);
    for part in [
        "### T1, `SOME_RULE.one`, look 2",
        "- `works` (ongoing damage): the session: count works",
        "since 2026-12-01T00:00:00Z. Its card: `docs/process/SOME_RULE/CLAUDE.md`.",
        "never reaches back past it: count from the landing or from that time's start, whichever is later.",
        "since the landing that the count could still cross its line, answer `early`",
    ] {
        assert!(page.contains(part), "{part}\n{page}");
    }
    assert!(!page.contains("- `used`"));
    assert!(!page.contains("say otherwise"));
    assert_eq!(c.pass(72.2, &pass).unwrap(), "");
    let said = [
        answer("T1", "works", "far", &json!(9)),
        answer("T1", "unbroken", "good", &json!(0)),
        answer("T2", "works", "far", &json!(4)),
    ]
    .join("\n");
    c.end(READ, 72.3, &format!("Here they are.\n{said}\n"));
    let ended = kept::read(&c.common(), READ);
    // cut short between its filings and its commit, the pass is done over whole
    let cut = |w: &World| {
        pass(&World {
            tree: w.tree,
            common: w.common,
            now: w.now,
            before: None,
            run: w.run,
            file: &|_| Err("no filing".to_owned()),
        })
    };
    assert_eq!(c.pass(72.3, &cut), Err("no filing".to_owned()));
    assert_eq!(kept::read(&c.common(), READ), ended);
    assert_eq!(left(&c.common()).len(), 3);
    assert!(c
        .pass(72.4, &pass)
        .unwrap()
        .contains("4 figure(s) left to a person settled"));
    let kept_rows = records(&c.dir);
    assert_eq!(stands(&kept_rows[0]), ["damage", "good", "unjudged"]);
    assert_eq!(stands(&kept_rows[1]), ["missed", "unread", "unjudged"]);
    assert_eq!(kept_rows[0]["figures"]["works"]["value"], 9);
    assert_eq!(kept_rows[0]["rule"], "one");
    let filed = left(&c.common());
    let first: Vec<(bool, bool)> = filed
        .iter()
        .map(|f| (f.first, f.note.contains("was read as")))
        .collect();
    assert_eq!(filed.len(), 3);
    assert!(first.contains(&(true, true)) && first.contains(&(false, true)));
    assert!(filed
        .iter()
        .any(|f| f.note.contains("the agent gave no answer to it")));
    assert!(filed.iter().all(|f| !f.note.contains('\n')));
    // the end not written, the pass is done over and does nothing twice
    let tip = git(&c.dir, &["rev-parse", "staging"]);
    kept::write(&c.common(), READ, &ended).unwrap();
    c.pass(72.5, &pass).unwrap();
    assert_eq!(git(&c.dir, &["rev-parse", "staging"]), tip);
    assert_eq!(left(&c.common()).len(), 3);
    // the figure passed over is not counted as read, and its change stands unread
    assert_eq!(c.pass(72.6, &counted), "UNREAD 1 READ 3 NOTHING 0");
    assert_eq!(c.pass(300.0, &counted), "UNREAD 0 READ 3 NOTHING 0");
    assert!(count_line(c.dir.path())
        .stdout
        .contains(" READ 3 NOTHING 0"));
}

// Would catch the first look read for every change, or for none where a miss is damage that goes on.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn a_first_look_is_read_only_where_a_miss_is_ongoing_damage() {
    let c = looked(
        "by-hand-first",
        &[by_hand("T1", true), by_hand("T2", false)],
        3.0,
    );
    let said = c.pass(3.1, &pass).unwrap();
    assert!(said.contains("1 change(s)"), "{said}");
    assert!(read_page(&c).contains("### T1") && !read_page(&c).contains("### T2"));
    // the second look was taken while the agent worked: its answer is of the first, and the second is asked about
    c.pass(72.0, &take).unwrap();
    c.end(READ, 72.1, &answer("T1", "works", "missed", &json!(9)));
    let said = c.pass(72.2, &pass).unwrap();
    assert!(said.contains("0 figure(s)") && said.contains("2 change(s)"));
    assert!(left(&c.common()).is_empty());
    let late = |hours: f64| c.pass(hours, &counted);
    assert_eq!(late(119.0), "UNREAD 0 READ 0 NOTHING 0");
    assert_eq!(late(121.0), "UNREAD 2 READ 0 NOTHING 0");
}

// Would catch a figure put off past the last look, one said with no word of how it was got taken as good, a use count never judged, and a
// figure that had nothing to count filed as a miss: of S1309's freeze, 0 refusals while no check of a page ran were read as damage.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn a_figure_too_early_or_with_nothing_to_count_waits_for_the_next_look_and_not_past_the_last() {
    let c = looked(
        "by-hand-early",
        &[by_hand("T1", false), by_hand("T2", true)],
        72.0,
    );
    c.pass(72.1, &pass).unwrap();
    assert!(read_page(&c).contains("- `nothing`: no occasion"));
    let said = [
        answer("T1", "works", "early", &Value::Null),
        json!({"task": "T1", "rule": "SOME_RULE.one", "figure": "unbroken", "stands": "good"})
            .to_string(),
        answer("T2", "works", "nothing", &json!(0)),
        answer("T2", "unbroken", "nothing", &json!(0)),
    ];
    c.end(READ, 72.2, &said.join("\n"));
    c.pass(72.3, &pass).unwrap();
    let all = records(&c.dir);
    assert_eq!(stands(&all[0]), ["early", "unread", "unjudged"]);
    assert_eq!(stands(&all[1]), ["nothing", "nothing", "unjudged"]);
    assert!(left(&c.common()).iter().all(|f| !f.note.contains("T2")));
    assert_eq!(c.pass(72.4, &counted), "UNREAD 1 READ 0 NOTHING 2");
    let last = 3.0 * 168.0;
    c.pass(last, &take).unwrap();
    c.pass(last + 0.1, &pass).unwrap();
    assert!(read_page(&c).contains("- `used`"));
    let said = [
        answer("T1", "works", "early", &Value::Null),
        answer("T1", "unbroken", "unread", &Value::Null),
        answer("T1", "used", "good", &json!(3)),
        answer("T2", "works", "nothing", &json!(0)),
        answer("T2", "unbroken", "good", &json!(0)),
        answer("T2", "used", "good", &json!(1)),
    ];
    c.end(READ, last + 0.2, &said.join("\n"));
    c.pass(last + 0.3, &pass).unwrap();
    let all = records(&c.dir);
    assert_eq!(stands(&all[0]), ["early", "unread", "unjudged"]);
    assert_eq!(stands(&all[2]), ["unread", "unread", "good"]);
    assert_eq!(stands(&all[3]), ["unread", "good", "good"]);
    // all that nobody could read is one task
    let marks: std::collections::BTreeSet<String> =
        left(&c.common()).into_iter().map(|f| f.mark).collect();
    assert_eq!(marks.len(), 1);
}

// Would catch a silent agent asked again without end, and silence nobody hears of.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn agents_that_answer_nothing_are_filed_and_end_for_the_day() {
    let c = looked("by-hand-silent", &[by_hand("T1", false)], 72.0);
    for n in 0..3 {
        let at = 72.1 + f64::from(n);
        assert!(c.pass(at, &pass).unwrap().contains("1 change(s)"));
        assert!(left(&c.common()).is_empty());
        c.end(READ, at + 0.1, "I could not.\n");
    }
    let said = c.pass(75.0, &pass).unwrap();
    assert!(said.contains("were not read") && !said.contains("change(s)"));
    assert!(left(&c.common())[0].key.starts_with("figures unread"));
    assert_eq!(c.pass(76.0, &pass).unwrap(), "");
    assert!(c.pass(97.0, &pass).unwrap().contains("1 change(s)"));
    assert_eq!(kept::read(&c.common(), READ)["failures"], 3);
}

// Would catch an agent that judges a time without the load it was taken under, a miss of the load's filed as the change's, one excused where
// the load had not moved, and one put off past the last look.
// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
#[test]
fn a_time_left_to_a_person_is_read_with_its_load() {
    let mut t = by_hand("T1", false);
    t["figures"]["works"]["clock"] = json!(true);
    let mut c = Clone::new("by-hand-load");
    c.dir = world("by-hand-load", &[t]);
    let at = c.common().join("karo-events/samples");
    std::fs::create_dir_all(&at).unwrap();
    let line = |(utc, cpu): (&str, u32)| {
        format!("{{\"utc\":\"{utc}\",\"own\":{{\"cpu_some\":[0,{cpu},0]}}}}\n")
    };
    let samples = [("2026-11-30T12:00:00Z", 6), ("2026-12-01T12:00:00Z", 36)];
    let samples: String = samples.into_iter().map(line).collect();
    std::fs::write(at.join("mem-samples.jsonl"), samples).unwrap();
    let read = |hours: f64| {
        c.pass(hours, &take).unwrap();
        c.pass(hours + 0.1, &pass).unwrap();
        let page = read_page(&c);
        let said = ["works", "unbroken"].map(|n| answer("T1", n, "cannottell", &json!(9)));
        c.end(READ, hours + 0.2, &said.join("\n"));
        c.pass(hours + 0.3, &pass).unwrap();
        (page, stands(records(&c.dir).last().unwrap()))
    };
    let (page, judged) = read(72.0);
    let load = "- `works`: the session: count works\n  - Its load: The machine before: work waited for a processor 6.0% of the time";
    assert!(page.contains(load), "{page}");
    assert_eq!(page.matches("Its load").count(), 1);
    assert_eq!(judged, ["cannottell", "unread", "unjudged"]);
    assert_eq!(left(&c.common()).len(), 1);
    let mut f = records(&c.dir)[0]["figures"]["works"].clone();
    assert!(excusable(&f));
    f["ongoing"] = json!(true);
    assert!(!excusable(&f));
    // no look comes after the third to tell
    assert_eq!(read(3.0 * 168.0).1[0], "unread");
}
