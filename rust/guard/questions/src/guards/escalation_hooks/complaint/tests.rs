// The record of the GM's complaints: the models' answers, the numbers `make` prints and the clock given by the test.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event, Reply};
use karo_os::iso;
use karo_os::session::Session;
use karo_os::tempdir::TempDir;
use karo_os::testkit;
use serde_json::{json, Value};

use super::heard::{heard, stop};
use super::{change, cli, file, is, list, rows, said};
use crate::guards::escalation_hooks::lapse::FAILED;

const SAID: &str = "2026-12-25T12:00:00Z";
const CHEAT: &str = "hide the words and leave the turns";

fn clock(utc: &str) {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let secs = iso::parse(utc).unwrap() as u64;
    karo_text::env::set("KARO_OWED_NOW", &secs.to_string());
}

// A clone with one open standalone task, S7, on its branch develop.
fn world() -> TempDir {
    karo_os::log::quiet();
    clock(SAID);
    let d = TempDir::new("guard-complaint");
    git(&d, &["init", "-q", "-b", "develop"]);
    let open = d.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&open).unwrap();
    let task = "---\nid: S7\ntitle: fewer wakes\ntype: Local\n---\n";
    std::fs::write(open.join("S7.md"), task).unwrap();
    commit(&d);
    let gm = [
        ("2026-12-25T11:00:00.100Z", "the map is slow"),
        ("2026-12-25T12:00:00.000Z", "still super chatty"),
        (
            "2026-12-25T19:59:18.250Z",
            "Okay.  It\u{2019}s the fifth\ntime I ask, you know",
        ),
        ("2026-12-25T20:00:42.000Z", "and the map?"),
        ("2026-12-25T21:00:00.000Z", "and the sixth time"),
        (SAID_ALSO, "still so chatty, again and again, and again now"),
    ];
    wrote(&d, &gm);
    d
}

const SAID_ALSO: &str = "2026-12-26T04:22:25.927Z";

// The session's transcript, with what the GM wrote and when, one of its own between, and the count that names it.
fn wrote(d: &Path, gm: &[(&str, &str)]) {
    let mut lines = String::new();
    for (at, words) in gm {
        lines += &format!(
            "{}\n",
            json!({"type": "assistant", "timestamp": at, "message": {"content": "a \"human\" word"}})
        );
        lines += &format!(
            "{}\n",
            json!({"type": "user", "timestamp": at, "origin": {"kind": "human"}, "message": {"content": words}})
        );
    }
    let tr = d.join(".git/tr.jsonl");
    std::fs::write(&tr, lines).unwrap();
    let lane = karo_text::names::lane_dir(&d.join(".git"));
    std::fs::create_dir_all(&lane).unwrap();
    let count = json!({"files": {"/no/such.jsonl": 0, (tr.to_string_lossy()): 9}});
    std::fs::write(lane.join("turns.json"), count.to_string()).unwrap();
}

fn git(d: &Path, args: &[&str]) {
    let said = testkit::git::run(&d.to_string_lossy(), args);
    assert!(said.ok(), "{}", said.err);
}

fn commit(d: &Path) {
    git(d, &["add", "-A"]);
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    git(d, &[&who[..], &["commit", "-q", "-m", "x"]].concat());
}

// Ticks S7 on develop.
fn tick_task(d: &Path) {
    let (open, closed) = (
        d.join("specs/open/standalone-tasks"),
        d.join("specs/closed/standalone-tasks"),
    );
    std::fs::create_dir_all(&closed).unwrap();
    std::fs::rename(open.join("S7.md"), closed.join("S7.md")).unwrap();
    commit(d);
}

// What `make <any>` prints from here on: `value` and `work`, or no number where `value` is none.
fn number(value: Option<f64>, work: u32) -> Rc<RefCell<Vec<String>>> {
    let asked = Rc::new(RefCell::new(Vec::new()));
    let seen = Rc::clone(&asked);
    testkit::program("make", move |_, args| {
        seen.borrow_mut().push(args.join(" "));
        match value {
            Some(v) => testkit::says(0, &format!("a turn\nNUMBER {v} WORK {work}\n")),
            None => testkit::says(2, "no such target\n"),
        }
    });
    asked
}

fn run<const N: usize>(d: &Path, name: &str, given: [&str; N]) -> Reply {
    let mut args = vec![name.to_owned(), d.to_string_lossy().into_owned()];
    args.extend(given.map(str::to_owned));
    cli(&args).unwrap()
}

