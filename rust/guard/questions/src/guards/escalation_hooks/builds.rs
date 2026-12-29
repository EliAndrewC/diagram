// What a Stop builds of this guard's patterns, and that no pattern's word check (`super::words`) refuses a text it matches. A Stop is a
// process of its own and a pattern is built on its first use in it, so one built for a message that cannot match it is paid for at
// every turn end. Each message is decided here in a process of its own - this test run again as that process - and its builds counted
// by `regex::BUILT`. The branches of the patterns of `promise/` and `owed/` stand in those modules' own tests, by [`matched`].

use std::process::Command;

use serde_json::json;

use karo_text::regex::Lazy;

// Each of `texts`, one a branch of `pattern`, still matches through the pattern's word check.
pub(crate) fn matched(pattern: &Lazy, texts: &[&str]) {
    for text in texts {
        assert!(pattern.is_match(text), "{text:?}");
    }
}

#[test]
fn each_branch_of_an_ask_or_an_offer_passes_its_word_check() {
    matched(&super::FENCE, &["```\nx\n```"]);
    matched(&super::CODE, &["a `b` c"]);
    matched(&super::QUOTED, &["a \"b\"", "a \u{201c}b\u{201d}"]);
    matched(
        &super::ASK,
        &[
            "Should I land it",
            "shall I",
            "do you want",
            "would you like",
            "would you prefer",
            "would you rather",
            "want me to",
            "which do you",
            "which one would you",
            "which of these should I",
            "which of the two shall I",
            "or should I",
            "or should we",
            "do you agree",
            "is that ok",
            "is that what you",
            "can you confirm",
            "let me know whether",
            "let me know which",
            "say go",
            "say the word",
            "say yes",
            "Approve or decline",
        ],
    );
    matched(
        &super::STATED,
        &[
            "Your call",
            "for you to decide",
            "ask you",
            "ask of you",
            "needs your word",
            "needs your go-ahead",
            "waiting on you",
            "waiting for your",
            "yours to choose",
        ],
    );
    matched(
        &super::NEGATED,
        &[
            "Nothing is ",
            "none ",
            "nobody ",
            "Neither ",
            "no one ",
            "not ",
            "never quite ",
            "isn't ",
            "isn\u{2019}t ",
        ],
    );
    matched(
        &super::EXCEPTED,
        &[" but", " except", " besides", " other than", " apart from"],
    );
    matched(&super::MEASURED, &["minutes of ", "spent "]);
    matched(&super::SENTENCE_START, &["", "Done. ", "| "]);
    matched(&super::NAME_OF, &["** is", " was", " were"]);
    matched(
        &super::KIND,
        &[
            "| **Normal** | Something ",
            "- **Normal**: anything that ",
            "2. Normal: a question that is still ",
            "| a decision which is ",
        ],
    );
    matched(&super::KIND_ENDS, &["", " | Once a day |", ", said once"]);
    matched(&super::CELL, &["a | "]);
    matched(&super::LABEL, &["** a:"]);
    matched(
        &super::LISTED,
        &[
            "landed, what's ",
            "and what is still ",
            "; what\u{2019}s ",
            ": what was ",
            "or what were ",
        ],
    );
    matched(&super::LIST_GOES_ON, &[".", "|", "", ", and what", " what"]);
    matched(
        &super::FIGURE,
        &["27% was ", "485 minutes of blocking were ", "2 hrs were "],
    );
    matched(&super::FIGURE_ENDS, &[".", "", ", about 27"]);
    matched(&super::WITH, &["minutes, with "]);
    matched(
        &super::SET_APART,
        &[
            " kept separate",
            " counted separately",
            " shown apart",
            " left aside",
            " held out",
        ],
    );
    matched(
        &super::DESCRIBED,
        &[
            "`x` does ask you",
            "\"x\" did  ask of you",
            "\u{201c}x\u{201d} does ask you",
        ],
    );
    matched(
        &super::REPORTED,
        &[
            "It asks: is a tree free?",
            "It asks whether it is?",
            "It asks if it is?",
        ],
    );
    matched(&super::ITEM, &["- a", "* a", "1. a", "12) a", "\u{663}. a"]);
    matched(
        &super::CHECKLIST,
        &[
            "The checklist:",
            "It has six questions in it:",
            "It answers these questions:",
        ],
    );
    matched(
        &super::CUT_OFF,
        &[
            "cut off",
            "got cut",
            "was cut",
            "cuts off",
            "truncated",
            "trailed off",
            "broke off",
            "stopped mid",
            "ended at",
        ],
    );
    matched(
        &super::FINISH,
        &[
            "What did you want to say?",
            "What was the rest?",
            "how did it end?",
            "Could you resend it?",
        ],
    );
    matched(&super::OWN, &["you", "I", "our"]);
    matched(
        &super::OFFER,
        &[
            "If you want",
            "if you'd like",
            "if you would rather",
            "if you agree",
            "let me know if",
            "happy to",
            "say so and I'll",
            "easy to revert",
            "easy to reverse",
            "easy to undo",
            "I can revert",
            "I can also drop",
            "I can easily put it back",
        ],
    );
    matched(&super::SAY_IF, &["Say if it helps", "Done. Say if not"]);
    matched(&super::ADDRESSED, &["you", "your", "I"]);
}

