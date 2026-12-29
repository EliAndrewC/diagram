// The window in two parts, the tasks' and the landings', each with its own totals, and a task's wait on a landing.
//
// The fixture: a builder for T2 in tree `pb` runs from 00:11 to 05:00 beside a landing of T1 (02:00 to 04:00, its gate 02:10 to
// 03:50) the session waits on. Tree `pa` was freed at 01:00 by T1's build half and handed to T1's closing half only at 04:30,
// after the landing; the session's handout for it at 02:30 was refused (T1's done commit not yet carried). Tree `pc` stood free
// from 00:30 to 01:30 with no landing running, and from 03:00 on with no handout after it, which counts to the window's end: so
// 03:00 to 04:00 of the landing. The session waits on the GM 05:10 to 05:20.

use std::fmt::Write as _;

use serde_json::{json, Value};

use super::super::events::ts;
use super::cli;

fn at(ms: &str) -> String {
    format!("2026-11-26T10:{ms}Z")
}

fn line(t: &str, ev: &str, extra: &Value) -> Value {
    let mut v = json!({"t": at(t), "sid": "s", "ev": ev, "task": "T1"});
    for (k, x) in extra.as_object().unwrap() {
        v[k] = x.clone();
    }
    v
}

fn bash(t0: &str, t1: &str, id: &str, extra: &Value, end: &str) -> [Value; 2] {
    let mut e = extra.clone();
    e["tool"] = json!("Bash");
    e["id"] = json!(id);
    [line(t0, "PreToolUse", &e), line(t1, end, &e)]
}

fn phase(step: &str, t0: &str, t1: &str, extra: &Value) -> Value {
    let mut v = json!({"t": at(t1), "ev": "Phase", "src": "land", "step": step, "t0": at(t0), "t1": at(t1), "sid": "s"});
    for (k, x) in extra.as_object().unwrap() {
        v[k] = x.clone();
    }
    v
}

fn lines() -> Vec<Value> {
    let none = json!({});
    let mut all = vec![
        line("00:00", "UserPromptSubmit", &none),
        line("00:10", "PreToolUse", &json!({"tool": "Agent", "id": "a2"})),
        line(
            "00:11",
            "PostToolUse",
            &json!({"tool": "Agent", "id": "a2", "aid": "B2"}),
        ),
        line(
            "00:11",
            "SubagentStart",
            &json!({"aid": "B2", "agent": "general-purpose", "task": "T2"}),
        ),
        line(
            "00:20",
            "Stop",
            &json!({"inflight": [{"id": "B2", "type": "subagent"}]}),
        ),
        line("01:55", "UserPromptSubmit", &json!({"gm": false})),
    ];
    all.extend(bash(
        "02:00",
        "02:01",
        "l1",
        &json!({"make": "land", "bg_id": "xl1"}),
        "PostToolUse",
    ));
    all.extend([
        line(
            "02:02",
            "Stop",
            &json!({"inflight": [{"id": "xl1", "type": "shell"}, {"id": "B2", "type": "subagent"}]}),
        ),
        line("02:29", "UserPromptSubmit", &json!({"gm": false})),
    ]);
    // the handout refused: T1's done commit is not yet carried
    all.extend(bash(
        "02:30",
        "02:31",
        "rb",
        &json!({"make": "builder-brief"}),
        "PostToolUseFailure",
    ));
    all.extend([
        line(
            "02:32",
            "Stop",
            &json!({"inflight": [{"id": "xl1", "type": "shell"}, {"id": "B2", "type": "subagent"}]}),
        ),
        phase("gate", "02:10", "03:50", &json!({"code": 0})),
        phase(
            "end",
            "02:00",
            "04:00",
            &json!({"tasks": ["T1"], "landed": true}),
        ),
        json!({"t": at("04:01"), "sid": "s", "ev": "BgEnd", "id": "l1"}),
        line("04:10", "UserPromptSubmit", &json!({"gm": false})),
        line(
            "04:20",
            "Stop",
            &json!({"inflight": [{"id": "B2", "type": "subagent"}]}),
        ),
        line(
            "05:00",
            "SubagentStop",
            &json!({"aid": "B2", "agent": "general-purpose", "task": "T2"}),
        ),
        line("05:01", "UserPromptSubmit", &json!({"gm": false})),
        // the session waits on the GM
        line("05:10", "Stop", &none),
        line("05:20", "UserPromptSubmit", &none),
    ]);
    all
}