fn right<const N: usize>(d: &Path, name: &str, given: [&str; N]) -> String {
    let said = run(d, name, given);
    assert_eq!(said.code, 0, "{}", said.stderr);
    said.stdout
}

fn wrong<const N: usize>(d: &Path, name: &str, given: [&str; N], why: &str) {
    let said = run(d, name, given);
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert!(said.stderr.contains(why), "{}", said.stderr);
}

fn row(d: &Path) -> Value {
    rows(&file(d)).remove(0)
}

fn open(d: &Path) {
    let given = [
        "WORDS=still super chatty",
        "CALLED=chatty, chatter",
        "GONE=no line with no news",
    ];
    assert_eq!(right(d, "complaint", given), "complaint #1 is open\n");
}

const TURNS: [&str; 6] = [
    "ID=#1",
    "RUN=make screen-turns",
    "MOST=4",
    "HOURS=2",
    "WORK=4",
    "COUNTS=turns that drew a line",
];

// A complaint at `state`, on the way there by every step before it.
fn at(state: &str) -> TempDir {
    let d = world();
    open(&d);
    let steps: [(&str, &dyn Fn()); 4] = [
        ("numbered", &|| {
            number(Some(20.0), 9);
            right(&d, "complaint-number", TURNS);
        }),
        ("tried", &|| {
            let cheat = format!("CHEAT={CHEAT}");
            let none = "NOGOOD=no such day is on record";
            right(&d, "complaint-tried", ["ID=1", &cheat, "PASSES=no", none]);
        }),
        ("fixing", &|| {
            let all = "SOURCES=job notices=9 S7; tool lines=3 left: the harness draws them";
            right(&d, "complaint-sources", ["ID=1", all]);
        }),
        ("proving", &|| {
            tick_task(&d);
            right(&d, "complaint-tick", []);
            clock("2026-12-25T15:00:00Z");
            number(Some(2.0), 9);
            right(&d, "complaint-tick", []);
        }),
    ];
    for (name, step) in steps {
        if is(&row(&d), state) {
            break;
        }
        step();
        assert!(is(&row(&d), name), "{}", row(&d));
    }
    assert!(is(&row(&d), state));
    d
}

// The whole way, and what the session is told on it. Would catch a complaint closed on its fixes landing, on a number taken over the hours
// before they acted, or on the number alone.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_complaint_closes_by_its_number_and_a_reader_and_nothing_else() {
    let d = at("fixing");
    assert_eq!(row(&d)["why"], "the fixes cover 9 of the 12 counted");
    let told = said(&d.join(".git")).unwrap();
    assert!(told.contains("`make screen-turns` over 2 hours, at most 4, 20 as they complained, on trial. Tell them so"), "{told}");
    assert_eq!(said(&d.join(".git")), None);
    // the task is still open
    assert_eq!(right(&d, "complaint-tick", []), "complaints: #1 fixing\n");
    assert_eq!(row(&d)["live"], Value::Null);
    tick_task(&d);
    right(&d, "complaint-tick", []);
    assert_eq!(row(&d)["live"], "2026-12-25T13:00:00Z");
    let asked = number(Some(2.0), 9);
    clock("2026-12-25T14:59:59Z");
    right(&d, "complaint-tick", []);
    assert!(asked.borrow().is_empty() && is(&row(&d), "fixing"));
    clock("2026-12-25T15:00:00Z");
    right(&d, "complaint-tick", []);
    let ran = "screen-turns SINCE=2026-12-25T13:00:00Z UNTIL=2026-12-25T15:00:00Z";
    assert_eq!(*asked.borrow(), [ran]);
    assert!(is(&row(&d), "proving"));
    let found = "WHY=two hours read, all of it news";
    let closed = right(&d, "complaint-verdict", ["ID=1", "VERDICT=DONE", found]);
    assert_eq!(closed, "#1 is closed\n");
    let told = said(&d.join(".git")).unwrap();
    assert!(
        told.contains("20 as they complained, 2 since the fixes")
            && told.contains("all of it news")
    );
    assert_eq!(right(&d, "complaint-tick", []), "complaints: \n");
    let all = right(&d, "complaints", []);
    for part in [
        "#1 closed since",
        "said 2026-12-25T12:00:00Z",
        "source: job notices 9, task S7",
        "3, left the harness draws them",
        "1 of 1 closed; 0 had a number",
    ] {
        assert!(all.contains(part), "{part}: {all}");
    }
}

