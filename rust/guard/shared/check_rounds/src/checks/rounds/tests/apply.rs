// `make apply-edits` is judged only as a call.

use serde_json::json;

use super::super::apply_refusal;
use karo_os::testkit::dir;

// A mention of `make apply-edits FROM=` - in a heredoc, a task title, a substitution - is no call, and the reply it names is not judged
// against an open round. The call is the one `karo_base::make::invoked` reads, the reply the one that call names.
// Asserts CHECKS_DECIDE_THEN_FREEZE.round_edits_alone.
#[test]
fn a_mentioned_apply_edits_is_no_call() {
    let d = dir("apply-mention");
    let reply = d.join("r.md");
    std::fs::write(
        &reply,
        "EDIT research/questions/0105-x.html\n<<<\nold\n===\nnew\n>>>\n",
    )
    .unwrap();
    let state = json!({"dispatches": {"a": {"check": "quote-check", "subjects": ["q:0105"], "state": "running", "t": 1000.0}}});
    let r = reply.display();
    let call = format!("make apply-edits FROM={r}");
    assert!(apply_refusal(&state, &call, 1000.0).contains("frozen"));
    for mention in [
        format!(
            "cat >> handoff.md <<'EOF'\n- applied: make apply-edits FROM={r} and recorded\nEOF"
        ),
        format!("make task-add F=1 TITLE='a reply read by make apply-edits FROM={r}'"),
        format!("echo make apply-edits FROM={r}"),
    ] {
        assert_eq!(apply_refusal(&state, &mention, 1000.0), "", "{mention}");
    }
    // a call beside a heredoc that mentions another reply judges the call's own
    let other = d.join("other.md");
    std::fs::write(&other, "no edits here\n").unwrap();
    let both = format!(
        "cat > n.md <<'EOF'\nmake apply-edits FROM={}\nEOF\nmake apply-edits FROM={r}",
        other.display()
    );
    assert!(apply_refusal(&state, &both, 1000.0).contains("frozen"));
    let timed = format!("timeout 60 make -s apply-edits FROM={r}");
    assert!(apply_refusal(&state, &timed, 1000.0).contains("frozen"));
}

// Every `make apply-edits` of a command is judged, not its first alone: with page 0106 frozen and 0105's round returned, a command whose
// first reply passes is refused for its second, however the two calls are joined and wherever each names its reply. Before 522 T46 the
// second went in unread.
// Asserts CHECKS_DECIDE_THEN_FREEZE.page_frozen and CHECKS_DECIDE_THEN_FREEZE.round_edits_alone.
#[test]
fn each_apply_edits_of_a_command_is_judged() {
    let d = dir("apply-each");
    let reply = |name: &str, page: &str, new: &str| {
        let file = d.join(name);
        std::fs::write(
            &file,
            format!("EDIT research/questions/{page}-x.html\n<<<\nold\n===\n{new}\n>>>\n"),
        )
        .unwrap();
        file.display().to_string()
    };
    let good = reply("good.md", "0105", "new");
    let older = reply("older.md", "0105", "stale");
    let frozen = reply("frozen.md", "0106", "new");
    let state = json!({
        "dispatches": {
            "a": {"check": "quote-check", "subjects": ["q:0105"], "state": "returned", "t": 1000.0},
            "b": {"check": "quote-check", "subjects": ["q:0106"], "state": "running", "t": 1000.0},
        },
        "edits": {"q:0105": [["research/questions/0105-x.html", "old", "new"]]},
    });
    for (second, said) in [
        (&frozen, "frozen while its checks run"),
        (&older, "not one its round's checks returned"),
    ] {
        for command in [
            format!("make apply-edits FROM={good} && make apply-edits FROM={second}"),
            format!("make apply-edits FROM={second} && make apply-edits FROM={good}"),
            format!("make apply-edits FROM={good}; make apply-edits FROM=\"{second}\"; ls"),
            format!("make apply-edits FROM={second}\nmake apply-edits FROM={good}"),
            format!("make apply-edits FROM={second}; make quick"),
            format!("(make apply-edits FROM={second})"),
            format!("make FROM={second} apply-edits"),
            format!("FROM={second} make apply-edits"),
        ] {
            let told = apply_refusal(&state, &command, 1000.0);
            assert!(told.contains(said), "{command}: {told}");
        }
    }
    let twice = format!("make apply-edits FROM={good} DRY=1 && make apply-edits FROM={good}");
    assert_eq!(apply_refusal(&state, &twice, 1000.0), "");
}