fn pool() -> String {
    let row = |t: &str, event: &str, tree: &str, detail: &str| json!({"utc": at(t), "event": event, "tree": format!("/x/{tree}"), "detail": detail});
    [
        row("00:00", "take", "pa", "451 T1"),
        row("00:00", "take", "pb", "451 T2"),
        row("00:00", "take", "pc", "451 T4"),
        row("00:30", "release", "pc", "451 T4"),
        row("01:00", "done", "pa", "451 T1"),
        row("01:00", "release", "pa", "451 T1"),
        row("01:30", "take", "pc", "451 T5"),
        row("03:00", "release", "pc", "451 T5"),
        row("04:30", "take", "pa", "451 T1"),
    ]
    .iter()
    .fold(String::new(), |mut t, v| {
        let _ = writeln!(t, "{v}");
        t
    })
}

// The fixture's clone, event log, pool log and transcripts under a scratch directory `name`, returned.
fn fixture(name: &str) -> karo_os::tempdir::TempDir {
    fixture_with(name, &[])
}

// [`fixture`] with `extra` lines added to its event log.
fn fixture_with(name: &str, extra: &[Value]) -> karo_os::tempdir::TempDir {
    let d = karo_gate_core::ci::fixtures::no_repo(name);
    let git = d.join("root/.git");
    std::fs::create_dir_all(git.join("karo-events")).unwrap();
    crate::layout_world::coordinator_of(&d.join("root"));
    let text = lines().iter().chain(extra).fold(String::new(), |mut t, v| {
        let _ = writeln!(t, "{v}");
        t
    });
    std::fs::write(git.join("karo-events/451-x.jsonl"), text).unwrap();
    std::fs::write(git.join("builder-pool.log"), pool()).unwrap();
    let tu = |id: &str, cmd: &str| {
        format!(
            "{}\n",
            json!({"message": {"content": [{"type": "tool_use", "id": id, "name": "Bash", "input": {"command": cmd}}]}})
        )
    };
    let home = d.join("home/p");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(
        home.join("s.jsonl"),
        [
            tu("l1", "make land F=451 T=T1 NOTE=x"),
            tu("rb", "make builder-brief T=T1 F=451 KIND=closing-half"),
        ]
        .concat(),
    )
    .unwrap();
    d
}

fn report(name: &str) -> String {
    let d = fixture(name);
    let root = d.join("root").display().to_string();
    let list = [
        "--root",
        &root,
        "--since",
        &at("00:00"),
        "--until",
        &at("05:30"),
    ];
    let args: Vec<String> = list.iter().map(|s| (*s).to_owned()).collect();
    let r = cli(&args, &d.join("home"), ts(&at("06:00")).unwrap());
    assert_eq!(r.code, 0, "{}", r.stderr);
    r.stdout
}

fn has(out: &str, wants: &[&str]) {
    for want in wants {
        assert!(out.contains(want), "{want}\n---\n{out}");
    }
}

// The percentage column `n` (1-based, of `| a | b | ...`) of each row of the table under `heading`, its totals rows left out.
fn shares(out: &str, heading: &str, n: usize) -> f64 {
    let from = out.find(heading).unwrap();
    out[from..]
        .lines()
        .skip(4)
        .take_while(|l| l.starts_with('|'))
        .filter(|l| !l.starts_with("| the tasks' side,") && !l.starts_with("| the landings' side,"))
        .filter_map(|l| {
            l.split('|')
                .nth(n)?
                .trim()
                .split_once('%')?
                .0
                .parse::<f64>()
                .ok()
        })
        .sum()
}

// The window's table in two parts, each with its own totals: no percentage of one part is of the other's total, the GM's row
// stays apart, and the tasks' side carries the minutes a task waited on a landing.
#[test]
fn the_window_s_table_is_in_two_parts_each_its_own_denominator() {
    let out = report("task-time-cross-parts");
    let tasks = "## The window: the tasks' side";
    let landings = "## The window: the landings' side (the second tier)";
    has(
        &out,
        &[
            &format!("{tasks}\n\n| category | minutes | % of the tasks' | blocking | % of the tasks' |"),
            &format!("{landings}\n\n| category | minutes | % of the landings' | blocking | % of the landings' |"),
            "| the tasks' side, working (all but waiting on the GM or the soft cap) | ",
            "| the landings' side, working | ",
            // the cross-blocking row: from 02:00 to 04:30 the larger count in each second, of the free trees during the landing
            // and the refused handout: one for 02:00 to 03:00 and 04:00 to 04:30, two (pa and pc free) for 03:00 to 04:00
            "| a task waited on a landing (cross-blocking, at 4 unlogged builder places) | - | | 3.5 | ",
            // the GM's row, of the whole
            "| the GM | 0.0 | 0.0% | 0.2 | ",
        ],
    );
    let (t, l) = (out.find(tasks).unwrap(), out.find(landings).unwrap());
    assert!(t < l && l < out.find("## The landed tasks").unwrap());
    // the landing's own run is on its side alone (its gate, waited on beside the builder, blocks nothing)
    assert!(!out[t..l].contains("| landing |"), "{out}");
    has(&out[l..], &["| landing | "]);
    // each part's percentages sum to its own 100
    for (h, n) in [(tasks, 5), (landings, 3), (landings, 5)] {
        let sum = shares(&out, h, n);
        assert!((sum - 100.0).abs() < 0.5, "{h} column {n}: {sum}\n{out}");
    }
}

