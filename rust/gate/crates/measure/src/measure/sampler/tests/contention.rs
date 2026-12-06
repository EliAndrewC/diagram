//! The sampler's loop with the other containers read through a stand-in `host-diag` and the builder count stepped (461 T230,
//! T231), its status naming the stepped count, and the report's lines beneath the table.

use serde_json::json;

use super::{put, report, verb, words, world};
use crate::measure::sampler::{host_diag, utc, work, DIR, PID};
use l7r_shared::builder_auto;

/// A stand-in `host-diag`: a script printing a reading of two scopes, this container's (its fixture `memory.current`, 8 GiB) and
/// one busy other, its CPU 3 cores a 10-second sample (its `usage_usec` up 30 s a run, counted in a file beside it; an io wait
/// alone is no busy container since 470 T144); the host's command is its first argument, which it ignores.
fn stand_in(dir: &std::path::Path) -> String {
    let path = dir.join("host-diag");
    put(
        &path,
        "#!/bin/sh\necho 'scope aaaaaaaaaaaaaaaaaaaa'\necho 'mem 8589934592'\necho 'scope bbbbbbbbbbbbbbbbbbbb'\necho 'mem 1000'\necho 'io full avg10=20.00 avg60=16.50 avg300=10.00 total=1'\nn=$(($(cat \"$0.n\" 2>/dev/null || echo 0) + 30000000)); echo $n > \"$0.n\"; echo \"usage_usec $n\"\n",
    );
    l7r_gate_core::write_executable(&path, &std::fs::read_to_string(&path).unwrap());
    path.to_string_lossy().into_owned()
}

#[test]
fn the_loop_reads_the_others_steps_the_count_down_and_takes_its_step_away_at_its_end() {
    let (dir, mut env) = world("others");
    env.host_diag = vec![stand_in(&dir)];
    env.max_s = 30;
    let mut at = 1_795_694_390;
    let mut clock = || {
        at += 10;
        at
    };
    let stepped = env.common.join(builder_auto::FILE);
    let mut during = None;
    work(&env, (77, 4242), &mut clock, &mut |_| {
        during = during.take().or_else(|| builder_auto::record(&env.common));
    });
    let first: serde_json::Value =
        serde_json::from_str(super::super::read(&env.samples()).lines().next().unwrap()).unwrap();
    assert_eq!(first["own_scope"], "aaaaaaaaaaaa");
    assert_eq!(
        first["others"],
        json!([{"id": "bbbbbbbbbbbb", "mem": 1000, "io_full": [20.0, 16.5, 10.0], "cpu_us": 30_000_000, "rbytes": 0, "wbytes": 0}])
    );
    assert_eq!(during.unwrap()["count"], 3);
    let log = super::super::read(&env.common.join(DIR).join("sampler.log"));
    assert!(log.contains("2026-11-26T12:00:20Z builders 4 -> 3 (ceiling 4): another container (bbbbbbbbbbbb) busy"), "{log}");
    // the sampler's end removed its pid file and its stepped count with it
    assert!(!stepped.exists() && !env.common.join(PID).exists());
    // the ceiling read from the tiers where no test names it: the coordinator's tree holds no record, so the default
    crate::layout_world::name_coordinator(&env.common, &dir.join("coordinator"));
    env.ceiling = None;
    assert_eq!(env.ceiling(), l7r_shared::builder_queue::BUILDERS);
}

#[test]
fn a_client_not_there_is_none_and_a_hang_is_unknown_on_time() {
    let (dir, mut env) = world("client");
    let there = stand_in(&dir);
    assert_eq!(host_diag(Some(&there)), vec![there.clone()]);
    assert!(host_diag(Some("")).is_empty() && host_diag(Some("0")).is_empty());
    assert!(host_diag(Some("/no/such/host-diag")).is_empty());
    let _ = host_diag(None);
    let none = super::super::host_reading(&env).unwrap_err();
    assert!(none.starts_with("no client ("), "{none}");
    let slow = dir.join("slow");
    l7r_gate_core::write_executable(&slow, "#!/bin/sh\nsleep 30\n");
    env.host_diag = vec![slow.to_string_lossy().into_owned()];
    env.host_timeout_ms = 200;
    assert_eq!(
        super::super::host_reading(&env),
        Err("timed out after 200 ms".to_owned())
    );
}