// Would catch a complaint left for closed where its fixes did not mend it, and one a reader found not done.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_number_past_its_bar_and_a_reader_s_no_send_it_back() {
    let d = at("fixing");
    tick_task(&d);
    right(&d, "complaint-tick", []);
    clock("2026-12-25T16:00:00Z");
    number(Some(4.5), 9);
    right(&d, "complaint-tick", []);
    assert!(is(&row(&d), "tried"));
    let d = at("proving");
    let found = "WHY=the notices are all still there";
    right(&d, "complaint-verdict", ["ID=1", "VERDICT=NOT-DONE", found]);
    assert!(is(&row(&d), "tried"));
    right(
        &d,
        "complaint-verdict",
        ["ID=1", "VERDICT=DROPPED", "WHY=the GM said to leave it"],
    );
    assert!(is(&row(&d), "dropped"));
}

// Would catch words a turn, the number that let the chattiness pass: good at a moment the GM complained, or passed by a cheat. And a fix
// chosen before the number stands.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_number_is_tried_before_any_fix_is_chosen() {
    let d = world();
    open(&d);
    wrong(
        &d,
        "complaint-sources",
        ["ID=1", "SOURCES=a=1 S7"],
        "#1 is open, and this is for one that is tried",
    );
    number(Some(3.0), 9);
    wrong(
        &d,
        "complaint-number",
        TURNS,
        "calls the hours before it good",
    );
    number(Some(3.0), 1);
    wrong(
        &d,
        "complaint-number",
        TURNS,
        "too little work before every moment",
    );
    number(None, 0);
    wrong(
        &d,
        "complaint-number",
        TURNS,
        "gave no line `NUMBER <n> WORK <n>`",
    );
    let d = at("numbered");
    let cheat = format!("CHEAT={CHEAT}");
    right(&d, "complaint-tried", ["ID=1", &cheat, "PASSES=yes"]);
    assert!(is(&row(&d), "open"));
    wrong(&d, "complaint-number", TURNS, "was tried and was wrong");
    // another beside it stands with it
    let beside = [
        "ID=1",
        "BESIDE=1",
        "RUN=make held-news",
        "LEAST=30",
        "HOURS=2",
        "WORK=1",
        "COUNTS=news shown",
        "STANDIN=no one marks what they missed",
    ];
    let said = right(&d, "complaint-number", beside);
    assert!(said.contains("at least 30, 20 as they complained; it calls 1 of the 1 moments bad"));
    assert_eq!(list(&row(&d), "numbers").len(), 2);
    let all = right(&d, "complaints", []);
    assert!(all.contains("  wrong number: `make screen-turns`"), "{all}");
}

// Would catch a bar that also calls bad a day the GM did not mind, and a day with nothing in it taken for a good one.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_stretch_they_did_not_mind_must_pass() {
    let d = at("numbered");
    let cheat = format!("CHEAT={CHEAT}");
    let good = "GOOD=2026-12-14T13:00:00Z/2026-12-14T19:00:00Z";
    let given = ["ID=1", &cheat, "PASSES=no", good];
    number(Some(1.0), 1);
    wrong(
        &d,
        "complaint-tried",
        given,
        "too little work to be called good",
    );
    number(Some(1.0), 9);
    right(&d, "complaint-tried", given);
    assert_eq!(
        (&row(&d)["trial"], &row(&d)["state"]),
        (&json!(false), &json!("tried"))
    );
    let d = at("numbered");
    number(Some(7.0), 9);
    let back = right(&d, "complaint-tried", given);
    assert!(back.contains("bad, 7, which the GM did not mind") && is(&row(&d), "open"));
}

// Would catch a number kept that had passed as they complained, and a thing they say twice kept as two.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn raised_again_it_fails_its_own_test() {
    let again = ["ID=1", "WORDS=fifth time I ask", "AT=2026-12-25T20:00:00Z"];
    let d = at("proving");
    assert_eq!(
        right(&d, "complaint", again),
        "#1 holds what the GM wrote at 2026-12-25T19:59:18Z\n"
    );
    assert!(is(&row(&d), "open") && list(&row(&d), "wrong").len() == 1);
    // its fixes not in yet, the number says the same as they do
    let d = at("fixing");
    right(&d, "complaint", again);
    let asked = number(Some(20.0), 9);
    right(&d, "complaint-tick", []);
    right(&d, "complaint-tick", []);
    assert_eq!(
        *asked.borrow(),
        ["screen-turns SINCE=2026-12-25T17:59:18Z UNTIL=2026-12-25T19:59:18Z"]
    );
    assert!(is(&row(&d), "fixing"));
    // and here it calls good what they complained of
    let sixth = ["ID=1", "WORDS=the sixth time", "AT=2026-12-25T21:00:00Z"];
    right(&d, "complaint", sixth);
    number(Some(1.0), 9);
    right(&d, "complaint-tick", []);
    assert!(
        is(&row(&d), "open") && field(&row(&d), "why").contains("raised it again at 2026-12-25T21")
    );
}

