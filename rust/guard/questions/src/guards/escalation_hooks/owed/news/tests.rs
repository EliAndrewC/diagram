// News for the GM through the Stop that tells it or does not, and through the commands and the prompt that name it.

use std::path::PathBuf;

use l7r_hooks::protocol::{Answer, Event};
use l7r_lane::owed_due::keep_news;
use l7r_os::session::Session;
use serde_json::{json, Value};

use super::holds;
use crate::guards::escalation_hooks::{judge, owed};

const SPLIT: &str = "The Makefile split you asked for is built and waiting to be promoted: the main file went from about 369 KB to 11 KB, with the targets in 22 files by subject. It shows no token saving so far. Do you want to keep the split whatever that shows, or decide once those figures are in?";
// What the session wrote on 2026-12-26 at 08:02Z, and the item was gone.
const LET_GO: &str = "NOT NEEDED: the Makefile split is built, with no token saving shown yet; I'll cover it in the morning report.";

struct World(l7r_os::tempdir::Held<PathBuf>);

impl World {
    // A clone whose list holds [`SPLIT`], written at the second 1000.
    fn new(tag: &str) -> Self {
        l7r_os::log::quiet();
        l7r_text::env::set("L7R_OWED_NOW", "1000");
        l7r_text::env::set("L7R_PROMPT_READS", "now");
        let d = l7r_os::tempdir::TempDir::new(&format!("guard-news-{tag}"));
        std::fs::create_dir_all(d.join(".git")).unwrap();
        let held = d.canonicalize().unwrap();
        let w = Self(d.hold(held));
        keep_news(&w.0.join(".git"), 1000, SPLIT).unwrap();
        w
    }

    fn event(&self, name: &str, input: Value) -> Vec<Answer> {
        let event = Event {
            name: name.to_owned(),
            input,
        };
        judge(&event, &Session::from_input(&event.input), &self.0)
    }

    // A turn of the session `s`, `quiet` where the GM did not start it, that wrote `texts`, the last its final message.
    fn turn(&self, quiet: bool, texts: &[&str]) -> Vec<Answer> {
        if quiet {
            l7r_lane_facts::shown::quiet(&self.0.join(".git"), "s", false);
        }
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

    fn done(&self) -> l7r_hooks::protocol::Reply {
        let at = self.0.to_string_lossy().into_owned();
        owed::cli(&[
            "owed-done".to_owned(),
            at,
            "1".to_owned(),
            "told".to_owned(),
        ])
        .unwrap()
    }
}

// Would catch news taken off the list by a turn that did not show it to the GM, by one that only named it, or by a command.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn only_a_message_shown_to_the_gm_takes_news_off_the_list() {
    let w = World::new("shown");
    w.turn(true, &[LET_GO]);
    assert!(w.open());
    // the whole of it, but in a turn whose text the GM is not shown
    w.turn(true, &[SPLIT, "Done."]);
    assert!(w.open());
    let said = w.done();
    assert!(said.code == 2 && w.open(), "{}", said.stdout);
    assert!(said.stderr.contains("no command closes it") && said.stderr.contains(SPLIT));
    let marked = format!("QUESTION: {SPLIT}");
    w.turn(true, &[&marked, "Done."]);
    assert!(!w.open());
    assert_eq!(owed::list(&w.0)[0]["done_note"], "said to the GM");
}

// Would catch news told in the GM's own turn, shorter than the helper worded it, asked for again; and a subagent's words taken for the session's.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn a_turn_of_the_gm_s_tells_it_in_its_own_words() {
    let w = World::new("own");
    let sub = json!({"session_id": "s", "agent_id": "a", "last_assistant_message": SPLIT});
    w.event("Stop", sub);
    w.turn(false, &["The Makefile is fine."]);
    assert!(w.open());
    w.turn(false, &["While you slept: the Makefile split is built, the main file 11 KB with its targets in 22 files. No token saving so far. Keep the split whatever the figures are, or decide then?", "Anything else?"]);
    assert!(!w.open());
}

// Would catch a question taken off the list by a message that told what stood round it and did not ask it, or that asked something else.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn news_that_asks_is_told_only_with_its_question() {
    let w = World::new("asks");
    let facts = SPLIT.split(" Do you").next().unwrap();
    let other = format!("{facts} Shall I start the map?");
    w.turn(
        false,
        &[
            facts,
            "The Makefile split is built and waiting; the main file shows no token saving.",
        ],
    );
    assert!(w.open());
    w.turn(false, &[&other]);
    assert!(w.open());
    assert!(holds("So. Is it up?", "Is it up?") && !holds("It is up.", "Is it up?"));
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
    let list = w.0.join(".git/l7r-owed.jsonl");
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
    assert!(w.turn(false, &["Good morning."]).is_empty());
    l7r_text::env::set("L7R_OWED_NOW", "4600");
    let held = w.turn(false, &["Good morning."]);
    let Some(Answer::Refuse(why)) = held.first() else {
        panic!("not held")
    };
    assert!(why.contains("OWED, DUE"), "{why}");
    assert!(why.contains("#5 news for the GM"), "{why}");
}
