// An answer stands while the figures it rests on are near what they were, is owed again once one has moved, and is told of once.

use std::fmt::Write as _;
use std::path::PathBuf;

use karo_os::iso::epoch;
use serde_json::{json, Value};

use super::super::settled::FILE;
use super::super::Place;
use super::{World, DUE, LIST, SET};
use crate::checks::scratch;
use crate::measure::how_sure::stamp;

// A tree of one setting, `places` at 4, that is no repository: nothing is set in it.
pub(super) fn still(tag: &str) -> World {
    let dir = scratch(tag);
    let tree = dir.canonicalize().unwrap();
    let place = Place {
        common: tree.join("common"),
        shell: "sh".into(),
        tree,
    };
    let w = World { place, _dir: dir };
    let row = json!({"takes": "count", "default": "4", "sets": "a count", "place": "sheet"});
    w.put(LIST, &json!({"places": row}).to_string());
    w
}

// An hour of samples to `until`, the disk's wait at `disk`, with a compiler at work, and as many of an idle machine.
fn samples(w: &World, until: &str, disk: f64) {
    let mut all = String::from("no sample\n");
    for n in 1..=70 {
        for (rustc, disk) in [(1, disk), (0, 0.0)] {
            let own = json!({"cpu_some": [0.0, 20.0, 0.0], "io_full": [0.0, disk, 0.0], "mem_full": [0.0, 1.0, 0.0]});
            let utc = stamp(epoch(until) - 30.0 * f64::from(n));
            let rest = json!({"anon": 2_147_483_648_u64, "rustc": rustc, "own": own}).to_string();
            let _ = writeln!(all, "{{\"utc\":\"{utc}\",{}", &rest[1..]);
        }
    }
    let _ = writeln!(all, "{{\"utc\":\"{}\",broken", stamp(epoch(until) - 5.0));
    let dir = w.place.common.join("karo-events/samples");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("mem-samples.jsonl"), all).unwrap();
    std::fs::write(dir.join("sampler.log"), "x").unwrap();
    std::fs::create_dir_all(dir.join("mem-samples-folder")).unwrap();
}

// Two finished tasks that compiled, `minutes` at the mean, beside one that did not, one of an older day and one with no minutes.
fn finished(w: &World, minutes: f64) {
    let row = |utc: &str, m: f64| {
        format!("{{\"utc\":\"{utc}\",\"minutes\":{{\"by\":{{\"compile\":{m}}}}}}}\n")
    };
    let mut all = row(SET, minutes - 1.0) + &row(SET, minutes + 1.0) + &row(SET, 0.0);
    all += &row("2026-12-01T00:00:00Z", 90.0);
    let _ = writeln!(all, "{{\"utc\":\"{SET}\",\"minutes\":\"unknown\"}}");
    let dir = w.place.common.join("karo-events/usage");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("usage.jsonl"), all).unwrap();
}

fn kept(w: &World, may_move: &Value, rests_on: &Value) {
    let answer = json!({"id": "disk", "asks": "does the disk's wait slow builders?", "answer": "no", "taken": "2026-12-04", "source": "a page",
        "decides": "nothing is lowered", "setting": "builders", "tried": [8, 12], "rests_on": rests_on, "may_move": {"disk-wait": "4"}});
    let all = json!({"may_move": may_move, "results": [answer]});
    w.put(FILE, &all.to_string());
}

fn far() -> Value {
    json!({"a setting": "40%", "disk-wait": "50", "processor-wait": "15", "memory-wait": "3", "memory-gib": "2", "compile-min": "40%"})
}

