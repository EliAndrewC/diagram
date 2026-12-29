// What the watchdog finds goes to a helper and not to the session, and comes back as news, as the session's own, or as it stood where no
// helper answered it. Nothing is lost between the two, and an ask waits for a helper only so long.

use std::cell::{Cell, RefCell};
use std::path::Path;

use karo_gate_task_tree::told;
use serde_json::json;

use super::{
    cli, judges, live, news, step, Desk, AGENT, BOUND_S, MOST, READER, STANDING_S, WAIT_S,
};
use crate::dispatch::Sent;
use crate::watchdog::{find, lines, Finding};

fn finding(kind: &'static str, line: &str) -> Finding {
    Finding {
        kind,
        line: line.to_owned(),
        evidence: json!({}),
    }
}

// A `/proc` in which the process `pid` is the `agent` at work, or, with none, gone.
fn process(proc: &Path, pid: u32, agent: Option<&str>) {
    let at = proc.join(pid.to_string());
    let Some(agent) = agent else {
        std::fs::remove_dir_all(at).unwrap();
        return;
    };
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("stat"), format!("{pid} (claude) S 1")).unwrap();
    let env = format!("{}={agent}\0", karo_lane_facts::agent::ENV);
    std::fs::write(at.join("environ"), env).unwrap();
}

// A desk whose helpers are pids past any the machine gives, so that no signal could reach a process: started ones, their prompts kept.
pub(super) struct World {
    pub(super) dir: told::Told,
    pub(super) prompts: RefCell<Vec<String>>,
    agents: RefCell<Vec<String>>,
    refused: Cell<bool>,
}

const FIRST: u32 = 3_000_000_000;

impl World {
    pub(super) fn new(name: &str) -> Self {
        let dir = told::dir(name);
        std::fs::create_dir_all(karo_text::names::lane_dir(dir.path())).unwrap();
        Self {
            dir,
            prompts: RefCell::default(),
            agents: RefCell::default(),
            refused: Cell::new(false),
        }
    }

    fn pid(n: usize) -> u32 {
        FIRST + u32::try_from(n).unwrap()
    }

    fn log(&self, n: usize) -> std::path::PathBuf {
        self.dir.path().join(format!("out-{n}"))
    }

    // One step at `now` on `found`: the lines that wake the session.
    pub(super) fn step(&self, now: f64, found: Vec<Finding>) -> Vec<String> {
        let proc = self.dir.path().join("proc");
        let start = |agent: &str, prompt: &str| {
            if self.refused.get() {
                return Err("no room".to_owned());
            }
            let n = self.prompts.borrow().len();
            self.prompts.borrow_mut().push(prompt.to_owned());
            self.agents.borrow_mut().push(agent.to_owned());
            process(&proc, Self::pid(n), Some(agent));
            Ok(Sent {
                pid: Self::pid(n),
                log: self.log(n),
            })
        };
        let d = Desk {
            common: self.dir.path(),
            proc: &proc,
            start: &start,
        };
        let woke = step(&d, now, found).unwrap();
        woke.into_iter().map(|f| f.line).collect()
    }

    // The helper `n` ends with `said`.
    pub(super) fn end(&self, n: usize, said: &str) {
        std::fs::write(self.log(n), said).unwrap();
        process(&self.dir.path().join("proc"), Self::pid(n), None);
    }
}

// Asserts COORDINATOR_KEPT_AWAKE.desk_answers_first.
#[test]
fn a_finding_goes_to_a_helper_and_only_what_cannot_wait_wakes_the_session() {
    let w = World::new("desk-news");
    let owed = || vec![finding(find::LANE, "lane: T1 ended - file it")];
    assert!(w.step(10.0, owed()).is_empty());
    assert!(w.prompts.borrow()[0].ends_with("lane: T1 ended - file it"));
    assert!(w.step(20.0, Vec::new()).is_empty());
    assert_eq!(w.prompts.borrow().len(), 1);
    // a report with nothing to tell wakes nobody, and the log keeps it beside its asks
    w.end(0, "Filed as S9.\n");
    assert!(w.step(30.0, Vec::new()).is_empty());
    let log = lines(w.dir.path());
    let last = log.last().unwrap();
    assert_eq!(
        (&last["event"], &last["report"], &last["woke"]),
        (&json!("desk"), &json!("Filed as S9."), &json!(0))
    );
    assert_eq!(last["asks"], "lane: T1 ended - file it");
    // the same words again are the lane's own second line, and go to a helper of their own
    assert!(w.step(40.0, owed()).is_empty());
    w.end(
        1,
        "Done.\n- **GM NOW: the lane stands still.**\n- **GM: the move is live.**\nSESSION: name S5 when you put question 3\nGM:\n",
    );
    let news = "watchdog: news for the GM: the lane stands still.\nwatchdog: its helper leaves to this session: name S5 when you put question 3";
    assert_eq!(w.step(50.0, Vec::new()), [news]);
    // a watch that ended before its wake was written leaves the news to the next
    assert_eq!(w.step(60.0, Vec::new()), [news]);
    super::told(w.dir.path());
    assert!(w.step(70.0, Vec::new()).is_empty());
    // news that stops no work woke nobody, and is on the log and the list
    let log = lines(w.dir.path());
    let kept: Vec<_> = log.iter().filter(|l| l["event"] == "kept").collect();
    assert_eq!(kept.len(), 1);
    assert_eq!(
        kept[0]["found"][0]["line"],
        "watchdog: news for the GM: the move is live."
    );
    assert_eq!(karo_lane::owed_due::news::untold(w.dir.path()).len(), 2);
    assert!(super::news("All is well.").is_empty());
}

