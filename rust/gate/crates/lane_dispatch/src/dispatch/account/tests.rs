// The builders' account: the login at the knob's default; a key account's key and workspace header given and the login's token
// taken out; a key past its budget less the margin passed over for the next; every key past it, or the account named missing a
// variable, a refused start naming its fix; and no key ever in a refusal or a `Debug`.

use std::path::{Path, PathBuf};
use std::process::Command;

use karo_lane::tiers::{set, By, BUILDER_ACCOUNT, LANE_DISPATCH};
use karo_os::tempdir::TempDir;
use serde_json::json;

use crate::dispatch::stand;

use super::{choose, keyed, order, parse, path, spend, Chosen, Key};

const BY: By = By {
    why: "the trial of 499 T26",
    who: "test",
    utc: "2026-12-20T12:00:00Z",
};

// The secrets of a test: both keys, their workspaces and budgets, a margin.
const KEYS: &str = "# keys\nKARO_KEY_JULIE='sk-julie-secret'\nKARO_KEY_ELI=\"sk-eli-secret\"\nKARO_WORKSPACE_JULIE=wrkspc_j\nKARO_WORKSPACE_ELI=wrkspc_e\nKARO_BUDGET_JULIE=100\nKARO_BUDGET_ELI=200\nKARO_MARGIN=10\nKARO_SPENT_BEFORE_ELI=5\n";

// A clone at a scratch directory, its common directory made and its builders on `account`, the secrets `keys` where given.
fn clone(tag: &str, account: &str, keys: Option<&str>) -> (TempDir, PathBuf) {
    let t = TempDir::new(tag);
    let common = t.path().join(".git");
    std::fs::create_dir_all(&common).unwrap();
    set(t.path(), BUILDER_ACCOUNT, account, BY).unwrap();
    if let Some(k) = keys {
        let file = path(&home(&common)).unwrap();
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, k).unwrap();
    }
    (t, common)
}

// The runner's environment, its `HOME` the scratch directory [`clone`] made.
fn home(common: &Path) -> impl Fn(&str) -> Option<String> {
    let home = common.parent().unwrap().to_string_lossy().into_owned();
    move |k: &str| (k == "HOME").then(|| home.clone())
}

// No dollars spent on any key.
fn none(_: &str) -> f64 {
    0.0
}

// Asserts BUILDER_ACCOUNT_BY_KNOB.account_by_knob.
#[test]
fn the_login_is_passed_through_at_the_knob_s_default() {
    let t = TempDir::new("account-inherit");
    let common = t.path().join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let c = choose(&common, &home(&common), &none).unwrap();
    assert_eq!(c, Chosen::inherit());
    assert!(!c.keyed());
    assert!(c.vars().is_empty());
    // at_dispatch reads the same, no transcripts named
    assert_eq!(
        super::at_dispatch(&common, &|_: &str| None).unwrap(),
        Chosen::inherit()
    );
}

// Asserts BUILDER_ACCOUNT_BY_KNOB.key_replaces_login.
// Asserts BUILDER_ACCOUNT_BY_KNOB.keys_in_one_file.
#[test]
fn a_key_account_is_given_its_key_and_workspace_never_shown() {
    let (_t, common) = clone("account-julie", "julie", Some(KEYS));
    let c = choose(&common, &home(&common), &none).unwrap();
    assert_eq!(c.name, "julie");
    // at a dispatch with no transcripts named, nothing is spent: the same key
    assert_eq!(super::at_dispatch(&common, &home(&common)).unwrap(), c);
    // a knob that takes no words names no other account
    assert!(super::words_of(karo_lane_facts::knobs::Takes::Seconds).is_empty());
    assert_eq!(c.vars(), ["ANTHROPIC_API_KEY", "ANTHROPIC_CUSTOM_HEADERS"]);
    let shown = format!("{c:?}");
    assert!(!shown.contains("sk-"), "{shown}");
    assert!(shown.contains("julie"), "{shown}");
    // the environment it gives: the key, the header, the login's token taken out
    let mut cmd = Command::new("sh");
    cmd.args(["-c", "env"])
        .env("CLAUDE_CODE_OAUTH_TOKEN", "login");
    c.apply(&mut cmd);
    let env = String::from_utf8(cmd.output().unwrap().stdout).unwrap();
    assert!(env.contains("ANTHROPIC_API_KEY=sk-julie-secret\n"), "{env}");
    let header = "ANTHROPIC_CUSTOM_HEADERS=anthropic-workspace-id: wrkspc_j\n";
    assert!(env.contains(header), "{env}");
    assert!(!env.contains("CLAUDE_CODE_OAUTH_TOKEN"), "{env}");
    // the login's own passes its environment through
    let mut cmd = Command::new("sh");
    cmd.args(["-c", "env"])
        .env("CLAUDE_CODE_OAUTH_TOKEN", "login");
    Chosen::inherit().apply(&mut cmd);
    let env = String::from_utf8(cmd.output().unwrap().stdout).unwrap();
    assert!(env.contains("CLAUDE_CODE_OAUTH_TOKEN=login"), "{env}");
}