#[test]
fn status_names_the_stepped_count_and_the_report_shows_the_others_beneath_its_table() {
    let (_dir, env) = world("contention");
    let said = verb(&words(&["status"]), &env).stderr;
    assert!(
        said.contains("sampler: the builder count is not stepped (461 T231)"),
        "{said}"
    );
    put(
        &env.common.join(builder_auto::FILE),
        r#"{"count": 3, "ceiling": 4, "utc": "2026-11-26T12:00:10Z", "why": "another container busy"}"#,
    );
    let said = verb(&words(&["status"]), &env).stderr;
    assert!(said.contains("sampler: the builder count is stepped to 3 of 4 since 2026-11-26T12:00:10Z: another container busy"), "{said}");
    let row = |secs: u64, extra: serde_json::Value| {
        let mut r = json!({"utc": utc(1_795_694_400 + secs), "anon": 1, "held": [],
            "host": {"io_full": [1.0, 6.0, 5.0], "cpu_some": [1.0, 2.0, 3.0]}, "own": {"io_full": [1.0, 4.0, 4.0]}});
        for (k, v) in extra.as_object().unwrap() {
            r[k] = v.clone();
        }
        r.to_string()
    };
    let text = [
        row(
            0,
            json!({"others": [{"id": "bbbbbbbbbbbb", "io_full": [0.0, 16.5, 0.0], "mem": 1_073_741_824_u64}]}),
        ),
        row(
            10,
            json!({"others": [{"id": "bbbbbbbbbbbb", "io_full": [0.0, 2.5, 0.0], "cpu_cores": 0.5}, {"id": "cccccccccccc", "mem": 9_663_676_416_u64, "proc": 2_147_483_648_u64}],
                "shared": {"max": 10_737_418_240_u64, "used": 9_663_676_416_u64}}),
        ),
        row(
            20,
            // a shared cap read with no use (no `used`) counts no sample of it
            json!({"others_unknown": "host-diag: timed out after 5000 ms", "shared": {"max": 10_737_418_240_u64}}),
        ),
    ];
    put(&env.samples(), &text.join("\n"));
    put(
        &l7r_shared::lane_log::write::path(&env.common),
        &[
            json!({"utc": "2026-11-26T12:00:10Z", "event": "knob", "knob": "builders-auto", "from": "4", "to": "3", "why": "busy"}).to_string(),
            json!({"utc": "2026-11-26T13:00:00Z", "event": "knob", "knob": "builders-auto", "from": "3", "to": "4", "why": "later"}).to_string(),
            json!({"utc": "2026-11-26T12:00:10Z", "event": "knob", "knob": "hand-in-base", "why": "builders-auto named"}).to_string(),
        ]
        .join("\n"),
    );
    let out = report(&env, &[]);
    for want in [
        "    io full avg60: host 6.0 / 6.0 %, own 4.0 / 4.0 %, host over own 2.0 / 2.0 %",
        "    cpu some avg60: host 2.0 / 2.0 %, own - %, host over own - %",
        "2 seen; 1 samples unknown, the last: host-diag: timed out after 5000 ms",
        "    bbbbbbbbbbbb | 2 | 9.5 / 16.5 | 0.50 / 0.50 | 1.00",
        // 461 T256: process memory (anon + kernel) where read, never the file cache memory.current holds
        "    cccccccccccc | 1 | - | - | 2.00",
        "  the containers' shared memory cap (461 T256; anon + kernel of their slice): 1 samples, used 9.00 / 9.00 GiB median / max of 10.00, least room 1.00 GiB",
        "the lane log's builders-auto lines): 1\n    2026-11-26T12:00:10Z 4 -> 3: busy",
    ] {
        assert!(out.contains(want), "{want}\n{out}");
    }
    // samples from before 461 T230: no lines beneath
    put(
        &env.samples(),
        &json!({"utc": utc(1_795_694_400), "anon": 1, "held": []}).to_string(),
    );
    assert!(!report(&env, &[]).contains("host against own"));
}
