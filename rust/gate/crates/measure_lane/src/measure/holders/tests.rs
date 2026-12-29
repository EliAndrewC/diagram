// `make holder-peaks` over a small event log and sampler file, each figure worked by hand below.
//
// The window 09:59Z to 11:00Z on 2026-12-01; `shared.used` 2.00 GiB but where said, a sample every 10 s from 09:59:00 to 10:42:00.
// - A: the lane gate's workspace coverage build (12 crates, `make done`) 10:00:00-10:05:00 in the clone, its own `slot-wait` to
//   10:00:30, so it holds from 10:00:30; 4.00 inside, 9.50 at 10:02:00 with 3 rustc. Its base is 2.00: added 7.50.
// - B: a builder's test build 10:10:00-10:11:00 in `-b2`, its `slot-small` code 0 to 10:10:10 - the small lane; 3.00 inside: 1.00.
//   Its line is copied into a second log, read once.
// - C: a tool build of `l7r-gate` 10:03:00-10:04:00 in `/c/x`, inside A: in neither ALONE nor NO-WIDE, A being wide; 0.00 added
//   (A's 4.00 the base too).
// - D: a test run of 10 s and a coverage run of 5 s, left out of the readings; E: a tier's lint 10:30:00-10:31:00, with no wait and so
//   wide, 8.20 at 10:30:30: 6.20, the highest sample with no coverage build live; a hooks suite 10:40:00-10:41:00, none, 0.00.
// - Skipped: a scratch run, a step ending past the window, a line not JSON, a wait no step holds, a sample with no `shared`. A guard-cases
//   run falls between two samples, so its group's coefficient is 0.

use std::fmt::Write as _;
use std::path::Path;

use super::cli;
use l7r_check_rounds::checks::arbiter::epoch_iso;

