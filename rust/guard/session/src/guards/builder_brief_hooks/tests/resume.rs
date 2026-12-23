// 470 T15, RED FIRST: a brief sent by `SendMessage` to a builder that has reported is held to the knob `builder-reuse` - refused at
// `fresh`, held to its marker as a dispatch at `warm`; a message with no marker, and the escape on a message line, pass. Before it
// the guard read `Agent` calls only, so every refusal below passed.

use serde_json::{json, Value};

use super::super::{decide, refusal, resumed, Said};
use super::{layout_world, marker, pool, T271};
use l7r_base::session::Session;
use l7r_hooks::protocol::{Answer, Event};
use l7r_lane::tiers::Reuse;

fn send(message: &str) -> Value {
    json!({"tool_name": "SendMessage", "tool_input": {"to": "a1", "summary": "next task", "message": message}})
}

// Asserts BUILDER_BRIEF_FROM_TOOLING.reuse_by_knob.
#[test]
fn a_brief_sent_to_a_reported_builder_is_held_to_the_knob() {
    let good = marker("fix", 1, "T334", T271).line();
    let body = format!("{good}\nBlocks: none\nWork in {T271} only.");
    // fresh: the brief refused, whatever its marker
    assert_eq!(
        resumed(&send(&body), &pool(), Reuse::Fresh),
        Said::Fresh(marker("fix", 1, "T334", T271))
    );
    // warm: a marker the pool bears out passes; one it does not is held as a dispatch's is
    assert_eq!(resumed(&send(&body), &pool(), Reuse::Warm), Said::Pass);
    let stray = marker("fix", 1, "T334", "/elsewhere/x").line();
    assert!(
        matches!(resumed(&send(&stray), &pool(), Reuse::Warm), Said::Tree(_, h) if h == "not a pool tree")
    );
    let jobs = marker("fix", 4, "T334", T271).line();
    assert!(matches!(
        resumed(&send(&jobs), &pool(), Reuse::Warm),
        Said::Jobs(_)
    ));
    let measure = format!(
        "{}\nJob 2: fix the reader.",
        marker("measurement", 2, "T334", T271).line()
    );
    assert!(matches!(
        resumed(&send(&measure), &pool(), Reuse::Warm),
        Said::Edits(..)
    ));
    // no marker line - a question, a mention - passes under either; the escape on a line of its own
    for reuse in [Reuse::Fresh, Reuse::Warm] {
        assert_eq!(
            resumed(&send("What did the gate say?"), &pool(), reuse),
            Said::Pass
        );
        assert_eq!(
            resumed(
                &send("The block opens `BUILDER-BRIEF <feature> <task>`."),
                &pool(),
                reuse
            ),
            Said::Pass
        );
    }
    let escaped = format!("{body}\nBUILDER_BRIEF_OK: quoting the brief back");
    assert_eq!(
        resumed(&send(&escaped), &pool(), Reuse::Fresh),
        Said::Escaped("quoting the brief back".to_owned())
    );
    assert_eq!(
        resumed(
            &send(&format!("{body}\nBUILDER_BRIEF_OK:")),
            &pool(),
            Reuse::Fresh
        ),
        Said::NoReason
    );
    // an Agent call is no resume
    let agent = json!({"tool_name": "Agent", "tool_input": {"prompt": body}});
    assert_eq!(resumed(&agent, &pool(), Reuse::Fresh), Said::Pass);
}

// Asserts BUILDER_BRIEF_FROM_TOOLING.reuse_by_knob.
#[test]
fn the_fresh_refusal_names_the_fresh_dispatch() {
    let (text, rule) = refusal(&Said::Fresh(marker("fix", 1, "T334", T271))).unwrap();
    assert_eq!(rule, "fresh-reuse");
    for words in [
        "451 T334's brief",
        "builder-reuse is\nfresh",
        "make builder-brief T=T334 F=451 KIND=fix",
        "BUILDER_BRIEF_OK: <reason",
    ] {
        assert!(text.contains(words), "{words}: {text}");
    }
}

// Asserts BUILDER_BRIEF_FROM_TOOLING.reuse_by_knob.
#[test]
fn the_guard_reads_the_knob_from_the_session_s_tree() {
    l7r_base::log::quiet();
    let dir = l7r_base::tempdir::TempDir::new("builder-brief-resume");
    let (main, coordinator, tree) = layout_world(&dir);
    let run = |message: &str| {
        let mut input = send(message);
        input["cwd"] = json!(coordinator.to_string_lossy());
        let mut s = Session::from_input(&input);
        s.main_seam = Some(main.to_string_lossy().into_owned());
        decide(
            &Event {
                name: "PreToolUse".to_owned(),
                input,
            },
            &s,
        )
    };
    let brief = format!(
        "{}\nWork in {} only.",
        marker("fix", 1, "T334", &tree.to_string_lossy()).line(),
        tree.display()
    );
    // no record: the default, fresh
    assert!(
        matches!(&run(&brief)[..], [Answer::Refuse(t)] if t.contains("builder-reuse is\nfresh"))
    );
    assert!(run("Did the hand-in print its next dispatch?").is_empty());
    std::fs::create_dir_all(coordinator.join("docs/settings")).unwrap();
    let knob = |state: &str| {
        json!({"builder-reuse": {"state": state, "why": "a test", "who": "t", "utc": ""}})
            .to_string()
    };
    std::fs::write(
        coordinator.join("docs/settings/switches.json"),
        knob("warm"),
    )
    .unwrap();
    assert!(run(&brief).is_empty());
    std::fs::write(
        coordinator.join("docs/settings/switches.json"),
        knob("fresh"),
    )
    .unwrap();
    assert_eq!(run(&brief).len(), 1);
}