// Asserts BUILDER_ACCOUNT_BY_KNOB.spent_key_passed_over.
// Asserts BUILDER_ACCOUNT_BY_KNOB.refused_not_login.
#[test]
fn a_key_past_its_budget_less_the_margin_is_passed_over_for_the_next() {
    let (_t, common) = clone("account-failover", "julie", Some(KEYS));
    // julie's 90 is at her 100 less the 10 margin: passed over; 89.99 is not
    assert_eq!(
        choose(&common, &home(&common), &|a| if a == "julie" {
            89.99
        } else {
            0.0
        })
        .unwrap()
        .name,
        "julie"
    );
    let c = choose(&common, &home(&common), &|a| {
        if a == "julie" {
            90.0
        } else {
            0.0
        }
    })
    .unwrap();
    assert_eq!(c.name, "eli");
    assert!(c.keyed());
    // eli's spent-before counts: 184 + 5 is under 190, 185 + 5 is not
    assert_eq!(
        choose(&common, &home(&common), &|a| if a == "julie" {
            90.0
        } else {
            184.0
        })
        .unwrap()
        .name,
        "eli"
    );
    let err = choose(&common, &home(&common), &|a| {
        if a == "julie" {
            90.0
        } else {
            185.0
        }
    })
    .unwrap_err();
    assert_eq!(err, format!("builder-account is julie but no API key has budget left - julie's key has spent $90.00 of $100.00 this month (margin $10.00); eli's key has spent $190.00 of $200.00 this month (margin $10.00) - no builder started; raise KARO_BUDGET_<ACCOUNT> in {}, or make tiers SET=builder-account=inherit REASON=\"<why>\" to run builders on the logged-in account", path(&home(&common)).unwrap().display()));
    assert!(!err.contains("sk-"));
}

// Asserts BUILDER_ACCOUNT_BY_KNOB.refused_not_login.
// Asserts BUILDER_ACCOUNT_BY_KNOB.spent_key_passed_over.
#[test]
fn the_account_named_missing_a_variable_refuses_the_start_naming_it() {
    let keys = "KARO_KEY_JULIE=sk-julie-secret\nKARO_BUDGET_JULIE=100\n";
    let (_t, common) = clone("account-missing", "julie", Some(keys));
    let err = choose(&common, &home(&common), &none).unwrap_err();
    assert_eq!(err, format!("builder-account is julie but {} has no KARO_WORKSPACE_JULIE - no builder started; add KARO_WORKSPACE_JULIE= to it, or make tiers SET=builder-account=inherit REASON=\"<why>\" to run builders on the logged-in account", path(&home(&common)).unwrap().display()));
    // every one it lacks named, an empty value lacking too
    let (_t, common) = clone("account-missing-all", "eli", Some("KARO_KEY_ELI=\n"));
    let err = choose(&common, &home(&common), &none).unwrap_err();
    assert!(err.contains("has no KARO_KEY_ELI, KARO_WORKSPACE_ELI, KARO_BUDGET_ELI - no builder started; add KARO_KEY_ELI= KARO_WORKSPACE_ELI= KARO_BUDGET_ELI= to it"), "{err}");
    // the next account missing one is passed over, said
    let keys = "KARO_KEY_JULIE=k\nKARO_WORKSPACE_JULIE=w\nKARO_BUDGET_JULIE=10\n";
    let (_t, common) = clone("account-next-missing", "julie", Some(keys));
    let err = choose(&common, &home(&common), &|_| 1.0).unwrap_err();
    assert!(err.contains("julie's key has spent $1.00 of $10.00 this month (margin $30.00); eli's key has no KARO_KEY_ELI, KARO_WORKSPACE_ELI, KARO_BUDGET_ELI - no builder started"), "{err}");
}

