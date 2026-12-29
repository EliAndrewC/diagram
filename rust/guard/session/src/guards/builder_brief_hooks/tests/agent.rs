// A marked builder's dispatch names the builder's own defined agent (`builder_brief::AGENT`), which loads no root `CLAUDE.md`. Sent as
// `general-purpose`, `claude` or no type, it would load the `CLAUDE.md` files, and is refused with the type named.

use serde_json::json;

use super::super::{decide, dispatched, refusal, Said};
use super::{brief, call, layout_world, marker, pool, T271};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

// Asserts BUILDER_BRIEF_FROM_TOOLING.builder_agent.
#[test]
fn a_marked_builder_is_dispatched_as_the_builder_agent() {
    let body = brief("fix", "STOP POINT (fix): red-first.");
    let m = marker("fix", 1, "T334", T271);
    for (kind, shown) in [
        ("", ""),
        ("general-purpose", "general-purpose"),
        ("claude", "claude"),
    ] {
        let said = dispatched(&call(kind, &body), &pool());
        assert_eq!(said, Said::Type(m.clone(), shown.to_owned()), "{kind}");
    }
    assert_eq!(dispatched(&call("builder", &body), &pool()), Said::Pass);
    // the marker's own refusals come first; the escape, a check and an unmarked dispatch are judged by `verdict` alone
    let gone = marker("fix", 1, "T334", "/m/.worktrees/b9");
    let stray = format!("{}\nthe task", gone.line());
    let want = Said::Tree(gone.clone(), "not a pool tree".to_owned());
    assert_eq!(dispatched(&call("general-purpose", &stray), &pool()), want);
    let why = format!("{body}BUILDER_BRIEF_OK: a fixture for a suite");
    let escaped = Said::Escaped("a fixture for a suite".to_owned());
    assert_eq!(dispatched(&call("", &why), &pool()), escaped);
    assert_eq!(dispatched(&call("impl-drift", &body), &pool()), Said::Pass);
    let named = format!("Build 451 T334 in {T271}.");
    let none = Said::NoMarker("T334".to_owned(), "451".to_owned());
    assert_eq!(dispatched(&call("builder", &named), &pool()), none);
    // a SendMessage names no type: never this rule's
    let send = json!({"tool_name": "SendMessage", "tool_input": {"message": body}});
    assert_eq!(dispatched(&send, &pool()), Said::Pass);
}

// Asserts BUILDER_BRIEF_FROM_TOOLING.builder_agent.
#[test]
fn the_type_refusal_names_the_builder_agent() {
    let m = marker("fix", 1, "T334", T271);
    let (text, rule) = refusal(&Said::Type(m, "general-purpose".to_owned())).unwrap();
    assert_eq!(rule, "not-builder-agent");
    assert!(text.starts_with("BLOCKED (builder-brief): 451 T334's builder is sent as subagent_type \"general-purpose\""), "{text}");
    assert!(
        text.contains("subagent_type \"builder\"") && text.contains("BUILDER_BRIEF_OK: <reason"),
        "{text}"
    );
}

// Asserts BUILDER_BRIEF_FROM_TOOLING.builder_agent.
#[test]
fn the_guard_refuses_a_general_purpose_builder() {
    karo_os::log::quiet();
    let dir = karo_os::tempdir::TempDir::new("builder-brief-agent");
    let (main, _, tree) = layout_world(&dir);
    let mut good = marker("fix", 1, "T334", T271);
    good.tree = tree;
    let run = |kind: &str| {
        let input = call(kind, &good.line());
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
    assert!(
        matches!(&run("general-purpose")[..], [Answer::Refuse(t)] if t.contains("subagent_type \"builder\""))
    );
    assert!(run("builder").is_empty());
}

// Would catch a claims round's dispatch, whose prompt quotes the builder's marker on a line of its own, refused as a builder of
// another type; and a real builder's brief passing because it names the round further down.
// Asserts BUILDER_BRIEF_FROM_TOOLING.builders_only.
#[test]
fn a_claims_round_that_quotes_a_marker_passes_as_any_type() {
    let body = brief("fix", "STOP POINT (fix): red-first.");
    let round = format!("Run the claims round for feature 451 T334. Its builder's brief:\n{body}");
    for kind in ["", "general-purpose", "claude", "builder"] {
        assert_eq!(
            dispatched(&call(kind, &round), &pool()),
            Said::Pass,
            "{kind}"
        );
    }
    let m = marker("fix", 1, "T334", T271);
    let builder = format!("{body}Run the claims round for no feature.");
    let want = Said::Type(m, "claude".to_owned());
    assert_eq!(dispatched(&call("claude", &builder), &pool()), want);
}
