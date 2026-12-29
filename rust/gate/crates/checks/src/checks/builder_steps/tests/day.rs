// What each step took in a day, and what is told of it.

use super::*;

// A hand-in's every apply writes a record under the step's own name, and so nearly every hand-in seemed to carry.
// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn the_record_of_an_apply_is_no_carry_of_the_day() {
    let w = World::new("steps-overlap");
    let day = "2026-12-22";
    let of = |src: &str, mins| {
        let line = phase(day, "builder-done", "carry", mins);
        line.replacen('{', &format!("{{\"src\":\"{src}\","), 1)
    };
    let log = [of("overlap", 7), of("hand-in", 2)];
    w.put(".git/karo-events/516-x.jsonl", &log.join("\n"));
    let took = cost::day(&w.root().join(".git"), day, &BTreeSet::new());
    let carry = &took["builder-done:carry"];
    assert_eq!((carry.times, carry.min), (1, 2.0));
}

// The session was told each day of the compiler cache's server and of a check inside a hand-in's step, as steps that no row names.
// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn the_server_and_what_runs_inside_another_step_are_no_steps_of_the_day() {
    let w = World::new("steps-inside");
    let day = "2026-12-22";
    let log = [
        phase(day, "builder-checks", "shared-build", 20),
        phase(day, "builder-done", "check:process-idents", 4),
        phase(day, "builder-checks", "check:process-idents", 3),
        phase(day, "builder-done", "write:lists", 5),
    ];
    w.put(".git/karo-events/516-x.jsonl", &log.join("\n"));
    let took = cost::day(&w.root().join(".git"), day, &BTreeSet::new());
    let named: Vec<&str> = took.keys().map(String::as_str).collect();
    assert_eq!(
        named,
        [
            "builder-checks:check:process-idents",
            "builder-done:write:lists"
        ]
    );
}

// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn a_day_s_steps_past_twice_their_stated_minutes_are_told_once_to_the_session() {
    let w = World::new("steps-cost");
    let day = "2026-12-22";
    let log = [
        phase(day, "builder-checks", "format", 20),
        phase(day, "builder-done", "unheard", 2),
        phase("2026-12-21", "builder-checks", "format", 20),
        phase(day, "land", "gate", 20),
        "{\"ev\":\"Other\",\"note\":\"\\\"Phase\\\" builder-done\",\"t1\":\"2026-12-22\"}"
            .to_owned(),
    ];
    w.put(".git/karo-events/516-x.jsonl", &log.join("\n"));
    let sample =
        json!({"utc": "2026-12-22T10:20:00Z", "tree_pss": {"516 T07": 6e9, "516 T0": 9e9}});
    w.put(
        ".git/karo-events/samples/mem-samples.jsonl",
        &sample.to_string(),
    );
    let took = cost::day(&w.root().join(".git"), day, &BTreeSet::new());
    assert_eq!(took.len(), 2, "{took:?}");
    assert_eq!(
        took["builder-checks:format"],
        cost::Took {
            min: 20.0,
            gb_min: 1.0,
            times: 1
        }
    );
    let table = w.ask(&["--cost", day]).stdout;
    let first = table.lines().next().unwrap();
    let listed = first.contains("20.0 min") && first.ends_with("builder-checks: rust format");
    assert!(listed, "{table}");
    assert!(table.contains("unlisted"), "{table}");
    // a day's minutes stand under the machine's load of that day, which this one's samples do not hold
    let load = "The machine before: not on record; now: not on record";
    assert!(table.contains(load), "{table}");

    let now = "2026-12-23T09:00:00Z";
    let told = daily(w.root(), now);
    assert_eq!(told.code, 0, "{}", told.stderr);
    assert!(told.stdout.contains("\"builder-checks: rust format\" (blocking) took 1200.0 s a run, stated 60.0 (20 min over 1 runs); the log holds steps no row names: builder-done:unheard"), "{}", told.stdout);
    let owed =
        std::fs::read_to_string(karo_lane::lane_log::write::path(&w.root().join(".git"))).unwrap();
    let named = owed.contains("\"owed\"") && owed.contains("builder-steps");
    assert!(named, "{owed}");
    // the same day again: nothing more is told
    assert!(!daily(w.root(), now).stdout.contains("took"));
    assert_eq!(
        std::fs::read_to_string(w.lane().join("builder-steps-cost.jsonl"))
            .unwrap()
            .lines()
            .count(),
        1
    );
    // a day with nothing over is kept and tells nothing, and a red check still tells its day
    w.put("Makefile", &MAKEFILE.replace("$(BUILDER_LINT)", "1"));
    let next = daily(w.root(), "2026-12-25T09:00:00Z");
    assert_eq!(next.code, 1);
    assert!(!next.stderr.contains("took"), "{}", next.stderr);
}

// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn a_command_builders_are_told_of_is_timed_by_their_calls_alone() {
    let w = World::new("steps-calls");
    let call = |sid: &str, make: &str, id: &str, ms: u64| {
        json!({"t": "2026-12-22T10:30:00.000Z", "sid": sid, "ev": "PostToolUse", "id": id, "make": make, "ms": ms}).to_string()
    };
    let mut held =
        serde_json::from_str::<serde_json::Value>(&phase("2026-12-22", "builder-done", "apply", 1))
            .unwrap();
    held["sid"] = json!("a");
    let log = [
        held.to_string(),
        call("a", "builder-done", "1", 1000),
        call("a", "decide", "2", 600_000),
        // moved to the background at two minutes, ended after twenty
        call("a", "decide", "3", 120_000),
        json!({"t": "2026-12-22T10:48:00.000Z", "ev": "BgEnd", "id": "3", "make": "decide", "t0": "2026-12-22T10:28:00.000Z"}).to_string(),
        call("a", "tiers", "4", 60_000),
        call("a", "untold", "5", 900_000),
        // no builder: it called neither command
        call("b", "decide", "6", 900_000),
    ];
    w.put(".git/karo-events/516-x.jsonl", &log.join("\n"));
    let sample = json!({"utc": "2026-12-22T10:25:00Z", "tree_pss": {"516 T07": 6e9}});
    w.put(
        ".git/karo-events/samples/mem-samples.jsonl",
        &sample.to_string(),
    );
    let mut rows = w.rows();
    rows[4]["commands"] = json!(["decide", "tiers", "builder-done"]);
    w.list(&rows);
    let told: BTreeSet<String> = ["decide", "tiers"].map(str::to_owned).into();
    let took = cost::day(&w.root().join(".git"), "2026-12-22", &told);
    let decide = cost::Took {
        min: 30.0,
        gb_min: 1.0,
        times: 2,
    };
    assert_eq!(took["make decide"], decide);
    assert_eq!(took.len(), 3, "{took:?}");
    // told beside the task asked for the changed row, which no reader has adopted
    let said = daily(w.root(), "2026-12-23T09:00:00Z").stdout;
    let named = said.contains("no row names: builder-done:apply, make decide - for each");
    assert!(named, "{said}");
}

// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn a_step_past_twice_its_memory_alone_is_told_of() {
    let w = World::new("steps-memory");
    let mut rows = w.rows();
    rows[0]["minutes_day"] = json!(20);
    w.list(&rows);
    let long = phase("2026-12-22", "builder-checks", "format", 20);
    w.put(".git/karo-events/516-x.jsonl", &long);
    let sample = json!({"utc": "2026-12-22T10:20:00Z", "tree_pss": {"516 T07": 60e9}});
    w.put(
        ".git/karo-events/samples/mem-samples.jsonl",
        &sample.to_string(),
    );
    let said = daily(w.root(), "2026-12-23T09:00:00Z").stdout;
    let told = said.contains(
        "rust format\" (blocking) took 10.000 GB-min a run, stated 0.000 (10 GB-min over 1 runs)",
    );
    assert!(told, "{said}");
}

