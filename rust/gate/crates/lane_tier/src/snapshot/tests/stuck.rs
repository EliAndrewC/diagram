// A bisection stuck on a change it cannot eject (one ejected already, or a tier's revert, with no open repair to wait for): every
// later bisection would end on it again, so `develop` would be held while the real reds later on `staging` are never named. The
// first such end names each red's own source (a line naming a file and its line, the chain's commit that last touched it), asks the
// round arbiter once and marks its owed line `stuck`. A later snapshot whose chain still holds the change is run whole, never
// bisected again nor asked again, and moves `develop` once it is green: what is tested is a snapshot that runs through the fix, and
// the change is never blamed or ejected again.

use std::fmt::Write as _;

use super::pin::ASK;
use super::*;

// A world whose base holds the ask's Makefile and the two features' spec directories.
fn world(tag: &str) -> World {
    let w = World::new(tag);
    commit(&w.root, "Makefile", ASK);
    commit(&w.root, "specs/open/features/475-x/spec.md", "spec\n");
    commit(&w.root, "specs/open/features/468-y/spec.md", "spec\n");
    for r in [STAGING, DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, "HEAD"]);
    }
    w
}

// `file` handed in as `feature task`: the commit on `staging` and its pool log's `done` line.
fn hand_in_as(w: &World, feature: &str, task: &str, file: &str) -> String {
    let sha = w.hand_in(file);
    let line = serde_json::json!({"event": "done", "handed_in": true, "detail": format!("{feature} {task}"), "commit": sha,
        "utc": karo_gate_core::record::repo::utc_now()});
    let log = w.common.join(karo_text::names::POOL_LOG);
    let mut text = std::fs::read_to_string(&log).unwrap_or_default();
    text.push_str(&line.to_string());
    text.push('\n');
    std::fs::write(&log, text).unwrap();
    sha
}

// The check `hooks-test`: red on T02's own file until its fix lands (T02 alone red, the whole tip not), and red on the
// pipe-race line of `tests/hooks/race.sh` until `race-fix.txt` lands, the line naming its file.
fn run(tree: &Path, target: &str, attempt: &Path) -> i32 {
    let has = |f: &str| tree.join(f).exists();
    let mut text = std::fs::read_to_string(attempt).unwrap_or_default();
    let _ = writeln!(text, "ran {target}");
    let code = match target {
        "hooks-test" if has("t02.txt") && !has("t02-fix.txt") => {
            text.push_str("HOOK TESTS FAILED: make-only-hooks.sh\n");
            2
        }
        "hooks-test" if has("tests/hooks/race.sh") && !has("race-fix.txt") => {
            text.push_str("pipe-race: tests/hooks/race.sh:3: x | grep -q y\n");
            2
        }
        _ => 0,
    };
    std::fs::write(attempt, text).unwrap();
    code
}

fn one(w: &World) -> bool {
    let checks = checks();
    let clock = || 100.0;
    let t = |c: &str| brought(&w.common, c);
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &run,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &|_: &Path| {},
        env: &|_: &str| None,
        second: None,
    };
    step(&tier, &mut None).unwrap()
}

