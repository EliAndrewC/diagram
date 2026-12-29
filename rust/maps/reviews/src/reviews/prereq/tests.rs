// The prerequisites and the verdict record on scratch repositories, the generation cache and the gate stubbed (`tools`).

use std::path::Path;

use serde_json::{json, Value};

use super::super::readings::tests::{stub, HAMLET};
use super::super::tests::{bare, map, put, sheet, tools};
use super::*;

// The sheet `s` owed its review, as `.git/owed` says it.
const SHEET: &str = "building-review s s\n";
const V: &str = ".git/review-verdicts/settlement-review--m.json";

fn run_in(root: &Path, a: &[&str]) -> Reply {
    let mut all: Vec<String> = a.iter().map(|s| (*s).to_owned()).collect();
    all.extend(["--clone".to_owned(), root.to_string_lossy().into_owned()]);
    cli_by(&all, &|clone| stub(clone))
}

// `run_in` with the gate's state and the figure pattern asked of the tree's own scripts, the `tools` stubs.
fn by_script(root: &Path, a: &[&str]) -> Reply {
    let mut all: Vec<String> = a.iter().map(|s| (*s).to_owned()).collect();
    all.extend(["--clone".to_owned(), root.to_string_lossy().into_owned()]);
    cli_by(&all, &|clone| Readings {
        gate: Box::new(|| gate_state(clone)),
        figure: Box::new(|| figure_pattern(clone)),
        ..stub(clone)
    })
}

fn read(root: &Path, rel: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(root.join(rel)).unwrap()).unwrap()
}

fn verdict() -> Value {
    json!({"verdict": "NEEDS-WORK", "engine_key": "abcdef0123456789", "strict": true, "findings": [{"id": "F1"}, {"id": "F2"}, "junk"]})
}