// The day's telling of a world whose one logged row says `row`, over `runs` lines of `mins` minutes each on `day`.
fn told_on(w: &World, day: u32, runs: usize, mins: u32) -> String {
    let date = format!("2026-12-{day}");
    let log = vec![phase(&date, "builder-checks", "format", mins); runs];
    w.put(".git/karo-events/516-x.jsonl", &log.join("\n"));
    let next = format!("2026-12-{}T09:00:00Z", day + 1);
    let got = daily(w.root(), &next);
    got.stdout + &got.stderr
}

// 2026-12-26 REPLAYED, small: `make rust-test` ran three times as often as on the day its row was stated from, each run cheaper, and was told
// of as past its cost day after day. A day of more runs is said once, and again only where it has doubled since; a dearer run every day.
// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn a_busier_day_is_said_once_and_a_dearer_run_each_day() {
    let w = World::new("steps-busier");
    let mut rows = w.rows();
    rows[0]["minutes_day"] = json!(20);
    rows[0]["runs_day"] = json!(10);
    w.list(&rows);
    // more runs, and what they cost together under the bar of a growth worth saying
    assert!(!told_on(&w, 10, 30, 2).contains("lane: builders' steps"));
    let more = told_on(&w, 11, 45, 2);
    let said = "no dearer a run but run more often, said once: \"builder-checks: rust format\" (blocking) 90 min over 45 runs, stated 20 over 10";
    assert!(more.contains(said), "{more}");
    assert!(!more.contains(") took "), "{more}");
    assert!(!told_on(&w, 12, 50, 2).contains("lane: builders' steps"));
    assert!(told_on(&w, 13, 95, 2).contains("190 min over 95 runs"));
    let lately = w.ask(&["--cost", "told"]).stdout;
    assert!(lately.contains("RUNNING 0 step(s)"), "{lately}");
    for day in [14, 15, 16] {
        let said = told_on(&w, day, 10, 5);
        let dearer = "took 300.0 s a run, stated 120.0 (50 min over 10 runs)";
        assert!(said.contains(dearer), "{said}");
    }
    let lately = w.ask(&["--cost", "told"]).stdout;
    assert!(lately.contains("RUNNING 1 step(s) dearer a run on each of the last 3 days told: builder-checks: rust format\nUNNAMED 0 "), "{lately}");
    assert!(lately.contains("TOLD 7 day(s)"), "{lately}");
}

// A part named beside the step's own line would count as a run of it, and so hide a run grown dear.
// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn a_step_s_runs_are_the_lines_of_its_own_name() {
    let w = World::new("steps-own-line");
    let mut rows = w.rows();
    rows[0]["logged"] = json!(["builder-checks:format", "builder-checks:part"]);
    w.list(&rows);
    let day = "2026-12-22";
    let mut log = vec![phase(day, "builder-checks", "part", 0); 20];
    log.push(phase(day, "builder-checks", "format", 20));
    w.put(".git/karo-events/516-x.jsonl", &log.join("\n"));
    let said = daily(w.root(), "2026-12-23T09:00:00Z").stdout;
    assert!(said.contains("(20 min over 1 runs)"), "{said}");
    // the step's own line gone, its part goes on: one run is taken, not a division by none
    w.put(
        ".git/karo-events/516-x.jsonl",
        &phase("2026-12-23", "builder-checks", "part", 20),
    );
    let said = daily(w.root(), "2026-12-24T09:00:00Z").stdout;
    assert!(said.contains("took 1200.0 s a run"), "{said}");
}

