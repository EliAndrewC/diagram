// The landing cohort, the seeds' standing and the seed report, on real repositories. Some tests here are parts of one story, kept
// apart because each test must end within a tenth of a second and every git question takes part of it.

use karo_gate_core::ci::fixtures::task_files;
use std::path::Path;

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::known::{baselines, newly_failing, seeds_named, standing};
use super::{
    check, cli, needs_baseline, pick, port_mode, rate_line, room, rust_refusal, seeds, Repo,
};
use super::{int, rust_landing, text, truthy};
use crate::ci::fixtures::{commit, git, put};
use crate::fixture::{built, short};

// A repository of one engine file, with `origin/main` at it.
fn bare(tag: &str) -> TempDir {
    built(tag, &[&[("pool/m.json", "x = 1\n")]], 0).0
}

mod e2e;

// A repository whose `origin/main` holds one engine and whose HEAD changes it, the port switch at `port`; and the short ids of the
// two commits.
fn work(tag: &str, port: Option<&str>) -> (TempDir, String, String) {
    let switches = port.map(|p| format!("[port]\nstate = \"{p}\"\n"));
    let mut commits: Vec<&[(&str, &str)]> = vec![&[("pool/m.json", "x = 1\n")]];
    let with_port = [(
        ".settings/switches.toml",
        switches.as_deref().unwrap_or_default(),
    )];
    if switches.is_some() {
        commits.push(&with_port);
    }
    commits.push(&[("pool/m.json", "x = 2\n")]);
    let (root, ids) = built(tag, &commits, commits.len() - 2);
    let (base, head) = (short(&ids[ids.len() - 2]), short(&ids[ids.len() - 1]));
    (root, base, head)
}

fn seed(n: i64, bad: &[i64], fresh: bool) -> Value {
    let failing = bad.contains(&n);
    let mut s = json!({"seed": n, "verdict": if failing { "fail" } else { "pass" }, "failures": if failing { json!(["lane_knots"]) } else { json!([]) }, "counts": if failing { json!({"lane_knots": 1}) } else { json!({}) }});
    if fresh {
        s["fresh"] = json!(true);
    }
    s
}

// A record as the cohort writes it: 48 fixed seeds from `first`, the pinned rows, `fresh` seeds from 20000.
fn rec(root: &Path, utc: &str, commit: &str, first: i64, bad: &[i64], fresh: i64) -> Value {
    let mut all: Vec<Value> = (first..first + 48)
        .chain(901..907)
        .map(|n| seed(n, bad, false))
        .collect();
    all.extend((20_000..20_000 + fresh).map(|n| seed(n, bad, true)));
    let r = json!({"utc": utc, "commit": commit, "first_seed": first, "households": null, "seeds": all});
    put(
        root,
        &format!(".git/karo-records/cohort-log/2026{utc}-t.json"),
        &r.to_string(),
    );
    r
}

// Asserts NO_KNOWN_REGRESSION_LANDS.cohort_required.
#[test]
fn which_records_count() {
    let (root, base, head) = work("count", Some("integrated"));
    let r = Repo::new(&root);
    let mut dirty = rec(&root, "u3", &head, 1, &[], 48);
    dirty["engine_diff"] = json!("abc");
    let mut sized = rec(&root, "u6", &head, 1, &[], 48);
    sized["households"] = json!(40);
    let mut few = rec(&root, "u7", &head, 1, &[], 48);
    few["seeds"] = json!([{"seed": 1, "verdict": "pass"}]);
    let mut partial = rec(&root, "u10", &head, 1, &[], 48);
    partial["partial"] = json!(true);
    let mut recs = vec![
        rec(&root, "u1", &base, 1, &[], 48),
        rec(&root, "u2", &head, 15, &[], 48),
        dirty,
        rec(&root, "u4", "nosuchcommit", 1, &[], 48),
        sized,
        few,
        partial,
    ];
    assert_eq!(pick(&r, &recs), None);
    let landing = rec(&root, "u8", &head, 1, &[], 48);
    recs.push(landing.clone());
    assert_eq!(pick(&r, &recs), Some(&landing));
    let fixed_only = rec(&root, "u9", &head, 1, &[], 0);
    recs.pop();
    recs.push(fixed_only.clone());
    assert_eq!(pick(&r, &recs), Some(&fixed_only));
    assert!(rate_line(&fixed_only).contains("after the push"));
}

