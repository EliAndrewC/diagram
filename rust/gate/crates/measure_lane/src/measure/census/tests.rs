// The census over a fake `/proc`: each compiler's origin, tree, profile and slot; the `l7r-*` processes kept; the looks taken for the
// window and no longer; the command line; and the tables.

use std::path::Path;

use super::super::events::ts;
use super::{look, origin, report, run, sample, tree_profile, Env};

// A process in the fake `/proc`: its pid, `comm`, parent, arguments, RSS in KiB and whether it holds a build slot.
fn proc(root: &Path, (pid, comm, parent): (u32, &str, u32), args: &[&str], rss: u64, slot: bool) {
    let d = root.join(pid.to_string());
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("stat"), format!("{pid} ({comm}) S {parent} 1 1 0")).unwrap();
    let mut cmd = args.join("\0").into_bytes();
    cmd.push(0);
    std::fs::write(d.join("cmdline"), cmd).unwrap();
    std::fs::write(
        d.join("status"),
        format!("Name:\t{comm}\nVmRSS:\t  {rss} kB\n"),
    )
    .unwrap();
    let env = if slot {
        "A=1\0L7R_BUILD_SLOT_HELD=1\0"
    } else {
        "A=1\0"
    };
    std::fs::write(d.join("environ"), env).unwrap();
}

const OUT: &str = "/home/u/.cache/l7r-cargo-target/diagram-b3/tool/deps";

// A machine with a compiler of every origin, the `l7r-*` processes the census keeps and those it does not.
#[expect(
    clippy::too_many_lines,
    reason = "one fake machine, a block a process tree the census must name"
)]
fn machine(dir: &Path) -> Env {
    let p = dir.join("proc");
    let rustc = |pid, parent, slot| {
        proc(
            &p,
            (pid, "rustc", parent),
            &["rustc", "--crate-name", "c", "--out-dir", OUT],
            1000,
            slot,
        );
    };
    proc(&p, (10, "bash", 1), &["bash"], 10, false);
    proc(
        &p,
        (20, "l7r-rust", 10),
        &["l7r-rust", "prewarm"],
        10,
        false,
    );
    proc(&p, (21, "cargo", 20), &["cargo", "test"], 10, false);
    rustc(30, 21, true);
    proc(
        &p,
        (40, "bash", 1),
        &["bash", "scripts/hooks/l7r-guard.sh", "x"],
        10,
        false,
    );
    proc(
        &p,
        (41, "cargo", 40),
        &["cargo", "build", "--profile", "tool"],
        10,
        false,
    );
    rustc(42, 41, false);
    proc(
        &p,
        (50, "bash", 1),
        &["bash", "scripts/gates/l7r-gate.sh", "rust"],
        10,
        false,
    );
    proc(
        &p,
        (51, "cargo", 50),
        &["cargo", "build", "--profile", "tool"],
        10,
        false,
    );
    rustc(52, 51, false);
    proc(
        &p,
        (60, "cargo", 1),
        &["cargo", "build", "--profile", "tool"],
        10,
        false,
    );
    proc(
        &p,
        (61, "clippy-driver", 60),
        &["clippy-driver"],
        2000,
        false,
    );
    proc(
        &p,
        (70, "l7r-gate", 1),
        &["l7r-gate", "lane", "--work", "--tier", "check"],
        11_000,
        false,
    );
    rustc(71, 70, true);
    proc(
        &p,
        (72, "l7r-gate", 1),
        &["l7r-gate", "lane", "--work"],
        14_000,
        false,
    );
    rustc(73, 72, true);
    proc(
        &p,
        (80, "l7r-gate", 1),
        &["l7r-gate", "measure", "task-time"],
        700_000,
        false,
    );
    rustc(81, 80, false);
    proc(&p, (90, "rust-analyzer", 1), &["rust-analyzer"], 10, false);
    rustc(91, 90, false);
    proc(
        &p,
        (95, "rustc", 999),
        &["rustc", "--out-dir", "/tmp/elsewhere/deps"],
        10,
        false,
    );
    proc(
        &p,
        (100, "l7r-rust", 1),
        &["l7r-rust", "test", "--crate", "x"],
        10,
        false,
    );
    rustc(101, 100, true);
    proc(
        &p,
        (110, "l7r-guard.good", 1),
        &["l7r-guard.good", "PreToolUse"],
        300_000,
        false,
    );
    proc(
        &p,
        (120, "l7r-gate", 1),
        &["l7r-gate", "tick"],
        9_000,
        false,
    );
    // what a look passes over: a name that is no pid, a stat it cannot read
    std::fs::create_dir_all(p.join("self")).unwrap();
    std::fs::create_dir_all(p.join("130")).unwrap();
    std::fs::write(p.join("130/stat"), "garbled").unwrap();
    std::fs::write(dir.join("memory.stat"), "file 9\nanon 4096\n").unwrap();
    Env {
        proc: p,
        memory_stat: dir.join("memory.stat"),
    }
}

