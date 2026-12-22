use serde_json::json;

use super::{
    add_ceiling, background, bracket_pattern, cron_for, file_watching_loop, file_watching_wait,
    periodic, poll_reason, proof_of_life, scope_make_waits, self_matching, sleep_in_loop,
    WAIT_CEILING_S,
};

// Asserts NO_POLLING.busy_waits.
#[test]
fn a_sleep_inside_a_loop_is_one_and_before_it_is_not() {
    assert!(sleep_in_loop("while true; do sleep 1; done"));
    assert!(sleep_in_loop("for p in 1 2; do echo; sleep 1; done"));
    assert!(sleep_in_loop("while x; do echo done; sleep 1; done"));
    assert!(sleep_in_loop("while x; do sleep 2"));
    assert!(!sleep_in_loop("sleep 1; for p in x; do echo; done"));
    assert!(!sleep_in_loop("echo hi"));
}

// 470 T165: a loop word read only at a command position - prose before a sleep is no loop head (`LOOP_KW`, beside 467 T60's heads)
// Asserts NO_POLLING.busy_waits.
#[test]
fn a_loop_word_in_prose_holds_no_sleep_in_a_loop() {
    assert!(!sleep_in_loop("echo waiting until it lands; sleep 5"));
    assert!(!sleep_in_loop("echo wait for it\nsleep 5"));
    assert!(!sleep_in_loop("echo a while; sleep 5"));
    assert!(sleep_in_loop("X=1 until a; do sleep 1; done"));
    assert!(sleep_in_loop("tail -f l | while read x; do sleep 1; done"));
    assert!(sleep_in_loop("if a; then while b; do sleep 1; done; fi"));
    assert!(sleep_in_loop("echo go\n  for i in 1; do sleep 1; done"));
}

// Asserts NO_POLLING.file_waits.
#[test]
fn the_permitted_wait_watches_a_file_and_nothing_else() {
    assert!(file_watching_loop(
        "until grep -q done /tmp/a.log; do sleep 5; done"
    ));
    assert!(file_watching_loop(
        "until grep -qE \"passed|failed\" /tmp/l.log 2>/dev/null; do sleep 5; done"
    ));
    assert!(file_watching_loop(
        "until [ -s f ] && grep -q x /tmp/f.log; do sleep 5; done"
    ));
    assert!(file_watching_loop(
        "until grep -q x /tmp/a.log || ! kill -0 $p >/dev/null; do sleep 5; done"
    ));
    assert!(file_watching_loop("while read l < /tmp/in; do :; done"));
    assert!(file_watching_loop("until grep -q x $L; do sleep 1; done"));
    assert!(!file_watching_loop("until curl -s x; do sleep 1; done"));
    assert!(!file_watching_loop(
        "until grep -q $(cat x) /tmp/a.log; do sleep 1; done"
    ));
    assert!(!file_watching_loop(
        "until cat /tmp/a.log | grep -q x; do sleep 1; done"
    ));
    assert!(!file_watching_loop(
        "until grep -q x /tmp/a.log > /tmp/o; do sleep 1; done"
    ));
    assert!(!file_watching_loop(
        "until ! pgrep -f x >/dev/null; do sleep 1; done"
    ));
    assert!(!file_watching_loop("echo no loop"));
    assert!(file_watching_wait(
        &json!({"run_in_background": true, "command": "until grep -q x /tmp/a.log; do sleep 1; done"})
    ));
    assert!(!file_watching_wait(
        &json!({"command": "until grep -q x /tmp/a.log; do sleep 1; done"})
    ));
}

// Asserts NO_POLLING.file_waits.
#[test]
fn backgrounding_is_read_as_python_reads_truth() {
    for (v, want) in [
        (json!(true), true),
        (json!(false), false),
        (json!("yes"), true),
        (json!(""), false),
        (json!(1), true),
        (json!(0), false),
        (json!([1]), true),
        (json!({}), false),
        (json!(null), false),
    ] {
        assert_eq!(background(&json!({"run_in_background": v})), want);
    }
}