// Catches the case of 2026-12-28: an answer measured at 5 builders and little waiting on the disk, still relied on at 12 and much; one owed
// again while nothing moved; and a mean over the idle hours, which would hide the wait.
// Asserts SETTING_CHANGED_WITHOUT_TASK.result_stands_while_near.
#[test]
fn an_answer_is_settled_while_its_figures_are_near_and_owed_again_once_one_moved() {
    let w = still("settled-near");
    kept(
        &w,
        &far(),
        &json!({"places": 5, "disk-wait": 2.0, "compile-min": 10.0, "ghz": null, "gone": 3}),
    );
    samples(&w, DUE, 5.0);
    finished(&w, 12.0);
    let said = w.ask(DUE, &["settled"]).stdout;
    assert!(
        said.contains("- SETTLED: does the disk's wait slow builders? (`disk`, taken 2026-12-04)"),
        "{said}"
    );
    assert!(said.contains("near: 10 minutes of compiling a task that compiled, now 12; 2 % of the time all work waited for the disk, now 5; places 5, now 4"), "{said}");
    assert!(
        said.contains("not compared: ghz, not on record then; gone, not on record now"),
        "{said}"
    );
    assert!(said.contains("KEPT 1 OWED 0 TOLD 0"), "{said}");
    assert_eq!(
        w.ask(DUE, &["moved"]).stdout,
        "no answer has moved that was not told\n"
    );
    // its own bound on the disk stands over the file's
    samples(&w, DUE, 9.0);
    let said = w.ask(DUE, &["settled"]).stdout;
    assert!(
        said.contains("- OWED AGAIN: ") && said.contains("KEPT 1 OWED 1 TOLD 0"),
        "{said}"
    );
    assert!(
        said.contains("moved too far: 2 % of the time all work waited for the disk, now 9\n"),
        "{said}"
    );
    kept(&w, &far(), &json!({"places": 12}));
    let said = w.ask(DUE, &["settled"]).stdout;
    assert!(said.contains("moved too far: places 12, now 4\n"), "{said}");
    // compiles that became much faster: 100% is half as well as double
    kept(
        &w,
        &json!({"compile-min": "100%"}),
        &json!({"compile-min": 21.2}),
    );
    finished(&w, 11.0);
    assert!(w.ask(DUE, &["settled"]).stdout.contains("- SETTLED"));
    finished(&w, 8.6);
    let said = w.ask(DUE, &["settled"]).stdout;
    assert!(
        said.contains("moved too far: 21.2 minutes of compiling a task that compiled, now 8.6\n"),
        "{said}"
    );
}

// Catches an answer told of at every look, and one taken again that is never told of again.
// Asserts SETTING_CHANGED_WITHOUT_TASK.result_stands_while_near.
#[test]
fn an_answer_that_moved_is_told_once_until_it_is_taken_again() {
    let w = still("settled-told");
    kept(&w, &far(), &json!({"places": 12}));
    let first = w.ask(DUE, &["moved"]).stdout;
    assert!(
        first.starts_with("answers of earlier trials no longer hold")
            && first.contains("moved: places 12, now 4"),
        "{first}"
    );
    assert_eq!(w.rows()[0]["tell"], first.trim_end());
    assert!(w.ask(DUE, &["moved"]).stdout.starts_with("no answer"));
    assert!(w
        .ask("2026-12-20T17:00:00Z", &["settled"])
        .stdout
        .contains("TOLD 1 "));
    let again = w.read(FILE).replace("2026-12-04", "2026-12-19");
    w.put(FILE, &again);
    assert!(w.ask(DUE, &["moved"]).stdout.starts_with("answers of"));
    assert_eq!(w.rows().len(), 2);
}

// Catches a value outside those tried taken for settled, and a trial run with nobody told what is known.
// Asserts SETTING_CHANGED_WITHOUT_TASK.result_stands_while_near.
#[test]
fn a_question_nobody_answered_is_never_tried_and_a_set_says_what_is_known() {
    let w = World::new("settled-never");
    let none = w.set("places", "5", SET, "").stdout;
    assert!(
        none.contains("What is settled of places was not read: .settings/results.json: "),
        "{none}"
    );
    kept(&w, &far(), &json!({"places": 4}));
    let asked = |words: &[&str]| w.ask(DUE, words).stdout;
    assert!(asked(&["settled", "--set", "builders", "--to", "10"]).contains("KEPT 1 "));
    assert!(asked(&["settled", "--ask", "Disk SLOW"]).contains("KEPT 1 "));
    for words in [
        ["--set", "builders", "--to", "20"],
        ["--set", "places", "--ask", ""],
        ["--set", "", "--ask", "memory"],
    ] {
        let all: Vec<&str> = std::iter::once("settled").chain(words).collect();
        assert!(asked(&all).contains("- NEVER TRIED: "), "{words:?}");
    }
    for words in [["settled", "--to", "9"], ["settled", "--set", "builders"]] {
        let bad = w.ask(
            DUE,
            &[words[0], words[1], words.get(2).unwrap_or(&""), "--to", "x"],
        );
        assert_ne!(bad.code, 0);
    }
    assert_eq!(w.ask(DUE, &["settled", "--to", "9"]).code, 1);
    let known = w.set("builders", "9", "2026-12-20T13:00:00Z", "").stdout;
    assert!(
        known.contains("TRIAL: builders 4 to 9") && known.contains("(`disk`, taken 2026-12-04)"),
        "{known}"
    );
}