#[test]
fn each_compiler_is_named_by_the_first_ancestor_that_names_it() {
    let d = crate::checks::scratch("census");
    let env = machine(&d);
    let cases = [
        (30, "prewarm"),
        (42, "guard-rebuild"),
        (52, "tool-rebuild"),
        (61, "tool-rebuild:unknown-wrapper"),
        (71, "lane:tier"),
        (73, "lane:land"),
        (81, "gate:measure"),
        (91, "rust-analyzer"),
        (95, "other"),
        (101, "checks:test"),
        (10, "other"),
    ];
    for (pid, want) in cases {
        assert_eq!(origin(&env, pid), want, "{pid}");
    }
    // a line naming the guard's wrapper, above no tool-profile cargo
    proc(
        &env.proc,
        (140, "bash", 1),
        &["sh", "-c", "l7r-guard.sh"],
        1,
        false,
    );
    proc(&env.proc, (141, "rustc", 140), &["rustc"], 1, false);
    assert_eq!(origin(&env, 141), "guard-rebuild");
    // an area's own program, its `comm` cut at 15 characters (501 T45)
    for (pid, comm, verb, want) in [
        (150, "l7r-gate-lane", "lane", "lane:land"),
        (152, "l7r-gate-measur", "measure", "gate:measure"),
    ] {
        proc(&env.proc, (pid, comm, 1), &[comm, verb], 1, false);
        proc(&env.proc, (pid + 1, "rustc", pid), &["rustc"], 1, false);
        assert_eq!(origin(&env, pid + 1), want);
    }
    let words = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        tree_profile(&words(&["--out-dir", OUT])),
        ("diagram-b3".to_owned(), "tool".to_owned())
    );
    let deep = "/c/l7r-cargo-target/t/debug/build/x";
    assert_eq!(
        tree_profile(&words(&["--out-dir", deep])),
        ("t".to_owned(), "debug/build".to_owned())
    );
    assert_eq!(
        tree_profile(&words(&["--out-dir", "/x/l7r-cargo-target"])),
        ("?".to_owned(), String::new())
    );
    assert_eq!(
        tree_profile(&words(&["--out-dir"])),
        ("?".to_owned(), "?".to_owned())
    );
    assert_eq!(
        tree_profile(&words(&["--out-dir", "/a/b"])),
        ("?".to_owned(), "/a/b".to_owned())
    );
}