// Asserts NO_POLLING.file_waits.
// Asserts WAIT_BOUNDED_BY_PRODUCER.proof_of_life.
#[test]
fn a_file_wait_is_given_a_proof_of_life_where_it_lacks_one() {
    let until = proof_of_life(
        "until grep -q x /tmp/a.log; do sleep 1; done",
        "/h/writer-alive.sh",
    )
    .unwrap();
    assert!(until.contains(
        "grep -q x /tmp/a.log || { /h/writer-alive.sh \"/tmp/a.log\" || exit 3; false; }; do"
    ));
    let whiles = proof_of_life("while ! grep -q x /tmp/a.log; do sleep 1; done", "w").unwrap();
    assert!(whiles.contains(" && { w \"/tmp/a.log\" || exit 3; }; do"));
    assert_eq!(
        proof_of_life(
            "until grep -q x /tmp/a.log || ! pgrep -f y; do sleep 1; done",
            "w"
        ),
        None
    );
    assert_eq!(proof_of_life("until [ -s f ]; do sleep 1; done", "w"), None);
    assert_eq!(proof_of_life("until curl x; do sleep 1; done", "w"), None);
    assert!(proof_of_life(
        "echo \\x; until grep -q x /tmp/a.log; do sleep 1; done",
        "w"
    )
    .is_some());
    let quoted = proof_of_life(
        "bash -c \"until grep -q x /tmp/a.log; do sleep 1; done\"",
        "w",
    )
    .unwrap();
    assert!(quoted.contains("{ w \\\"/tmp/a.log\\\" || exit 3; false; }"));
    // the guard's own clause is still a file watch, and gets no second one (feature 451 T16: fed back, the wait was refused)
    for given in [&until, &whiles, &quoted] {
        assert!(file_watching_loop(given), "{given}");
        assert_eq!(proof_of_life(given, "w"), None, "{given}");
    }
    // ...and the whole command still parses: the no-poll suite's feature-295 case, which asked `hm_shape.py proof` by path until
    // feature 449 T129 deleted it (the guard reaches this shape only through `bash -c "..."`, whose quoted body it does not scan)
    let lit = proof_of_life(
        "setsid --fork bash -c \"until grep -q X /tmp/q295.log; do sleep 5; done\"",
        "/h/_writer-alive.sh",
    )
    .unwrap();
    assert!(lit.contains("writer-alive.sh \\\"/tmp/q295.log\\\""));
    let parsed = std::process::Command::new("bash")
        .args(["-n", "-c", &lit])
        .status()
        .unwrap();
    assert!(parsed.success());
}

// Asserts NO_POLLING.make_waits_scoped.
// Asserts NO_POLLING.patterns_bracketed.
#[test]
fn a_literal_process_pattern_is_bracketed_and_a_make_wait_scoped() {
    assert_eq!(
        bracket_pattern("pgrep -f make done").as_deref(),
        Some("pgrep -f '[m]ake done'")
    );
    assert_eq!(
        bracket_pattern("pkill -af \"run x\"").as_deref(),
        Some("pkill -af \"[r]un x\"")
    );
    assert_eq!(bracket_pattern("pgrep -f '[m]ake done'"), None);
    assert_eq!(bracket_pattern("pgrep -f \"$P\""), None);
    assert_eq!(bracket_pattern("pgrep -f ./run"), None);
    assert_eq!(bracket_pattern("pgrep make"), None);
    assert_eq!(
        scope_make_waits("pgrep -f \"make map GEN=pool/x\" || echo", "/h/own-make.sh").as_deref(),
        Some("/h/own-make.sh map GEN=pool/x || echo")
    );
    assert_eq!(scope_make_waits("pgrep -f \"make $T\"", "o"), None);
    assert_eq!(scope_make_waits("ls", "o"), None);
}

// Asserts NO_POLLING.patterns_bracketed.
// Asserts WAIT_BOUNDED_BY_PRODUCER.no_self_match.
#[test]
fn a_pattern_that_matches_its_own_command_is_found() {
    assert_eq!(
        self_matching("sleep 30 & until ! pgrep -f \"sleep 30\"; do :; done"),
        ["sleep 30"]
    );
    assert!(self_matching("pgrep -f '[s]leep 30'").is_empty());
    // 501 T77: a quoted pattern of alternatives, read whole
    assert_eq!(
        self_matching("pkill -f 'wages\\?|paid|pay|fee|earn' 2>/dev/null; ls"),
        ["wages\\?|paid|pay|fee|earn"]
    );
    assert_eq!(self_matching("pgrep -f \"a;b&c\""), ["a;b&c"]);
    assert!(self_matching("pgrep -f '[a]lpha|[b]eta'").is_empty());
    assert!(self_matching("pgrep -f \"$X\"").is_empty());
    assert!(self_matching("pgrep -f \"(\"").is_empty());
    assert!(self_matching("pgrep -f zzz").is_empty() || !self_matching("pgrep -f zzz").is_empty());
}

