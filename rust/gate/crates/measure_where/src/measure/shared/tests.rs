// The names shared with the reports above: a time as text, a tick read from a task list's history, the `SINCE=last` marker, the samples'
// files, and the category a run, an agent or a turn is booked to.

use karo_gate_core::ci::fixtures::task_files;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{git_at, put};

use super::super::events::ts;
use super::super::where_time::columns::{Run, Split};
use super::{asked, cats, dir_name, iso_of, repos, samples, since_of, split_own, ticked, Key};

fn key(feature: &str, task: &str) -> Key {
    (feature.to_owned(), task.to_owned())
}

#[test]
fn a_time_is_hours_back_or_as_written() {
    let now = ts("2026-11-25T12:00:00Z").unwrap();
    assert_eq!(iso_of(now), "2026-11-25T12:00:00Z");
    assert_eq!(since_of("3h", now).unwrap(), "2026-11-25T09:00:00Z");
    assert_eq!(since_of("2026-11-25", now).unwrap(), "2026-11-25");
    assert!(since_of("xh", now).is_err());
}

#[test]
fn a_task_of_another_feature_and_a_tree_are_named_by_their_parts() {
    assert_eq!(split_own("464:T48"), Some(("464", "T48")));
    assert_eq!(split_own("T48"), None);
    assert_eq!(split_own("a:T48"), None);
    assert_eq!(split_own("standalone:S2"), Some(("standalone", "S2")));
    assert_eq!(dir_name("/karo/.worktrees/b1/"), "b1");
    assert!(repos(Path::new("/nowhere/at/all")).is_empty());
}

#[test]
fn the_marker_is_read_by_its_greatest_end() {
    let d = crate::checks::scratch("shared-asked");
    let marker = d.join("karo-events/task-time-asked.log");
    assert_eq!(asked::last(&marker), None);
    asked::mark(&marker, "2026-11-25T12:00:00Z", "x").unwrap();
    asked::mark(&marker, "2026-11-25T11:00:00Z", "y").unwrap();
    assert_eq!(asked::last(&marker).unwrap(), "2026-11-25T12:00:00Z");
    karo_gate_core::ci::fixtures::held(&d, &[]);
    assert!(asked::marker(&d).ends_with(".git/karo-events/task-time-asked.log"));
}

#[test]
fn the_samples_files_are_listed_oldest_first() {
    let d = crate::checks::scratch("shared-samples");
    for name in ["mem-samples.1.jsonl", "mem-samples.3.jsonl", "sampler.log"] {
        put(&d, name, "");
    }
    let names: Vec<PathBuf> = samples::files(&d);
    assert_eq!(
        names,
        ["mem-samples.3.jsonl", "mem-samples.1.jsonl", samples::FILE].map(|n| d.join(n))
    );
}

// A box that leaves the open list with its done line anywhere in the window is a tick; one still open (its line restated), a withdrawal
// and an archive move are none. `develop` and HEAD are both read, each task at its earliest tick.
#[test]
fn a_tick_is_a_box_that_left_the_open_list_with_its_done_line() {
    let d = crate::checks::scratch("shared-ticks");
    let commit = |at: &str, open: &str, done: &str| {
        task_files(&d.join("specs/open/features/451-x"), open);
        put(&d, "specs/open/features/451-x/tasks-done.md", done);
        git_at(&d, at, &["add", "-A"]);
        git_at(&d, at, &["commit", "-q", "-m", "x"]);
    };
    karo_gate_core::ci::fixtures::held(&d, &["-b", "main"]);
    let first = "- [ ] T1 one\n- [ ] T2 two\n- [ ] T3 three\n";
    commit("2026-11-25T10:00:00Z", first, "- [x] T0 zero\n");
    git_at(&d, "2026-11-25T10:00:00Z", &["branch", "develop"]);
    commit(
        "2026-11-25T10:05:00Z",
        "- [ ] T2 two, restated\n",
        "- [x] T1 one\n- [x] T3 three Withdrawn 2026-11-25: a duplicate\n",
    );
    let at = |t: &str| ts(t).unwrap();
    let window = (at("2026-11-25T10:01:00Z"), at("2026-11-25T11:00:00Z"));
    let one = (at("2026-11-25T10:05:00Z"), key("451-x", "T1"));
    assert_eq!(ticked::ticks(&d, window, "").unwrap(), [one.clone()]);
    assert!(ticked::ticks(&d, window, "452").unwrap().is_empty());
    assert!(ticked::on_develop(&d, window).unwrap().is_empty());
    git_at(&d, "2026-11-25T10:06:00Z", &["branch", "-f", "develop"]);
    assert_eq!(ticked::on_develop(&d, window).unwrap(), [one.clone()]);
    assert_eq!(ticked::ticks(&d, window, "451-x").unwrap(), [one]);
}

// The landings of `make land` with the ticks beside them: a tick of a landed task moves it to the tick's time, one before the window
// takes it out, and a tick with no landing is one.
#[test]
fn a_tick_and_a_landing_of_one_task_are_one() {
    let landed = vec![(50.0, key("a", "T1")), (60.0, key("a", "T2"))];
    let ticks = [
        (5.0, key("a", "T1")),
        (40.0, key("a", "T2")),
        (45.0, key("a", "T3")),
    ];
    let got = ticked::with(landed, &ticks, 10.0);
    assert_eq!(got, [(40.0, key("a", "T2")), (45.0, key("a", "T3"))]);
}