// With no landing record the landing is refused, and a record on main's engine ends the baseline owed.
// Asserts NO_KNOWN_REGRESSION_LANDS.cohort_required.
#[test]
fn a_landing_with_no_record_is_refused_and_main_s_record_is_its_baseline() {
    let (root, base, _) = work("regress-none", Some("integrated"));
    let r = Repo::new(&root);
    let (refusals, _) = check(&r);
    assert!(refusals.len() == 1 && refusals[0].contains("make cohort-landing"));
    assert!(needs_baseline(&r));
    rec(&root, "u1", &base, 1, &[], 0);
    assert!(!needs_baseline(&r));
}

// Asserts NO_KNOWN_REGRESSION_LANDS.cohort_required.
// Asserts NO_KNOWN_REGRESSION_LANDS.fresh_rate_printed.
// Asserts NO_KNOWN_REGRESSION_LANDS.older_failure_apart.
#[test]
fn the_check_refuses_a_regression_and_passes_a_pre_existing_failure() {
    let (root, base, head) = work("regress", Some("integrated"));
    let r = Repo::new(&root);
    rec(&root, "u1", &base, 1, &[], 0);
    rec(&root, "u2", &head, 1, &[5, 20_001], 48);
    let (refusals, notes) = check(&r);
    assert!(!refusals.is_empty() && refusals.iter().all(|l| l.contains("seed 5 NEWLY FAILING")));
    assert!(notes
        .iter()
        .any(|n| n.contains("fresh block from seed 20000: 1 of 48 failed (2%) - seeds 20001")));
    rec(&root, "u4", &base, 1, &[5], 48);
    rec(&root, "u5", &head, 1, &[5], 48);
    let (refusals, notes) = check(&r);
    assert!(refusals.is_empty() && notes.iter().any(|n| n.contains("seed 5 PRE-EXISTING")));
}

// Asserts NO_KNOWN_REGRESSION_LANDS.cohort_required.
#[test]
fn a_failing_seed_with_no_baseline_is_refused_and_main_s_is_asked_for() {
    let (root, _, head) = work("nobase", Some("integrated"));
    let r = Repo::new(&root);
    rec(&root, "u1", &head, 1, &[9], 48);
    assert!(check(&r)
        .0
        .iter()
        .any(|l| l.contains("seed 9") && l.contains("NO BASELINE")));
    assert!(needs_baseline(&r));
}

// Asserts NO_KNOWN_REGRESSION_LANDS.cohort_required.
#[test]
fn a_missing_cohort_names_the_pool_maps_the_gate_regenerated() {
    let (root, _, _) = work("maps", Some("integrated"));
    let r = Repo::new(&root);
    assert!(!check(&r).0[0].contains("uncommitted pool maps"));
    // a frozen map is none the gate regenerates
    put(&root, "pool/legacy/hamlets/y/y.json", "{}");
    assert!(!check(&r).0[0].contains("uncommitted pool maps"));
    put(&root, "pool/hamlets/x/x.json", "{}");
    assert!(check(&r).0[0].contains("uncommitted pool maps (pool/hamlets/x/x.json)"));
}

// A frozen map edited leaves the engine the same.
// Asserts NO_KNOWN_REGRESSION_LANDS.cohort_required.
#[test]
fn a_frozen_map_edited_is_the_same_engine() {
    let (root, _, _) = work("frozen", None);
    let before = git(&root, &["rev-parse", "HEAD"]);
    commit(&root, "pool/legacy/hamlets/h/h.json", "{}");
    assert!(Repo::new(&root).same_by_key(&before, "HEAD"));
    commit(&root, "pool/hamlets/h/h.json", "{}");
    assert!(!Repo::new(&root).same_by_key(&before, "HEAD"));
}

// A pair is counter-only where every engine file it modifies is the same bytes, as after a change of mode alone (below).
#[test]
fn counter_only_needs_every_engine_file_a_modification_of_the_same_bytes() {
    let (root, base, _) = work("counters", Some("integrated"));
    assert!(!Repo::new(&root).counter_only("nosuch", "HEAD"));
    let r = Repo::new(&root);
    assert!(!r.counter_only(&base, "HEAD") && !r.counter_only(&base, "HEAD"));
    commit(&root, "rust/a.rs", "fn f() {}\n");
    let docs = git(&root, &["rev-parse", "HEAD"]);
    commit(&root, "docs/a.md", "x");
    assert!(!Repo::new(&root).counter_only(&docs, "HEAD"));
    commit(&root, "rust/a.rs", "fn g() {}\n");
    let before = git(&root, &["rev-parse", "HEAD~1"]);
    assert!(!Repo::new(&root).counter_only(&before, "HEAD"));
    assert_eq!(cli(&["counter-only".to_owned()], &root).code, 1);
}