// Asserts COORDINATOR_KEPT_AWAKE.desk_answers_first.
#[test]
fn an_ask_past_three_helpers_waits_for_a_place_and_what_cannot_wait_skips_it() {
    let w = World::new("desk-many");
    assert_eq!(
        w.step(1.0, vec![finding("dispatch", "start it")]),
        ["start it"]
    );
    assert!(w.prompts.borrow().is_empty());
    super::told(w.dir.path());
    for n in 0..MOST {
        let ask = format!("ask {n}");
        assert!(w.step(10.0, vec![finding("pick", &ask)]).is_empty());
        assert!(w.prompts.borrow()[n].ends_with(&ask));
    }
    // past the most there may be, an ask waits, and goes to the first place that is free
    let more = |at: f64, line: &str| w.step(at, vec![finding("pick", line)]);
    assert!(more(11.0, "one more").is_empty());
    assert_eq!(w.prompts.borrow().len(), MOST);
    w.end(1, "Done.");
    assert!(w.step(20.0, Vec::new()).is_empty());
    assert!(w.prompts.borrow()[MOST].ends_with("\n\none more"));
    // and one that found no place in its time wakes the session, while a later one still waits
    assert!(more(30.0, "too long").is_empty() && more(100.0, "later").is_empty());
    assert!(w.step(29.0 + WAIT_S, Vec::new()).is_empty());
    let woke = w.step(30.0 + WAIT_S, Vec::new());
    assert_eq!(woke.len(), 1);
    assert!(woke[0].contains("3 have been at work") && woke[0].ends_with("\ntoo long"));
    assert_eq!(w.prompts.borrow().len(), MOST + 1);
}

// Would catch the desk judged by its own helpers, as #587 was on 2026-12-26, which called their work whole where two items were not.
// Asserts COORDINATOR_KEPT_AWAKE.desk_answers_first.
#[test]
fn an_ask_that_judges_the_desk_goes_to_a_reader_of_its_own() {
    let w = World::new("desk-judged");
    let judged = crate::wake::due_line(587, "#587 S1844's desk is live: read its first reports");
    let both = format!("lane: T1 ended\n{judged}");
    assert!(w.step(1.0, vec![finding(find::LANE, &both)]).is_empty());
    assert_eq!(*w.agents.borrow(), [AGENT, READER]);
    let prompts = w.prompts.borrow().clone();
    assert!(prompts[0].ends_with("\n\nlane: T1 ended") && prompts[1].ends_with(&judged));
    // the reader is known at work by its own name, and its word wakes the session as a helper's does
    assert!(w.step(2.0, Vec::new()).is_empty());
    w.end(1, "SESSION: two items were lost");
    let woke = w.step(3.0, Vec::new());
    assert_eq!(
        woke,
        ["watchdog: its helper leaves to this session: two items were lost"]
    );
    assert_eq!(
        cli(
            w.dir.path(),
            w.dir.path(),
            [Some("audit the desk".to_owned()), None],
            4.0
        )
        .code,
        0
    );
    let _ = w.step(5.0, Vec::new());
    assert_eq!(w.agents.borrow().last().unwrap(), READER);
    for ask in [
        "lane: the builder of S1925 ended - read the desk's report",
        "owed: #5 tell the GM the desk is live",
        "owed: #5 read the desktop's log",
    ] {
        assert!(!judges(ask), "{ask}");
    }
}

// A condition that holds is found at each check: it is asked once an hour, not once a minute.
// Asserts COORDINATOR_KEPT_AWAKE.desk_answers_first.
#[test]
fn what_still_holds_is_asked_again_after_an_hour() {
    let w = World::new("desk-again");
    let due = || vec![finding("owed-due", "#5 is due")];
    for at in [0.0, 60.0, 3599.0] {
        let _ = w.step(at, due());
    }
    assert_eq!(w.prompts.borrow().len(), 1);
    let _ = w.step(3601.0, due());
    assert_eq!(w.prompts.borrow().len(), 2);
}