// Asserts BUILDER_ACCOUNT_BY_KNOB.refused_not_login.
#[test]
fn a_key_account_with_no_secrets_file_refuses_the_start() {
    let (_t, common) = clone("account-no-file", "eli", None);
    let err = choose(&common, &home(&common), &none).unwrap_err();
    let file = path(&home(&common)).unwrap();
    let opens = format!(
        "builder-account is eli but its secrets file {} does not read (",
        file.display()
    );
    assert!(err.starts_with(&opens), "{err}");
    assert!(err.ends_with("- no builder started; write it (mode 600) with KARO_KEY_ELI=, KARO_WORKSPACE_ELI= and KARO_BUDGET_ELI=, or make tiers SET=builder-account=inherit REASON=\"<why>\" to run builders on the logged-in account"), "{err}");
}

// Catches a key account's builder started on the login, or on keys of another place, where the runner's `HOME` holds no secrets file.
// Asserts BUILDER_ACCOUNT_BY_KNOB.keys_in_one_file.
// Asserts BUILDER_ACCOUNT_BY_KNOB.refused_not_login.
#[test]
fn the_keys_are_read_under_home_alone() {
    let (t, common) = clone("account-home", "eli", None);
    assert_eq!(
        path(&home(&common)),
        Some(t.path().join(".config/l7r/builder-keys.env"))
    );
    // the place they were first looked for in is not read
    let old = common.join("karo-secrets");
    std::fs::create_dir_all(&old).unwrap();
    std::fs::write(old.join("builder-keys.env"), KEYS).unwrap();
    assert!(choose(&common, &home(&common), &none).is_err());
    for no_home in [None, Some(String::new())] {
        let env = |_: &str| no_home.clone();
        let err = choose(&common, &env, &none).unwrap_err();
        assert_eq!(err, "builder-account is eli but its secrets file ~/.config/l7r/builder-keys.env is not looked for, the runner's environment naming no HOME - no builder started; start the runner with HOME set, or make tiers SET=builder-account=inherit REASON=\"<why>\" to run builders on the logged-in account");
    }
}

// Asserts BUILDER_ACCOUNT_BY_KNOB.spent_key_passed_over.
#[test]
fn the_file_s_lines_are_read_quotes_and_comments_dropped() {
    assert_eq!(
        parse("# c\nA='x'\n B = \"y\" \nC=z\nno equals\nD='half\n"),
        [("A", "x"), ("B", "y"), ("C", "z"), ("D", "'half")]
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
    );
    let nowhere = std::path::Path::new("/nowhere/.git");
    assert_eq!(order(nowhere, "eli"), ["eli", "julie"]);
    assert_eq!(order(nowhere, "julie"), ["julie", "eli"]);
    let c = keyed(
        "eli".to_owned(),
        Key {
            secret: "k".to_owned(),
            workspace: "w".to_owned(),
            budget: 1.0,
            before: 0.0,
        },
    );
    assert_eq!(c.name, "eli");
}

// The launch on a key account records the account on its line, which its spend is counted by; the login's records none.
// Asserts BUILDER_ACCOUNT_BY_KNOB.spend_from_transcripts.
#[test]
fn a_launch_on_a_key_records_its_account() {
    let (t, common) = clone("account-launch", "julie", Some(KEYS));
    let _stand = stand::dir("account-launch-stand");
    let stub = t.path().join("stub");
    stand::script(&stub, "#!/bin/sh\nexit 0\n");
    let cmd = vec![stub.to_string_lossy().into_owned()];
    let c = choose(&common, &home(&common), &none).unwrap();
    let tree = t.path().join("b1");
    std::fs::create_dir_all(&tree).unwrap();
    crate::dispatch::alone::start(&common, &tree, "run-499-T26", &cmd, ("P", &c)).unwrap();
    crate::dispatch::alone::start(
        &common,
        &tree,
        "run-499-T27",
        &cmd,
        ("P", &Chosen::inherit()),
    )
    .ok();
    let text = std::fs::read_to_string(karo_lane_facts::launched::path(&common)).unwrap();
    let lines: Vec<serde_json::Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines[0]["account"], "julie");
    assert!(!text.contains("sk-"), "{text}");
    assert!(lines.get(1).is_none_or(|l| l.get("account").is_none()));
}

// A fix-up whose account refuses its start is written unmoved, saying why, and starts nothing.
// Asserts BUILDER_ACCOUNT_BY_KNOB.account_by_knob.
// Asserts BUILDER_ACCOUNT_BY_KNOB.refused_not_login.
#[test]
fn a_fix_up_on_a_spent_account_is_left_to_the_session_saying_why() {
    let (t, common) = clone("account-fixup", "eli", None);
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let got = crate::dispatch::builder::owe(
        &common,
        &|_: &str| None,
        ("lane-1", "r1"),
        "exit 9",
        "mend it",
    )
    .unwrap();
    assert!(got.is_none());
    let lines = crate::log::read(&common).to_vec();
    let owed: Vec<_> = lines.iter().filter(|l| l["event"] == "owed").collect();
    let line = owed[0]["line"].as_str().unwrap();
    let opens = "mend it - no builder started: builder-account is eli but its secrets file ";
    assert!(line.starts_with(opens), "{line}");
    assert!(owed[0].get("pid").is_none());
}