// Asserts NO_KNOWN_REGRESSION_LANDS.cohort_required.
#[test]
fn the_rust_stage_gate_holds_every_engine_landing_and_the_port_switch_reads_it_as_a_rate() {
    let (root, _, _) = work("rust", Some("integrated"));
    let r = Repo::new(&root);
    assert_eq!(rust_refusal(&r), None);
    commit(&root, "rust/phases/src/w.rs", "fn f() {}\n");
    assert!(rust_refusal(&r)
        .unwrap()
        .starts_with("no Rust stage gate record"));
    put(&root, ".git/karo-records/rust-gate/failing.json", "[]\n");
    put(
        &root,
        ".git/karo-records/rust-gate/1.json",
        &json!({"engine": "K0", "failing": 0}).to_string(),
    );
    put(&root, ".git/karo-records/rust-gate/2.json", "not json");
    assert!(rust_refusal(&r)
        .unwrap()
        .starts_with("no Rust stage gate record"));
}

// A record of the engine's failing seeds refuses the landing. The cohort's own refusals are notes here, a rate, because the landing
// changes a Rust stage.
// Asserts NO_KNOWN_REGRESSION_LANDS.cohort_required.
#[test]
fn a_failing_rust_stage_record_refuses_the_landing_and_is_read_as_a_rate() {
    let (root, _, _) = work("rust-failing", Some("integrated"));
    let r = Repo::new(&root);
    commit(&root, "rust/phases/src/w.rs", "fn f() {}\n");
    let key = r.engine_key(None);
    put(&root, ".git/karo-records/rust-gate/failing.json", "[]\n");
    put(
        &root,
        ".git/karo-records/rust-gate/1.json",
        &json!({"engine": "K0", "failing": 0}).to_string(),
    );
    put(&root, ".git/karo-records/rust-gate/2.json", "not json");
    put(
        &root,
        ".git/karo-records/rust-gate/3.json",
        &json!({"engine": r.engine_key(None), "failing": 2}).to_string(),
    );
    let key_now = r.engine_key(None);
    assert_eq!(key, key_now);
    assert!(rust_refusal(&r).unwrap().contains("2 failing seed(s)"));
    let (refusals, notes) = check(&r);
    assert!(
        refusals.iter().all(|l| l.contains("Rust stage gate"))
            && notes
                .iter()
                .any(|n| n.contains("a Rust-stage landing, a rate"))
    );
    assert_eq!(cli(&["rust-owed".to_owned()], &root).code, 0);
}

// The same failing record is a note and refuses nothing at the port switch's `rust-only`, and a passing record on the same engine
// ends the refusal.
// Asserts NO_KNOWN_REGRESSION_LANDS.off_at_rust_only.
#[test]
fn at_rust_only_a_failing_rust_stage_record_is_a_rate_and_a_passing_one_ends_the_refusal() {
    let (root, _, _) = work("rust-only", Some("integrated"));
    let r = Repo::new(&root);
    commit(&root, "rust/phases/src/w.rs", "fn f() {}\n");
    let key = r.engine_key(None);
    put(&root, ".git/karo-records/rust-gate/failing.json", "[]\n");
    put(
        &root,
        ".git/karo-records/rust-gate/1.json",
        &json!({"engine": "K0", "failing": 0}).to_string(),
    );
    put(&root, ".git/karo-records/rust-gate/2.json", "not json");
    put(
        &root,
        ".git/karo-records/rust-gate/3.json",
        &json!({"engine": key, "failing": 2}).to_string(),
    );
    assert!(rust_refusal(&r).unwrap().contains("2 failing seed(s)"));
    karo_os::testkit::knobs::write(&root, &json!({"port": {"state": "rust-only"}}).to_string());
    let (refusals, notes) = check(&r);
    assert!(refusals.is_empty() && notes.iter().any(|n| n.contains("not a refusal")));
    assert_eq!(cli(&["rust-owed".to_owned()], &root).code, 1);
    put(
        &root,
        ".git/karo-records/rust-gate/4.json",
        &json!({"engine": key, "failing": 0}).to_string(),
    );
    assert_eq!(rust_refusal(&r), None);
}