const LOG: &str = r#"{"ev":"Phase","step":"cover-build","t0":"2026-12-01T10:00:00.000Z","t1":"2026-12-01T10:05:00.000Z","make":"done","clone":"/c/diagram-backlog","crates":["rust/gate","rust/gate/crates/arbiter","c3","c4","c5","c6","c7","c8","c9","c10","c11","c12"]}
{"ev":"Phase","step":"slot-wait","t0":"2026-12-01T10:00:00.000Z","t1":"2026-12-01T10:00:30.000Z","make":"done","clone":"/c/diagram-backlog"}
{"ev":"Phase","step":"build","t0":"2026-12-01T10:10:00.000Z","t1":"2026-12-01T10:11:00.000Z","make":"builder-checks","clone":"/c/diagram-backlog-b2","crates":["rust/gate/crates/measure"]}
{"ev":"Phase","step":"slot-small","t0":"2026-12-01T10:10:00.000Z","t1":"2026-12-01T10:10:10.000Z","code":0,"make":"builder-checks","clone":"/c/diagram-backlog-b2"}
{"ev":"Phase","step":"tool-build","t0":"2026-12-01T10:03:00.000Z","t1":"2026-12-01T10:04:00.000Z","clone":"/c/x","name":"l7r-gate"}
{"ev":"Phase","step":"test","t0":"2026-12-01T10:20:00.000Z","t1":"2026-12-01T10:20:10.000Z","make":"quick","clone":"/c/x","crates":["rust/gate/crates/lane"]}
{"ev":"Phase","step":"cover-run","t0":"2026-12-01T10:20:00.000Z","t1":"2026-12-01T10:20:05.000Z","make":"quick","clone":"/c/x"}
{"ev":"Phase","step":"guard-cases","t0":"2026-12-01T10:41:31.000Z","t1":"2026-12-01T10:41:35.000Z","clone":""}
{"ev":"Phase","step":"lint","t0":"2026-12-01T10:30:00.000Z","t1":"2026-12-01T10:31:00.000Z","make":"check-tier","clone":"/c/diagram-backlog-check","crates":["rust/gate/crates/checks"]}
{"ev":"Phase","step":"suite","t0":"2026-12-01T10:40:00.000Z","t1":"2026-12-01T10:41:00.000Z","make":"check-tier","clone":"/c/diagram-backlog-check","name":"l7r-guard.sh"}
{"ev":"Phase","step":"build","t0":"2026-12-01T10:12:00.000Z","t1":"2026-12-01T10:13:00.000Z","clone":"/c/x","scratch":true}
{"ev":"Phase","step":"build","t0":"2026-12-01T11:00:00.000Z","t1":"2026-12-01T11:30:00.000Z","clone":"/c/x"}
{"ev":"Phase","step":"slot-wait","t0":"2026-12-01T10:38:00.000Z","t1":"2026-12-01T10:38:30.000Z","clone":"/c/none"}
{"ev":"Run","step":"Phase"}
{"ev":"Phase" not json
"#;

// The GiB at a sample, by the account above.
fn used(t: f64) -> f64 {
    let at = |u: &str| epoch_iso(&format!("2026-12-01T{u}Z"));
    if (t - at("10:02:00")).abs() < 1.0 {
        9.5
    } else if (t - at("10:30:30")).abs() < 1.0 {
        8.2
    } else if at("10:00:30") <= t && t <= at("10:05:00") {
        4.0
    } else if at("10:10:10") <= t && t <= at("10:11:00") {
        3.0
    } else {
        2.0
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a fixed positive epoch second"
)]
fn samples() -> String {
    let mut out = String::new();
    for i in 0..=258_u32 {
        let t = epoch_iso("2026-12-01T09:59:00Z") + f64::from(i * 10);
        let (_, _, _, h, m, s) =
            l7r_os::log::civil(epoch_iso("2026-12-01T09:59:00Z") as u64 + u64::from(i * 10));
        let key = if i == 258 { "t" } else { "utc" };
        let rustc = if (t - epoch_iso("2026-12-01T10:02:00Z")).abs() < 1.0 {
            3
        } else {
            0
        };
        let _ = writeln!(
            out,
            r#"{{"{key}":"2026-12-01T{h:02}:{m:02}:{s:02}Z","rustc":{rustc},"shared":{{"max":10737418240,"used":{}}}}}"#,
            used(t) * 1_073_741_824.0
        );
    }
    out + "{\"utc\":\"2026-12-01T10:50:00Z\"}\nnot json\n{\"utc\":\"2026-12-01T12:00:00Z\",\"shared\":{\"used\":1}}\n"
}

// A common directory holding the log twice (B's line in the second copy too) and the samples.
fn common() -> crate::checks::TempDir {
    let dir = crate::checks::scratch("holders");
    std::fs::create_dir_all(dir.join("l7r-events/samples")).unwrap();
    std::fs::write(dir.join("l7r-events/470-x.jsonl"), LOG).unwrap();
    std::fs::write(
        dir.join("l7r-events/451-y.jsonl"),
        LOG.lines().nth(2).unwrap(),
    )
    .unwrap();
    std::fs::write(dir.join("l7r-events/notes.txt"), "").unwrap();
    std::fs::write(dir.join("l7r-events/samples/mem-samples.jsonl"), samples()).unwrap();
    dir
}

// Runs of spaces as one: a column is as wide as the longest program's name in it, which is not what these tests ask.
fn squeezed(text: &str) -> String {
    let mut out = text.to_owned();
    while out.contains("  ") {
        out = out.replace("  ", " ");
    }
    out
}

fn has(hay: &str, needle: &str) {
    assert!(squeezed(hay).contains(&squeezed(needle)), "{hay}");
}

fn opens(hay: &str, needle: &str) {
    assert!(hay.starts_with(needle), "{hay}");
}

fn ends(hay: &str, needle: &str) {
    assert!(hay.ends_with(needle), "{hay}");
}

fn run(words: &[&str], dir: &Path) -> crate::Reply {
    let mut args = vec!["--common".to_owned(), dir.display().to_string()];
    args.extend(words.iter().map(|w| (*w).to_owned()));
    cli(&args, epoch_iso("2026-12-01T11:00:00Z"))
}

#[test]
fn the_readings_tables_name_each_kind_by_what_it_added_alone_beside_others_and_any() {
    let dir = common();
    let got = run(&["--from", "2026-12-01T09:59"], &dir);
    assert_eq!(got.code, 0, "{}", got.stderr);
    let out = got.stdout;
    opens(&out, "window 2026-12-01T09:59:00Z .. 2026-12-01T11:00:00Z; 259 samples; 5 spans of 20 s or more\n");
    let section = |name: &str| {
        out.split(&format!("\n{name}: "))
            .nth(1)
            .unwrap()
            .split("\n\n")
            .next()
            .unwrap()
            .to_owned()
    };
    let alone = section("ALONE");
    // A beside C, C beside A: in neither ALONE nor NO-WIDE; E first by what it added
    let rows: Vec<&str> = alone.lines().skip(2).collect();
    assert_eq!(rows[0], "lint                             1 wide 1                 1    6.20    6.20    6.20     0  2.00  8.20  2026-12-01T10:30:30 60s wide [checks]", "{alone}");
    assert_eq!(rows[1], "test build (builder)             1 small 1                1    1.00    1.00    1.00     0  2.00  3.00  2026-12-01T10:10:10 50s small [measure]", "{alone}");
    has(
        &alone,
        "\ncoverage build workspace (lane gate)     1 wide 1                 0\n",
    );
    has(
        &alone,
        "\ntool build (l7r-gate)            1 wide 1                 0",
    );
    has(
        &alone,
        "\nhooks suite (tier)               1 none 1                 1    0.00",
    );
    has(&alone, "\ncoverage build workspace (lane gate)     1 wide 1                 0\ntool build (l7r-gate)            1 wide 1                 0");
    let no_wide = section("NO-WIDE");
    assert!(!no_wide.contains("tool build (l7r-gate)            1 wide 1                 1"));
    let any = section("ANY");
    opens(any.lines().nth(2).unwrap(), "coverage build workspace (lane gate)     1 wide 1                 1    7.50    7.50    7.50     3  2.00  9.50  2026-12-01T10:02:00 270s wide [gate,arbiter,c3,c4,c5,c6,c7,c8,c9,c10,c1]");
    has(&any, "\ntool build (l7r-gate)            1 wide 1                 1    0.00    0.00    0.00     0  4.00  4.00");
    // D is under 20 s: in no table, only in the regression
    assert!(!any.contains("test run"));
    // the high samples: 9.50 with A live, 8.20 without
    has(
        &out,
        "  >= 8.0 GiB:    2 samples,    1 with a coverage build live (50%)\n",
    );
    has(
        &out,
        "  >= 9.3 GiB:    1 samples,    1 with a coverage build live (100%)\n",
    );
    has(&out, "the highest with none live:\n    2026-12-01T10:30:30  8.20 rustc  0  lint wide -check\n    2026-12-01T10:10:10  3.00 rustc  0  test build (builder) small -b2\n");
    ends(
        &out,
        "  coverage builds by size: coverage build workspace (lane gate) 12 crates 1\n",
    );
}

#[test]
fn the_regression_reads_a_floor_and_each_group_by_its_live_spans() {
    let got = run(
        &["--from", "2026-12-01T09:59", "--to", "2026-12-01T11:00"],
        &common(),
    );
    let out = got.stdout;
    let reg = out.split("\nREGRESSION over 259 samples (residual sd 0.49 GiB): GiB a live span adds, on the mean\n").nth(1).unwrap();
    // the floor the 2.00 most samples read; A's 4.00 and its one 9.50 over 27 samples, C's beside it taken out
    opens(reg, "  floor              2.00   (live on the mean 1.00, at most 1)\n  coverage build workspace   2.26   (live on the mean 0.11, at most 1)\n");
    has(
        reg,
        "\n  test build         1.00   (live on the mean 0.02, at most 1)\n",
    );
    has(
        reg,
        "\n  guard cases        0.00   (live on the mean 0.00, at most 0)\n",
    );
    // no sample in the window: said, no solve
    let none = run(
        &["--from", "2026-12-02T00:00", "--to", "2026-12-02T01:00"],
        &common(),
    )
    .stdout;
    has(&none, "\nREGRESSION: no samples in the window\n");
    has(
        &none,
        "  >= 8.0 GiB:    0 samples,    0 with a coverage build live (0%)",
    );
}

#[test]
fn a_burst_lists_each_sample_with_every_span_live_at_it() {
    let got = run(
        &[
            "--from",
            "2026-12-01T09:59",
            "--at",
            "2026-12-01T10:03:30",
            "2026-12-01T10:03:40",
        ],
        &common(),
    );
    assert_eq!(
        got.stdout,
        "10:03:30  4.00 rustc  0  coverage build workspace (lane gate) wide clone [gate,arbiter,c3,c4,c5,c6,c7,c8,c9,c10,c11,c12] +180s; tool build (l7r-gate) wide /c/x [l7r-gate] +30s\n\
         10:03:40  4.00 rustc  0  coverage build workspace (lane gate) wide clone [gate,arbiter,c3,c4,c5,c6,c7,c8,c9,c10,c11,c12] +190s; tool build (l7r-gate) wide /c/x [l7r-gate] +40s\n"
    );
}

#[test]
fn a_window_the_wrong_way_round_no_logs_or_an_unreadable_file_is_a_usage_error() {
    let dir = common();
    let bad = run(
        &["--from", "2026-12-02T00:00", "--to", "2026-12-01T00:00"],
        &dir,
    );
    assert_eq!(bad.code, 2);
    has(&bad.stderr, "--from the earlier");
    assert_eq!(run(&["--nonsense"], &dir).code, 2);
    let empty = crate::checks::scratch("holders-empty");
    let none = run(&[], &empty);
    assert_eq!(none.code, 2);
    has(&none.stderr, "no event logs or no samples under");
    // --events and --samples given: a directory as a samples file is unreadable, named
    let events = dir.join("l7r-events").display().to_string();
    let unread = run(&["--events", &events, "--samples", &events], &dir);
    assert_eq!(unread.code, 2);
    has(&unread.stderr, &format!("{events}: "));
    let given = dir
        .join("l7r-events/samples/mem-samples.jsonl")
        .display()
        .to_string();
    let ok = run(&["--events", &events, "--samples", &given], &dir);
    has(&ok.stdout, "; 259 samples; 5 spans");
    // the default window: the two days before now
    let default = run(&[], &dir).stdout;
    opens(
        &default,
        "window 2026-11-29T11:00:00Z .. 2026-12-01T11:00:00Z; 259 samples",
    );
}

// The slot directory's marks, beside the log above, the window from 09:59Z.
// - M1 a builder's test build in `-b3` at 10:01:20, no Phase line: killed at the first sample at or past 9.3 GiB in its reach (the
//   longest closed build, B's 50 s), 10:02:00's 9.50 - a span of 40 s, beside A: in ANY only, its base A's 4.00, added 5.50.
// - M2 B's own mark, closed by B's line; M3 (in `holds.1.jsonl`) C's, its mark's make `guard-edit` where C's line has none: closed.
// - M4 a `guard-cases` mark no line closes, with no closed `guard-cases` span to give it a reach; M5 a lint at 10:35:00; M7 a build at
//   10:00:30 in `/c/y`, the 9.50 90 s past it, out of its 50 s reach: all three open, no span.
// - M8 a `format` mark, a step no Phase line closes. M6 at 09:00, before the window; a line not JSON; a line not a mark.
fn slots(dir: &Path) -> String {
    let slots = dir.join("slots");
    std::fs::create_dir_all(&slots).unwrap();
    let mark = |t0: &str, rest: &str| {
        format!(
            r#"{{"ev":"Hold","src":"rust","t0":"2026-12-01T{t0}Z",{rest},"pid":1,"slot":"wide"}}"#
        )
    };
    let now = [
        mark("10:01:20.000", r#""clone":"/c/diagram-backlog-b3","make":"builder-checks","step":"build","crates":["rust/guard"]"#),
        mark("10:10:10.000", r#""clone":"/c/diagram-backlog-b2","make":"builder-checks","step":"build","crates":["rust/gate/crates/measure"]"#).replace("wide", "small"),
        mark("10:20:00.000", r#""clone":"/c/diagram-backlog-check","make":"check-tier","step":"guard-cases","name":"l7r_guard""#),
        mark("10:35:00.000", r#""clone":"/c/diagram-backlog-check","make":"check-tier","step":"lint","crates":["rust/gate/crates/checks"]"#),
        mark("09:00:00.000", r#""clone":"/c/x","make":"quick","step":"build","crates":["rust/guard"]"#),
        mark("10:00:30.000", r#""clone":"/c/y","make":"quick","step":"build","crates":["rust/guard"]"#),
        mark("10:36:00.000", r#""clone":"/c/diagram-backlog-check","make":"check-tier","step":"format","crates":["rust/guard"]"#),
        "not json".to_owned(),
        r#"{"ev":"Other","t0":"2026-12-01T10:01:00Z"}"#.to_owned(),
    ];
    std::fs::write(slots.join("holds.jsonl"), now.join("\n") + "\n").unwrap();
    let old = mark(
        "10:03:00.000",
        r#""clone":"/c/x","make":"guard-edit","step":"tool-build","name":"l7r-gate""#,
    );
    std::fs::write(slots.join("holds.1.jsonl"), old + "\n").unwrap();
    slots.display().to_string()
}

#[test]
fn a_mark_no_phase_line_closes_is_a_span_from_its_take_to_the_kill() {
    let dir = common();
    let slots = slots(&dir);
    let got = run(&["--from", "2026-12-01T09:59", "--slots", &slots], &dir);
    assert_eq!(got.code, 0, "{}", got.stderr);
    let out = got.stdout;
    opens(&out, "window 2026-12-01T09:59:00Z .. 2026-12-01T11:00:00Z; 259 samples; 6 spans of 20 s or more\nholds: 7 marks; 2 closed by a Phase line, 1 killed (a span from its mark to the kill), 3 open (no Phase line, no kill in reach), 1 of a step no Phase line closes\n");
    has(&out, "\ntest build (builder) (killed)     1 wide 1                 1    5.50    5.50    5.50     3  4.00  9.50  2026-12-01T10:02:00 40s wide [guard]\n");
    // in ANY alone: A is wide beside it
    let alone = out.split("\nNO-WIDE: ").next().unwrap();
    let in_alone = alone.contains("(killed)     1 wide 1                 1");
    assert!(!in_alone, "{alone}");
    // the regression counts it in its group, `test build`
    has(&out, "\n  test build ");
    let burst = run(
        &[
            "--from",
            "2026-12-01T09:59",
            "--slots",
            &slots,
            "--at",
            "2026-12-01T10:02:00",
            "2026-12-01T10:02:00",
        ],
        &dir,
    );
    assert_eq!(
        burst.stdout,
        "10:02:00  9.50 rustc  3  coverage build workspace (lane gate) wide clone [gate,arbiter,c3,c4,c5,c6,c7,c8,c9,c10,c11,c12] +90s; test build (builder) (killed) wide -b3 [guard] +40s\n"
    );
    // no slot directory's marks: the line says so, no span added
    let empty = crate::checks::scratch("holders-slots");
    let none = run(
        &[
            "--from",
            "2026-12-01T09:59",
            "--slots",
            &empty.display().to_string(),
        ],
        &dir,
    )
    .stdout;
    has(&none, "; 5 spans of 20 s or more\nholds: 0 marks;");
}

// The guard cases' line closes their mark and is a span: `tests/hooks/guard-cases.sh` writes a `guard-cases` Phase line (name
// `l7r_guard`) at its end, so M4 above is closed by one of 10:20:00-10:20:40 in the tier's tree. That line is a wide holder's span, its
// kind `guard cases (tier)`; its `slot-wait` to 10:20:05 is its own, so it holds from 10:20:05: 35 s.
#[test]
fn a_guard_cases_line_closes_its_mark_and_is_a_wide_span() {
    let dir = common();
    std::fs::write(
        dir.join("l7r-events/470-z.jsonl"),
        concat!(
            r#"{"ev":"Phase","src":"rust","step":"guard-cases","t0":"2026-12-01T10:20:00.000Z","t1":"2026-12-01T10:20:40.000Z","make":"check-tier","clone":"/c/diagram-backlog-check","name":"l7r_guard"}"#,
            "\n",
            r#"{"ev":"Phase","src":"rust","step":"slot-wait","t0":"2026-12-01T10:20:00.000Z","t1":"2026-12-01T10:20:05.000Z","code":0,"make":"check-tier","clone":"/c/diagram-backlog-check"}"#,
            "\n"
        ),
    )
    .unwrap();
    let slots = slots(&dir);
    let got = run(&["--from", "2026-12-01T09:59", "--slots", &slots], &dir);
    assert_eq!(got.code, 0, "{}", got.stderr);
    let out = got.stdout;
    has(&out, "\nholds: 7 marks; 3 closed by a Phase line, 1 killed (a span from its mark to the kill), 2 open (no Phase line, no kill in reach), 1 of a step no Phase line closes\n");
    has(&out, "\nguard cases (tier) ");
    has(&out, " 35s wide [l7r_guard]\n");
}

// The dependents' compile is read: `check --dependents`' `cargo check` writes a `check` Phase line for each crate, so M9, a `check` mark
// at 10:38:00 in `-b4`, is closed by its line of 10:38:00-10:38:30 and read as a wide holder's span of 30 s, its kind
// `dependents check (builder)`.
#[test]
fn a_dependents_check_line_closes_its_mark_and_is_a_wide_span() {
    let dir = common();
    std::fs::write(
        dir.join("l7r-events/477-z.jsonl"),
        concat!(
            r#"{"ev":"Phase","src":"rust","step":"check","t0":"2026-12-01T10:38:00.000Z","t1":"2026-12-01T10:38:30.000Z","code":0,"make":"builder-checks","clone":"/c/diagram-backlog-b4","crates":["rust/gate/crates/task"]}"#,
            "\n"
        ),
    )
    .unwrap();
    let slots = slots(&dir);
    let mut holds = std::fs::read_to_string(Path::new(&slots).join("holds.jsonl")).unwrap();
    holds.push_str(r#"{"ev":"Hold","src":"rust","t0":"2026-12-01T10:38:00.000Z","clone":"/c/diagram-backlog-b4","make":"builder-checks","step":"check","crates":["rust/gate/crates/task"],"pid":1,"slot":"room"}"#);
    holds.push('\n');
    // M10, a `check` mark at 10:01:30 that no line closes, taken before the logs' first `check` line, as a mark is that was written
    // before the step had a line. It stays counted apart - never read as open, or as killed by the 9.50 at 10:02:00, within the 30 s
    // reach the closed `check` span gives it.
    holds.push_str(r#"{"ev":"Hold","src":"rust","t0":"2026-12-01T10:01:30.000Z","clone":"/c/diagram-backlog-b4","make":"builder-checks","step":"check","crates":["rust/gate/crates/land"],"pid":1,"slot":"wide"}"#);
    holds.push('\n');
    std::fs::write(Path::new(&slots).join("holds.jsonl"), holds).unwrap();
    let got = run(&["--from", "2026-12-01T09:59", "--slots", &slots], &dir);
    assert_eq!(got.code, 0, "{}", got.stderr);
    let out = got.stdout;
    has(&out, "\nholds: 9 marks; 3 closed by a Phase line, 1 killed (a span from its mark to the kill), 3 open (no Phase line, no kill in reach), 2 of a step no Phase line closes\n");
    has(&out, "\ndependents check (builder) ");
    has(&out, " 30s wide [task]\n");
}

// A kind read in two slots, a kind's two readings told apart, and the by-size line's `workspace`: a second builder's test build in
// `-b2`, on a wide slot after its `slot-wait`, before B and adding less, each of the tree's two waits matched to its own step; a
// builder's coverage build of 3 crates; and a lane gate's of 20.
#[test]
fn two_spans_of_a_kind_on_one_tree_and_each_coverage_build_size_are_read() {
    let dir = common();
    let twenty: Vec<String> = (1..=20).map(|i| format!("\"w{i}\"")).collect();
    let more = format!(
        r#"{{"ev":"Phase","step":"build","t0":"2026-12-01T10:06:00.000Z","t1":"2026-12-01T10:07:00.000Z","make":"builder-checks","clone":"/c/diagram-backlog-b2","crates":["rust/gate/crates/lane"]}}
{{"ev":"Phase","step":"slot-wait","t0":"2026-12-01T10:06:00.000Z","t1":"2026-12-01T10:06:20.000Z","make":"builder-checks","clone":"/c/diagram-backlog-b2"}}
{{"ev":"Phase","step":"cover-build","t0":"2026-12-01T10:22:00.000Z","t1":"2026-12-01T10:23:00.000Z","make":"crate-checks","clone":"/c/y","crates":["a","b","c"]}}
{{"ev":"Phase","step":"cover-build","t0":"2026-12-01T10:34:00.000Z","t1":"2026-12-01T10:35:00.000Z","make":"land","clone":"/c/z","crates":[{}]}}
"#,
        twenty.join(",")
    );
    std::fs::write(dir.join("l7r-events/472-z.jsonl"), more).unwrap();
    let got = run(&["--from", "2026-12-01T09:59"], &dir);
    assert_eq!(got.code, 0, "{}", got.stderr);
    let out = got.stdout;
    has(&out, "; 8 spans of 20 s or more\n");
    has(&out, "\ntest build (builder)             2 wide 1 small 1");
    has(&out, "\ncoverage build workspace (lane gate)     2 wide 2");
    has(&out, "\ncoverage build 1-9 crates (builder)");
    ends(
        &out,
        "  coverage builds by size: coverage build 1-9 crates (builder) 3 crates 1; coverage build workspace (lane gate) 12 crates 1; coverage build workspace (lane gate) workspace 1\n",
    );
}

// A mark with neither crates nor a name joins any line of its step (`build`: B's, closed), and a killed holder in the small slot is
// written `small`.
#[test]
fn a_nameless_mark_joins_its_step_and_a_killed_small_holder_is_small() {
    let dir = common();
    let slots = dir.join("slots");
    std::fs::create_dir_all(&slots).unwrap();
    std::fs::write(
        slots.join("holds.jsonl"),
        concat!(
            r#"{"ev":"Hold","src":"rust","t0":"2026-12-01T10:09:00.000Z","step":"build","pid":1,"slot":"wide"}"#,
            "\n",
            r#"{"ev":"Hold","src":"rust","t0":"2026-12-01T10:01:20.000Z","clone":"/c/diagram-backlog-b5","make":"builder-checks","step":"build","crates":["rust/guard"],"pid":1,"slot":"small"}"#,
            "\n"
        ),
    )
    .unwrap();
    let slots = slots.display().to_string();
    let got = run(&["--from", "2026-12-01T09:59", "--slots", &slots], &dir);
    assert_eq!(got.code, 0, "{}", got.stderr);
    has(&got.stdout, "\nholds: 2 marks; 1 closed by a Phase line, 1 killed (a span from its mark to the kill), 0 open (no Phase line, no kill in reach), 0 of a step no Phase line closes\n");
    let burst = run(
        &[
            "--from",
            "2026-12-01T09:59",
            "--slots",
            &slots,
            "--at",
            "2026-12-01T10:02:00",
            "2026-12-01T10:02:00",
        ],
        &dir,
    );
    has(
        &burst.stdout,
        "test build (builder) (killed) small -b5 [guard] +40s\n",
    );
}