// Catches a look that keeps no figures, a trial not judged taken for an answer, and an older look at the same values standing beside the newer.
// Asserts SETTING_CHANGED_WITHOUT_TASK.result_stands_while_near.
#[test]
fn a_look_keeps_the_figures_its_answer_rests_on() {
    let w = World::new("settled-look");
    w.put(FILE, &json!({"may_move": far(), "results": []}).to_string());
    w.squeezed();
    w.set("builders", "8", SET, "");
    samples(&w, DUE, 5.0);
    assert_eq!(w.ask(DUE, &["look"]).code, 0);
    let line = w.kept().remove(0);
    assert_eq!(
        line["rests_on"],
        json!({"places": 4.0, "disk-wait": 5.0, "processor-wait": 20.0, "memory-wait": 1.0, "memory-gib": 2.0})
    );
    let mut newer = line.clone();
    newer["trial"] = json!("builders@newer");
    let mut spoiled = line.clone();
    spoiled["to"] = json!("9");
    spoiled["word"] = json!("NOT JUDGED");
    let file = super::super::record::kept(&w.place.tree);
    for l in [newer, spoiled, json!({"trial": "old", "word": "BETTER"})] {
        super::super::record::append(&file, &l).unwrap();
    }
    let said = w.ask(DUE, &["settled"]).stdout;
    assert!(
        said.contains("- SETTLED: is builders better at 8 than at 4? (`builders@newer`"),
        "{said}"
    );
    assert!(said.contains("KEPT 1 OWED 0"), "{said}");
}

// Catches a file that does not read passed over in silence: every answer would then seem never tried.
// Asserts SETTING_CHANGED_WITHOUT_TASK.result_stands_while_near.
#[test]
fn a_file_or_a_bound_that_does_not_read_is_said() {
    let w = still("settled-bad");
    w.put(FILE, "{");
    assert_eq!(w.ask(DUE, &["moved"]).code, 1);
    for word in ["some", "0", "-4%"] {
        kept(&w, &json!({"a setting": word}), &json!({"places": 4}));
        let bad = w.ask(DUE, &["settled"]);
        assert!(
            bad.code == 1
                && bad
                    .stderr
                    .contains(&format!("disk, places: may move \"{word}\"")),
            "{}",
            bad.stderr
        );
    }
    kept(&w, &json!({}), &json!({"places": 4}));
    assert_eq!(w.ask(DUE, &["moved"]).code, 1);
}

// Catches a kept answer the tool cannot read, one that rests on nothing, and one whose figure is no figure or setting there is.
// Asserts SETTING_CHANGED_WITHOUT_TASK.result_stands_while_near.
#[test]
fn every_answer_kept_can_be_read_and_names_figures_there_are() {
    let tree = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let all: Value =
        serde_json::from_str(&std::fs::read_to_string(tree.join(FILE)).unwrap()).unwrap();
    let answers = all["results"].as_array().unwrap();
    assert!(answers.len() >= 4);
    for a in answers {
        let figures = a["rests_on"].as_object().unwrap();
        assert!(figures.values().any(Value::is_number), "{}", a["id"]);
        for name in figures.keys() {
            let measured = super::super::conditions::MEASURED
                .iter()
                .any(|(m, _)| m == name);
            assert!(
                measured || karo_lane_facts::knobs::knob(&tree, name).is_ok(),
                "{name}"
            );
        }
    }
    let w = still("settled-kept");
    w.put(FILE, &all.to_string());
    assert_eq!(w.ask(DUE, &["settled"]).code, 0);
}