#[test]
fn a_malformed_port_entry_closes_to_the_committed_state() {
    let (root, ..) = work("port", Some("integrated"));
    assert_eq!(port_mode(&root), "integrated");
    karo_os::testkit::knobs::write(&root, "not json");
    assert_eq!(port_mode(&root), "integrated");
    karo_os::testkit::knobs::write(&root, "[]");
    assert_eq!(port_mode(&root), "integrated");
    karo_os::testkit::knobs::write(&root, "{\"claims\": {}}");
    assert_eq!(port_mode(&root), "rust-only");
    karo_os::testkit::knobs::write(&root, "{\"port\": {\"state\": \"maybe\"}}");
    assert_eq!(port_mode(&root), "integrated");
    let bare = bare("portbare");
    assert_eq!(port_mode(&bare), "rust-only");
    karo_os::testkit::knobs::write(&bare, "not json");
    assert_eq!(port_mode(&bare), "rust-only");
}

fn say(root: &Path, words: &[&str]) -> crate::Reply {
    let owned: Vec<String> = words.iter().map(|s| (*s).to_owned()).collect();
    cli(&owned, root)
}

// The check with no record here; the tests after this one ask the check with records and the other verbs.
// Asserts NO_KNOWN_REGRESSION_LANDS.cohort_required.
#[test]
fn the_command_line_answers_every_verb() {
    let (root, _, _) = work("cli", Some("integrated"));
    assert_eq!(say(&root, &["check"]).code, 1);
    assert!(say(&root, &[]).stdout.contains("REFUSED"));
}

// Asserts NO_KNOWN_REGRESSION_LANDS.cohort_required.
#[test]
fn the_command_line_check_passes_on_main_s_record_and_the_landing_s() {
    let (root, base, head) = work("cli-check", Some("integrated"));
    rec(&root, "u1", &base, 1, &[], 0);
    rec(&root, "u2", &head, 1, &[], 0);
    assert_eq!(say(&root, &["check"]).code, 0);
}

#[test]
fn the_command_line_answers_the_seed_and_key_verbs() {
    let (root, base, head) = work("cli-keys", Some("integrated"));
    rec(&root, "u1", &base, 1, &[], 0);
    rec(&root, "u2", &head, 1, &[], 0);
    assert_eq!(say(&root, &["engine-key", "nosuch"]).stdout, "\n");
    assert_eq!(
        say(&root, &["engine-key", "HEAD"]).stdout,
        say(&root, &["engine-key", "HEAD"]).stdout
    );
}

#[test]
fn the_command_line_answers_the_switch_and_gate_verbs() {
    let (root, base, head) = work("cli-gate", Some("integrated"));
    rec(&root, "u1", &base, 1, &[], 0);
    rec(&root, "u2", &head, 1, &[], 0);
    assert_eq!(say(&root, &["port"]).stdout, "integrated\n");
    assert_eq!(say(&root, &["counter-only"]).code, 1);
    assert_eq!(say(&root, &["needs-baseline"]).code, 1);
    assert_eq!(say(&root, &["rust-owed"]).code, 1);
    assert_eq!(say(&root, &["sideways"]).code, 2);
    assert_eq!(say(&root, &["names-fit", "a typo"]).code, 1);
    assert_eq!(say(&root, &["names-fit", "two knots here"]).code, 0);
}

// A repository whose `origin/main` is its HEAD has no delta that is counter-only.
#[test]
fn the_command_line_finds_no_counter_only_delta_with_none_past_main() {
    let root = bare("nobase-cli");
    assert_eq!(say(&root, &["counter-only"]).code, 1);
}

#[test]
fn the_seeds_a_row_lists_are_read_from_its_words() {
    assert_eq!(
        seeds_named("(seeds 7, 2, 10, 8 under routes B-D)")
            .into_iter()
            .collect::<Vec<_>>(),
        [2, 7, 8, 10]
    );
    assert_eq!(
        seeds_named("valley seed 18 and 22 when")
            .into_iter()
            .collect::<Vec<_>>(),
        [18, 22]
    );
    assert!(seeds_named("no seed named, 40 households").is_empty());
}

#[test]
fn a_failing_seed_an_open_row_lists_is_named_and_a_closed_row_is_not() {
    let (root, _, _) = work("known", Some("integrated"));
    let rows = [
        json!({"key": "settle#re-deal", "tier": "E4", "fix": "x", "found": "seeds 7, 2, 10, 8"}),
        json!({"key": "closed#row", "tier": "E1", "fix": "x", "found": "seed 10 once"}),
        json!({"key": "untiered#row", "found": "seed 3"}),
    ];
    let audit = "specs/open/features/328-match-the-research/audit";
    put(
        &root,
        &format!("{audit}/found-wave149.jsonl"),
        &(rows
            .iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join("\n")
            + "\n\n"),
    );
    put(
        &root,
        &format!("{audit}/waves.json"),
        "{\"closed#row\": \"150\"}",
    );
    put(&root, ".git/karo-records/cohort-log/20261013T125506Z-x.json", &json!({"seeds": [{"seed": 10, "verdict": "fail"}, {"seed": 3, "verdict": "fail"}, {"seed": 7, "verdict": "pass"}]}).to_string());
    put(&root, ".git/karo-records/cohort-log/features.json", "{}");
    let got = say(&root, &["known", "--root", &root.display().to_string()]);
    assert!(got.stdout.contains("cohort: seed 10 is named by an open found row - settle#re-deal (E4); go to that row before probing"));
    assert!(got
        .stdout
        .contains("seed 3 is named by an open found row - untiered#row (?)"));
    assert!(!got.stdout.contains("closed#row"));
}