fn asked(w: &World) -> Vec<String> {
    std::fs::read_to_string(w.common.join("asked"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

// Asserts LANE_CARRIED_PAST_A_STICK.stuck_run_whole.
#[test]
fn a_bisection_stuck_on_a_change_it_cannot_eject_names_each_red_s_source_asks_once_and_bisects_no_more(
) {
    let w = world("check-stuck");
    let before = w.tip(DEVELOP);
    let t02 = hand_in_as(&w, "475", "T02", "t02.txt");
    // T02 ejected before, its revert never made: it stands in the chain and cannot be ejected again
    crate::log::append(
        &w.common,
        &karo_gate_core::record::repo::utc_now(),
        "eject",
        &serde_json::json!({"batch": "check-0", "change": t02, "why": "revert"}),
    )
    .unwrap();
    let _fix = hand_in_as(&w, "468", "r141", "t02-fix.txt");
    let race = hand_in_as(&w, "468", "T74", "tests/hooks/race.sh");
    assert!(one(&w));
    // the bisection ends on T02 (its prefix alone red), which it cannot eject: nothing ejected, develop held
    assert_eq!(of(&w, "eject").len(), 1);
    assert_eq!(w.tip(DEVELOP), before);
    let owed: Vec<String> = of(&w, "owed")
        .iter()
        .filter(|l| l["unnamed"].is_null())
        .map(|l| l["line"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(owed.len(), 1, "{owed:?}");
    // the red's own source named: the file its line names and the chain's commit that last touched it, with its hand-in
    let source = format!("tests/hooks/race.sh:3 ({} 468 T74)", &race[..10]);
    assert!(owed[0].contains("which it cannot eject"), "{}", owed[0]);
    assert!(owed[0].contains(&source), "{}", owed[0]);
    assert!(owed[0].contains("ask:tier-475-T02-stuck"), "{}", owed[0]);
    // the round arbiter asked once, under T02's feature, with the snapshot's output
    let words = asked(&w);
    assert_eq!(words.len(), 1, "{words:?}");
    assert!(
        words[0].starts_with("SUBJECT=tier-475-T02-stuck FILES=")
            && words[0].ends_with("check-1.log spec=475-x dir=specs/open/features/475-x"),
        "{}",
        words[0]
    );
    let stuck: Vec<Value> = of(&w, "owed")
        .into_iter()
        .filter(|l| !l["stuck"].is_null())
        .collect();
    assert_eq!(stuck.len(), 1);
    assert_eq!(stuck[0]["stuck"], t02.as_str());
    assert_eq!(stuck[0]["trigger"], "ask:tier-475-T02-stuck");
    // a later hand-in: the snapshot run whole, red, not bisected and not asked again - its source named again, no second mark
    hand_in_as(&w, "468", "T80", "b.txt");
    assert!(one(&w));
    assert!(prefix_runs(&w, "check-2").is_empty());
    assert_eq!(asked(&w).len(), 1);
    let again: Vec<String> = of(&w, "owed")
        .iter()
        .filter(|l| l["id"] == "check-2")
        .map(|l| l["line"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(again.len(), 1, "{again:?}");
    assert!(
        again[0].contains("not bisected") && again[0].contains(&source),
        "{}",
        again[0]
    );
    assert_eq!(w.tip(DEVELOP), before);
    assert_eq!(
        of(&w, "owed")
            .iter()
            .filter(|l| !l["stuck"].is_null())
            .count(),
        1
    );
    // the snapshot that runs through the fix: green, develop moved over T02
    let fixed = hand_in_as(&w, "468", "T75", "race-fix.txt");
    assert!(one(&w));
    assert_eq!(w.tip(DEVELOP), fixed);
    assert_eq!(asked(&w).len(), 1);
}

// Asserts LANE_CARRIED_PAST_A_STICK.stuck_run_whole.
#[test]
fn a_source_no_change_of_the_chain_touched_is_said_so_never_develop_s_own_and_a_path_outside_the_tree_is_none(
) {
    let w = world("check-stuck-sources");
    let s = hand_in_as(&w, "468", "T74", "tests/hooks/race.sh");
    let d = git(&w.root, &["rev-parse", &format!("{s}^")]);
    let output = "pipe-race: tests/hooks/race.sh:3: x\n --> spec.rs:8:94\nMakefile:12: here\n/abs/f.rs:1: no\nnone:x\ntests/hooks/race.sh:9: twice\n";
    let named = super::super::red::stuck::sources(&w.root, output, &d, &s, &[]);
    assert_eq!(
        named,
        [
            format!("tests/hooks/race.sh:3 ({})", &s[..10]),
            "Makefile:12 (no change here touched it, and develop was not seen red in it)"
                .to_owned()
        ]
    );
}