// Would catch an item that the wait's step gave one helper going to a second as the watchdog's own finding, as #587 did on 2026-12-26.
// Asserts COORDINATOR_KEPT_AWAKE.desk_answers_first.
#[test]
fn an_item_the_lane_named_is_no_second_ask_as_a_finding() {
    let w = World::new("desk-item");
    let lane = |item: &str| crate::wake::due_line(5, item);
    let due = |item: &str| {
        vec![Finding {
            kind: "owed-due",
            line: format!("watchdog: owed item due - {item}"),
            evidence: json!({"owed": [5], (find::AS_LANE): lane(item)}),
        }]
    };
    let both = format!("lane: T1 ended\n{}", lane("#5 judge it"));
    let _ = w.step(0.0, vec![finding(find::LANE, &both)]);
    let _ = w.step(60.0, due("#5 judge it"));
    assert_eq!(w.prompts.borrow().len(), 1);
    let _ = w.step(120.0, due("#5 judge both"));
    assert_eq!(w.prompts.borrow().len(), 2);
    let _ = w.step(3700.0, due("#5 judge it"));
    assert_eq!(w.prompts.borrow().len(), 3);
}

// Asserts COORDINATOR_KEPT_AWAKE.desk_answers_first.
#[test]
fn an_ask_no_helper_answered_wakes_the_session_as_it_stands() {
    let w = World::new("desk-none");
    w.refused.set(true);
    let one = |line: &str| vec![finding(find::LANE, line)];
    let woke = w.step(1.0, one("lane: red"));
    assert_eq!(woke, ["watchdog: no helper answered what follows (no room) - it is this session's:\nlane: red"]);
    super::told(w.dir.path());
    w.refused.set(false);
    // one dead with no report
    assert!(w.step(2.0, one("lane: a")).is_empty());
    process(&w.dir.path().join("proc"), World::pid(0), None);
    let woke = w.step(3.0, Vec::new());
    assert!(woke[0].contains("it ended with no report") && woke[0].ends_with("\nlane: a"),);
    super::told(w.dir.path());
    // one alive past its bound: its pid is past any a signal is sent to
    assert!(w.step(4.0, one("lane: b")).is_empty());
    let woke = w.step(5.0 + BOUND_S, Vec::new());
    assert!(woke[0].contains("it passed its bound") && woke[0].ends_with("\nlane: b"),);
}

// Asserts COORDINATOR_KEPT_AWAKE.desk_answers_first.
#[test]
fn an_ask_by_hand_and_a_standing_one_are_laid_by_the_command() {
    let w = World::new("desk-hand");
    let at = w.dir.path();
    let run = |ask: &str, every: &str| {
        let some = |s: &str| Some(s.to_owned());
        cli(at, at, [some(ask), some(every)], 1.0)
    };
    assert_eq!((run("", "").code, run("a", "b").code), (2, 2));
    assert_eq!(run("", "missing").code, 1);
    assert_eq!(run("why is b3 idle", " ").code, 0);
    std::fs::write(at.join("check.md"), "the half-hourly check").unwrap();
    assert_eq!(run("", "check.md").code, 0);
    let _ = w.step(100.0, Vec::new());
    let first = w.prompts.borrow()[0].clone();
    assert!(first.ends_with("asked by hand: why is b3 idle\n\nthe half-hourly check"));
    let _ = w.step(99.0 + STANDING_S, Vec::new());
    assert_eq!(w.prompts.borrow().len(), 1);
    let _ = w.step(100.0 + STANDING_S, Vec::new());
    assert_eq!(w.prompts.borrow().len(), 2);
    assert_eq!(run("", "none").code, 0);
    let _ = w.step(200.0 + 2.0 * STANDING_S, Vec::new());
    assert_eq!(w.prompts.borrow().len(), 2);
    assert!(news("").is_empty());
}