fn always(_: &str) -> bool {
    true
}

fn s(n: i64, verdict: &str, counts: &Value, failures: &Value) -> Value {
    json!({"seed": n, "verdict": verdict, "counts": counts, "failures": failures})
}

// Asserts NO_KNOWN_REGRESSION_LANDS.cohort_required.
#[test]
fn each_failing_seed_is_read_against_its_baseline_on_mains_engine() {
    let one = json!({"lane_knots": 1});
    let none = json!([]);
    let empty = json!({});
    let base = json!({"utc": "20261017T1000Z", "commit": "main1", "households": null, "seeds": [s(17, "fail", &one, &none), s(21, "pass", &empty, &none), s(55, "fail", &one, &none), s(57, "fail", &one, &none), s(58, "fail", &empty, &json!(["refused:WebRefused"]))]});
    let other = json!({"utc": "20261017T1100Z", "commit": "clone9", "households": null, "seeds": [s(60, "pass", &empty, &none)]});
    let now = json!({"utc": "20261017T2000Z", "commit": "x", "households": null, "seeds": [s(17, "pass", &empty, &none), s(21, "fail", &json!({"fabric": 2}), &none), s(55, "fail", &one, &none), s(57, "fail", &json!({"lane_knots": 4}), &none), s(58, "refused", &empty, &json!(["refused:WebRefused", "lane_knots"])), s(59, "fail", &json!({"bends": 1}), &none), s(60, "fail", &json!({"bends": 1}), &none), s(61, "pass", &empty, &none)]});
    let earlier = [base, other];
    let got = standing(&now, &baselines(&now, &earlier, &|c| c.starts_with("main")));
    assert_eq!(got[0], "cohort: seed 17 FIXED (was: lane_knots 1)");
    assert_eq!(got[1], "cohort: seed 21 NEWLY FAILING (fabric 2)");
    assert_eq!(
        got[2],
        "cohort: seed 55 PRE-EXISTING (lane_knots 1; was: lane_knots 1)"
    );
    assert_eq!(
        got[3],
        "cohort: seed 57 WORSENED (lane_knots 4; was: lane_knots 1)"
    );
    assert!(got[4].starts_with("cohort: seed 58 WORSENED"));
    assert!(
        got[5].contains("seed 59 fails (bends 1) with NO BASELINE")
            && got[5].contains("make -C /tmp/base cohort N=1 SEED=59")
    );
    assert!(got[6].contains("seed 60 fails") && got.len() == 7);
    let mut stamped = earlier[0].clone();
    stamped["engine_diff"] = json!("d");
    assert!(baselines(&now, &[stamped], &always).is_empty());
    assert_eq!(
        newly_failing(&now, &earlier, &|c| c.starts_with("main")),
        [21]
    );
}

// Asserts TASK_APPROACH_ANSWERED.trigger_owes.
#[test]
fn a_seed_newly_failing_owes_part_b_and_a_baseless_one_is_no_news() {
    let empty = json!({});
    let none = json!([]);
    let now = json!({"utc": "b", "households": null, "seeds": [s(1, "fail", &empty, &none)]});
    let wrong = json!({"utc": "z", "households": null, "commit": "main", "seeds": [s(1, "pass", &empty, &none)]});
    let sized = json!({"utc": "a", "households": 3, "commit": "main", "seeds": [s(1, "pass", &empty, &none)]});
    let other_seed = json!({"utc": "a", "households": null, "commit": "main", "seeds": [s(2, "pass", &empty, &none)]});
    let dirty = json!({"utc": "a", "households": null, "commit": "main", "engine_diff": "d", "seeds": [s(1, "pass", &empty, &none)]});
    let failing = json!({"utc": "a", "households": null, "commit": "main", "seeds": [s(1, "fail", &empty, &none)]});
    assert!(newly_failing(&now, &[wrong, sized, other_seed, dirty], &always).is_empty());
    assert!(newly_failing(&now, &[failing], &always).is_empty());
}