// A month's spend: this account's launches this month matched to their transcripts (sub-agents too), priced, and cached by bytes.
// Asserts BUILDER_ACCOUNT_BY_KNOB.spend_from_transcripts.
#[test]
fn a_key_s_spend_is_its_launches_transcripts_this_month() {
    let (t, common) = clone("account-spend", "julie", Some(KEYS));
    let projects = t.path().join("projects");
    let dir = projects.join("-karo--worktrees-b1");
    std::fs::create_dir_all(dir.join("s1/subagents")).unwrap();
    let turn = |id: &str, at: &str, model: &str| {
        json!({"type": "assistant", "timestamp": at, "message": {"id": id, "model": model, "usage": {"input_tokens": 1_000_000, "output_tokens": 0}}}).to_string()
    };
    // s1: two turns of one message, then another - $8 at Opus; its sub-agent $2 at Sonnet
    let s1 = [
        json!({"type": "user"}).to_string(),
        turn("m1", "2026-12-20T10:00:05.250Z", "claude-opus-5-5"),
        turn("m1", "2026-12-20T10:00:06Z", "claude-opus-5-5"),
        turn("m2", "2026-12-20T10:00:07Z", "claude-opus-5-7"),
    ]
    .join("\n");
    std::fs::write(dir.join("s1.jsonl"), s1).unwrap();
    std::fs::write(
        dir.join("s1/subagents/a.jsonl"),
        turn("m3", "2026-12-20T10:01:00Z", "claude-sonnet-5-6"),
    )
    .unwrap();
    // s0 began before the launch, s2 past its ten minutes: neither the launch's
    std::fs::write(
        dir.join("s0.jsonl"),
        turn("m4", "2026-12-20T09:59:59Z", "claude-opus-5-5"),
    )
    .unwrap();
    std::fs::write(
        dir.join("s2.jsonl"),
        turn("m5", "2026-12-20T10:10:01Z", "claude-opus-5-5"),
    )
    .unwrap();
    std::fs::write(dir.join("notes.txt"), "x").unwrap();
    let launched = karo_lane_facts::launched::path(&common);
    std::fs::create_dir_all(launched.parent().unwrap()).unwrap();
    let line = |utc: &str, account: &str| {
        json!({"utc": utc, "tree": "/karo/.worktrees/b1", "account": account}).to_string()
    };
    let lines = [
        line("2026-12-20T10:00:00Z", "julie"),
        line("2026-12-20T10:00:00Z", "eli"),
        line("2026-11-20T10:00:00Z", "julie"),
        line("2026-12-21T00:00:00Z", "julie"),
        "not json".to_owned(),
    ];
    std::fs::write(&launched, lines.join("\n")).unwrap();
    let julie = || spend::spent(&common, Some(&projects), "julie", "2026-12");
    let got = julie();
    assert!((got.usd - 10.0).abs() < 1e-9, "{got:?}");
    // the version with no row is named beside the one it was priced as
    let unlisted = [("claude-opus-5-7".to_owned(), "claude-opus-5-6")];
    assert_eq!(got.unlisted, unlisted.into());
    let nothing = spend::Spent::default();
    assert_eq!(spend::spent(&common, None, "julie", "2026-12"), nothing);
    let eli = spend::spent(&common, Some(&projects), "eli", "2026-11");
    assert_eq!(eli, nothing);
    // read again from the cache while a transcript's bytes stand
    let cache = launched.with_file_name(spend::CACHE);
    let mut kept: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&cache).unwrap()).unwrap();
    let s1 = dir.join("s1.jsonl").to_string_lossy().into_owned();
    kept[&s1]["tokens"] = json!({"claude-opus-5-6": [25_000_000, 0, 0, 0]});
    std::fs::write(&cache, kept.to_string()).unwrap();
    let got = julie();
    assert!((got.usd - 102.0).abs() < 1e-9, "{got:?}");
    assert!(got.unlisted.is_empty(), "{got:?}");
    // Catches dollars cached at a wrong price kept: an entry of dollars alone is counted again, the same bytes or not
    kept[&s1] = json!({"bytes": kept[&s1]["bytes"], "usd": 100.0});
    std::fs::write(&cache, kept.to_string()).unwrap();
    let got = julie();
    assert!((got.usd - 10.0).abs() < 1e-9, "{got:?}");
}