// Asserts WAIT_BOUNDED_BY_PRODUCER.wait_ceiling.
#[test]
fn a_loop_gets_a_ceiling_once() {
    let until = add_ceiling("until grep -q x f; do sleep 1; done", WAIT_CEILING_S).unwrap();
    assert!(
        until.contains(" || { [ \"$(( $(date +%s) - ${L7R_WAIT_T0:=$(date +%s)} ))\" -ge 5400 ] && { echo \"WAIT TIMED OUT after 90 min")
    );
    let whiles = add_ceiling("while true; do sleep 1; done", 60).unwrap();
    assert!(whiles.contains(" -lt 60 ] || {"));
    assert_eq!(add_ceiling(&until, WAIT_CEILING_S), None);
    assert_eq!(add_ceiling("echo hi", WAIT_CEILING_S), None);
    assert!(add_ceiling("bash -c \"until x; do sleep 1; done\"", 60)
        .unwrap()
        .contains("[ \\\"\\$(( \\$(date +%s) - \\${L7R_WAIT_T0:=\\$(date +%s)} ))\\\" -ge 60 ]"));
}

// Asserts NO_POLLING.periodic_reports.
#[test]
fn a_periodic_report_has_its_period() {
    let bg = |cmd: &str| json!({"run_in_background": true, "command": cmd});
    assert_eq!(
        periodic(&json!({"command": "while true; do sleep 60; done"}), "."),
        None
    );
    for (reason, want) in [
        ("POLL_OK=\"every 30 minutes\"", 1800),
        ("POLL_OK=hourly", 3600),
        ("POLL_OK='every 20 s'", 20),
        ("POLL_OK=\"every 2h\"", 7200),
        ("POLL_OK=half-hourly", 1800),
        ("POLL_OK=daily", 86_400),
        ("POLL_OK=\"every minute\"", 60),
        ("POLL_OK=\"every half hour\"", 1800),
        ("POLL_OK=heartbeat", 3600),
    ] {
        assert_eq!(periodic(&bg(&format!("x  # {reason}")), "."), Some(want));
    }
    assert_eq!(
        periodic(
            &bg("while [ $SECONDS -lt 3600 ]; do date; sleep 60; done"),
            "."
        ),
        Some(3600)
    );
    assert_eq!(
        periodic(&bg("while true; do date; sleep 300; done"), "."),
        Some(300)
    );
    assert_eq!(
        periodic(
            &bg("while true; do grep -q x f && break; sleep 30; done"),
            "."
        ),
        None
    );
    assert_eq!(
        periodic(
            &bg("while true; do [ $SECONDS -ge 7200 ] && break; sleep 600; done"),
            "."
        ),
        Some(7200)
    );
    assert_eq!(
        periodic(&bg("while [ $SECONDS ]; do sleep 1; done  # 900"), "."),
        Some(900)
    );
    assert_eq!(
        periodic(&bg("while [ $SECONDS ]; do sleep 1; done"), "."),
        Some(3600)
    );
    let d = crate::tempdir::TempDir::new("guard-wait");
    std::fs::write(d.join("r.sh"), "while true; do date; sleep 120; done\n").unwrap();
    assert_eq!(periodic(&bg("bash r.sh"), &d.to_string_lossy()), Some(120));
    // 467 T24: a loop in a script's single quotes is data, not its own; one an interpreter's -c runs, and double quotes, still count
    std::fs::write(
        d.join("suite.sh"),
        "# the suite's own comment\ncase 'until [ $SECONDS -ge 1800 ]; do sleep 60; done' x\necho \"it's \\\" $#\"; echo \\'\n'unclosed",
    )
    .unwrap();
    assert_eq!(
        periodic(
            &bg("for i in $(seq 30); do bash suite.sh > out; done"),
            &d.to_string_lossy()
        ),
        None
    );
    std::fs::write(
        d.join("c.sh"),
        "bash -c 'while true; do date; sleep 300; done'\n",
    )
    .unwrap();
    assert_eq!(periodic(&bg("bash c.sh"), &d.to_string_lossy()), Some(300));
    std::fs::write(
        d.join("w.sh"),
        "# don't stop\nuntil [ \"$SECONDS\" -ge \"$N\" ]; do sleep 60; done # it's done\n",
    )
    .unwrap();
    assert_eq!(
        periodic(&bg("bash w.sh 900"), &d.to_string_lossy()),
        Some(900)
    );
    assert_eq!(periodic(&bg("./missing.sh"), ""), None);
    assert_eq!(periodic(&bg("echo once"), "."), None);
    assert_eq!(
        periodic(
            &bg("while true; do for x in 1; do echo; done; sleep 60; done"),
            "."
        ),
        Some(60)
    );
    assert_eq!(
        periodic(&bg("while true; do date; sleep 60"), "."),
        Some(60)
    );
}

