// The records' readers on scratch files.

use std::path::Path;

use super::super::tests::put;
use super::*;

#[test]
fn the_readers_take_what_the_python_took() {
    assert!(utc("nope").abs() < f64::EPSILON);
    assert!((utc("1970-01-01T00:00:10Z") - 10.0).abs() < f64::EPSILON);
    let r = crate::checks::scratch("ty-records");
    assert!(jsonl(&r.join("missing")).is_empty());
    put(&r, "a.jsonl", "{\"a\": 1}\n[2]\nnope\n");
    assert_eq!(jsonl(&r.join("a.jsonl")).len(), 1);
    assert!(ledger_rows(&r).unwrap().is_empty());
    put(&r, ".tooling/logs/review-ledger/2026-10.md", "no table\n");
    assert!(ledger_rows(&r).unwrap().is_empty());
    let mut t = Tools::new();
    tally_guards(&mut t, &r.join("nowhere"));
    std::fs::create_dir_all(r.join("logs/d.json")).unwrap();
    put(&r, "logs/e.json", "[1]");
    tally_guards(&mut t, &r.join("logs"));
    assert!(t.is_empty());
    put(
        &r,
        "logs/f.json",
        "{\"guard\": \"g\", \"utc\": \"1970-01-01T00:00:10Z\", \"event\": \"blocked\"}",
    );
    tally_guards(&mut t, &r.join("logs"));
    let g = &t[&("guard".to_owned(), "g".to_owned())];
    assert_eq!((g.uses.len(), g.hits, g.misses), (1, 1, 0));
}

#[test]
fn the_arbiter_counts_from_its_first_dispatch() {
    let mut t = Tools::new();
    let r = crate::checks::scratch("ty-arbiter");
    put(&r, "e.jsonl", "{\"t\": \"2026-01-10T00:00:00Z\", \"ev\": \"SubagentStart\", \"agent\": \"round-arbiter\"}\n");
    tally_events(&mut t, &[r.join("e.jsonl")], 0.0);
    put(&r, "specs/open/features/1-x/arbiter.jsonl", "{\"ruling\": \"process-fault\", \"utc\": \"2026-01-01T00:00:00Z\"}\n{\"ruling\": \"process-fault\", \"utc\": \"2026-01-10T00:00:00Z\"}\n");
    assert!(tally_arbiter(&mut t, &r));
    assert_eq!(
        t[&("review".to_owned(), "round-arbiter".to_owned())].hits,
        1
    );
    // one filed with the standalone tasks counts too
    put(
        &r,
        "specs/open/standalone-tasks/arbiter.jsonl",
        "{\"ruling\": \"process-fault\", \"utc\": \"2026-01-11T00:00:00Z\"}\n",
    );
    assert!(tally_arbiter(&mut t, &r));
    assert_eq!(
        t[&("review".to_owned(), "round-arbiter".to_owned())].hits,
        3
    );
}

// A line that marks no hook event (`events::ASIDE`) is passed over: a `Phase` span names the run's make target, and is no run of it.
#[test]
fn a_phase_or_a_bgend_line_is_no_run_of_its_target() {
    let mut t = Tools::new();
    let r = crate::checks::scratch("ty-aside");
    put(
        &r,
        "e.jsonl",
        "{\"t\": \"2026-01-10T00:00:00Z\", \"ev\": \"Phase\", \"make\": \"static\", \"step\": \"build\"}\n\
         {\"t\": \"2026-01-10T00:00:01Z\", \"ev\": \"BgEnd\", \"make\": \"static\", \"id\": \"x\"}\n",
    );
    tally_events(&mut t, &[r.join("e.jsonl")], 0.0);
    assert!(t.is_empty());
}

