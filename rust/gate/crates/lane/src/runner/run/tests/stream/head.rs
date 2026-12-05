//! THE LANE'S LINT HEAD START (feature 468 T73): once a batch red in lint has ended its attempt and its one fix-up is asked, the lane
//! runs `make lint-fix` over each red crate in its own tree, one crate a call, keeps what changed as one commit on the batch as
//! carried at its ref, names it on a `linted` line and in the `owed` line as the builder's first pick, and puts the tree back.

use super::super::super::fixup::head::CAP_KNOB;
use super::*;
use l7r_shared::builder_queue::repairs::linted;

/// The lint fix's stand-in: a line appended to the crate's tracked `a.txt`, red for the crate `lib`'s (`red`) while fixing it.
fn lint_fix(w: &World, red: bool) {
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let fails = if red { "; [ \"$(CRATE)\" != lib ]" } else { "" };
    let rule = format!("lint-fix:\n\t@printf 'linted\\n' >> $(CRATE)/a.txt{fails}\n");
    put(&w.clone, "Makefile", &format!("{makefile}{rule}"));
    git(&w.clone, &["commit", "-qam", "the lint fix's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
}

fn land_tree(w: &World) -> std::path::PathBuf {
    w.dir.path().join("repo-land")
}

#[test]
fn a_lint_red_owed_while_its_gate_ran_gets_the_lanes_lint_fix_as_a_head_start_once_the_gate_ends() {
    let w = streaming("lane-head-early", &phase("lint"));
    lint_fix(&w, false);
    let one = w.hand_in("461", "T01", "lib/a.txt", "a\n");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        w.events(),
        ["batch", "carry", "fixup", "owed", "run", "fixup", "linted", "owed"]
    );
    let lines = w.lane();
    let base = lines[2]["base"].as_str().unwrap().to_owned();
    let sha = lines[6]["commit"].as_str().unwrap().to_owned();
    assert_eq!(
        lines[6],
        json!({"utc": lines[6]["utc"], "event": "linted", "repair": "r1", "batch": "lane-1", "commit": sha, "base": base,
            "crates": ["lib"], "failed": [], "left": []})
    );
    // one commit on the batch as carried, at the head start's ref; the lane's tree put back at the base
    let kept = format!("{}lane-1", linted::KEPT);
    assert_eq!(git(&w.clone, &["rev-parse", &kept]), sha);
    assert_eq!(git(&w.clone, &["rev-parse", &format!("{sha}^")]), base);
    assert_eq!(
        git(&w.clone, &["show", &format!("{sha}:lib/a.txt")]),
        "a\nlinted"
    );
    let tree = land_tree(&w);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), base);
    assert_eq!(
        git(&tree, &["status", "--porcelain", "--untracked-files=no"]),
        ""
    );
    let attempt = lines[4]["attempt"].as_str().unwrap();
    let log = std::fs::read_to_string(format!("{attempt}.lint-fix")).unwrap();
    assert!(
        log.starts_with("== make lint-fix CRATE=lib: exit 0\n"),
        "{log}"
    );
    assert_eq!(
        lines[7]["line"],
        format!("lane: batch lane-1's fix-up (repair r1), its gate ended: the lane's clippy --fix and format of 1 crate(s) committed at {} ({kept}): its builder takes it first - git cherry-pick -n {sha} - and mends only what is still red", &sha[..10])
    );
    // the brief's reader offers it
    let got = linted::of(&w.common, &lines, "r1").unwrap();
    assert_eq!((got.commit, got.crates), (sha, vec!["lib".to_owned()]));
    // the batch's end deletes the ref
    let name = "refs/l7r/batch/lane-1";
    let fix = w.dir.path().join("fix-lane-1");
    let at = fix.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, name]);
    put(&fix, "fixed.txt", "fixed\n");
    git(&fix, &["add", "-A"]);
    git(&fix, &["commit", "-qm", "the fix-up"]);
    let fixed = git(&fix, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", name, &fixed]);
    assert_eq!(step(&l), Ok(true));
    assert!(w
        .lane()
        .iter()
        .any(|x| x["event"] == "landed" && x["landed"] == json!([one])));
    assert!(git(&w.clone, &["for-each-ref", linted::KEPT]).is_empty());
}

/// The lane's environment with the head start's cap at 2.
fn capped(key: &str) -> Option<String> {
    (key == CAP_KNOB).then(|| "2".to_owned())
}