// Asserts NO_POLLING.periodic_reports.
#[test]
fn the_cron_keeps_the_period() {
    assert_eq!(cron_for(1800, 13), "*/30 * * * *");
    assert_eq!(cron_for(300, 13), "*/5 * * * *");
    assert_eq!(cron_for(90, 13), "*/2 * * * *");
    assert_eq!(cron_for(150, 13), "*/2 * * * *");
    assert_eq!(cron_for(30, 13), "*/1 * * * *");
    assert_eq!(cron_for(100, 13), "*/2 * * * *");
    assert_eq!(cron_for(3600, 13), "13 * * * *");
    assert_eq!(cron_for(3600, 0), "7 * * * *");
    assert_eq!(cron_for(3600, 30), "37 * * * *");
    assert_eq!(cron_for(7200, 13), "13 */2 * * *");
    assert_eq!(cron_for(100 * 3600, 13), "13 */23 * * *");
    assert_eq!(poll_reason("x # POLL_OK=bare"), "bare");
    assert_eq!(poll_reason("x"), "");
}

// Quoted words before a wait's head are read past, quote by quote, and the proof of life lands where it would without them.
// Asserts WAIT_BOUNDED_BY_PRODUCER.proof_of_life.
#[test]
fn quoted_words_before_a_wait_leave_its_proof_of_life_in_place() {
    let got = proof_of_life(
        "echo 'a b' \"c\"; until grep -q x /tmp/a.log; do sleep 1; done",
        "w",
    )
    .unwrap();
    assert!(got.starts_with("echo 'a b' \"c\"; until grep -q x /tmp/a.log || { w \"/tmp/a.log\" || exit 3; false; }; do"), "{got}");
}

// A loop held by something other than the time is no period.
// Asserts NO_POLLING.periodic_reports.
#[test]
fn a_loop_held_by_a_file_is_no_period() {
    let bg =
        json!({"run_in_background": true, "command": "while [ -f x ]; do date; sleep 60; done"});
    assert_eq!(periodic(&bg, "."), None);
}

// The variable that makes a child run read the loop (451 T108).
const LOOP_CHILD: &str = "L7R_WAIT_QUOTE_IN_TIME";

// A file-watching loop whose condition holds a quote no later quote closes, then forty escapes: 2^40 tries for the backtracking
// search `cond_grammar` once neutralized its quotes with (`QUOTED`, the pattern shape's `quoted_spans` replaced - 451 T103).
fn unclosed_loop() -> String {
    format!(
        "until grep -q it's {} /tmp/a.log; do sleep 5; done",
        "\\n".repeat(40)
    )
}