// Every tree is a worktree under `<checkout>/.worktrees/`, its `.git` a FILE, so no tree's own `.git` is the directory that holds the
// logs. The resolver's main checkout is read instead: its git directory, once, from any tree, a worktree never listed.
#[test]
fn a_layout_tree_reads_the_main_checkout_s_git_dir() {
    let d = crate::checks::scratch("ty-layout");
    let main = std::fs::canonicalize(d.path()).unwrap().join("diagram");
    let common = main.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let tree = |at: &Path, id: &str| {
        let gd = common.join("worktrees").join(id);
        std::fs::create_dir_all(&gd).unwrap();
        std::fs::create_dir_all(at).unwrap();
        std::fs::write(gd.join("commondir"), "../..\n").unwrap();
        std::fs::write(at.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
    };
    let coordinator = crate::layout_world::coordinator_of(&main);
    tree(&coordinator, "coordinator");
    tree(&main.join(".worktrees/b1"), "b1");
    let want = vec![common.clone()];
    assert_eq!(git_dirs(&coordinator), want);
    assert_eq!(git_dirs(&main.join(".worktrees/b1")), want);
    assert_eq!(git_dirs(&main), want);
    // a directory in no git tree is its own base, owning no git directory
    let lone = crate::checks::scratch("ty-dirs-lone");
    assert!(git_dirs(&lone).is_empty());
}

// Each record is read a line at a time and kept no longer: the reader hands each line's object on as it reads it. A `\r\n`, a line
// separator inside a line and bytes that are not UTF-8 are read as `splitlines` over the whole file would read them, and an error of
// the fold ends the read.
#[test]
fn each_object_hands_on_a_line_at_a_time() {
    let r = crate::checks::scratch("ty-each");
    let path = r.join("a.jsonl");
    std::fs::write(
        &path,
        b"{\"a\": 1}\r\n{\"b\": 2}\xe2\x80\xa8{\"c\": \"\xff\"}\nnope\n[3]\n{\"d\": 4}",
    )
    .unwrap();
    let mut keys = Vec::new();
    each_object(&path, |m| {
        keys.extend(m.keys().cloned());
        Ok(())
    })
    .unwrap();
    assert_eq!(keys, ["a", "b", "c", "d"]);
    let mut seen = 0;
    let stopped = each_object(&path, |_| {
        seen += 1;
        Err("stop".to_owned())
    });
    assert_eq!((stopped, seen), (Err("stop".to_owned()), 1));
    // a fold that keeps nothing (no capture, so Copy), its body run by this first read
    let skip = |_: Row| -> Result<(), Raised> { Ok(()) };
    assert!(each_object(&path, skip).is_ok());
    assert!(each_object(&r, skip).is_ok());
    // a file whose read fails, whoever runs the test (a mode-0 file is read by root): page 0 of a process's memory is unmapped
    let unreadable = Path::new("/proc/self/mem");
    assert!(each_object(unreadable, skip)
        .unwrap_err()
        .starts_with("OSError: "));
    assert!(jsonl(unreadable).is_empty());
}

// The usage logs and the event logs are tallied across their files: the earliest usage time is when the log began, and a make run's
// PreToolUse in one event log is settled by its PostToolUse in a later one.
#[test]
fn the_logs_are_tallied_across_their_files() {
    let r = crate::checks::scratch("ty-across");
    put(
        &r,
        "u1.jsonl",
        "{\"utc\": \"1970-01-01T00:00:30Z\", \"tool\": \"x\", \"outcome\": \"refused\"}\n",
    );
    put(
        &r,
        "u2.jsonl",
        "{\"utc\": \"1970-01-01T00:00:20Z\", \"tool\": \"x\", \"kind\": \"hook\"}\n",
    );
    let mut t = Tools::new();
    let began = tally_usage(
        &mut t,
        &[r.join("u1.jsonl"), r.join("missing"), r.join("u2.jsonl")],
    );
    assert!((began - 20.0).abs() < f64::EPSILON);
    assert_eq!(t[&("step".to_owned(), "x".to_owned())].hits, 1);
    assert_eq!(t[&("guard".to_owned(), "x".to_owned())].uses, [20.0]);
    put(
        &r,
        "e1.jsonl",
        "{\"t\": \"1970-01-01T00:00:10Z\", \"ev\": \"PreToolUse\", \"make\": \"lint\", \"id\": \"a\"}\n\
         {\"t\": \"1970-01-01T00:00:11Z\", \"ev\": \"PreToolUse\", \"make\": \"lint\", \"id\": \"b\"}\n",
    );
    put(
        &r,
        "e2.jsonl",
        "{\"t\": \"1970-01-01T00:00:12Z\", \"ev\": \"PostToolUse\", \"make\": \"lint\", \"id\": \"a\"}\n",
    );
    let mut t = Tools::new();
    tally_events(&mut t, &[r.join("e1.jsonl"), r.join("e2.jsonl")], 0.0);
    let lint = &t[&("target".to_owned(), "lint".to_owned())];
    // run a ended; run b has no end, its outcome an intervention
    assert_eq!((lint.uses.len(), lint.hits), (2, 1));
}

// The days that the host's nightly tidy packed are tallied beside today's, an entry in both read once.
#[test]
fn the_archived_days_firings_are_tallied_too() {
    let r = crate::checks::scratch("ty-archive");
    let row = "{\"guard\": \"g\", \"utc\": \"1970-01-01T00:00:10Z\", \"event\": \"blocked\"}";
    put(&r, "logs/f.json", row);
    crate::measure::guard_log::testkit::pack(
        &r.join("logs"),
        "1970-01-01",
        &[("f.json", row), ("a.json", row), ("b.json", "[1]")],
    );
    let mut t = Tools::new();
    tally_guards(&mut t, &r.join("logs"));
    let g = &t[&("guard".to_owned(), "g".to_owned())];
    assert_eq!((g.uses.len(), g.hits), (2, 2));
}