// The live start, by a stand-in for `claude`, and none where the runner starts no agents.
// Asserts COORDINATOR_KEPT_AWAKE.desk_answers_first.
#[test]
fn the_helper_is_started_by_the_runner_s_program_or_not_at_all() {
    let w = World::new("desk-live");
    let common = w.dir.path().join(".git");
    let tree = karo_text::layout::Layout::from_common(&common).coordinator();
    std::fs::create_dir_all(&tree).unwrap();
    std::fs::create_dir_all(karo_text::names::lane_dir(&common)).unwrap();
    let stub = w.dir.path().join("stub");
    karo_gate_core::write_executable(&stub, "#!/bin/sh\necho \"$2 $4 $KARO_DESK_SCRATCH\"\n");
    let env = |k: &str| match k {
        crate::dispatch::PROGRAM => Some(stub.to_string_lossy().into_owned()),
        "SCRATCH_SWEEP_TMP" => Some(w.dir.path().to_string_lossy().into_owned()),
        _ => None,
    };
    let none = live(&common, &|_| None, AGENT, "x");
    assert!(none.is_err_and(|e| e.contains("run-dispatch")));
    let by = karo_lane::tiers::By {
        why: "the desk's test",
        who: "test",
        utc: "2026-12-26T00:00:00Z",
    };
    karo_lane::tiers::set(&tree, karo_lane::tiers::RUN_DISPATCH, "runner", by).unwrap();
    let run = |agent: &str| {
        let sent = live(&common, &env, agent, "look").unwrap();
        let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
        let said = || std::fs::read_to_string(&sent.log).unwrap_or_default();
        while !said().contains(agent) && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        said()
    };
    // the folder is made, and named alike to the helper and to the guard
    let said = run(AGENT);
    let own = said.trim_end().rsplit(' ').next().unwrap();
    assert!(Path::new(own).is_dir(), "{said}");
    let words = format!("look\n\nYour scratch folder, made for you alone: {own} {AGENT} {own}\n");
    assert_eq!(said, words);
    assert_eq!(run("process-look"), "look process-look \n");
}

// Would catch two helpers given one folder, and a start that tries for ever where none can be made.
// Asserts COORDINATOR_KEPT_AWAKE.desk_deletes_nothing.
#[test]
fn each_helper_has_a_scratch_folder_of_its_own() {
    let dir = told::dir("desk-scratch");
    let made = [(); 2].map(|()| super::scratch(dir.path(), 7.9).unwrap());
    let named = |n: usize| dir.path().join(format!("desk-{n}"));
    assert_eq!(made.map(std::path::PathBuf::from), [named(7), named(8)]);
    let none = super::scratch(&dir.path().join("gone"), 7.0);
    assert!(none.is_err_and(|e| e.contains("its scratch folder")));
}

// Would catch a helper's news for the GM known to the session alone, which may let it go; and news lost, or kept twice, by a runner that ended
// before it had taken the helper's record away.
// Asserts COORDINATOR_KEPT_AWAKE.desk_answers_first.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn news_for_the_gm_is_on_the_owed_list_before_the_session_is_woken() {
    let w = World::new("desk-news-kept");
    let common = w.dir.path();
    let run = || {
        let r = json!({"pid": 0, "t": 1.0, "log": w.log(0).to_string_lossy(), "asks": "a"});
        super::put(common, 1.0, super::RUN, &r.to_string()).unwrap();
    };
    let owed =
        || std::fs::read_to_string(common.join(karo_lane::owed_due::FILE)).unwrap_or_default();
    std::fs::write(
        w.log(0),
        "Done.\nSESSION: stop it\nGM: keep the split?\n- **GM:** the map is up",
    )
    .unwrap();
    run();
    // the list cannot be written: nothing is taken for told, and the record stays for the next step
    std::fs::create_dir(common.join(karo_lane::owed_due::FILE)).unwrap();
    let d = Desk {
        common,
        proc: common,
        start: &|_, _| Err(String::new()),
    };
    assert!(step(&d, 2.0, Vec::new()).is_err());
    std::fs::remove_dir(common.join(karo_lane::owed_due::FILE)).unwrap();
    assert_eq!(w.step(3.0, Vec::new()).len(), 1);
    let first = owed();
    assert_eq!(first.lines().count(), 2, "{first}");
    assert!(
        first.contains(r#""gm":"keep the split?""#) && first.contains(r#""gm":"the map is up""#)
    );
    run();
    let _ = w.step(4.0, Vec::new());
    assert_eq!(owed(), first);
}

// The wake over a standstill of `develop` skips the desk, and its news for the GM stands on the owed list before the session is woken.
// Asserts COORDINATOR_KEPT_AWAKE.standstill_owned.
#[test]
fn a_standstill_past_its_helper_s_time_wakes_the_session_and_keeps_the_gm_s_news() {
    let w = World::new("desk-stuck");
    let stuck = Finding {
        evidence: json!({"gm": "work waits"}),
        ..finding(crate::watchdog::progress::stuck::STUCK, "develop stands")
    };
    assert_eq!(w.step(60.0, vec![stuck]), ["develop stands"]);
    assert!(w.prompts.borrow().is_empty());
    let news = karo_lane::owed_due::news::untold(w.dir.path());
    assert_eq!((news.len(), &news[0].1["gm"]), (1, &json!("work waits")));
}