// `builder-done: tick` was stated at 166.5 minutes for 94.4: its three parts' lines lie inside its own, and were added to it.
// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn a_part_inside_a_step_s_own_line_is_not_counted_twice() {
    let w = World::new("steps-inside-whole");
    let mut rows = w.rows();
    rows[0]["logged"] = json!([
        "builder-checks:format",
        "builder-checks:format:part",
        "builder-checks:formatted"
    ]);
    w.list(&rows);
    let log = ["format", "format:part", "formatted"]
        .map(|s| phase("2026-12-22", "builder-checks", s, 10));
    w.put(".git/karo-events/516-x.jsonl", &log.join("\n"));
    let table = w.ask(&["--cost", "2026-12-22"]).stdout;
    let own = "20.0 min       1.0 stated";
    assert!(table.lines().any(|l| l.contains(own)), "{table}");
    // the part has a row all the same
    assert!(!table.contains("unlisted"), "{table}");
}

// A command one builder in many runs to measure was told of as a step with no row; it is printed as a reading and told of never, and one
// that no row calls a reading still is.
// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn a_reading_is_told_apart_from_a_step_with_no_row() {
    let w = World::new("steps-reading");
    let mut rows = w.rows();
    rows[3]["commands"] = json!(["builder-done", "census", "tiers"]);
    rows[3]["readings"] = json!(["census"]);
    w.list(&rows);
    let call = |make: &str| {
        json!({"t": "2026-12-22T10:30:00.000Z", "sid": "a", "ev": "PostToolUse", "id": make, "make": make, "ms": 600_000}).to_string()
    };
    let log = ["builder-done", "census", "tiers"].map(call);
    w.put(".git/karo-events/516-x.jsonl", &log.join("\n"));
    let table = w.ask(&["--cost", "2026-12-22"]).stdout;
    let line = |of: &str| {
        let mut each = table.lines();
        each.find(|l| l.ends_with(of)).unwrap_or_default()
    };
    assert!(line("make census").contains("a reading"), "{table}");
    assert!(line("make tiers").contains("unlisted"), "{table}");
    let got = daily(w.root(), "2026-12-23T09:00:00Z");
    let said = got.stdout + &got.stderr;
    assert!(said.contains("no row names: make tiers - for"), "{said}");
}

// Of 3,788 s given to make decide on 2026-12-28, 2,143 lay within its own runs, and a run followed over three calls was counted as three.
// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn a_call_s_time_is_a_command_s_only_as_far_as_it_ran_and_a_followed_run_is_one() {
    let w = World::new("steps-shared");
    let day = "2026-12-22";
    let line = |step: &str, from: &str, to: &str| {
        json!({"ev": "Phase", "step": step, "make": "decide", "sid": "a", "clone": "/x", "t0": format!("{day}T{from}Z"), "t1": format!("{day}T{to}Z")}).to_string()
    };
    let call = |makes: &[&str], id: &str, end: &str, mins: u64| {
        json!({"t": format!("{day}T{end}Z"), "sid": "a", "ev": "PostToolUse", "id": id, "make": makes[0], "makes": makes, "ms": mins * 60_000}).to_string()
    };
    let log = [
        call(&["builder-checks"], "1", "09:00:00", 1),
        line("run-start", "10:01:00", "10:01:01"),
        line("run-keep", "10:07:59", "10:08:00"),
        // one run of seven minutes over two calls of five
        call(&["decide"], "2", "10:05:00", 5),
        call(&["decide"], "3", "10:10:00", 5),
        line("run-start", "11:01:00", "11:01:01"),
        line("run-keep", "11:02:59", "11:03:00"),
        // named second, and the rest of the call is the other's
        call(&["task-add", "decide"], "4", "11:10:00", 10),
    ];
    w.put(".git/karo-events/516-x.jsonl", &log.join("\n"));
    let told: BTreeSet<String> = ["decide", "task-add"].map(str::to_owned).into();
    let took = cost::day(&w.root().join(".git"), day, &told);
    let of = |make: &str| (took[make].times, took[make].min);
    assert_eq!(of("make decide"), (2, 9.0));
    assert_eq!(of("make task-add"), (1, 8.0));
}