// The cross-blocking row names each source and its figure, and what the records cannot show.
#[test]
fn a_task_s_wait_on_a_landing_names_each_source() {
    let out = report("task-time-cross-sources");
    has(
        &out,
        &[
            "A task waited on a landing (cross-blocking): 3.5 min, in the tasks' side's blocking.",
            // pa free 01:00 to 04:30, the landing 02:00 to 04:00: 2.0; pc free from 03:00 with no handout after, counted to the
            // window's end: 03:00 to 04:00 of the landing, 1.0; its 00:30 to 01:30 span had no landing
            "a free pool tree not handed out while a landing ran: 3.0 min",
            // the refused handout at 02:30, to T1's next handout at 04:30
            "a handout refused while its task's done commit was not carried: 2.0 min (1 refused)",
            // no soft-cap window in the fixture
            "inside a soft-cap window (a main session's soft cap's stop to its raise - the cap held the handouts, not the landing; 471 \
             T20): 0.0 min.",
            "Not in the records:",
        ],
    );
}

// The figure read in process for the pieces of `make tier-counts`: the window's figure as the report prints it, and two pieces
// that cut the window summing to it, each second counted once.
#[test]
fn the_figure_is_read_in_process_for_each_piece() {
    let dir = fixture("task-time-cross-waited");
    let (root, dirs) = (dir.join("root"), dir.join("home"));
    let stamp = |m: &str| ts(&at(m)).unwrap();
    let (start, mid, end) = (stamp("00:00"), stamp("03:00"), stamp("05:30"));
    let spans = [(start, end), (start, mid), (mid, end)];
    let got = super::waited(&root, &spans, 48.0, &dirs).unwrap();
    assert!((got[0].both - 210.0).abs() < 1e-6, "{got:?}");
    assert_eq!(got[0].n_refused, 1);
    let split = got[1].both + got[2].both - got[0].both;
    assert!(split.abs() < 1e-6, "{got:?}");
    assert!(super::waited(&root, &[], 48.0, &dirs).unwrap().is_empty());
}

// The seconds inside a soft-cap window (`book/capped.rs`) are cut out of both sources: the cap held the handouts, not the
// landing. From the session's stop at 03:00 (cap 70) to its raise at 03:30 (cap 80), pa and pc free during the landing, 1.0 min
// of tree-minutes, and the refused handout's 0.5 min are cut, so the 3.5 min figure reads 2.5.
#[test]
fn the_seconds_inside_a_soft_cap_window_are_cut_out_of_both_sources() {
    let cap = |t: &str, step: &str, n: u32| json!({"t": at(t), "sid": "s", "ev": "Phase", "src": "soft-cap", "step": step, "t0": at(t), "t1": at(t), "cap": n, "account": "u1"});
    let dir = fixture_with(
        "task-time-cross-capped",
        &[cap("03:00", "stop", 70), cap("03:30", "cap", 80)],
    );
    let (root, dirs) = (dir.join("root"), dir.join("home"));
    let stamp = |m: &str| ts(&at(m)).unwrap();
    let got = super::waited(&root, &[(stamp("00:00"), stamp("05:30"))], 48.0, &dirs).unwrap();
    let c = &got[0];
    let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
    let ok = near(c.both, 150.0) && near(c.idle, 120.0) && near(c.refused, 90.0);
    assert!(ok && near(c.capped, 60.0), "{c:?}");
    assert_eq!(c.n_refused, 1);
}

// Red if the report's own reading of the wait let the runs go before it had read them (the refused handout is found by its run and its
// command), or kept them while the text is made: a week's are 42 MB.
#[test]
fn the_runs_are_let_go_once_the_wait_is_read() {
    use super::gathered::{gather, waited_in, waited_last};
    let dir = fixture("task-time-cross-let-go");
    let (root, home) = (dir.join("root"), dir.join("home"));
    let mut g = gather(&root, (&at("00:00"), &at("05:30"), 48.0), &home, false).unwrap();
    g.runs.waits.push((0.0, 1.0));
    assert!(!g.runs.runs.is_empty() && !g.subs.commands.is_empty());
    let first = waited_in(&g, g.window);
    let last = waited_last(&mut g);
    assert_eq!((last.n_refused, last.both), (1, first.both));
    assert_eq!((g.runs.runs.capacity(), g.subs.commands.capacity()), (0, 0));
    // what the footnotes read of the runs stays
    assert_eq!(g.runs.waits.len(), 1);
}