#[test]
fn a_look_writes_every_compiler_and_the_l7r_processes_it_keeps() {
    let d = crate::checks::scratch("census");
    let env = machine(&d);
    let v = look(&env, ts("2026-11-29T20:00:00Z").unwrap(), 2.0);
    assert_eq!(v["t"], "2026-11-29T20:00:00Z");
    assert_eq!(
        (v["anon"].as_u64(), v["every"].as_f64()),
        (Some(4096), Some(2.0))
    );
    let procs = v["procs"].as_array().unwrap();
    assert_eq!(procs.len(), 10);
    let first = &procs[0];
    assert_eq!(first["origin"], "prewarm");
    assert_eq!(
        (
            first["tree"].as_str(),
            first["prof"].as_str(),
            first["crate"].as_str()
        ),
        (Some("diagram-b3"), Some("tool"), Some("c"))
    );
    assert_eq!(
        (first["slot"].as_bool(), first["rss_kb"].as_u64()),
        (Some(true), Some(1000))
    );
    assert_eq!(
        first["chain"],
        serde_json::json!(["cargo", "l7r-rust:prewarm", "bash"])
    );
    let named = procs.iter().find(|p| p["comm"] == "clippy-driver").unwrap();
    assert_eq!(
        (named["crate"].as_str(), named["slot"].as_bool()),
        (Some("?"), Some(false))
    );
    // the two lane runners, the big measure and the big guard hook; not the small tick
    let lanes: Vec<u64> = v["lanes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["pid"].as_u64().unwrap())
        .collect();
    assert_eq!(lanes, [70, 72, 80, 110]);
    assert_eq!(v["lanes"][0]["args"], "lane --work --tier check");
    // no cgroup file: no anonymous memory read
    let bare = Env {
        proc: env.proc.clone(),
        memory_stat: d.join("none"),
    };
    assert_eq!(look(&bare, 0.0, 2.0)["anon"].as_u64(), Some(0));
}

#[test]
fn the_census_looks_for_its_window_and_no_longer() {
    let d = crate::checks::scratch("census");
    let env = machine(&d);
    let now = std::cell::Cell::new(1000.0);
    let paused = std::cell::RefCell::new(Vec::new());
    let mut clock = || now.get();
    let mut pause = |s: f64| {
        paused.borrow_mut().push(s);
        now.set(now.get() + s);
    };
    let out = d.join("a/census.jsonl");
    assert_eq!(
        sample(&env, (5.0, 2.0), &out, (&mut clock, &mut pause)).unwrap(),
        4
    );
    // the last pause is cut to the window's end
    assert_eq!(*paused.borrow(), [2.0, 2.0, 1.0]);
    assert_eq!(std::fs::read_to_string(&out).unwrap().lines().count(), 4);
    // a window of none still looks once, and pauses never
    assert_eq!(
        sample(&env, (0.0, 2.0), &out, (&mut clock, &mut pause)).unwrap(),
        1
    );
    assert!(sample(
        &env,
        (0.0, 2.0),
        &d.join("a/census.jsonl/x"),
        (&mut clock, &mut pause)
    )
    .is_err());
}

#[test]
fn the_command_runs_a_census_or_reports_an_earlier_one() {
    let d = crate::checks::scratch("census");
    let env = machine(&d);
    let now = std::cell::Cell::new(ts("2026-11-29T20:00:00Z").unwrap());
    let ask = |a: &[&str]| {
        let mut clock = || now.get();
        let mut pause = |s: f64| now.set(now.get() + s);
        let words: Vec<String> = a.iter().map(|s| (*s).to_owned()).collect();
        run(&words, &env, (&mut clock, &mut pause))
    };
    let common = d.join("git");
    let c = common.display().to_string();
    let r = ask(&["--common", &c, "--seconds", "4"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let file = common.join("l7r-census/census-2026-11-29T200000Z.jsonl");
    assert!(
        r.stdout.starts_with(&format!(
            "census: 3 looks written to {}\n\nlooks: 3, ",
            file.display()
        )),
        "{}",
        r.stdout
    );
    let out = d.join("mine.jsonl").display().to_string();
    let mine = ask(&["--seconds", "0", "--every", "1", "--out", &out]);
    assert!(
        mine.stdout.contains("census: 1 looks written to"),
        "{}",
        mine.stdout
    );
    let again = ask(&["--report", &out]);
    assert_eq!(again.code, 0);
    assert!(again.stdout.starts_with("looks: 1, "), "{}", again.stdout);
    let gone = ask(&["--report", "/nowhere/census.jsonl"]);
    assert_eq!(gone.code, 1);
    assert!(gone
        .stderr
        .starts_with("census: REPORT=/nowhere/census.jsonl: "));
    for bad in [
        &["--seconds", "x", "--out", &out][..],
        &["--seconds", "-1"],
        &["--seconds", "1", "--every", "nan"],
        &["--bogus"],
    ] {
        assert_eq!(ask(bad).code, 2, "{bad:?}");
    }
    let long = ask(&["--seconds", "14401", "--out", &out]);
    assert_eq!(long.code, 2);
    assert!(long.stderr.contains("at most 14400 s"), "{}", long.stderr);
    assert_eq!(
        ask(&["--seconds", "1", "--every", "0", "--out", &out]).code,
        2
    );
    let nowhere = ask(&["--seconds", "1"]);
    assert_eq!(nowhere.code, 2);
    assert!(nowhere.stderr.contains("--common or --out is needed"));
    let blocked = ask(&["--seconds", "0", "--out", &format!("{out}/x")]);
    assert_eq!(blocked.code, 1);
    assert!(blocked.stderr.starts_with(&format!("census: {out}/x: ")));
}

#[test]
fn the_tables_count_each_origin_its_episodes_and_the_processes_kept() {
    assert_eq!(report::render(""), "census: no looks\n");
    let p = |origin: &str, tree: &str, slot: bool, rss: u64| serde_json::json!({"comm": "rustc", "tree": tree, "origin": origin, "slot": slot, "rss_kb": rss});
    let lane = |pid: u64, comm: &str, args: &str, rss: u64| serde_json::json!({"pid": pid, "comm": comm, "args": args, "rss_kb": rss});
    let looks = [
        (
            "20:00:00",
            vec![
                p("checks:test", "b1", true, 1 << 20),
                p("checks:test", "b1", false, 1 << 20),
                p("lane:tier", "lane", true, 10),
            ],
            vec![
                lane(7, "l7r-gate", "lane --work", 14_336),
                lane(9, "l7r-guard.good", "PreToolUse", 300_000),
            ],
        ),
        (
            "20:00:02",
            vec![p("checks:test", "b1", true, 10)],
            vec![
                lane(7, "l7r-gate", "lane --work", 10_240),
                lane(8, "l7r-gate", "measure task-time", 700_000),
            ],
        ),
        // past the bridge of three intervals: a new episode
        (
            "20:00:10",
            vec![
                p("checks:test", "b1", false, 10),
                p("prewarm", "b2", false, 10),
            ],
            vec![
                lane(9, "l7r-guard.good", "PreToolUse", 250_000),
                lane(11, "l7r-guard.good", "PreToolUse", 250_000),
            ],
        ),
    ];
    let text: String = looks
        .iter()
        .map(|(t, procs, lanes)| serde_json::json!({"t": format!("2026-11-29T{t}Z"), "every": 2.0, "procs": procs, "lanes": lanes}).to_string() + "\n")
        .collect::<String>()
        + "not json\n";
    let out = report::render(&text);
    for want in [
        "looks: 3, 2026-11-29T20:00:00Z to 2026-11-29T20:00:10Z\n",
        "| checks:test | 4 | 2 | 2.00 | no, yes | b1: 2, 4,2 |\n",
        "| lane | 1 | 1 | 0.00 | yes | lane: 1, 2 |\n",
        "| prewarm | 1 | 1 | 0.00 | no | b2: 1, 2 |\n",
        "looks with an unslotted compile beside a slotted one: 1 of 3; the most unslotted at once: 2 at 2026-11-29T20:00:10Z (2 compiler processes in all)\n",
        "  7 l7r-gate lane --work 2026-11-29T20:00:00Z - 2026-11-29T20:00:02Z (2 looks)  14 / 14 / 10\n",
        "  8 l7r-gate measure task-time 2026-11-29T20:00:02Z - 2026-11-29T20:00:02Z (1 looks)  684 / 684 / 684\n",
        "  9 l7r-guard.good PreToolUse 2026-11-29T20:00:00Z - 2026-11-29T20:00:10Z (2 looks)  293 / 293 / 244\n",
        "  other l7r-* over 200 MB: 3 processes, RSS max 684 MiB, median of their maxima 293 MiB\n",
        "  guard hook processes over 200 MB: at most 2 at one look (2026-11-29T20:00:10Z), 0.48 GiB together; looks with any: 2 of 3\n",
    ] {
        assert!(out.contains(want), "{want}\n---\n{out}");
    }
    // seen once and small: not listed, but counted among the others
    assert!(!out.contains("  11 l7r-guard.good"), "{out}");
    let quiet = report::render("{\"t\": \"2026-11-29T20:00:00Z\", \"procs\": [], \"lanes\": []}\n");
    assert!(quiet.contains("the most unslotted at once: 0\n"), "{quiet}");
    assert!(quiet.contains("guard hook processes over 200 MB: at most 0 at one look, 0.00 GiB together; looks with any: 0 of 1"), "{quiet}");
}

#[test]
fn the_live_command_reads_the_wall_clock() {
    let d = crate::checks::scratch("census-live");
    let out = d.join("live.jsonl").display().to_string();
    let words: Vec<String> = ["--seconds", "1", "--every", "0.5", "--out", &out]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    let r = super::cli(&words);
    assert_eq!(r.code, 0, "{}", r.stderr);
    // a look over the live /proc takes what the machine allows, so the count is at least one, not a figure, and on a loaded
    // machine one look can outlast the window: the pause between looks has its own test below
    let looks = std::fs::read_to_string(&out).unwrap().lines().count();
    assert!(looks >= 1, "{looks} looks: {}", r.stdout);
}

#[test]
fn the_live_pause_waits_out_the_seconds_it_is_given() {
    let began = std::time::Instant::now();
    super::nap(0.01);
    assert!(began.elapsed() >= std::time::Duration::from_millis(10));
}
