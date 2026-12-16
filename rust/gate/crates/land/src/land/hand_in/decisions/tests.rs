// A hand-in's Decisions list (461 T171): asked past the builder's review tier, never at `builder` or of a fix-up.

use std::path::Path;

use l7r_shared::tempdir::TempDir;

use super::{listed, refusal, Asked};

// A tree its own registry names the coordinator's (476 T33: the develop branch layout, whose coordinator's tree holds the switch
// record), the record holding `tier` if any.
fn tree(tier: Option<&str>) -> TempDir {
    let t = TempDir::new("hand-in-decisions");
    std::fs::create_dir_all(t.path().join(".git")).unwrap();
    super::super::super::tests::layout::coordinator(t.path());
    if let Some(tier) = tier {
        std::fs::create_dir_all(t.path().join("docs/settings")).unwrap();
        let record = serde_json::json!({"review-tier": {"state": tier}});
        std::fs::write(
            t.path().join(l7r_shared::switches::FILE),
            record.to_string(),
        )
        .unwrap();
    }
    t
}

fn asked<'a>(tree: &'a Path, message: &'a str, kind: &'a str) -> Asked<'a> {
    Asked {
        tree,
        base: "HEAD",
        feature: "461",
        tasks: &[],
        note: "461 T171: the knob",
        message,
        kind,
        staged: false,
    }
}

const LISTED: &str =
    "461 T171: the knob\n\nDecisions:\n- the default develop-to-main: the GM's words\n";

#[test]
fn a_list_is_a_decisions_line_and_an_item_or_words_on_its_own_line() {
    assert!(listed(LISTED));
    assert!(listed("s\n\nDecisions:\n\n* one: why\n"));
    assert!(listed(
        "s\n\nDecisions: none - the task line dictated each\n"
    ));
    assert!(!listed("s\n\nDecisions:\n"));
    assert!(!listed("s\n\nDecisions:\nprose, no item\n"));
    assert!(!listed("461 T171: the knob\n"));
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn past_the_builder_s_tier_a_hand_in_with_no_list_is_refused_and_one_with_it_accepted() {
    for tier in [None, Some("develop-to-main")] {
        let t = tree(tier);
        assert_eq!(refusal(&asked(t.path(), LISTED, "fix")), None);
        let why = refusal(&asked(t.path(), "461 T171: the knob\n", "fix")).unwrap();
        let word = tier.unwrap_or("develop-to-main");
        assert!(why.starts_with(&format!("review-tier is {word} (the task's brief line): the commit's message carries no Decisions: list")), "{why}");
        let printf = why.contains("MSG=\"$(printf '461 T171: the knob\\n\\nDecisions:\\n- ");
        assert!(printf, "{why}");
        // a fix-up's commit is the batch's: no list asked
        assert_eq!(refusal(&asked(t.path(), "f\n", "fixup")), None);
    }
    // at the builder's tier the plan section is owed instead: no list asked
    let t = tree(Some("builder"));
    assert_eq!(
        refusal(&asked(t.path(), "461 T171: the knob\n", "fix")),
        None
    );
}

// 477 T313, RED FIRST: the Decisions list is asked by the review tier on the task's last brief line of the pool's log (477 T309's
// reading, `l7r_gate_task::tick::briefed`), not the tier in force at the hand-in - a task briefed at develop-to-main and handed in
// after the switch to builder owes its list, one briefed at builder handed in after a switch back owes none. A line with no tier
// reads by its time against 477 T308's brief (2026-12-09T14:48:38Z); a task no brief names is asked as the tier in force says.
// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn the_list_is_asked_by_the_tier_the_task_was_briefed_at() {
    let brief = |detail: &str, tier: Option<&str>, utc: &str| {
        let mut line = serde_json::json!({"utc": utc, "event": "brief", "tree": "/w/b1", "detail": detail, "kind": "fix"});
        if let Some(t) = tier {
            line["tier"] = serde_json::json!(t);
        }
        line.to_string()
    };
    let (before, after) = ("2026-12-09T14:00:00Z", "2026-12-09T14:48:38Z");
    let log = [
        brief("461 T05", Some("develop-to-main"), after),
        brief("461 T06", None, before),
        brief("461 T07", Some("builder"), before),
        brief("461 T08", None, after),
        // T10 briefed at builder, then again past it: the later brief decides
        brief("461 T10", Some("builder"), after),
        brief("461 T10,T11", Some("develop-to-main"), after),
        // T12's only brief is another feature's
        brief("462 T12", Some("builder"), after),
    ]
    .join("\n");
    let unlisted = "461 T171: the knob\n";
    // T09 no brief names: the tier in force
    let cases: [(&str, &[&str], &[&str]); 2] = [
        (
            "builder",
            &["T05", "T06", "T10", "T11"],
            &["T07", "T08", "T12", "T09"],
        ),
        (
            "develop-to-main",
            &["T05", "T06", "T10", "T12", "T09"],
            &["T07", "T08"],
        ),
    ];
    // every wrong answer gathered, so a red run counts them all (the old code's: 6 of 13)
    let mut wrong = Vec::new();
    for (in_force, owes, owes_none) in cases {
        let t = tree(Some(in_force));
        let pool = t.path().join(".git").join(l7r_shared::builder_queue::LOG);
        std::fs::write(&pool, format!("{log}\n")).unwrap();
        let judged = owes
            .iter()
            .map(|t| (t, true))
            .chain(owes_none.iter().map(|t| (t, false)));
        for (task, owed) in judged {
            let tasks = [(*task).to_owned()];
            let a = Asked {
                tasks: &tasks,
                ..asked(t.path(), unlisted, "fix")
            };
            let right = refusal(&a).is_some() == owed;
            wrong.extend((!right).then_some(format!("{in_force} {task}")));
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}
