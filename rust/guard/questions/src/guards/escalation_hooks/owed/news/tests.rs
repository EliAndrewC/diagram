// News for the GM through the Stop that tells it or does not, and through the commands and the prompt that name it.

use std::path::PathBuf;

use karo_hooks::protocol::{Answer, Event};
use karo_lane::owed_due::news::keep;
use karo_os::session::Session;
use serde_json::{json, Value};

use super::holds;
use crate::guards::escalation_hooks::{judge, owed};

const SPLIT: &str = "The Makefile split you asked for is built and waiting to be promoted: the main file went from about 369 KB to 11 KB, with the targets in 22 files by subject. It shows no token saving so far. Do you want to keep the split whatever that shows, or decide once those figures are in?";
// What the session wrote on 2026-12-26 at 08:02Z, and the item was gone.
const LET_GO: &str = "NOT NEEDED: the Makefile split is built, with no token saving shown yet; I'll cover it in the morning report.";

struct World(karo_os::tempdir::Held<PathBuf>);

impl World {
    // A clone whose list holds [`SPLIT`], written at the second 1000.
    fn new(tag: &str) -> Self {
        karo_os::log::quiet();
        karo_text::env::set("KARO_OWED_NOW", "1000");
        karo_text::env::set("KARO_PROMPT_READS", "now");
        let d = karo_os::tempdir::TempDir::new(&format!("guard-news-{tag}"));
        std::fs::create_dir_all(d.join(".git")).unwrap();
        let held = d.canonicalize().unwrap();
        let w = Self(d.hold(held));
        keep(&w.0.join(".git"), 1000, SPLIT, true).unwrap();
        w
    }

    fn event(&self, name: &str, input: Value) -> Vec<Answer> {
        let event = Event {
            name: name.to_owned(),
            input,
        };
        judge(&event, &Session::from_input(&event.input), &self.0)
    }

    // A turn of the session `s` that wrote `texts`, the last its final message.
    fn turn(&self, texts: &[&str]) -> Vec<Answer> {
        let mut lines = vec![json!({"type": "user", "message": {"content": "go on"}})];
        lines.extend(texts.iter().map(
            |t| json!({"type": "assistant", "message": {"content": [{"type": "text", "text": t}]}}),
        ));
        let lines: Vec<String> = lines.iter().map(ToString::to_string).collect();
        let tr = self.0.join("tr.jsonl");
        std::fs::write(&tr, lines.join("\n")).unwrap();
        self.event("Stop", json!({"session_id": "s", "transcript_path": tr, "last_assistant_message": texts.last()}))
    }

    fn open(&self) -> bool {
        owed::list(&self.0)[0]["state"] == "open"
    }

    fn done(&self) -> karo_hooks::protocol::Reply {
        self.answered("")
    }

    // `make owed-done ID=1 NOTE=told`, with `words` as ANSWERED=.
    fn answered(&self, words: &str) -> karo_hooks::protocol::Reply {
        let at = self.0.to_string_lossy().into_owned();
        owed::cli(&["owed-done", &at, "1", "told", words].map(str::to_owned)).unwrap()
    }

    // The session's transcript, as the count of its turns names it.
    fn transcript(&self, records: &[Value]) {
        let lines: Vec<String> = records.iter().map(ToString::to_string).collect();
        let tr = self.0.join("said.jsonl");
        std::fs::write(&tr, lines.join("\n")).unwrap();
        let lane = karo_text::names::lane_dir(&self.0.join(".git"));
        std::fs::create_dir_all(&lane).unwrap();
        let count = json!({"files": {"/no/such.jsonl": 0, (tr.to_string_lossy()): 9}});
        std::fs::write(lane.join("turns.json"), count.to_string()).unwrap();
    }
}