#[test]
fn a_lint_red_at_the_attempts_end_names_the_head_start_on_its_owed_line_its_cap_and_a_failing_crate_kept(
) {
    // the landing writes its red lines and ends at once: the fix-up is asked at the attempt's end
    let quick = format!("{}; exit 1; fi\n", STREAM.split("; i=0;").next().unwrap());
    let w = world("lane-head-late");
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    put(
        &w.clone,
        "Makefile",
        &makefile.replacen("land:\n", &quick, 1),
    );
    git(&w.clone, &["commit", "-qam", "the quick landing"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    let reds = [
        phase_of("lib", "lint"),
        phase_of("z", "format"),
        phase_of("y", "lint"),
    ]
    .concat();
    std::fs::write(w.common.join("stream-red"), reds).unwrap();
    lint_fix(&w, true);
    w.hand_in("461", "T01", "lib/a.txt", "a\n");
    w.hand_in("461", "T02", "z/a.txt", "z\n");
    w.hand_in("461", "T03", "y/a.txt", "y\n");
    let l = Lane {
        env: &capped,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    let lines = w.lane();
    let at = lines.iter().position(|x| x["event"] == "linted").unwrap();
    let line = &lines[at];
    assert_eq!(line["crates"], json!(["lib", "z"]));
    assert_eq!(line["failed"], json!(["lib"]));
    assert_eq!(line["left"], json!(["y"]));
    let sha = line["commit"].as_str().unwrap();
    // a failing crate's edits are kept all the same: the next gate reads them like any other
    assert_eq!(
        git(&w.clone, &["show", &format!("{sha}:lib/a.txt")]),
        "a\nlinted"
    );
    assert_eq!(
        git(&w.clone, &["show", &format!("{sha}:z/a.txt")]),
        "z\nlinted"
    );
    assert_eq!(git(&w.clone, &["show", &format!("{sha}:y/a.txt")]), "y");
    let owed = lines.last().unwrap()["line"].as_str().unwrap().to_owned();
    assert!(
        owed.starts_with("lane: batch lane-1 red at attempt 1 only in what one pass fixes"),
        "{owed}"
    );
    assert!(owed.ends_with(&format!("; the lane's clippy --fix and format of 2 crate(s) committed at {} ({}lane-1, 1 crate(s) past its cap left whole): its builder takes it first - git cherry-pick -n {sha} - and mends only what is still red", &sha[..10], linted::KEPT)), "{owed}");
}

/// A crate of the tooling's (468 T93, `fixup::head::WHOLE`), its tracked file a change of the set holds.
const TOOL: &str = "rust/gate/crates/x";

/// 468 T93: a batch red only in a tooling crate's lint, which the lane's lint fix leaves clean, takes the head start as its fix-up's
/// commit at the batch's ref - no `owed` line, no builder - and the ref reads as the one commit the runner's next step takes.
#[test]
fn a_lint_red_the_head_start_fixes_whole_is_the_fix_up_s_commit_and_no_builder_is_owed() {
    let quick = format!("{}; exit 1; fi\n", STREAM.split("; i=0;").next().unwrap());
    let w = world("lane-head-whole");
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    put(
        &w.clone,
        "Makefile",
        &makefile.replacen("land:\n", &quick, 1),
    );
    git(&w.clone, &["commit", "-qam", "the quick landing"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    std::fs::write(w.common.join("stream-red"), phase_of(TOOL, "lint")).unwrap();
    lint_fix(&w, false);
    w.hand_in("461", "T01", &format!("{TOOL}/a.txt"), "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.events(), ["batch", "carry", "run", "fixup", "linted"]);
    let lines = w.lane();
    let base = lines[3]["base"].as_str().unwrap().to_owned();
    let sha = lines[4]["commit"].as_str().unwrap().to_owned();
    let name = "refs/l7r/batch/lane-1";
    assert_eq!(lines[4]["fixup"], name);
    assert_eq!(git(&w.clone, &["rev-parse", name]), sha);
    assert_eq!(git(&w.clone, &["rev-parse", &format!("{sha}^")]), base);
    assert_eq!(
        git(&w.clone, &["show", &format!("{sha}:{TOOL}/a.txt")]),
        "a\nlinted"
    );
    assert!(git(&w.clone, &["log", "-1", "--format=%B", &sha])
        .contains("taken whole as the fix-up (468 T93)"));
    assert!(fixup::holds(&w.common, &lines[3], "lane-1")
        .contains("ONE commit on the batch as carried: taken at the runner's next step"));
    assert!(l7r_shared::lane_wake::take_unread(&w.common).is_empty());
}

/// 468 T93: at the knob's `runner` a lint red owed while the gate ran, the head start clean, starts no builder at the gate's end.
/// Since 468 T227 the head start is made first at the early red, in a tree of its own: whole, it is held (no builder started then
/// either), and made again at the gate's end in the lane's tree and taken.
#[test]
fn at_lane_dispatch_runner_an_early_lint_red_the_head_start_fixes_whole_starts_no_builder() {
    let w = streaming("lane-head-whole-runner", &phase_of(TOOL, "lint"));
    lint_fix(&w, false);
    w.hand_in("461", "T01", &format!("{TOOL}/a.txt"), "a\n");
    l7r_shared::tiers::set(
        &w.clone,
        l7r_shared::tiers::LANE_DISPATCH,
        "runner",
        l7r_shared::tiers::By {
            why: "468 T93's test",
            who: "test",
            utc: "2026-12-03T12:00:00Z",
        },
    )
    .unwrap();
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    assert_eq!(seen(&w), "early");
    assert_eq!(
        w.events(),
        ["batch", "carry", "fixup", "linted", "owed", "run", "fixup", "linted"]
    );
    let lines = w.lane();
    assert_eq!(lines[3]["held"], true);
    assert_eq!(lines[4]["deferred"], true);
    assert!(!w.dir.path().join(fixup::head::SIDE).exists());
    let sha = lines[7]["commit"].as_str().unwrap();
    assert_eq!(git(&w.clone, &["rev-parse", "refs/l7r/batch/lane-1"]), sha);
    assert!(lines.iter().all(|x| x["move"] != "dispatch"));
}

/// 468 T93: the same red owed while the gate ran at the knob's `session` - whose early `owed` line woke the session, so a builder
/// may be at work - keeps the head start a head start.
#[test]
fn at_lane_dispatch_session_an_early_lint_red_keeps_the_head_start_a_head_start() {
    let w = streaming("lane-head-whole-session", &phase_of(TOOL, "lint"));
    lint_fix(&w, false);
    w.hand_in("461", "T01", &format!("{TOOL}/a.txt"), "a\n");
    let l = Lane {
        env: &fast,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        w.events(),
        ["batch", "carry", "fixup", "owed", "run", "fixup", "linted", "owed"]
    );
    let lines = w.lane();
    assert!(lines[6].get("fixup").is_none());
    assert_eq!(
        git(&w.clone, &["rev-parse", "refs/l7r/batch/lane-1"]),
        lines[6]["base"].as_str().unwrap()
    );
}

/// The format fix's stand-in: a trailing space on every line of the crate's tracked `a.txt`, a change of whitespace alone.
fn format_fix(w: &World) {
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let rule = "lint-fix:\n\t@sed -i 's/$$/ /' $(CRATE)/a.txt\n";
    put(&w.clone, "Makefile", &format!("{makefile}{rule}"));
    git(&w.clone, &["commit", "-qam", "the format fix's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
}

/// A world whose landing is red at once with `red`'s Phase line, the batch's one change at `lib/a.txt`, the lint fix `fix`'s.
fn quick_red(tag: &str, red: &str, fix: fn(&World)) -> World {
    let quick = format!("{}; exit 1; fi\n", STREAM.split("; i=0;").next().unwrap());
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    put(
        &w.clone,
        "Makefile",
        &makefile.replacen("land:\n", &quick, 1),
    );
    git(&w.clone, &["commit", "-qam", "the quick landing"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    std::fs::write(w.common.join("stream-red"), red).unwrap();
    fix(&w);
    w.hand_in("461", "T01", "lib/a.txt", "a\n");
    w
}

/// 468 T207: a batch red only on a format diff, in a crate outside the tooling, whose fix is whitespace alone, takes the lane's
/// commit as its fix-up - no builder, one mechanical fix-up commit at the batch's ref.
#[test]
fn a_format_red_outside_the_tooling_fixed_by_whitespace_alone_is_the_fix_up_s_commit_and_no_builder_is_owed(
) {
    let w = quick_red("lane-head-format", &phase_of("lib", "format"), format_fix);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.events(), ["batch", "carry", "run", "fixup", "linted"]);
    let lines = w.lane();
    let base = lines[3]["base"].as_str().unwrap().to_owned();
    let sha = lines[4]["commit"].as_str().unwrap().to_owned();
    let name = "refs/l7r/batch/lane-1";
    assert_eq!(lines[4]["fixup"], name);
    assert_eq!(git(&w.clone, &["rev-parse", name]), sha);
    assert_eq!(git(&w.clone, &["rev-parse", &format!("{sha}^")]), base);
    assert_eq!(git(&w.clone, &["show", &format!("{sha}:lib/a.txt")]), "a");
    assert!(git(&w.clone, &["log", "-1", "--format=%B", &sha]).contains(
        "taken whole as the fix-up (468 T207): a format red alone, its fix whitespace alone"
    ));
    assert!(l7r_shared::lane_wake::take_unread(&w.common).is_empty());
}

/// 468 T207: the same format red whose fix moves more than whitespace (a token a claim's fingerprint reads) outside the tooling stays
/// a head start, a builder owed.
#[test]
fn a_format_red_outside_the_tooling_whose_fix_moves_tokens_keeps_the_head_start_a_head_start() {
    let w = quick_red("lane-head-format-tokens", &phase_of("lib", "format"), |w| {
        lint_fix(w, false);
    });
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        w.events(),
        ["batch", "carry", "run", "fixup", "linted", "owed"]
    );
    let lines = w.lane();
    assert!(lines[4].get("fixup").is_none());
}

/// The landing's first pass's stand-in in the world's `scripts/gates` (468 T209): its four gates and `l7r-gate.sh` (the stale
/// coverage exemptions, the push's table) each exit 0, but the claims gate, which owes a claim where `claims` is false.
fn first_pass(w: &World, claims: bool) {
    use std::os::unix::fs::PermissionsExt;
    let owed = if claims {
        "exit 0"
    } else {
        "echo 'claims-gate: 1 claim owed (rust/lib/a.rs)'; exit 1"
    };
    let gates = [
        ("claims-gate.sh", owed),
        ("review-gate.sh", "exit 0"),
        ("plan-gate.sh", "exit 0"),
        ("entry-gate.sh", "exit 0"),
        ("l7r-gate.sh", "exit 0"),
    ];
    for (gate, body) in gates {
        let rel = format!("scripts/gates/{gate}");
        put(&w.clone, &rel, &format!("#!/bin/sh\n{body}\n"));
        let at = w.clone.join(&rel);
        std::fs::set_permissions(&at, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    git(&w.clone, &["add", "-A"]);
    git(&w.clone, &["commit", "-qm", "the first pass's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
}

/// 468 T209: a lint red outside the tooling whose fix moves tokens, the landing's first pass clear of the lane's commit (no claim
/// owed, no declaration), takes the commit as its fix-up - no builder.
#[test]
fn a_lint_red_outside_the_tooling_the_first_pass_clears_is_the_fix_up_s_commit_and_no_builder_is_owed(
) {
    let w = quick_red("lane-head-engine", &phase_of("lib", "lint"), |w| {
        first_pass(w, true);
        lint_fix(w, false);
    });
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.events(), ["batch", "carry", "run", "fixup", "linted"]);
    let lines = w.lane();
    let base = lines[3]["base"].as_str().unwrap().to_owned();
    let sha = lines[4]["commit"].as_str().unwrap().to_owned();
    let name = "refs/l7r/batch/lane-1";
    assert_eq!(lines[4]["fixup"], name);
    assert_eq!(git(&w.clone, &["rev-parse", name]), sha);
    assert_eq!(git(&w.clone, &["rev-parse", &format!("{sha}^")]), base);
    assert_eq!(
        git(&w.clone, &["show", &format!("{sha}:lib/a.txt")]),
        "a\nlinted"
    );
    assert!(git(&w.clone, &["log", "-1", "--format=%B", &sha]).contains(
        "taken whole as the fix-up (468 T209): the landing's first pass asks nothing of it"
    ));
    // the lane's tree put back at the base, nothing the pass did left tracked in it
    let tree = land_tree(&w);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), base);
    assert_eq!(
        git(&tree, &["status", "--porcelain", "--untracked-files=no"]),
        ""
    );
    assert!(l7r_shared::lane_wake::take_unread(&w.common).is_empty());
}

/// 468 T209: the same red whose commit the first pass refuses (a claim owed) stays a head start, a builder owed.
#[test]
fn a_lint_red_outside_the_tooling_the_first_pass_refuses_keeps_the_head_start_a_head_start() {
    let w = quick_red("lane-head-engine-owed", &phase_of("lib", "lint"), |w| {
        first_pass(w, false);
        lint_fix(w, false);
    });
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        w.events(),
        ["batch", "carry", "run", "fixup", "linted", "owed"]
    );
    let lines = w.lane();
    assert!(lines[4].get("fixup").is_none());
    assert_eq!(
        git(&w.clone, &["rev-parse", "refs/l7r/batch/lane-1"]),
        lines[4]["base"].as_str().unwrap()
    );
}