// Asserts BUILDER_ACCOUNT_BY_KNOB.spend_from_transcripts.
#[test]
fn a_transcript_is_priced_by_model_each_message_once() {
    let (t, common) = clone("account-priced", "julie", Some(KEYS));
    let line = |id: &str, model: &str, u: serde_json::Value| {
        json!({"type": "assistant", "message": {"id": id, "model": model, "usage": u}}).to_string()
    };
    let text = [
        line("a", "claude-haiku-5-5", json!({"input_tokens": 1_000_000, "output_tokens": 1_000_000, "cache_read_input_tokens": 1_000_000, "cache_creation_input_tokens": 1_000_000})),
        line("a", "claude-haiku-5-5", json!({"input_tokens": 1_000_000})),
        json!({"type": "user", "message": {"id": "u"}}).to_string(),
        "{broken".to_owned(),
    ]
    .join("\n");
    let month = karo_gate_core::record::repo::utc_now()[..7].to_owned();
    let at = format!("{month}-01T00:00:00Z");
    let spent = |text: &str| {
        let dir = t.path().join(".claude/projects/-t");
        std::fs::create_dir_all(&dir).unwrap();
        let first = json!({"type": "user", "timestamp": at}).to_string();
        std::fs::write(dir.join("s.jsonl"), format!("{first}\n{text}")).unwrap();
        let launched = karo_lane_facts::launched::path(&common);
        std::fs::create_dir_all(launched.parent().unwrap()).unwrap();
        let of = |account: &str| json!({"utc": at, "tree": "/t", "account": account}).to_string();
        std::fs::write(&launched, [of("julie"), of("eli")].join("\n")).unwrap();
        spend::spent(
            &common,
            spend::projects(&home(&common)).as_deref(),
            "julie",
            &month,
        )
    };
    let got = spent(&text);
    assert!((got.usd - 0.735).abs() < 1e-9, "{got:?}");
    // a notice of Claude Code's own has no tokens and is no model without a price
    let notice = line("n", "<synthetic>", json!({"input_tokens": 0}));
    assert_eq!(spent(&notice), spend::Spent::default());
    // Catches a refusal whose dollars rest on another model's price and do not say so. 100 million fresh tokens of a Sonnet not listed: $200
    let new = line(
        "s",
        "claude-sonnet-5-7",
        json!({"input_tokens": 100_000_000}),
    );
    assert!((spent(&new).usd - 200.0).abs() < 1e-9);
    let why = super::at_dispatch(&common, &home(&common)).unwrap_err();
    let held = why.contains("julie's key has spent $200.00 of $100.00");
    assert!(held, "{why}");
    let named = "on the logged-in account; no price is known for claude-sonnet-5-7: priced as claude-sonnet-5-6";
    assert!(why.ends_with(named), "{why}");
}

// Asserts BUILDER_ACCOUNT_BY_KNOB.spend_from_transcripts.
#[test]
fn the_transcripts_are_under_the_config_dir_else_home() {
    let both = [("CLAUDE_CONFIG_DIR", "/c"), ("HOME", "/h")];
    let env = |k: &str| {
        both.iter()
            .find(|(n, _)| *n == k)
            .map(|(_, v)| (*v).to_owned())
    };
    assert_eq!(spend::projects(&env), Some(PathBuf::from("/c/projects")));
    let home = |k: &str| (k == "HOME").then(|| "/h".to_owned());
    assert_eq!(
        spend::projects(&home),
        Some(PathBuf::from("/h/.claude/projects"))
    );
    assert_eq!(spend::projects(&|_: &str| None), None);
    assert!(spend::transcript(Path::new("/no/such"), "/t", "2026-12-20T10:00:00Z").is_none());
}

// Two transcripts begun within a launch's ten minutes: the launch's is the first begun.
// Asserts BUILDER_ACCOUNT_BY_KNOB.spend_from_transcripts.
#[test]
fn of_two_transcripts_after_a_launch_the_first_begun_is_its() {
    let t = TempDir::new("account-transcript-first");
    let dir = t.path().join("-t");
    std::fs::create_dir_all(&dir).unwrap();
    let at = |utc: &str| json!({"type": "user", "timestamp": utc}).to_string();
    std::fs::write(dir.join("late.jsonl"), at("2026-12-20T10:05:00Z")).unwrap();
    std::fs::write(dir.join("early.jsonl"), at("2026-12-20T10:00:30Z")).unwrap();
    let got = spend::transcript(t.path(), "/t", "2026-12-20T10:00:00Z");
    assert_eq!(got, Some(dir.join("early.jsonl")));
}