// The two letters beyond ASCII that `(?i)` reads as ASCII ones pass a word check, as the pattern would match them.
#[test]
fn a_letter_that_folds_onto_an_ascii_one_passes_every_word_check() {
    matched(&super::SAY_IF, &["\u{17f}ay if it helps"]);
    matched(&super::ASK, &["i\u{17f} that ok", "a\u{212a} is that ok"]);
    assert!(!super::said("plain", &["say"]) && !super::said("", &["say"]));
}

// The variable naming the message a child run decides.
const CHILD: &str = "KARO_QUESTIONS_BUILDS_OF";

// Each final message and the patterns a Stop builds for it, by [`name`]: none for one that holds no trigger word, not even one that
// says `I` or carries a figure; the ones its words reach for the others.
const BUILDS: &[(&str, &[&str])] = &[
    ("The batch landed; the lane is quiet.", &[]),
    ("Both suites pass, 214 tests, and I read each red.", &[]),
    // no bookkeeping verb after the `I'll`, and no `I won't` beside the `whenever`
    ("I'll have the check-in ready when you're back.", &[]),
    ("I've noted it; I'll be here, raise it whenever suits.", &[]),
    ("I'll tag it once that is in.", &["DEFERRED"]),
    (
        "It asks nothing.\n- a\n- b\nSay if it helps.",
        &["SAY_IF", "ITEM"],
    ),
    ("About 6 to 12 hours, all of it measured.", &["RANGE"]),
];

// The name a built pattern goes by in its module, read from the start of its own text; another pattern by its text.
fn name(pattern: &str) -> &str {
    [
        ("(?i)(?:\\bI(?:'ll| will)\\s+(?:also", "DEFERRED"),
        ("(?i)(^|[.!?:]\\s+)[\\s*_-]*say if", "SAY_IF"),
        ("^(\\d+[.)]|[-*])", "ITEM"),
        ("(?i)\\b(?:between\\s+)?", "RANGE"),
    ]
    .iter()
    .find(|(start, _)| pattern.starts_with(start))
    .map_or(pattern, |(_, n)| n)
}

#[test]
fn a_stop_builds_only_the_patterns_its_message_could_match() {
    let d = karo_os::tempdir::TempDir::new("guard-questions-builds");
    if let Some(message) = std::env::var_os(CHILD) {
        karo_os::log::quiet();
        std::fs::create_dir_all(d.join(".git")).unwrap();
        let input = json!({"session_id": "t", "last_assistant_message": message.to_string_lossy(), "background_tasks": []});
        let session = karo_os::session::Session::from_input(&input);
        let name = "Stop".to_owned();
        let event = karo_hooks::protocol::Event { name, input };
        let _ = super::judge(&event, &session, &d.canonicalize().unwrap());
        let built = karo_text::regex::BUILT.lock().unwrap().clone();
        println!("T34 built {}", json!(built));
        return;
    }
    for &(message, want) in BUILDS {
        let out = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "guards::escalation_hooks::builds::a_stop_builds_only_the_patterns_its_message_could_match",
                "--nocapture",
            ])
            .env(CHILD, message)
            .env_remove(karo_lane_facts::agent::ENV)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout);
        let line = said.lines().find_map(|l| l.split_once("T34 built "));
        let built: Vec<String> = serde_json::from_str(line.unwrap().1).unwrap();
        let names: Vec<&str> = built.iter().map(|p| name(p)).collect();
        assert_eq!(names, want, "{message}");
    }
}