// Asserts REVIEW_ON_GREEN_GATE.red_voids.
#[test]
fn a_verdict_record_is_the_reviews_last_act() {
    let r = bare("verdict");
    put(&r, ".git/owed", HAMLET);
    map(&r, "pool", "m", &["well"]);
    put(
        &r,
        ".git/pairing-state.json",
        r#"{"review_dispatch_key": "k123"}"#,
    );
    put(&r, ".git/f.json", r#"[{"what": "a"}, {"id": "X9"}, 3]"#);
    let f = r.join(".git/f.json").to_string_lossy().into_owned();
    put(&r, ".git/green", "");
    let said = run_in(
        &r,
        &[
            "verdict",
            "--unit",
            "settlement-review--m",
            "--verdict",
            "PASS",
            "--findings-file",
            &f,
        ],
    );
    assert_eq!(
        said.stdout,
        "recorded PASS for settlement-review--m (engine key k123, gate green)\n"
    );
    let rec = read(&r, V);
    assert_eq!(
        rec["findings"],
        json!([{"what": "a", "id": "F1"}, {"id": "X9"}])
    );
    assert_eq!(rec["content_key"].as_str().unwrap().len(), 16);
    // red: recorded NOT-REVIEWABLE, carrying the prior verdict's findings
    std::fs::remove_file(r.join(".git/green")).unwrap();
    put(&r, ".git/live", "123 make done\n\n");
    let said = run_in(
        &r,
        &[
            "verdict",
            "--map",
            "settlement-review--m",
            "--verdict",
            "PASS",
        ],
    );
    assert!(said.stdout.ends_with("gate running)\n"));
    std::fs::remove_file(r.join(".git/live")).unwrap();
    put(&r, ".git/pairing-state.json", "[]");
    let said = run_in(
        &r,
        &[
            "verdict",
            "--map",
            "settlement-review--m",
            "--verdict",
            "NEEDS-WORK",
        ],
    );
    assert_eq!(said.stdout, "recorded NOT-REVIEWABLE for settlement-review--m (engine key NONE - no dispatch recorded, gate red)\n");
    let rec = read(&r, V);
    assert_eq!(
        (rec["concluded"].clone(), rec["carried_from"].clone()),
        (json!("NEEDS-WORK"), json!("k123"))
    );
    let bad = run_in(&r, &["verdict", "--map", "m", "--verdict", "BOGUS"]);
    assert_eq!((bad.code, bad.stdout.as_str()), (1, ""));
    put(&r, ".git/obj.json", "{}");
    let obj = r.join(".git/obj.json").to_string_lossy().into_owned();
    let notlist = run_in(
        &r,
        &[
            "verdict",
            "--map",
            "m",
            "--verdict",
            "PASS",
            "--findings-file",
            &obj,
        ],
    );
    assert_eq!(
        (notlist.code, notlist.stdout.as_str()),
        (
            2,
            "--findings-file must hold a JSON list of {id, severity, what}\n"
        )
    );
}

// An `outside` finding is recorded only where its `what` names the wrong outcome a reader of the sheet would meet. The first finding, a
// privy drawn against the granary, names one in its `effect:`; the second, on old log entries in the notes, names none.
#[test]
fn an_outside_finding_is_recorded_only_with_the_wrong_outcome_it_names() {
    let r = bare("verdict-outside");
    map(&r, "pool", "m", &["well"]);
    put(&r, ".git/green", "");
    let run = |findings: &str| {
        put(&r, ".git/f.json", findings);
        let f = r.join(".git/f.json").to_string_lossy().into_owned();
        run_in(
            &r,
            &[
                "verdict",
                "--unit",
                "building-review--m",
                "--verdict",
                "PASS",
                "--findings-file",
                &f,
            ],
        )
    };
    let privy = r#"{"id": "O1", "severity": "outside", "what": "the garrison privy stands 0.5 ft off the granary; effect: sheet - a privy drawn against the grain store's wall"}"#;
    let log = r#"{"severity": "outside", "what": "the older log entries T276, T299 and T312 still give the armory at the west end with no pointer"}"#;
    let bad = run(&format!(
        "[{privy}, {log}, {{\"id\": \"N1\", \"severity\": \"nitpick\", \"what\": \"a label\"}}]"
    ));
    assert_eq!(
        (bad.code, bad.stderr.as_str()),
        (2, "review-verdict: refused - `outside` finding F2 names no wrong outcome its reader or user meets: end its `what` with `effect: <map|sheet|page|tool> - <the wrong outcome its reader or user meets>`, or take it out of the findings file and list it in your reply (451 T219)\n")
    );
    assert!(run(&format!("[{privy}]"))
        .stdout
        .starts_with("recorded PASS"));
    // a tool that answers wrongly is a wrong outcome too (`docs/process/feature-work/part-2.md`)
    let tool = r#"{"id": "O2", "severity": "outside", "what": "the bundle's crop cuts the north range; effect: tool - make review-bundle crops a sheet wider than its page"}"#;
    assert!(run(&format!("[{tool}]"))
        .stdout
        .starts_with("recorded PASS"));
}

// Asserts REVIEW_ON_GREEN_GATE.findings_answered.
#[test]
fn a_finding_is_accepted_with_a_reason_for_its_round() {
    let r = bare("accept");
    let acc = |finding: &str, reason: &str| {
        run_in(
            &r,
            &[
                "accept",
                "--map",
                "settlement-review--m",
                "--finding",
                finding,
                "--reason",
                reason,
            ],
        )
    };
    assert_eq!(acc("F1", "short").stdout, "an acceptance needs a REASON of at least two words and eight characters - it is what a later audit reads\n");
    assert_eq!(
        acc("F1", "left on purpose").stdout,
        "settlement-review--m's last verdict raised no finding 'F1' (it raised: none)\n"
    );
    put(&r, V, &verdict().to_string());
    assert_eq!(acc("F9", "left on purpose").code, 1);
    put(
        &r,
        ".git/review-dispositions/settlement-review--m.json",
        r#"{"accepted": [{"finding": "F1", "round": "abcdef012345", "reason": "old"}, {"finding": "F2", "round": "zz", "reason": "x y"}, 5]}"#,
    );
    let ok = acc("F1", " left on purpose ");
    assert_eq!(
        (ok.code, ok.stdout.as_str()),
        (0, "accepted F1 on settlement-review--m\n")
    );
    assert_eq!(
        read(&r, ".git/review-dispositions/settlement-review--m.json")["accepted"],
        json!([{"finding": "F2", "round": "zz", "reason": "x y"}, {"finding": "F1", "round": "abcdef012345", "reason": "left on purpose"}])
    );
    // a NOT-REVIEWABLE verdict's own findings, where a red gate downgraded a concluded review
    put(
        &r,
        V,
        r#"{"verdict": "NOT-REVIEWABLE", "carried_from": "fedcba9876543210", "carried": [{"id": "F3"}], "concluded": "PASS", "findings": [{"id": "F4"}]}"#,
    );
    assert_eq!(acc("F4", "read-only").code, 0);
    // a reason the acceptance took is one the readers count
    assert!(accepted_ids(&r, "settlement-review--m", "").contains("F4"));
    assert_eq!(
        read(&r, ".git/review-dispositions/settlement-review--m.json")["accepted"][2]["round"],
        json!("fedcba987654")
    );
}

// Asserts REVIEW_ON_GREEN_GATE.findings_answered.
#[test]
fn a_verdict_with_no_findings_owes_no_record() {
    let r = bare("nofindings");
    put(
        &r,
        V,
        r#"{"verdict": "PASS", "engine_key": "K", "findings": []}"#,
    );
    assert!(unverified_findings(&r, "settlement-review--m", &[]).is_empty());
    assert_eq!(answers_hint(&r, "settlement-review--m"), "");
}

#[test]
fn a_review_is_recorded_only_at_its_engine_key() {
    let r = bare("recorded");
    let rec = |maps: &str, key: &str| run_in(&r, &["recorded", "--maps", maps, "--key", key]).code;
    assert_eq!(rec("settlement-review--m", "K"), 1);
    put(
        &r,
        V,
        &json!({"verdict": "PASS", "engine_key": "K"}).to_string(),
    );
    assert_eq!(rec("settlement-review--m", "K"), 0);
    assert_eq!(rec("settlement-review--m", "J"), 1);
    assert_eq!(rec("", "K"), 1);
    assert_eq!(rec("settlement-review--m", ""), 1);
    put(&r, V, r#"{"verdict": "NOT-REVIEWABLE", "engine_key": "K"}"#);
    assert_eq!(rec("settlement-review--m", "K"), 1);
    put(&r, V, r#"{"verdict": "MAYBE"}"#);
    assert_eq!(rec("settlement-review--m", "K"), 1);
}

// A review at an older engine key still answers for its sheet while the sheet's drawing and notes hash as the review read them, for
// `recorded` and for `answered` (which the review tree's busy check and the push's review gate ask).
// Asserts REVIEW_OWED_ON_OCCASION.ships_on_verdict.
#[test]
fn a_verdict_at_an_older_key_is_carried_while_its_sheet_hashes_as_reviewed() {
    let r = bare("carried");
    put(&r, ".git/owed", SHEET);
    sheet(&r, "pool/legacy", "s", &["gate"]);
    let v = ".git/review-verdicts/building-review--s.json";
    let reviewed = content_key(&r, "s");
    let at = |verdict: &str, key: &str, content: &str| {
        put(
            &r,
            v,
            &json!({"verdict": verdict, "engine_key": key, "content_key": content}).to_string(),
        );
    };
    let rec = |key: &str| {
        run_in(
            &r,
            &["recorded", "--maps", "building-review--s", "--key", key],
        )
        .code
    };
    let answered = |key: &str| {
        run_in(
            &r,
            &["answered", "--unit", "building-review--s", "--key", key],
        )
        .code
    };
    let both = |key: &str| (rec(key), answered(key));
    // carried at K1: a PASS or a NEEDS-WORK, its sheet as reviewed
    at("PASS", "K0", &reviewed);
    assert_eq!(both("K1"), (0, 0));
    at("NEEDS-WORK", "K0", &reviewed);
    assert_eq!(both("K1"), (0, 0));
    // no judgment to carry
    at("NOT-REVIEWABLE", "K0", &reviewed);
    assert_eq!(both("K1"), (1, 1));
    // at its key
    at("PASS", "K1", "");
    assert_eq!(both("K1"), (0, 0));
    assert_eq!(answered(""), 1);
    // no content key recorded
    at("PASS", "K0", "");
    assert_eq!(both("K1"), (1, 1));
    // the sheet moved
    at("PASS", "K0", &reviewed);
    put(&r, "pool/legacy/compounds/s/s.notes.md", "notes moved\n");
    assert_eq!(both("K1"), (1, 1));
    assert_eq!(
        run_in(&r, &["answered", "--unit", "nope", "--key", "K1"]).code,
        1
    );
}

// Asserts REVIEW_ONE_UNIT_PER_DISPATCH.units_counted.
#[test]
fn a_dispatch_names_its_units_else_its_maps() {
    let r = bare("named");
    map(&r, "pool", "inashiro", &[]);
    map(&r, "pool", "m", &[]);
    let named = |prompt: &str, maps: &[&str]| {
        put(&r, ".git/p.md", prompt);
        let mut a = vec!["named", "--prompt-file"];
        let p = r.join(".git/p.md").to_string_lossy().into_owned();
        a.push(&p);
        a.extend_from_slice(maps);
        run_in(&r, &a).stdout
    };
    assert_eq!(named("UNIT: glyph-check--b-c\n.git/review-snapshot/size-audit--x-y/clone UNIT:settlement-review--a", &[]), "glyph-check--b-c\nsettlement-review--a\nsize-audit--x-y\n");
    assert_eq!(named("look at review-snapshot/m and inashiro", &[]), "m\n");
    assert_eq!(named("review INASHIRO and m-x, not mm", &[]), "inashiro\n");
    assert_eq!(named("aa and bb-c", &["--maps", "aa bb"]), "aa\n");
    let missing = run_in(&r, &["named", "--prompt-file", "/no/such/file"]);
    assert_eq!((missing.code, missing.stdout.as_str()), (1, ""));
}

// Asserts REVIEW_OWED_ON_OCCASION.ships_on_verdict.
#[test]
fn the_content_key_is_the_sheets_drawing_and_notes() {
    let r = bare("ck");
    put(&r, ".git/owed", SHEET);
    assert_eq!(content_key(&r, ""), "");
    assert_eq!(content_key(&r, "s"), "");
    sheet(&r, "pool/legacy", "s", &["gate"]);
    let first = content_key(&r, "s");
    assert_eq!(first.len(), 16);
    put(&r, "pool/legacy/compounds/s/s.notes.md", "notes\n");
    assert_ne!(content_key(&r, "s"), first);
    assert_eq!(
        run_in(&r, &["content-key", "--map", "building-review--s"])
            .stdout
            .len(),
        17
    );
    assert_eq!(run_in(&r, &["content-key", "--unit", "nope"]).stdout, "\n");
}

// Asserts REVIEW_ON_GREEN_GATE.state_named.
#[test]
fn the_paired_gate_is_green_running_or_red() {
    let r = bare("gate");
    tools(&r);
    assert_eq!(by_script(&r, &["gate-state"]).stdout, "red\n");
    put(&r, ".git/live", "9 make verify\n");
    assert_eq!(by_script(&r, &["gate-state"]).stdout, "running\n");
    put(&r, ".git/live", "9 make quick\n");
    assert_eq!(by_script(&r, &["gate-state"]).stdout, "red\n");
    put(&r, ".git/green", "");
    assert_eq!(by_script(&r, &["gate-state"]).stdout, "green\n");
}

// A probe that failed to run is its own state, never red: `finished-run-hooks.sh live` exiting 1 with nothing on stdout, for want of a
// guard binary, would otherwise read as a red gate and hide that the probe is dead. It is named, with its fix, and a verdict is not
// written beside it - neither recorded NOT-REVIEWABLE as on a red gate nor carried as on a running one.
// Asserts REVIEW_ON_GREEN_GATE.state_named.
#[test]
fn a_probe_that_failed_to_run_is_named_never_red() {
    let r = bare("probe");
    tools(&r);
    put(&r, ".git/probe-dead", "");
    let said = by_script(&r, &["gate-state"]);
    assert_eq!((said.code, said.stdout.as_str()), (0, "probe-failed\n"));
    assert!(
        said.stderr.contains("finished-run-hooks.sh live"),
        "{}",
        said.stderr
    );
    assert!(said.stderr.contains("KARO_GUARD_TARGET"), "{}", said.stderr);
    // a green stamp needs no probe: it stands whatever the probe does
    put(&r, ".git/green", "");
    assert_eq!(by_script(&r, &["gate-state"]).stdout, "green\n");
    std::fs::remove_file(r.join(".git/green")).unwrap();
    let said = by_script(
        &r,
        &[
            "verdict",
            "--map",
            "settlement-review--m",
            "--verdict",
            "PASS",
        ],
    );
    assert_eq!(said.code, 1, "{said:?}");
    assert!(said.stdout.is_empty(), "{said:?}");
    assert!(said.stderr.contains("unknown, not red"), "{}", said.stderr);
    assert!(
        said.stderr.contains("finished-run-hooks.sh live"),
        "{}",
        said.stderr
    );
    assert!(!r
        .join(".git/review-verdicts/settlement-review--m.json")
        .exists());
}

// `check` as the command line runs it, the generation cache's answer stood in for - current unless the map's folder holds `.stale` - so
// no test needs a published entry; the cache itself is asked where it is what a test tests
// (`the_cache_failing_or_the_figure_pattern_failing_fails_the_check`).
fn check_in(root: &Path, a: &[&str]) -> Reply {
    let mut all: Vec<String> = a.iter().map(|s| (*s).to_owned()).collect();
    all.extend(["--clone".to_owned(), root.to_string_lossy().into_owned()]);
    let p = parse_with(&all, &specs(), 1).unwrap();
    check_asking(
        root,
        &p,
        &mut |map| Ok(json!(!root.join(map).join(".stale").exists())),
        &stub(root),
    )
}

// A pool map `m` whose folder holds every render but its manifest, and the prompt file `.git/p.md`.
fn checked(name: &str) -> (karo_os::tempdir::Held<std::path::PathBuf>, String) {
    let r = bare(name);
    put(&r, ".git/owed", HAMLET);
    map(&r, "pool", "m", &["well"]);
    for ext in [".svg", ".png", ".html"] {
        put(&r, &format!("pool/hamlets/m/m{ext}"), "x");
    }
    let p = r.join(".git/p.md").to_string_lossy().into_owned();
    (r, p)
}

// Asserts REVIEW_ON_GREEN_GATE.findings_answered.
// Asserts REVIEW_ON_GREEN_GATE.map_current.
// Asserts REVIEW_ON_GREEN_GATE.figures_recorded.
#[test]
fn a_check_names_every_unmet_prerequisite() {
    let (r, p) = checked("check");
    put(&r, V, &json!({"verdict": "NEEDS-WORK", "engine_key": "abcdef0123456789", "strict": true, "findings": [{"id": "F1"}, {"id": "F2"}, {"id": "F3"}]}).to_string());
    put(&r, "specs/open/features/900-x/measurements.json", &json!({
        "t89-a": {"value": 42.5, "verifies": "F1", "subject": "settlement-review--m", "quantity": "q", "source": "s", "answers": "abcdef0123456789"},
        "t89-weak": {"value": 1, "verifies": "F3", "subject": "settlement-review--m", "quantity": "q", "source": "s", "answers": "short"},
        "t89-b": {"value": "1,234 px"},
        "not-an-entry": 5
    }).to_string());
    put(&r, "specs/open/features/901-y/measurements.json", "[1]");
    put(
        &r,
        ".git/review-dispositions/settlement-review--m.json",
        r#"{"accepted": [{"finding": "F2", "round": "abcdef012345", "reason": "left on purpose"}]}"#,
    );
    put(&r, ".git/p.md", "UNIT: settlement-review--m\n\nThe belt is 42.5 px wide (m:t89-a) and 1,234 px long.\n\nIt took 17 s, observed 2026-11-11, method: a stopwatch.\n\nIt costs 9 s `and 3 s named`.\n");
    let check = |extra: &[&str]| {
        let mut a = vec!["check", "--prompt-file", &p];
        a.extend_from_slice(extra);
        check_in(&r, &a)
    };
    let said = check(&["--maps", "settlement-review--m"]);
    assert_eq!(said.code, 1);
    assert_eq!(
        said.stdout,
        "FR-003 settlement-review--m: finding(s) F3 from its last review have no record verifying them - add a measurements.json entry with \
         \"verifies\", \"subject\": \"settlement-review--m\" and \"answers\": \"abcdef012345\", or `make review-accept MAP=settlement-review--m FINDING=<id> REASON=\"...\"` for one deliberately left\n\
         FR-004 this is a review of FIXES, and the gate is not green for this engine key - run `make done` first\n\
         FR-006 figure(s) quoted with no record behind them: 1,234 px; 9 s - cite the `m:` key or record it\n"
    );
    // the map stale, a snapshot named, a missing render, a snapshot of an older map, no generator
    put(&r, "pool/hamlets/m/.stale", "");
    put(&r, ".git/p.md", "x");
    let stale = check(&["--maps", "m", "--gate-green", "yes"]);
    assert!(
        stale.stdout.contains(
            "FR-005 m: the generation cache does not serve it as it stands - the map on disk is not what the engine draws now - `make map MAP=pool/hamlets/m`"
        ),
        "{}",
        stale.stdout
    );
    std::fs::remove_file(r.join("pool/hamlets/m/.stale")).unwrap();
}

// A snapshot the dispatch names must be whole and of the pool's map.
// Asserts REVIEW_ON_GREEN_GATE.map_current.
#[test]
fn a_named_snapshot_must_be_whole_and_of_the_pools_map() {
    let (r, p) = checked("snapshot");
    let check = |extra: &[&str]| {
        let mut a = vec!["check", "--prompt-file", &p];
        a.extend_from_slice(extra);
        check_in(&r, &a)
    };
    put(&r, ".git/p.md", "review .git/review-snapshot/m");
    assert!(check(&["--maps", "m"])
        .stdout
        .contains("the review snapshot the dispatch names lacks .json .svg .png .html"));
    for ext in [".json", ".svg", ".png", ".html"] {
        put(&r, &format!(".git/review-snapshot/m/clone/m{ext}"), "old");
    }
    assert!(check(&["--maps", "m"])
        .stdout
        .contains("is of an older map than the pool's"));
}

// A map whose folder lacks a render, or that no live map bears, is refused; a whole one passes.
// Asserts REVIEW_ON_GREEN_GATE.map_current.
#[test]
fn a_map_missing_a_render_or_no_live_map_is_refused_and_a_whole_one_passes() {
    let (r, p) = checked("whole");
    let check = |extra: &[&str]| {
        let mut a = vec!["check", "--prompt-file", &p];
        a.extend_from_slice(extra);
        check_in(&r, &a)
    };
    put(&r, ".git/p.md", "x");
    std::fs::remove_file(r.join("pool/hamlets/m/m.png")).unwrap();
    assert!(check(&["--maps", "m"])
        .stdout
        .contains("its pool folder lacks .png"));
    assert!(check(&["--maps", "nosuch"])
        .stdout
        .contains("nosuch: no live pool map by that name"));
    put(&r, "pool/hamlets/m/m.png", "x");
    let clean = check(&["--maps", "m"]);
    assert_eq!((clean.code, clean.stdout.as_str()), (0, ""));
    // a unit's slug no owed unit bears is no map name: it is refused as a unit not owed now, with how to see the owed ones, and never as
    // "no live pool map by that name", which would say nothing of a compound whose legend is missing until it is redrawn
    let gone = check(&["--maps", "size-audit--side-gate"]).stdout;
    assert!(gone.contains("size-audit--side-gate: no review unit of that name is owed now"));
    assert!(gone.contains("karo-gate.sh reviews owed --root <clone> --units"));
    assert!(!gone.contains("no live pool map"));
}

// A building sheet has no manifest to miss; a unit names the map it is reviewed on.
// Asserts REVIEW_ON_GREEN_GATE.map_current.
#[test]
fn a_sheet_is_checked_against_the_snapshot_its_unit_names() {
    let (r, p) = checked("sheet");
    put(&r, ".git/owed", SHEET);
    sheet(&r, "pool", "s", &["gate"]);
    for ext in [".png", ".html"] {
        put(&r, &format!("pool/compounds/s/s{ext}"), "x");
    }
    put(&r, ".git/p.md", "x .git/review-snapshot/building-review--s");
    assert!(check_in(
        &r,
        &["check", "--prompt-file", &p, "--maps", "building-review--s"]
    )
    .stdout
    .contains("FR-005 s: the review snapshot the dispatch names lacks .svg .png .html"));
}

// The generation cache that cannot answer, and the figure pattern's failing, fail the check; through the command line the cache is asked
// in process, and a fixture with no cache serves nothing.
#[test]
fn the_cache_failing_or_the_figure_pattern_failing_fails_the_check() {
    let (r, p) = checked("broken");
    tools(&r);
    put(&r, ".git/p.md", "x");
    let mut all: Vec<String> = ["check", "--prompt-file", &p, "--maps", "m", "--clone"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    all.push(r.to_string_lossy().into_owned());
    let parsed = parse_with(&all, &specs(), 1).unwrap();
    let broken = check_asking(
        &r,
        &parsed,
        &mut |_| Err("the cache: broken".to_owned()),
        &stub(&r),
    );
    assert_eq!(
        (broken.code, broken.stdout.as_str(), broken.stderr.as_str()),
        (1, "", "the cache: broken")
    );
    let check = |extra: &[&str]| {
        let mut a = vec!["check", "--prompt-file", &p];
        a.extend_from_slice(extra);
        by_script(&r, &a)
    };
    assert!(check(&["--maps", "m"])
        .stdout
        .contains("FR-005 m: the generation cache does not serve it"));
    put(&r, ".git/no-pattern", "");
    assert_eq!(check(&["--maps", ""]).code, 1);
    assert_eq!(check(&["--maps", ""]).stdout, "");
}

#[test]
fn the_command_line_reads_as_argparse_did() {
    assert_eq!(
        cli(&["nope".to_owned(), "--clone".to_owned(), ".".to_owned()]).code,
        2
    );
    assert_eq!(cli(&["named".to_owned()]).code, 2);
    assert_eq!(cli(&[]).code, 2);
    assert_eq!(
        cli(&[
            "check".to_owned(),
            "--clone".to_owned(),
            ".".to_owned(),
            "--gate-green".to_owned(),
            "maybe".to_owned()
        ])
        .code,
        2
    );
    assert_eq!(
        cli(&[
            "check".to_owned(),
            "--clone".to_owned(),
            ".".to_owned(),
            "--prompt-file".to_owned(),
            "/no/such".to_owned()
        ])
        .code,
        1
    );
    assert_eq!(
        cli(&[
            "check".to_owned(),
            "--clone".to_owned(),
            ".".to_owned(),
            "extra".to_owned()
        ])
        .code,
        2
    );
}

#[test]
fn the_figure_pattern_is_the_spec_lints() {
    let r = bare("pattern");
    tools(&r);
    let re = figure_pattern(&r).unwrap();
    assert!(re.is_match("12 px").unwrap() && !re.is_match("12 pxs").unwrap());
    let none = super::super::tests::dir("nopattern");
    assert!(figure_pattern(&none).is_err());
    // written by `install`, never this process: a script it wrote itself can be "Text file busy" when run
    std::fs::create_dir_all(none.join("scripts/gates")).unwrap();
    karo_gate_core::write_executable(
        &none.join("scripts/gates/karo-gate.sh"),
        "#!/bin/sh\necho '('\n",
    );
    assert!(figure_pattern(&none).is_err());
}

// A one-shot label labels its own sentence or clause, not every figure of its paragraph, as in the spec lint: a figure in the next
// sentence is still unresolved; the label closing its clause in parentheses, with its semicolon, or capitalized, still labels it; a label
// quoted in backticks names one and labels nothing.
// Asserts REVIEW_ON_GREEN_GATE.figures_recorded.
#[test]
fn a_one_shot_label_labels_its_own_clause_not_the_paragraph() {
    let none = bare("oneshot");
    let figure = (stub(&none).figure)().unwrap();
    let said = |prompt: &str| unresolved_figures(prompt, &[], &figure);
    assert_eq!(
        said("It took 17 s, observed 2026-11-11, method: a stopwatch. The gate then ran 40 s."),
        vec!["40 s"]
    );
    assert_eq!(
        said("- the build took 12 s (observed 2026-11-11; method: a stopwatch)\n- the gate 9 s"),
        vec!["9 s"]
    );
    assert!(said("It took 17 s, Observed 2026-11-11, Method: a stopwatch.").is_empty());
    assert_eq!(
        said("It took 17 s, `observed 2026-11-11, method: a stopwatch`."),
        vec!["17 s"]
    );
    // the bare word says nothing of how the figure was measured
    assert_eq!(
        said("Observed 2026-11-11, the new method took 5 s."),
        vec!["5 s"]
    );
}

// Catches a project with no scripts of its own whose gate reads as dead or red, and whose quoted figures are not judged.
// Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
#[test]
fn a_project_with_no_scripts_is_answered_by_the_running_build() {
    let r = bare("kept");
    tools(&r);
    karo_os::testkit::tools_elsewhere(&r, &r.join("kept"));
    assert!(figure_pattern(&r).is_ok());
    assert_eq!(gate_state(&r), "red");
    put(&r, ".git/live", "9 make verify\n");
    assert_eq!(gate_state(&r), "running");
    put(&r, ".git/green", "");
    assert_eq!(gate_state(&r), "green");
}