// 2026-12-27 REPLAYED, small: the machine slept 47 minutes under a pick of the tests, which was told of as a step of 47 minutes. A step's own
// line says what it slept, whatever the sampler did meanwhile; a call's does not, and is read from the sampler's gap.
// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn the_time_the_machine_slept_is_no_step_s() {
    let w = World::new("steps-slept");
    let day = "2026-12-22";
    let samples = ["10:00:00", "10:05:00", "10:25:00", "10:29:00"]
        .map(|t| json!({"utc": format!("{day}T{t}Z"), "tree_pss": {}}).to_string());
    w.put(
        ".git/karo-events/samples/mem-samples.jsonl",
        &samples.join("\n"),
    );
    let call = |make: &str, ms: u64| {
        json!({"t": format!("{day}T10:30:00.000Z"), "sid": "a", "ev": "PostToolUse", "id": make, "make": make, "ms": ms}).to_string()
    };
    let step = phase(day, "builder-checks", "format", 28);
    let slept = step.replacen('{', "{\"asleep\":1200,", 1);
    let calls = [call("builder-done", 1000), call("decide", 28 * 60_000)];
    let took = |log: &[&str], of: &str| {
        w.put(".git/karo-events/516-x.jsonl", &log.join("\n"));
        let told: BTreeSet<String> = ["decide".to_owned()].into();
        cost::day(&w.root().join(".git"), day, &told)[of].min
    };
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    assert!(near(took(&[&slept], "builder-checks:format"), 8.0));
    assert!(near(took(&[&step], "builder-checks:format"), 28.0));
    let own = [calls[0].as_str(), &calls[1]];
    assert!(near(took(&own, "make decide"), 8.0));
    // a sampler that stopped while steps went on ending is no sleep
    let other = phase(day, "land", "gate", 1).replace("10:30:00", "10:15:00");
    let busy = [own[0], own[1], &other];
    assert!(near(took(&busy, "make decide"), 28.0));
}

// A refused row may not state more, and three said 0 GB-min of steps that hold some: each busy day told of them. An adopted row states its own.
// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn a_refused_step_is_held_against_the_memory_it_says_was_measured() {
    let w = World::new("steps-refused");
    let mut rows = w.rows();
    rows[0]["minutes_day"] = json!(20);
    rows[0]["gb_min_measured"] = json!(8);
    let long = phase("2026-12-22", "builder-checks", "format", 20);
    w.put(".git/karo-events/516-x.jsonl", &long);
    let sample = json!({"utc": "2026-12-22T10:20:00Z", "tree_pss": {"516 T07": 60e9}});
    w.put(
        ".git/karo-events/samples/mem-samples.jsonl",
        &sample.to_string(),
    );
    let told = |rows: &[Value]| {
        w.list(rows);
        let _ = std::fs::remove_file(w.lane().join("builder-steps-cost.jsonl"));
        let got = daily(w.root(), "2026-12-23T09:00:00Z");
        (got.stdout + &got.stderr).contains("GB-min a run")
    };
    rows[0]["judged"] = json!({"verdict": "adopt"});
    assert!(told(&rows));
    rows[0]["judged"] = json!({"verdict": "refuse"});
    assert!(!told(&rows));
}

// Without its runs a row can only be compared by sums, and a lower count of runs would raise what a run may cost unseen.
// Asserts BUILDER_STEP_WEIGHED.row_judged
#[test]
fn a_logged_row_states_its_runs_and_a_dearer_run_wants_a_reader() {
    let w = World::new("steps-runs");
    let mut rows = w.rows();
    rows[0]["runs_day"] = json!(0);
    w.list(&rows);
    let got = w.said();
    assert!(got.contains("does not say its runs_day"), "{got}");
    rows[0]["runs_day"] = json!(2);
    w.list(&rows);
    assert_eq!(w.ask(&[]).code, 0);
    rows[0]["runs_day"] = json!(0.5);
    w.list(&rows);
    w.filed(&["rust format", "no reader has adopted"]);
}