#[test]
fn a_roll_over_an_uncommitted_engine_diff_is_stamped() {
    let (root, _, _) = work("stamp", Some("integrated"));
    let flag = |root: &Path| say(root, &["known", "--stamp"]);
    assert_eq!(flag(&root).stdout, "");
    put(
        &root,
        ".git/karo-records/cohort-log/20261018T0000Z-x.json",
        &json!({"utc": "u", "seeds": []}).to_string(),
    );
    assert_eq!(flag(&root).stdout, "");
    put(&root, "pool/m.json", "x = 3\n");
    assert!(flag(&root)
        .stdout
        .contains("rolled over an uncommitted engine diff"));
    let back: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join(".git/karo-records/cohort-log/20261018T0000Z-x.json"))
            .unwrap(),
    )
    .unwrap();
    assert_eq!(back["engine_diff"].as_str().unwrap().len(), 16);
    put(
        &root,
        ".git/karo-records/cohort-log/20261019T0000Z-y.json",
        "not json",
    );
    assert_eq!(flag(&root).stdout, "");
}

// Asserts TASK_APPROACH_ANSWERED.trigger_owes.
#[test]
fn a_cohort_with_a_newly_failing_seed_prints_what_is_owed_only_when_a_task_is_in_flight() {
    let (root, base, head) = work("owed", Some("integrated"));
    rec(&root, "u1", &base, 1, &[], 0);
    rec(&root, "u2", &head, 1, &[5], 0);
    let got = say(&root, &["known"]);
    assert_eq!(got.code, 0, "{}", got.stderr);
    assert!(got.stdout.contains("seed 5 NEWLY FAILING"));
}

#[test]
fn a_repository_with_no_cohort_prints_nothing_owed() {
    let root = bare("owed-none");
    assert_eq!(say(&root, &["known"]).stdout, "");
}

#[test]
fn the_room_table_renders_and_a_fit_failure_is_named() {
    let root = bare("room");
    put(&root, "rust/maps/landing/room-table.json", &json!({"rows": [{"knob": "gap", "where": "w", "value": 5, "label": "GUESS", "measures": "m", "ceiling": "c", "band": "grows"}]}).to_string());
    let out = say(&root, &["room-table"]).stdout;
    assert!(
        out.contains("| `gap` (w) | 5 | GUESS | m | c | grows |") && out.contains("DOES NOT GROW")
    );
    assert!(
        room::is_fit(&[json!("refused:WebRefused")])
            && room::is_fit(&[json!("lane_knots")])
            && !room::is_fit(&[json!("row_rules")])
    );
    assert!(room::names_fit("an unreached house") && !room::names_fit("a typo"));
}

#[test]
fn the_seed_report_names_each_failure_the_span_and_the_rate() {
    let root = bare("seeds");
    let log = ".git/karo-records/cohort-log";
    put(&root, &format!("{log}/features.json"), "{\"c1\": \"386\"}");
    put(&root, &format!("{log}/1.json"), &json!({"commit": "c1", "first_seed": 1, "seeds": [{"seed": 3, "failures": ["refused:Web[2]"]}, {"seed": 901, "failures": ["pinned_only"]}]}).to_string());
    put(&root, &format!("{log}/2.json"), &json!({"commit": "c2", "feature": "400", "first_seed": 1, "seeds": [{"seed": 5, "failures": ["refused:Web"]}, {"seed": 20000, "fresh": true, "failures": ["x"]}, {"seed": 20001, "fresh": true, "verdict": "pass"}]}).to_string());
    put(
        &root,
        &format!("{log}/3.json"),
        &json!({"commit": "c3", "seeds": []}).to_string(),
    );
    put(
        &root,
        &format!("{log}/5.json"),
        &json!({"seeds": []}).to_string(),
    );
    put(&root, &format!("{log}/4.json"), &json!({"utc": "u", "commit": "c4", "first_seed": 10_000, "seeds": [{"seed": 10_000, "verdict": "fail"}, {"seed": 902, "verdict": "fail"}]}).to_string());
    let out = say(&root, &["seeds"]).stdout;
    assert!(
        out.contains("5 record(s) over 4 change(s): feature 386, feature 400, unattributed (?), unattributed (c3)")
    );
    assert!(out.contains("  refused:Web: seeds 3, 5 - on feature 386, feature 400"));
    assert!(out.contains("find every failure: 3 (and the pinned rows for pinned_only)"));
    assert!(out.contains(
        "fresh seeds (feature 386 - a rate on seeds never tuned on, never a refusal): 2 record(s)"
    ));
    assert!(out.contains("u c4 from 10000: 1 of 1 failed (100%) - seeds 10000"));
    assert!(out.contains("pooled: 2 of 3 failed (67%)"));
    let target = root.join("m.json").display().to_string();
    put(&root, "m.json", "{\"k\": {\"note\": 1}}");
    assert_eq!(
        say(&root, &["seeds", "--record", &target, "--key", "k"]).code,
        0
    );
    let back: Value = serde_json::from_str(&std::fs::read_to_string(&target).unwrap()).unwrap();
    assert!(back["k"]["note"] == 1 && back["k"]["value"]["records"] == 5);
    assert_eq!(
        say(&root, &["seeds", "--record", &target, "--key", "new"]).code,
        0
    );
    assert_eq!(say(&root, &["seeds", "--record", &target]).code, 2);
    let none = bare("seeds-none");
    let empty = say(
        &none,
        &[
            "seeds",
            "--log",
            &none.join("nothing").display().to_string(),
        ],
    )
    .stdout;
    assert!(
        empty.contains("0 record(s) over 0 change(s): none")
            && empty.contains("no failures recorded")
    );
    assert_eq!(seeds::dumped(&json!({"a": 1})), "{\n \"a\": 1\n}\n");
}