// A reply named through the command's own variables or a loop is judged as one named by its path, each round of the loop apart. Would
// catch `R=<reply>; make apply-edits FROM=$R` read as a file called `$R`, found nowhere and let through.
// Asserts CHECKS_DECIDE_THEN_FREEZE.page_frozen and CHECKS_DECIDE_THEN_FREEZE.round_edits_alone.
#[test]
fn a_reply_named_through_the_commands_variables_is_judged() {
    let d = dir("apply-named");
    for (name, page) in [("good.md", "0105"), ("frozen.md", "0106")] {
        let text = format!("EDIT research/questions/{page}-x.html\n<<<\nold\n===\nnew\n>>>\n");
        std::fs::write(d.join(name), text).unwrap();
    }
    let state = json!({
        "dispatches": {
            "a": {"check": "quote-check", "subjects": ["q:0105"], "state": "returned", "t": 1000.0},
            "b": {"check": "quote-check", "subjects": ["q:0106"], "state": "running", "t": 1000.0},
        },
        "edits": {"q:0105": [["research/questions/0105-x.html", "old", "new"]]},
    });
    let at = d.display();
    let forms = |name: &str| {
        [
            format!("R={at}/{name}; make apply-edits FROM=$R"),
            format!(
                "export D={at} && cd /tmp && make apply-edits FROM=\"$D/{name}\" # the round's"
            ),
            format!("D={at}\nR=${{D}}/{name}\n(time make apply-edits FROM=$R) | tail -3"),
            format!(
                "for r in good {}; do make apply-edits FROM={at}/$r.md; done",
                name.trim_end_matches(".md")
            ),
            format!(
                "R={at}/good.md; make apply-edits FROM=$R; R={at}/{name}; make apply-edits FROM=$R"
            ),
        ]
    };
    for command in forms("frozen.md") {
        let told = apply_refusal(&state, &command, 1000.0);
        assert!(
            told.contains("frozen while its checks run"),
            "{command}: {told}"
        );
    }
    for command in forms("good.md") {
        assert_eq!(apply_refusal(&state, &command, 1000.0), "", "{command}");
    }
}

// A reply the guard cannot read is refused while a page's round is open, since it may edit that page, and passes once none is. Would
// catch one named by a substitution, a glob or a name set elsewhere, or not written yet, let through unread.
// Asserts CHECKS_DECIDE_THEN_FREEZE.page_frozen and CHECKS_DECIDE_THEN_FREEZE.round_edits_alone.
#[test]
fn a_reply_that_cannot_be_read_is_refused_while_a_round_is_open() {
    let d = dir("apply-unread");
    let at = d.display();
    let state = |to: &str| json!({"dispatches": {"a": {"check": "quote-check", "subjects": ["q:0105"], "state": to, "t": 1000.0}}});
    for command in [
        format!("make apply-edits FROM=$(ls {at}/*.md | head -1)"),
        format!("for r in {at}/*.md; do make apply-edits FROM=$r; done"),
        format!("ls {at} | while read r; do make apply-edits FROM={at}/$r; done"),
        format!("cat > {at}/r.md <<'EOF'\nEDIT x\nEOF\nmake apply-edits FROM={at}/r.md"),
    ] {
        for open in ["running", "returned"] {
            let told = apply_refusal(&state(open), &command, 1000.0);
            assert!(
                told.contains("cannot be read before this command runs"),
                "{command}: {told}"
            );
        }
        assert_eq!(
            apply_refusal(&state("answered"), &command, 1000.0),
            "",
            "{command}"
        );
        assert_eq!(apply_refusal(&json!({}), &command, 1000.0), "", "{command}");
    }
}