#[test]
fn an_agent_and_a_turn_have_one_category_each() {
    for (kind, cat) in [
        ("claims-triage", Some("claims round: agents")),
        ("modal-triage", Some(cats::RECORD)),
        (
            "escalation-check",
            Some("the GM's filter: agents (escalation-check)"),
        ),
        ("research-pass", Some(cats::PAGES)),
        (
            "work-budget",
            Some("other review agents (work-budget, message-check)"),
        ),
        ("impl-drift", Some("claims round: agents")),
        ("quote-check", Some(cats::RECORD)),
        (
            "settlement-review",
            Some("map and building reviews: agents"),
        ),
        ("spec-fidelity", Some("plan review: agents")),
        ("round-arbiter", Some("arbiter: agents")),
        ("builder", None),
    ] {
        assert_eq!(cats::review_cat(kind), cat, "{kind}");
    }
    for (tool, what) in [
        ("Read", "reading code"),
        ("Edit", "writing code"),
        ("Bash", "running a command (the model's turn)"),
        ("Agent", "dispatching an agent"),
        ("", "writing its reply"),
        ("WebFetch", "other tools (WebFetch)"),
    ] {
        assert_eq!(
            cats::tool_cat("builders", tool),
            format!("builders: {what}")
        );
    }
    assert_eq!(cats::phase_cat("docs"), "record builds and docs");
    assert_eq!(cats::phase_cat("review"), cats::PAGES);
    assert_eq!(cats::phase_cat("tests"), "tests");
    assert!(cats::is_wait(super::program::PAGE_WAIT));
    assert!(!cats::is_wait("tests"));
}

// A run whose log line named no target.
fn run_of(id: &str) -> Run {
    Run {
        id: id.into(),
        t0: 0.0,
        t1: 1.0,
        sid: "".into(),
        by: "".into(),
        bg_id: "".into(),
        makes: Vec::new(),
        bucket: "other",
        task: "".into(),
        bg: false,
        open: false,
        split: Split::default(),
        failed: false,
        tree: "".into(),
    }
}

#[test]
fn a_run_is_booked_by_the_targets_it_ran() {
    for (command, cat, label) in [
        ("make format && make land", "landing", "make land"),
        (
            "make builder-checks CRATE=x",
            "tests",
            "make builder-checks",
        ),
        ("make hamlet", cats::MAPS, "make hamlet"),
        ("make decide", "plan review: commands", "make decide"),
        (
            "make claims-owed",
            "claims round: commands",
            "make claims-owed",
        ),
        ("make arbiter-ask", "arbiter: commands", "make arbiter-ask"),
        (
            "make record-owed",
            "record and pop-up checks: commands",
            "make record-owed",
        ),
        ("make builder-tree", cats::POOL, "make builder-tree"),
        ("make carry", cats::CARRY, "make carry"),
        (
            "make no-such-goal",
            cats::BOOKED_ELSEWHERE,
            "make no-such-goal",
        ),
    ] {
        let commands = HashMap::from([("r".into(), command.into())]);
        let got = cats::run_cat(&run_of("r"), &commands);
        assert_eq!(got, (cat.to_owned(), label.to_owned()), "{command}");
    }
    let unread = cats::run_cat(&run_of("r"), &HashMap::new());
    assert_eq!(unread.0, cats::UNREAD);
}

// A task that is a file of its own ticks as its file moves to `closed/`, and a standalone task as its file moves to the closed folder.
#[test]
fn a_task_s_own_file_ticks_as_it_moves_to_closed() {
    let d = crate::checks::scratch("shared-ticks-file");
    let text = "---\nid: F451.T4\ntitle: four\ntype: Lane\n---\n\nWhy.\n";
    let commit = |at: &str| {
        git_at(&d, at, &["add", "-A"]);
        git_at(&d, at, &["commit", "-q", "-m", "x"]);
    };
    git_at(&d, "2026-11-25T10:00:00Z", &["init", "-q", "-b", "main"]);
    put(&d, "specs/open/features/451-x/tasks/F451.T4.md", text);
    let alone = ["open", "closed"].map(|f| format!("specs/{f}/standalone-tasks/S2.md"));
    let two = "---\nid: S2\ntitle: two\ntype: Lane\n---\n\nWhy.\n";
    put(&d, &alone[0], two);
    commit("2026-11-25T10:00:00Z");
    std::fs::remove_file(d.join("specs/open/features/451-x/tasks/F451.T4.md")).unwrap();
    put(
        &d,
        "specs/open/features/451-x/tasks/closed/F451.T4.md",
        text,
    );
    std::fs::remove_file(d.join(&alone[0])).unwrap();
    put(&d, &alone[1], two);
    commit("2026-11-25T10:05:00Z");
    let at = |t: &str| ts(t).unwrap();
    let window = (at("2026-11-25T10:00:00Z"), at("2026-11-25T11:00:00Z"));
    let tick = |f: &str, t: &str| (at("2026-11-25T10:05:00Z"), key(f, t));
    let (one, own) = (tick("451-x", "T4"), tick("standalone-tasks", "S2"));
    let all = ticked::ticks(&d, window, "").unwrap();
    let both = all.contains(&one) && all.contains(&own);
    assert!(both && all.len() == 2, "{all:?}");
    assert_eq!(ticked::ticks(&d, window, "standalone").unwrap(), [own]);
}