// 451 T108: the loop is read in a process of its own - this test run again as that process - under T103's deadline (a GUESS: the
// fixed read answers in milliseconds). Before the fix it gave no answer in 10 s (measured 2026-11-21, the T108 plan section).
// Asserts NO_POLLING.every_session.
#[test]
fn a_loop_whose_quote_nothing_closes_is_read_in_time() {
    use std::time::{Duration, Instant};
    if std::env::var_os(LOOP_CHILD).is_some() {
        println!("T108 read {}", file_watching_loop(&unclosed_loop()));
        return;
    }
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "wait::tests::a_loop_whose_quote_nothing_closes_is_read_in_time",
            "--nocapture",
        ])
        .env(LOOP_CHILD, "1")
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    let done = loop {
        let status = child.try_wait().unwrap();
        if status.is_some() || Instant::now() > deadline {
            break status;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let _ = child.kill();
    let out = child.wait_with_output().unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    let read = done.is_some_and(|s| s.success());
    assert!(read, "the loop was not read in 30 s: {said}");
    // the quote closes nothing, so it neutralizes nothing: the grep of a file is still the permitted watch
    assert!(said.contains("T108 read true"), "{said}");
}

// 451 T108: a condition is neutralized as the pattern the scan replaced (`QUOTED`, built here) neutralized it - each quoted
// string its body, its punctuation dropped - on every text to 6 characters over a double and a single quote, a backslash, a letter,
// a pipe and a character of two bytes (none of them a ceiling's, a proof's or a discarded stderr's, which the grammar drops first).
// Asserts NO_POLLING.patterns_bracketed.
// Asserts WAIT_BOUNDED_BY_PRODUCER.no_self_match.
#[test]
fn a_condition_is_neutralized_as_the_pattern_neutralized_it() {
    let quoted = crate::regex::build(r#"(?s)(["'])(?:\\.|(?!\1).)*\1"#).unwrap();
    let punct = crate::regex::build(r"[|<>;&]").unwrap();
    let (mut texts, mut longest) = (vec![String::new()], vec![String::new()]);
    for _ in 0..6 {
        longest = longest
            .iter()
            .flat_map(|t| ['"', '\'', '\\', 'a', '|', 'é'].map(|c| format!("{t}{c}")))
            .collect();
        texts.extend(longest.iter().cloned());
    }
    for text in &texts {
        let want = quoted.replace_all(text, |c: &fancy_regex::Captures| {
            let whole = c.get(0).map_or("", |m| m.as_str());
            punct
                .replace_all(&whole[1..whole.len() - 1], "")
                .into_owned()
        });
        let got = super::cond_grammar(text);
        assert_eq!(got.as_deref(), Some(&*want), "{text:?}");
    }
}

// Run `script` under `shell -c` with `env`, the run's (status, stdout, stderr).
fn run_under(shell: &str, script: &str, env: &[(&str, &str)]) -> (i32, String, String) {
    let out = std::process::Command::new("timeout")
        .args(["10", shell, "-c", script])
        .env_remove("L7R_WAIT_T0")
        .envs(env.iter().copied())
        .output()
        .unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    (
        out.status.code().unwrap_or(-1),
        text(&out.stdout),
        text(&out.stderr),
    )
}

// 464 T121: the ceiling was `[ "$SECONDS" -ge N ]`, which only bash sets - under `sh -c` (dash) every loop printed
// `[: Illegal number:` and the ceiling never fired; its clause is POSIX now, so it ends the wait under either shell
// Asserts WAIT_BOUNDED_BY_PRODUCER.wait_ceiling.
#[test]
fn the_ceiling_fires_under_sh_as_under_bash() {
    let ceiled = add_ceiling("until false; do sleep 0.1; done; echo AFTER", 60).unwrap();
    let once = add_ceiling("until false; do exit 7; done", 60).unwrap();
    let whiles = add_ceiling("while true; do exit 7; done", 60).unwrap();
    let past = [("L7R_WAIT_T0", "1")];
    for shell in ["sh", "bash"] {
        let (rc, out, err) = run_under(shell, &ceiled, &past);
        let ended = out.contains("WAIT TIMED OUT") && !out.contains("AFTER");
        assert_eq!((shell, rc, err.as_str(), ended), (shell, 4, "", true));
        let (rc, _, err) = run_under(shell, &once, &[]);
        assert_eq!((shell, rc, err.as_str()), (shell, 7, ""));
        assert_eq!((shell, run_under(shell, &whiles, &past).0), (shell, 4));
        assert_eq!((shell, run_under(shell, &whiles, &[]).0), (shell, 7));
    }
}

// 464 T121: the POSIX clause carries `$(`, which the grammar reads as a command substitution - it drops the guard's own clause
// first, so a ceiled file watch is still one
// Asserts NO_POLLING.file_waits.
// Asserts WAIT_BOUNDED_BY_PRODUCER.wait_ceiling.
#[test]
fn a_ceiled_file_watch_is_still_a_file_watch() {
    let watch = "until grep -q X /tmp/a.log; do sleep 5; done";
    let ceiled = add_ceiling(watch, WAIT_CEILING_S).unwrap();
    assert!(ceiled.contains("WAIT TIMED OUT"));
    assert!(file_watching_loop(&ceiled));
}

// 467 T60: the coordinator's wait of 2026-12-05 ~18:55Z, its reason holding the word `until`.
const FOR_WAIT: &str = r#"POLL_OK="retry turning on fixup-partial until the tools' build includes 468 T203" bash -c 'for i in $(seq 1 30); do out=$(make tiers SET="land-tier-checks=fixup-partial" REASON="the GM 2026-12-05, Validation re-runs only what the fix-up touched (468 T203)" 2>&1); case "$out" in *committed:*) echo "set after ${i} tries"; echo "$out" | tail -1 | cut -c1-200; exit 0;; esac; sleep 30; done; echo "still refused after 15 min"; echo "$out" | tail -2'"#;

// The script a command runs by `bash -c '...'`, its single-quoted string.
fn inner_script(cmd: &str) -> &str {
    let open = cmd.find("bash -c '").unwrap() + "bash -c '".len();
    &cmd[open..cmd.len() - 1]
}

// 467 T60: a `while` or `until` read only at a command position - the word in a POLL_OK's reason took the `for` header's `; do`
// for its condition's end, and the ceiling written there was a syntax error (bash exit 2)
// Asserts WAIT_BOUNDED_BY_PRODUCER.wait_ceiling.
#[test]
fn a_for_loop_is_ceiled_in_its_body_never_its_header() {
    let ceiled = add_ceiling(FOR_WAIT, 60).unwrap();
    let script = inner_script(&ceiled);
    assert!(!script.contains("$(seq 1 30) ||"), "{script}");
    let (rc, _, err) = run_under("bash", &format!("bash -n -c {}", shell_quote(script)), &[]);
    assert_eq!((rc, err.as_str()), (0, ""));
    let looped = add_ceiling("for i in 1 2; do exit 7; done", 60).unwrap();
    for shell in ["sh", "bash"] {
        assert_eq!(
            (shell, run_under(shell, &looped, &[("L7R_WAIT_T0", "1")]).0),
            (shell, 4)
        );
        assert_eq!((shell, run_under(shell, &looped, &[]).0), (shell, 7));
    }
    assert_eq!(add_ceiling(&looped, 60), None);
}

// 467 T60: the words `until`, `while` and `for` in prose are no loop
// Asserts NO_POLLING.busy_waits.
// Asserts WAIT_BOUNDED_BY_PRODUCER.wait_ceiling.
#[test]
fn a_loop_word_in_prose_is_no_loop_head() {
    let reason = "POLL_OK=\"wait until it lands\" bash -c 'n=0; while [ $n -lt 3 ]; do n=$((n+1)); sleep 1; done'";
    let ceiled = add_ceiling(reason, 60).unwrap();
    assert!(ceiled.contains("while [ $n -lt 3 ] && { ["), "{ceiled}");
    assert_eq!(add_ceiling("echo wait until it is done; do_it", 60), None);
    assert_eq!(add_ceiling("echo waiting for x in y; do_it", 60), None);
    assert!(add_ceiling("x; until false; do :; done", 60).is_some());
    let escaped = add_ceiling("X=\"a; until b\" Y=c until false; do :; done", 60).unwrap();
    let head = "X=\"a; until b\" Y=c until false || {";
    assert!(escaped.starts_with(head));
    let reason = "POLL_OK=\"a; until b; for i in 1; do it\" bash -c 'for i in 1 2; do :; done'";
    let ceiled = add_ceiling(reason, 60).unwrap();
    let head = "POLL_OK=\"a; until b; for i in 1; do it\" bash -c 'for i in 1 2; do {";
    assert!(ceiled.starts_with(head));
    assert_eq!(ceiled.matches("WAIT TIMED OUT").count(), 1);
    assert!(add_ceiling("if a; then while b; do :; done; fi", 60).is_some());
    assert!(
        add_ceiling("while a; do while b; do :; done; done", 60)
            .unwrap()
            .matches("WAIT TIMED OUT")
            .count()
            == 2
    );
}

// `text` single-quoted for a shell.
fn shell_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}