// Would catch news taken off the list by a turn that only named it or by a command, or left on by one that told it before its last text.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn only_a_message_that_tells_it_takes_news_off_the_list() {
    let w = World::new("shown");
    w.turn(&[LET_GO]);
    assert!(w.open());
    let said = w.done();
    assert!(said.code == 2 && w.open(), "{}", said.stdout);
    assert!(said.stderr.contains("no NOTE= closes it") && said.stderr.contains(SPLIT));
    w.turn(&[SPLIT, "Done."]);
    assert!(!w.open());
    assert_eq!(owed::list(&w.0)[0]["done_note"], "said to the GM");
}

// Would catch news told shorter than the helper worded it, asked for again; and a subagent's words taken for the session's.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn a_turn_tells_it_in_its_own_words() {
    let w = World::new("own");
    let sub = json!({"session_id": "s", "agent_id": "a", "last_assistant_message": SPLIT});
    w.event("Stop", sub);
    w.turn(&["The Makefile is fine."]);
    assert!(w.open());
    w.turn(&["While you slept: the Makefile split is built, the main file 11 KB with its targets in 22 files. No token saving so far. Keep the split whatever the figures are, or decide then?", "Anything else?"]);
    assert!(!w.open());
}

// Would catch a question taken off the list by a message that told what stood round it and did not ask it, or that asked something else.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn news_that_asks_is_told_only_with_its_question() {
    let w = World::new("asks");
    let facts = SPLIT.split(" Do you").next().unwrap();
    let other = format!("{facts} Shall I start the map?");
    w.turn(&[
        facts,
        "The Makefile split is built and waiting; the main file shows no token saving.",
    ]);
    assert!(w.open());
    // and the refusal says why that telling did not count
    let why = "told at 1970-01-01T00:16:40Z without its question, so it stays";
    assert!(w.done().stderr.contains(why));
    w.turn(&[&other]);
    assert!(w.open());
    assert!(holds("So. Is it up?", "Is it up?") && !holds("It is up.", "Is it up?"));
}

// A message of the GM's, written at `at`.
fn gm(at: &str, words: &str) -> Value {
    json!({"type": "user", "timestamp": at, "origin": {"kind": "human"}, "message": {"content": words}})
}

const LATER: &str = "1970-01-01T01:00:00.000Z";

// Would catch news that the GM has answered kept on the list for ever; and news closed by words that they never wrote, wrote before it came,
// or that are no more than a piece of one of their words.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn the_gm_s_answer_closes_it() {
    let w = World::new("answered");
    let none = "no message since 1970-01-01T00:16:40Z holds ANSWERED=\"keep the split\"";
    assert!(w.answered("keep the split").stderr.contains(none));
    w.transcript(&[
        gm("1970-01-01T00:10:00.000Z", "yes, go ahead"),
        json!({"type": "assistant", "timestamp": LATER, "message": {"content": "drop it now"}}),
        gm(
            LATER,
            "Yesterday's was fine. Keep  the split, whatever it shows.",
        ),
    ]);
    for words in ["go ahead", "drop it now", "yes", "the split was"] {
        assert_eq!(w.answered(words).code, 2, "{words}");
        assert!(w.open(), "{words}");
    }
    let said = w.answered("keep the split");
    assert_eq!((said.code, w.open()), (0, false), "{}", said.stderr);
    let note = "answered by the GM at 1970-01-01T01:00:00Z: keep the split";
    assert_eq!(owed::list(&w.0)[0]["done_note"], note);
    let again = w.answered("keep the split").stderr;
    assert!(again.contains("no open item ID=1"), "{again}");
}

// Would catch a one-word answer refused, which is all that a yes or no question needs.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn a_whole_message_of_one_word_is_an_answer() {
    let w = World::new("yes");
    w.transcript(&[gm(LATER, "Yes.")]);
    assert_eq!(w.answered("yes").code, 0);
}