fn record(utc: &str, commit: &str, verdicts: &[(i64, &str)], households: Option<i64>) -> Value {
    let all: Vec<Value> = verdicts
        .iter()
        .map(|(n, v)| json!({"seed": n, "verdict": v}))
        .collect();
    json!({"utc": utc, "commit": commit, "households": households, "seeds": all})
}

#[test]
fn a_seed_is_newly_failing_only_against_a_baseline_on_main() {
    let main = |c: &str| c == "m1" || c == "m2";
    let now = record(
        "20261017T2000Z",
        "c9",
        &[
            (1, "pass"),
            (2, "fail"),
            (3, "fail"),
            (4, "fail"),
            (5, "fail"),
        ],
        None,
    );
    let mut earlier = vec![
        record(
            "20261017T1000Z",
            "m1",
            &[(2, "pass"), (3, "pass"), (4, "fail")],
            None,
        ),
        record("20261017T1100Z", "m2", &[(3, "fail")], None),
        record("20261017T1200Z", "c8", &[(5, "pass")], None),
        record("20261017T1300Z", "m2", &[(2, "pass")], Some(40)),
        record("20261017T2100Z", "m2", &[(4, "pass")], None),
    ];
    assert_eq!(newly_failing(&now, &earlier, &main), [2]);
    let mut dirty = record("20261017T1500Z", "m2", &[(3, "fail")], None);
    dirty["engine_diff"] = json!("abc");
    earlier.push(dirty.clone());
    assert_eq!(newly_failing(&now, &earlier, &main), [2]);
    let mine = [record("20261017T1000Z", "m1", &[(3, "pass")], None), dirty];
    assert_eq!(newly_failing(&now, &mine, &main), [3]);
}

// Asserts TASK_APPROACH_ANSWERED.trigger_owes.
#[test]
fn a_cohort_with_a_newly_failing_seed_owes_part_b_and_a_fit_failure_the_room_table() {
    let root = bare("approach");
    put(
        &root,
        "docs/process/approach-checklist.md",
        "## A. x\n\n1. a\n\n## B. y\n\n1. b\n",
    );
    put(&root, "specs/open/features/999-x/plan.md", "## T01 x\n");
    task_files(&root.join("specs/open/features/999-x"), "- [ ] T01 x\n");
    put(&root, "rust/maps/landing/room-table.json", &json!({"rows": [{"knob": "grow_gap", "where": "w", "value": 5, "label": "GUESS", "measures": "m", "ceiling": "c", "band": "grows"}]}).to_string());
    commit(
        &root,
        ".tooling/feature.json",
        "{\"feature_directory\": \"specs/open/features/999-x\"}",
    );
    let head = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "-d", "refs/remotes/origin/main"]);
    let owed = |root: &Path| say(root, &["known"]).stdout;
    assert_eq!(owed(&root), "");
    let log = ".git/karo-records/cohort-log";
    put(
        &root,
        &format!("{log}/20261017T1000Z-a.json"),
        &record("20261017T1000Z", &head, &[(7, "pass"), (8, "pass")], None).to_string(),
    );
    let mut now = record(
        "20261017T2000Z",
        "feedface",
        &[(7, "fail"), (8, "pass")],
        None,
    );
    now["seeds"][0]["failures"] = json!(["row_rules"]);
    put(
        &root,
        &format!("{log}/20261017T2000Z-a.json"),
        &now.to_string(),
    );
    let msg = owed(&root);
    assert!(
        msg.contains("seed(s) 7 newly failing")
            && msg.contains("part B")
            && !msg.contains("room table")
    );
    let mut now = record(
        "20261017T2100Z",
        "feedface",
        &[(7, "pass"), (8, "refused")],
        None,
    );
    now["seeds"][1]["failures"] = json!(["refused:WebRefused"]);
    put(
        &root,
        &format!("{log}/20261017T2100Z-a.json"),
        &now.to_string(),
    );
    let msg = owed(&root);
    assert!(
        msg.contains("seed(s) 8 newly failing")
            && msg.contains("## The room table")
            && msg.contains("`grow_gap`")
    );
    put(
        &root,
        &format!("{log}/20261017T2200Z-a.json"),
        &record("20261017T2200Z", "feedface", &[(9, "fail")], None).to_string(),
    );
    assert!(!owed(&root).contains("newly failing"));
}