// Would catch a wait with no end: a night too quiet to tell, a number that stopped running, tasks that never land, an agent that never answers.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn every_wait_ends() {
    for value in [Some(1.0), None] {
        let d = at("fixing");
        tick_task(&d);
        right(&d, "complaint-tick", []);
        number(value, 1);
        clock("2026-12-26T12:00:00Z");
        right(&d, "complaint-tick", []);
        assert!(is(&row(&d), "fixing"));
        clock("2027-01-02T12:00:00Z");
        right(&d, "complaint-tick", []);
        assert!(is(&row(&d), "open"));
    }
    for (state, soon, late, why) in [
        (
            "fixing",
            "2027-01-01T11:00:00Z",
            "2027-01-01T13:00:00Z",
            "its tasks have not all landed",
        ),
        (
            "tried",
            "2026-12-27T11:00:00Z",
            "2026-12-27T13:00:00Z",
            "no agent of the runner's",
        ),
    ] {
        let d = at(state);
        let common = d.join(".git");
        let _ = said(&common);
        clock(soon);
        right(&d, "complaint-tick", []);
        assert_eq!(said(&common), None);
        clock(late);
        right(&d, "complaint-tick", []);
        right(&d, "complaint-tick", []);
        let told = said(&common).unwrap();
        assert!(told.contains(why) && told.lines().count() == 1, "{told}");
    }
}

// Would catch one complaint whose number fails holding up the others, and the failure not said.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn one_that_fails_stops_no_other() {
    let d = at("fixing");
    right(&d, "complaint", ["ID=1", "WORDS=and again now"]);
    open_second(&d);
    clock("2026-12-28T12:00:00Z");
    number(None, 0);
    wrong(
        &d,
        "complaint-tick",
        [],
        "#1: `make screen-turns` gave no line",
    );
    assert_eq!(rows(&file(&d))[1]["told"], true);
}

fn open_second(d: &Path) {
    let given = [
        "WORDS=the map is slow",
        "CALLED=slow map",
        "GONE=it opens at once",
    ];
    assert_eq!(right(d, "complaint", given), "complaint #2 is open\n");
}

// Would catch an answer taken with a part missing or wrong.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn an_answer_that_lacks_a_part_is_refused() {
    let d = world();
    assert_eq!(right(&d, "complaints", []), "no complaint is recorded\n");
    assert!(cli(&["question-miss".to_owned()]).is_none() && cli(&[]).is_none());
    let nowhere = cli(&["complaints".to_owned(), "/".to_owned()]).unwrap();
    assert!(nowhere.stderr.contains("is in no git tree"));
    let words = "WORDS=still so chatty";
    wrong(
        &d,
        "complaint",
        [words, "GONE=no more lines"],
        "CALLED= is wanted",
    );
    wrong(&d, "complaint", ["WORDS=no"], "WORDS= is wanted");
    wrong(&d, "complaint", [words, "AT=noon"], "is no time");
    wrong(&d, "complaint", [words, "ID=9"], "is no complaint");
    open(&d);
    let with = |i: usize, new: &'static str| {
        let mut given = TURNS;
        given[i] = new;
        given
    };
    for (i, new, why) in [
        (1, "RUN=make a; rm b", "is no `make <target>`"),
        (1, "RUN=sh count", "is no `make <target>`"),
        (2, "MOST=few", "one of MOST= and LEAST="),
        (3, "HOURS=0", "HOURS= is wanted"),
        (4, "WORK=", "WORK= is wanted"),
        (5, "COUNTS=turns", "COUNTS= is wanted"),
    ] {
        wrong(&d, "complaint-number", with(i, new), why);
    }
    let d = at("numbered");
    let cheat = format!("CHEAT={CHEAT}");
    let tried = |given: [&str; 4], why: &str| wrong(&d, "complaint-tried", given, why);
    tried(["ID=1", &cheat, "", ""], "PASSES=yes or PASSES=no");
    tried(["ID=1", &cheat, "PASSES=no", ""], "or NOGOOD=");
    tried(
        ["ID=1", &cheat, "PASSES=no", "GOOD=last week"],
        "is no stretch",
    );
    let d = at("tried");
    for (all, why) in [
        ("SOURCES=notices S7", "is no source"),
        ("SOURCES=notices=9", "is no source"),
        ("SOURCES=notices=many S7", "is no source"),
        ("SOURCES=notices=9 left: no", "is no source"),
        ("SOURCES=notices=9 S99", "is no task"),
        (
            "SOURCES=notices=9 left: drawn by the harness",
            "no source has a task",
        ),
    ] {
        wrong(&d, "complaint-sources", ["ID=1", all], why);
    }
    wrong(
        &d,
        "complaint-verdict",
        ["ID=1", "VERDICT=MAYBE", "WHY=it looks well"],
        "is none of DONE",
    );
}