// Would catch the item #646 of 2026-12-28, which the GM answered in another session, whose message said so; and a message of a session's that
// says nothing of them taken for their answer.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn an_answer_given_in_another_session_closes_it_by_that_session_s_message() {
    let host = json!({"kind": "peer", "name": "Host", "body": "Eli approved your S2031 patch. Nothing for you to do."});
    let sent = json!({"type": "user", "timestamp": LATER, "origin": host, "message": {"content": "Another session sent a message"}});
    let queued = json!({"type": "attachment", "timestamp": LATER, "attachment": {"origin": host, "prompt": "x"}});
    for rec in [sent, queued] {
        let w = World::new("relayed");
        w.transcript(&[rec, json!({"timestamp": LATER, "by": "peer"})]);
        assert_eq!(w.answered("Nothing for you to do").code, 2);
        assert_eq!(w.answered("Eli approved your S2031 patch").code, 0);
        let note = "answered by the GM, as the session Host said, at 1970-01-01T01:00:00Z: Eli approved your S2031 patch";
        assert_eq!(owed::list(&w.0)[0]["done_note"], note);
    }
}

// Would catch short news that nothing can close, or that anything closes.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn short_news_is_held_by_its_own_words() {
    assert!(holds("Well: it is up now.", "it is up") && !holds("It is down.", "it is up"));
    assert!(holds("The review page is live.", "page live") && !holds("The page.", "page live"));
}

// Would catch news left among the uncounted rest at the GM's prompt, or let stand by every Stop.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn it_is_named_first_at_a_prompt_and_holds_a_stop_after_an_hour() {
    let w = World::new("named");
    let at = w.0.to_string_lossy().into_owned();
    let list = w.0.join(".git/karo-owed.jsonl");
    let mut text = String::new();
    for n in 0..4 {
        text += &json!({"utc": "1970-01-01T00:00:00Z", "at": 0, "note": format!("chore {n}"), "when": "1970-01-01T00:00", "state": "open", "reminded": 1000}).to_string();
        text += "\n";
    }
    std::fs::write(&list, text + &std::fs::read_to_string(&list).unwrap()).unwrap();
    let said = w.event(
        "UserPromptSubmit",
        json!({"session_id": "s", "prompt": "morning"}),
    );
    let [Answer::Print(said), ..] = &said[..] else {
        panic!("nothing said")
    };
    let first = format!("make owed-done ID=<n>`:\n  #5 news for the GM: {SPLIT} (since 1970-01-01T00:16:40Z: say it to the GM");
    assert!(said.contains(&first), "{said}");
    assert!(said.contains("and 2 more due"), "{said}");
    let owed = owed::cli(&["owed".to_owned(), at]).unwrap();
    assert!(owed.stdout.contains("#5 news for the GM: "));
    assert!(w.turn(&["Good morning."]).is_empty());
    karo_text::env::set("KARO_OWED_NOW", "4600");
    let held = w.turn(&["Good morning."]);
    let Some(Answer::Refuse(why)) = held.first() else {
        panic!("not held")
    };
    assert!(why.contains("OWED, DUE"), "{why}");
    assert!(why.contains("#5 news for the GM"), "{why}");
}

// Would catch news told in a turn the GM did not start before it is due, or left out of their own prompt, some of it or all.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn news_not_yet_due_is_named_at_the_gm_s_own_prompt_alone_and_all_of_it() {
    let w = World::new("waits");
    let common = w.0.join(".git");
    std::fs::remove_file(common.join(karo_lane::owed_due::FILE)).unwrap();
    let all = [
        "the map is up",
        "builds are slower",
        "a disk is full",
        "the page moved",
    ];
    for text in all {
        keep(&common, 1000, text, false).unwrap();
    }
    let reads = owed::reads::Reads::default();
    let woken = owed::note(&w.0, &reads, false).unwrap();
    assert_eq!(woken, "owed: 4 open, none due - `make owed`");
    let his = owed::note(&w.0, &reads, true).unwrap();
    assert!(all.iter().all(|t| his.contains(t)), "{his}");
    assert!(!his.contains("more due"), "{his}");
}