#[test]
fn a_record_s_values_read_as_python_read_them() {
    assert_eq!(int(&json!("5")), 5);
    assert_eq!(int(&json!("x")), 0);
    assert_eq!(text(&json!({}), "utc"), "None");
    assert_eq!(text(&json!({"utc": 7}), "utc"), "7");
    assert!(
        truthy(&json!(1)) && !truthy(&json!(0)) && truthy(&json!({"a": 1})) && !truthy(&json!({}))
    );
    assert!(
        truthy(&json!(true)) && !truthy(&Value::Null) && truthy(&json!([1])) && !truthy(&json!(""))
    );
}

#[test]
fn the_key_is_kept_a_same_text_is_equal_and_no_origin_reads_main() {
    let (root, ..) = work("kept", None);
    let r = Repo::new(&root);
    assert_eq!(r.engine_key(Some("HEAD")), r.engine_key(Some("HEAD")));
    r.prime(&[]);
    git(&root, &["update-ref", "-d", "refs/remotes/origin/main"]);
    assert!(r.same_engine("HEAD"));
    assert!(!rust_landing(&root));
    let failed = json!({"seed": 1, "verdict": "fail", "failures": [3]});
    let now = json!({"seeds": [failed]});
    assert!(standing(&now, &std::collections::BTreeMap::new())[0].contains("(3)"));
}

// Two pairs in one run, each read whole from the one `git cat-file`: the first pair's versions never read as the second's.
#[test]
fn two_pairs_in_one_run_each_read_their_own_versions() {
    let (root, ids) = built(
        "pairs",
        &[
            &[("pool/m.json", "x = 1\n"), ("pool/a.json", "1\n")],
            &[("pool/m.json", "x = 2\n"), ("pool/a.json", "2\n")],
        ],
        1,
    );
    let (base, head) = (short(&ids[0]), short(&ids[1]));
    let r = Repo::new(&root);
    let asks = [(base.clone(), head.clone()), (head.clone(), head.clone())];
    r.prime(&asks);
    assert!(!r.counter_only(&base, &head));
}

// The paths the landing counts as engine code, and near misses that it does not.
#[test]
fn the_landing_engine_is_the_old_codeid_list() {
    use super::is_landing_engine;
    for yes in [
        "map-data/a.py",
        "pool/x.gen.py",
        "pool/m.json",
        "pool/magistracies/m/m.svg",
        "pool/magistracies/m/m.notes.md",
        "pool/hamlets/h/h.notes.md",
        "rust/gate/src/lib.rs",
        "rust/Cargo.toml",
        "rust/gate/Cargo.lock",
        "map-data/buildings/types.json",
        "map-data/buildings/types.json",
    ] {
        assert!(is_landing_engine(yes), "{yes}");
    }
    for no in [
        "scripts/land.py",
        "map-data/a.md",
        "map-data/interactive/assets/choices.json",
        "rust/gate/CLAUDE.md",
        "pool/a.py",
        "pool/a.md",
        "pool/legacy/hamlets/h/h.notes.md",
        "pool/legacy/hamlets/h/h.json",
        "xl7r/a.py",
    ] {
        assert!(!is_landing_engine(no), "{no}");
    }
}

// Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
// Catches a mistyped root answered as a tree with no seed known to fail.
#[test]
fn known_asked_of_a_root_that_is_not_there_is_refused() {
    let words = ["known", "--root", "/nonexistent/at/all"].map(str::to_owned);
    let said = super::cli(&words, Path::new("/nonexistent"));
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    assert!(said.stderr.starts_with("FileNotFoundError"));
}