// Would catch a change said to be kept where the record could not be written.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_record_that_cannot_be_written_is_said() {
    let d = at("tried");
    std::fs::create_dir(file(&d).with_extension("jsonl.tmp")).unwrap();
    let sources = ["ID=1", "SOURCES=notices=9 S7"];
    wrong(&d, "complaint-sources", sources, "could not be written");
    wrong(
        &d,
        "complaint",
        ["ID=1", "WORDS=again and again"],
        "could not be written",
    );
    let new = [
        "WORDS=still so chatty",
        "CALLED=chatty",
        "GONE=no more lines",
    ];
    wrong(&d, "complaint", new, "could not be written");
    let held = answers(vec![complains("none"), complains("none")]);
    assert_eq!(
        heard(
            &d,
            &[(SAID_ALSO.to_owned(), "chatty".to_owned())],
            "",
            &held
        ),
        Err("the record of the GM's complaints could not be written")
    );
}

fn complains(same: &str) -> Value {
    json!({"complains": "the lines", "words": "still super chatty", "called": "chatty", "gone": "no line with no news", "same": same, "verdict": "HOLD"})
}

// A reader that gives `all` in turn, then fails.
fn answers(all: Vec<Value>) -> impl Fn(&str, &str, &str) -> Option<Value> {
    let left = RefCell::new(all.into_iter());
    move |_, _, _| left.borrow_mut().next()
}

// Would catch a row opened by one read of two, one said again opened as another, and a failed read taken for a pass.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_gm_s_words_open_a_row_where_two_reads_agree() {
    let d = world();
    let pass = json!({"verdict": "PASS"});
    let gm = |at: &str, said: &str| [(at.to_owned(), said.to_owned())];
    let first = gm("2026-12-26T04:22:25Z", "Hm. Still super chatty!");
    let hear = |all: Vec<Value>| heard(&d, &first, "Landed.", &answers(all));
    assert_eq!(hear(vec![pass.clone()]), Ok(()));
    assert_eq!(hear(vec![complains("none"), pass]), Ok(()));
    assert_eq!(hear(vec![]), Err(FAILED));
    let mut bare = complains("none");
    bare["gone"] = json!("");
    assert_eq!(hear(vec![bare, complains("none")]), Err(FAILED));
    assert!(rows(&file(&d)).is_empty());
    assert_eq!(hear(vec![complains("none"), complains("none")]), Ok(()));
    let known = RefCell::new(String::new());
    let read = |_: &str, _: &str, given: &str| {
        given.clone_into(&mut known.borrow_mut());
        Some(complains("#1"))
    };
    // the read copied the words on record, which are not what they wrote this time
    heard(&d, &gm("2026-12-26T05:00:09Z", " again! "), "Fixed.", &read).unwrap();
    assert!(known
        .borrow()
        .contains("ON RECORD:\n#1 \"still super chatty\"\n\n"));
    let all = rows(&file(&d));
    assert_eq!(all.len(), 1);
    assert_eq!(field(&all[0], "utc"), "2026-12-26T04:22:25Z");
    let moments: Vec<(&str, &str)> = list(&all[0], "moments")
        .iter()
        .map(|m| (field(m, "utc"), field(m, "words")))
        .collect();
    let want = [
        ("2026-12-26T04:22:25Z", "still super chatty"),
        ("2026-12-26T05:00:09Z", "again!"),
    ];
    assert_eq!(moments, want);
    assert_eq!(
        heard(
            &d,
            &[],
            "",
            &answers(vec![complains("#1"), complains("#1")])
        ),
        Err(FAILED)
    );
}

