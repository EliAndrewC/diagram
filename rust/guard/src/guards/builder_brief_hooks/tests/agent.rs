//! 470 T107, RED FIRST: a marked builder's dispatch names the builder's own defined agent (`builder_brief::AGENT`, 470 T103), which
//! loads no CLAUDE.md; sent as `general-purpose`, `claude` or no type it loads both (27,859 bytes) and is refused, naming the type.
//! Before it only a note of `make builder-brief` asked for the type, so every refusal below passed.

use serde_json::json;

use super::super::{decide, dispatched, refusal, Said};
use super::{brief, call, marker, pool, T271};
use crate::protocol::{Answer, Event};
use crate::shared::builder_pool::{write, Tree};
use crate::shared::session::Session;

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
    // the marker's own refusals come first, and the escape, a check, a mention and an unmarked dispatch are verdict's alone
    let gone = marker("fix", 1, "T334", "/m/.clones/c-x");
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

#[test]
fn the_guard_refuses_a_general_purpose_builder() {
    crate::shared::log::quiet();
    let dir = crate::shared::tempdir::TempDir::new("builder-brief-agent");
    let main = dir.join("m");
    std::fs::create_dir_all(main.join(".clones/c/.git")).unwrap();
    let held = Tree {
        tree: main.join(".clones/c-t271"),
        feature: "451".to_owned(),
        tasks: vec!["T334".to_owned()],
        since: String::new(),
    };
    write(&main.join(".clones/c/.git"), std::slice::from_ref(&held)).unwrap();
    let mut good = marker("fix", 1, "T334", T271);
    good.tree = held.tree;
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