// Would catch the session calling done what the GM still sees, and a message held for saying that it is not done, or of another thing.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn an_open_complaint_is_not_called_done() {
    let d = at("fixing");
    let said = |message: &str| {
        let input = json!({"session_id": "s", "last_assistant_message": message});
        let e = Event {
            name: "Stop".to_owned(),
            input,
        };
        stop(&e, &Session::from_input(&e.input), &d)
    };
    for message in [
        "The chattiness isn\u{2019}t fixed yet.",
        "Once S7 lands the chatter is gone.",
        "S7 is done. The chatter stands at 20 an hour.",
        "The map is fixed.",
    ] {
        assert!(said(message).is_empty(), "{message}");
    }
    let lie = "It landed.\nThe chatter is gone, at last!";
    let held = said(lie);
    let [Answer::Refuse(why)] = &held[..] else {
        panic!("{held:?}")
    };
    assert!(
        why.contains("the GM's complaint #1 (\"still super chatty\") done")
            && why.contains(
                "  The chatter is gone, at last!\nIts status: the fixes cover 9 of the 12"
            )
    );
    assert!(said(lie).is_empty(), "once a message");
    right(
        &d,
        "complaint-verdict",
        ["ID=1", "VERDICT=DROPPED", "WHY=the GM said so"],
    );
    assert!(said("The chatter is fixed.").is_empty());
}

// Would catch words of one day set down at another's time, as the first complaint's first moment was: the numbers are then tried at an hour that
// those words did not complain of.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_moment_is_a_message_of_the_gm_s_at_its_own_time() {
    let d = world();
    let new =
        |words: &'static str, at: &'static str| [words, "CALLED=chatty", "GONE=no more lines", at];
    let chatty = "WORDS=still super chatty";
    let why = "is not what the GM wrote at AT=2026-12-25T20:00:00Z. They wrote:\n  2026-12-25T20:00:42Z: \"and the map?\"\n  2026-12-25T19:59:18Z: \"Okay. It's the fifth time I ask, you know\"";
    wrong(&d, "complaint", new(chatty, "AT=2026-12-25T20:00:00Z"), why);
    wrong(
        &d,
        "complaint",
        new(chatty, "AT=2026-12-25T23:00:00Z"),
        "wrote nothing within a minute",
    );
    wrong(
        &d,
        "complaint",
        new("WORDS=never said so", ""),
        "no message of the GM's holds",
    );
    wrong(
        &d,
        "complaint",
        new("WORDS=[...] [...]", ""),
        "no message of the GM's holds",
    );
    assert!(rows(&file(&d)).is_empty());
    right(&d, "complaint", new("WORDS=It's the fifth [...] I ask", ""));
    assert_eq!(field(&row(&d), "utc"), "2026-12-25T19:59:18Z");
}

// Would catch the wrong words staying on record beside the right ones, or a number's tries at that moment forgotten.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_moment_given_wrong_words_is_put_right_by_its_own_message() {
    let d = at("proving");
    change(&d, 1, |row| {
        let wrong =
            json!({"utc": "2026-12-25T19:59:00Z", "words": "of another day", "checked": true});
        row["utc"] = wrong["utc"].clone();
        row["words"] = wrong["words"].clone();
        let later = list(row, "moments")[0].clone();
        row["moments"] = json!([wrong, later]);
    })
    .unwrap();
    right(
        &d,
        "complaint",
        [
            "ID=1",
            "WORDS=the fifth time I ask",
            "AT=2026-12-25T19:59:00Z",
        ],
    );
    let row = row(&d);
    let want =
        json!({"utc": "2026-12-25T19:59:18Z", "words": "the fifth time I ask", "checked": true});
    assert_eq!(
        (list(&row, "moments").len(), &row["moments"][0]),
        (2, &want)
    );
    assert_eq!((&row["utc"], &row["words"]), (&want["utc"], &want["words"]));
    assert!(is(&row, "proving"));
    std::fs::create_dir(file(&d).with_extension("jsonl.tmp")).unwrap();
    let again = ["ID=1", "WORDS=the fifth time I ask"];
    wrong(&d, "complaint", again, "could not be written");
}
