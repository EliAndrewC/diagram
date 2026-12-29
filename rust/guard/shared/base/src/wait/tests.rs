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

// A loop word is read only at a command position: prose before a sleep is no loop head.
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
// Asserts WAIT_BOUNDED_BY_PRODUCER.clause_escaped.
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
    // the guard's own clause is still a file watch, and gets no second one: a rewrite given back must not be refused
    for given in [&until, &whiles, &quoted] {
        assert!(file_watching_loop(given), "{given}");
        assert_eq!(proof_of_life(given, "w"), None, "{given}");
    }
    // ...and the whole command still parses, its clause escaped for the double quotes it stands in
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

// Catches the added quotes taking in what follows an unquoted pattern: `$(pgrep -f 1.87.0)` came back with its `)` quoted and no
// longer parsed, and a redirect or an option quoted with the pattern changed what is searched for.
// Asserts NO_POLLING.patterns_bracketed.
#[test]
fn an_unquoted_process_pattern_ends_at_its_word() {
    for (cmd, fixed) in [
        (
            "for p in $(pgrep -f 1.87.0); do echo $p; done",
            "for p in $(pgrep -f '[1].87.0'); do echo $p; done",
        ),
        ("(pgrep -f foo)", "(pgrep -f '[f]oo')"),
        ("echo `pgrep -f foo`", "echo `pgrep -f '[f]oo'`"),
        ("pgrep -f foo >/dev/null", "pgrep -f '[f]oo' >/dev/null"),
        ("pgrep -f foo>/tmp/a", "pgrep -f '[f]oo'>/tmp/a"),
        ("pgrep -f foo 2>/tmp/a", "pgrep -f '[f]oo' 2>/tmp/a"),
        ("pgrep -f foo\necho up", "pgrep -f '[f]oo'\necho up"),
        ("pgrep -f foo | wc -l", "pgrep -f '[f]oo' | wc -l"),
        ("pkill -f foo -u agent", "pkill -f '[f]oo' -u agent"),
        ("pgrep -f foo # why", "pgrep -f '[f]oo' # why"),
        ("pgrep -f foo\\|bar | wc", "pgrep -f '[f]oo|bar' | wc"),
        ("pgrep -f foo\\ bar; ls", "pgrep -f '[f]oo bar'; ls"),
        (
            "pgrep -f \"foo\\.a (b)\" >x",
            "pgrep -f \"[f]oo\\.a (b)\" >x",
        ),
    ] {
        assert_eq!(bracket_pattern(cmd).as_deref(), Some(fixed), "{cmd:?}");
        assert_eq!(bracket_pattern(fixed), None, "{fixed:?}");
    }
    assert_eq!(bracket_pattern("pgrep -f 2>/dev/null"), None);
    assert_eq!(bracket_pattern("pgrep -f $(cat p)"), None);
    assert_eq!(self_matching("x=$(pgrep -f foo)"), ["foo"]);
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
    // a quoted pattern of alternatives, read whole
    assert_eq!(
        self_matching("pkill -f 'wages\\?|paid|pay|fee|earn' 2>/dev/null; ls"),
        ["wages\\?|paid|pay|fee|earn"]
    );
    assert_eq!(self_matching("pgrep -f \"a;b&c\""), ["a;b&c"]);
    assert!(self_matching("pgrep -f '[a]lpha|[b]eta'").is_empty());
    // one letter: `[X]` holds the X it matches, so no bracket hides it
    assert_eq!(self_matching("pkill -f '[X]' ; sleep 1"), ["[X]"]);
    assert!(self_matching("pgrep -f \"$X\"").is_empty());
    assert!(self_matching("pgrep -f \"(\"").is_empty());
    assert!(self_matching("pgrep -f zzz").is_empty() || !self_matching("pgrep -f zzz").is_empty());
}

// Asserts WAIT_BOUNDED_BY_PRODUCER.wait_ceiling.
// Asserts WAIT_BOUNDED_BY_PRODUCER.clause_escaped.
#[test]
fn a_loop_gets_a_ceiling_once() {
    let until = add_ceiling("until grep -q x f; do sleep 1; done", WAIT_CEILING_S).unwrap();
    assert!(
        until.contains(" || { [ \"$(( $(date +%s) - ${KARO_WAIT_T0:=$(date +%s)} ))\" -ge 5400 ] && { echo \"WAIT TIMED OUT after 90 min")
    );
    let whiles = add_ceiling("while true; do sleep 1; done", 60).unwrap();
    assert!(whiles.contains(" -lt 60 ] || {"));
    assert_eq!(add_ceiling(&until, WAIT_CEILING_S), None);
    assert_eq!(add_ceiling("echo hi", WAIT_CEILING_S), None);
    assert!(add_ceiling("bash -c \"until x; do sleep 1; done\"", 60)
        .unwrap()
        .contains("[ \\\"\\$(( \\$(date +%s) - \\${KARO_WAIT_T0:=\\$(date +%s)} ))\\\" -ge 60 ]"));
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
    let d = karo_os::tempdir::TempDir::new("guard-wait");
    std::fs::write(d.join("r.sh"), "while true; do date; sleep 120; done\n").unwrap();
    assert_eq!(periodic(&bg("bash r.sh"), &d.to_string_lossy()), Some(120));
    // a loop in a script's single quotes is data, not its own; one an interpreter's -c runs, and double quotes, still count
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

// The variable that makes a child run read the loop.
const LOOP_CHILD: &str = "KARO_WAIT_QUOTE_IN_TIME";

// A file-watching loop whose condition holds a quote no later quote closes, then forty escapes: 2^40 tries for a backtracking search of
// quoted strings.
fn unclosed_loop() -> String {
    format!(
        "until grep -q it's {} /tmp/a.log; do sleep 5; done",
        "\\n".repeat(40)
    )
}

// The loop is read in a process of its own - this test run again as that process - under a deadline, a guess: the scan answers in
// milliseconds, where a backtracking search gives no answer in 10 s.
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

// A condition is neutralized as the pattern built here neutralizes it - each quoted string its body, its punctuation dropped - on every
// text to 4 characters over a double and a single quote, a backslash, a letter, a pipe and a character of two bytes (none of them a
// ceiling's, a proof's or a discarded stderr's, which the grammar drops first).
// Asserts NO_POLLING.patterns_bracketed.
// Asserts WAIT_BOUNDED_BY_PRODUCER.no_self_match.
#[test]
fn a_condition_is_neutralized_as_the_pattern_neutralized_it() {
    let quoted = karo_text::regex::build(r#"(?s)\\.|('[^']*'|"(?:\\.|[^"\\])*")"#).unwrap();
    let punct = karo_text::regex::build(r"[|<>;&]").unwrap();
    let texts = karo_os::testkit::texts_by(&["\"", "'", "\\", "a", "|", "é"], 4);
    for text in &texts {
        let want = quoted.replace_all(text, |c: &fancy_regex::Captures| {
            let Some(quoted) = c.get(1).map(|m| m.as_str()) else {
                return c[0].to_owned();
            };
            punct
                .replace_all(&quoted[1..quoted.len() - 1], "")
                .into_owned()
        });
        let got = super::cond_grammar(text);
        assert_eq!(got.as_deref(), Some(&*want), "{text:?}");
    }
}

// Run `script` under `shell -c` with `env`, the run's (status, stdout, stderr).
fn run_under(shell: &str, script: &str) -> (i32, String, String) {
    let out = std::process::Command::new("timeout")
        .args(["10", shell, "-c", script])
        .env_remove("KARO_WAIT_T0")
        .output()
        .unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    (
        out.status.code().unwrap_or(-1),
        text(&out.stdout),
        text(&out.stderr),
    )
}

// Only bash sets `$SECONDS`: under `sh -c` (dash) a ceiling that used it would print an error on every loop and never fire. The clause
// is POSIX, so it ends the wait under either shell.
// Asserts WAIT_BOUNDED_BY_PRODUCER.wait_ceiling.
#[test]
fn the_ceiling_fires_under_sh_as_under_bash() {
    let ceiled = add_ceiling("until false; do sleep 0.1; done; echo AFTER", 60).unwrap();
    let once = add_ceiling("until false; do exit 7; done", 60).unwrap();
    let whiles = add_ceiling("while true; do exit 7; done", 60).unwrap();
    let past = "KARO_WAIT_T0=1; ";
    let cases = [
        format!("{past}{ceiled}"),
        once,
        format!("{past}{whiles}"),
        whiles,
    ];
    for shell in ["sh", "bash"] {
        let (out, err) = codes_under(shell, &cases);
        assert_eq!((shell, err.as_str()), (shell, ""));
        assert!(out.contains("WAIT TIMED OUT") && !out.contains("AFTER"));
        assert_eq!((shell, codes(&out)), (shell, vec![4, 7, 4, 7]));
    }
}

// `scripts` run one after another by one `shell`, each in a subshell of its own so that its `exit` ends it alone, its exit code printed
// after it on a line opening `code `: what they printed, and their errors.
fn codes_under(shell: &str, scripts: &[String]) -> (String, String) {
    let each = scripts
        .iter()
        .map(|s| format!("(\n{s}\n)\necho \"code $?\"\n"));
    let (rc, out, err) = run_under(shell, &each.collect::<String>());
    assert_eq!(rc, 0, "{err}");
    (out, err)
}

// The exit codes [`codes_under`] printed.
fn codes(out: &str) -> Vec<i32> {
    let said = out.lines().filter_map(|l| l.strip_prefix("code "));
    said.map(|c| c.parse().unwrap()).collect()
}

// The ceiling's clause carries `$(`, which the grammar reads as a command substitution. It drops the guard's own clause first, so a
// ceiled file watch is still one.
// Asserts NO_POLLING.file_waits.
// Asserts WAIT_BOUNDED_BY_PRODUCER.wait_ceiling.
#[test]
fn a_ceiled_file_watch_is_still_a_file_watch() {
    let watch = "until grep -q X /tmp/a.log; do sleep 5; done";
    let ceiled = add_ceiling(watch, WAIT_CEILING_S).unwrap();
    assert!(ceiled.contains("WAIT TIMED OUT"));
    assert!(file_watching_loop(&ceiled));
}

// A wait whose escape gives a reason that holds the word `until`.
const FOR_WAIT: &str = r#"POLL_OK="retry turning on fixup-partial until the tools' build includes 468 T203" bash -c 'for i in $(seq 1 30); do out=$(make tiers SET="land-tier-checks=fixup-partial" REASON="the GM 2026-12-05, Validation re-runs only what the fix-up touched (468 T203)" 2>&1); case "$out" in *committed:*) echo "set after ${i} tries"; echo "$out" | tail -1 | cut -c1-200; exit 0;; esac; sleep 30; done; echo "still refused after 15 min"; echo "$out" | tail -2'"#;

// The script a command runs by `bash -c '...'`, its single-quoted string.
fn inner_script(cmd: &str) -> &str {
    let open = cmd.find("bash -c '").unwrap() + "bash -c '".len();
    &cmd[open..cmd.len() - 1]
}

// A `while` or `until` is read only at a command position: the word in a `POLL_OK`'s reason would take the `for` header's `; do` for its
// condition's end, and a ceiling written there is a syntax error (bash exit 2).
// Asserts WAIT_BOUNDED_BY_PRODUCER.wait_ceiling.
#[test]
fn a_for_loop_is_ceiled_in_its_body_never_its_header() {
    let ceiled = add_ceiling(FOR_WAIT, 60).unwrap();
    let script = inner_script(&ceiled);
    assert!(!script.contains("$(seq 1 30) ||"), "{script}");
    let (rc, _, err) = run_under("bash", &format!("bash -n -c {}", shell_quote(script)));
    assert_eq!((rc, err.as_str()), (0, ""));
    let looped = add_ceiling("for i in 1 2; do exit 7; done", 60).unwrap();
    let cases = [format!("KARO_WAIT_T0=1; {looped}"), looped.clone()];
    for shell in ["sh", "bash"] {
        let (out, _) = codes_under(shell, &cases);
        assert_eq!((shell, codes(&out)), (shell, vec![4, 7]));
    }
    assert_eq!(add_ceiling(&looped, 60), None);
}

// The words `until`, `while` and `for` in prose are no loop.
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

// A here-document's prose, each line one the loop or pattern readers would take for shell code.
const PROSE: &str = "cat > /tmp/n.md <<'EOF'\nIt's plain:\nwhile the lane runs, what to do is wait\nuntil [ -f /tmp/x ] is so, do; for x in y; do\n\
WAIT TIMED OUT\npgrep -f paid; pgrep -f \"make test\"\nEOF\n";

// Catches a guard's clause or a bracket written into the text of a file the command saves.
// Asserts WAIT_BOUNDED_BY_PRODUCER.wait_ceiling.
#[test]
fn a_here_documents_prose_is_left_as_written() {
    assert_eq!(add_ceiling(PROSE, 60), None);
    assert_eq!(proof_of_life(PROSE, "alive"), None);
    assert_eq!(bracket_pattern(PROSE), None);
    assert_eq!(scope_make_waits(PROSE, "own"), None);
    assert!(self_matching(PROSE).is_empty());
    assert!(!file_watching_loop(PROSE));
    let report = "cat > n <<E\nwhile [ $SECONDS -lt 600 ]; do sleep 60; done\nE";
    let input = json!({"command": report, "run_in_background": true});
    assert_eq!(periodic(&input, ""), None);
}

// Catches the command's own loop left without its clause, or given one escaped for a quote only the prose opens, because of a body
// beside it.
// Asserts WAIT_BOUNDED_BY_PRODUCER.wait_ceiling.
// Asserts WAIT_BOUNDED_BY_PRODUCER.clause_escaped.
#[test]
fn a_loop_after_a_here_document_is_ceiled_and_the_text_kept() {
    let own = "until [ -f /tmp/x ]; do sleep 1; done";
    for prose in [PROSE, "cat > n <<E\nan 8\" pipe\nE\n"] {
        let cmd = format!("{prose}{own}");
        assert!(file_watching_loop(&cmd));
        let proof = proof_of_life(&cmd, "alive").unwrap();
        let ceiled = add_ceiling(&proof, 60).unwrap();
        let alone = add_ceiling(&proof_of_life(own, "alive").unwrap(), 60).unwrap();
        assert_eq!(ceiled, format!("{prose}{alone}"));
    }
    // a pattern of the command's own is still matched against the whole text the process list shows
    let cmd = "cat > n <<E\npaid\nE\npgrep -f '[p]aid'";
    assert_eq!(self_matching(cmd), ["[p]aid"]);
    let program = "python3 - <<E\nrun('pkill -f paid')\nE";
    assert!(bracket_pattern(program).is_some());
}

// Catches a script a shell reads from a here-document losing its ceiling, or given one that does not parse.
// Asserts WAIT_BOUNDED_BY_PRODUCER.wait_ceiling.
#[test]
fn a_here_document_a_shell_runs_is_ceiled() {
    let body = "<<'E'\nwhile true; do exit 7; done\nfor i in 1; do exit 7; done\nE";
    let piped = body.replacen('\n', " | bash\n", 1);
    for cmd in [
        format!("bash {body}"),
        format!("timeout 5 sh -s {body}"),
        format!("cat {piped}"),
        format!("bash -c \"$(cat {body}\n)\""),
    ] {
        let ceiled = add_ceiling(&cmd, 60).unwrap();
        assert_eq!(ceiled.matches("exit 4").count(), 2, "{ceiled}");
        let (rc, _, err) = run_under("bash", &format!("bash -n <<'X_X'\n{ceiled}\nX_X"));
        assert_eq!((rc, err.as_str()), (0, ""), "{ceiled}");
    }
}

// Catches a clause put behind the condition's line end, where bash reads `&&` at a line's start: a syntax error.
// Asserts WAIT_BOUNDED_BY_PRODUCER.wait_ceiling.
#[test]
fn a_loop_whose_do_is_on_the_next_line_still_parses() {
    let ceiled = add_ceiling("while true\ndo exit 7; done", 60).unwrap();
    assert!(ceiled.starts_with("while true && {"), "{ceiled}");
    let cases = [format!("KARO_WAIT_T0=1; {ceiled}"), ceiled.clone()];
    let (out, _) = codes_under("bash", &cases);
    assert_eq!(codes(&out), [4, 7]);
}

// `script` as a shell's `-c` string in double quotes, or in single ones.
fn in_double(script: &str) -> String {
    let mut body = script.to_owned();
    for c in ['\\', '"', '$', '`'] {
        body = body.replace(c, &format!("\\{c}"));
    }
    format!("bash -c \"{body}\"")
}

fn in_single(script: &str) -> String {
    format!("bash -c '{script}'")
}

// Catches a ceiling escaped for one quote where its loop stands in two, or none, or in single quotes round double ones: a syntax error
// in the shell that runs it, where the loop itself runs.
// Asserts WAIT_BOUNDED_BY_PRODUCER.wait_ceiling.
// Asserts WAIT_BOUNDED_BY_PRODUCER.clause_escaped.
#[test]
fn a_ceiling_is_escaped_for_every_quote_round_its_loop() {
    let after = ":; until false; do exit 7; done";
    let first = "while true; do exit 7; done";
    let each = "for i in 1; do exit 7; done";
    let mut cases = Vec::new();
    for script in [after, first, each] {
        let two = in_double(&in_double(script));
        cases.extend([
            in_double(script),
            in_double(&two),
            in_double(&in_single(script)),
            in_single(&in_double(script)),
            two,
        ]);
    }
    // a quote in a comment or a here-document's text opens nothing, at any level
    cases.push(in_single(&format!(": # an 8\" pipe\n{after}")));
    cases.push(in_double(&format!(
        "cat > /dev/null <<E\n8\" pipe\nE\n{after}"
    )));
    // a substitution's text is code again, whatever quote holds it, and the quote goes on behind it
    cases.push(format!("bash -c \"$(cat <<'E'\n{after}\nE\n)\""));
    cases.push(format!("bash -c \": $( (echo a) ); {after}\""));
    for cmd in &cases {
        let ceiled = add_ceiling(cmd, 60).unwrap();
        let past = format!("export KARO_WAIT_T0=1; {ceiled}");
        let (out, err) = codes_under("bash", &[ceiled.clone(), past]);
        assert_eq!((codes(&out), err.as_str()), (vec![7, 4], ""), "{ceiled}");
    }
}

// Catches the guard's own rewrite, given back as a new call, read as a busy wait because its clauses are escaped.
// Asserts NO_POLLING.file_waits.
// Asserts WAIT_BOUNDED_BY_PRODUCER.proof_of_life.
// Asserts WAIT_BOUNDED_BY_PRODUCER.clause_escaped.
#[test]
fn a_rewritten_file_watch_is_still_one_inside_any_quotes() {
    let watch = "until grep -q X /tmp/a.log; do sleep 5; done";
    let one = in_double(watch);
    for cmd in [in_double(&one), in_single(&one), one] {
        let proof = proof_of_life(&cmd, "/bin/false").unwrap();
        let (rc, _, err) = run_under("bash", &format!("{proof} 2>/dev/null"));
        assert_eq!((rc, err.as_str()), (3, ""), "{proof}");
        let ceiled = add_ceiling(&proof, 60).unwrap();
        assert!(file_watching_loop(&ceiled), "{ceiled}");
        assert_eq!(proof_of_life(&ceiled, "/bin/false"), None, "{ceiled}");
    }
}

// Catches the watched file's variable escaped where the command leaves it to an outer shell: the shell that runs the loop has none of
// that name, and the check is asked of no file.
// Asserts WAIT_BOUNDED_BY_PRODUCER.proof_of_life.
// Asserts WAIT_BOUNDED_BY_PRODUCER.clause_escaped.
#[test]
fn the_file_checked_is_expanded_by_the_shell_that_expands_the_condition() {
    let outer = r#"F=/tmp/no-such.log; bash -c "until [ -s $F ]; do sleep 5; done""#;
    let quoted = r#"F=/tmp/no-such.log; bash -c "until [ -s \"$F\" ]; do sleep 5; done""#;
    let inner = in_double("F=/tmp/no-such.log; until [ -s \"$F\" ]; do sleep 5; done");
    let nested = in_double(&inner);
    let plain = "F=/tmp/no-such.log; until [ -s \"$F\" ]; do sleep 5; done";
    for cmd in [outer, quoted, &inner, &nested, plain] {
        let proof = proof_of_life(cmd, "! echo").unwrap();
        let (rc, out, _) = run_under("bash", &proof);
        assert_eq!((rc, out.as_str()), (3, "/tmp/no-such.log\n"), "{proof}");
    }
    // a path the grammar read past a quoted mark is not in the condition as it stands, and is taken as read
    let proof = proof_of_life("until [ -s \"/tmp/a&b.log\" ]; do sleep 5; done", "w").unwrap();
    assert!(proof.contains("{ w \"/tmp/ab.log\" || exit 3"), "{proof}");
}

// Catches a file watch refused as a busy wait because the path, or the string sought, stands in the escaped quotes of the string round
// the loop (S2069), and its proof of life asked of a file the running shell does not watch.
// Asserts NO_POLLING.file_waits.
// Asserts WAIT_BOUNDED_BY_PRODUCER.proof_of_life.
#[test]
fn a_file_watch_is_read_as_the_shell_that_runs_it_is_given_it() {
    let set = "D=/tmp; F=/tmp/no-such.log";
    for cond in [
        r#"grep -q x "$F""#,
        "grep -q x $F",
        r#"grep -q x "/tmp/no-such.log""#,
        r#"grep -q "a b|c" "${F}""#,
        r#"grep -q x "$D"/no-such.log"#,
        r#"[ -s "$F" ] || grep -q "x" "$F""#,
    ] {
        let plain = format!("{set}; until {cond} 2>/dev/null; do sleep 5; done");
        let one = in_double(&plain);
        for cmd in [in_double(&one), in_single(&one), one, plain] {
            assert!(file_watching_loop(&cmd), "{cmd}");
            let proof = proof_of_life(&cmd, "! echo").unwrap();
            let (rc, out, _) = run_under("bash", &proof);
            assert_eq!((rc, out.as_str()), (3, "/tmp/no-such.log\n"), "{proof}");
        }
    }
    let outer = r#"F=/tmp/a.log; bash -c "x=1; until grep -q x \"$F\"; do sleep 5; done""#;
    assert!(file_watching_loop(outer));
    assert!(file_watching_loop(&in_double(
        "while read l < \"/tmp/in\"; do :; done"
    )));
}

// Catches a wait on no file let through because the marks between two escaped strings were read as one string's text.
// Asserts NO_POLLING.busy_waits.
#[test]
fn a_wait_on_no_file_is_none_in_escaped_quotes_either() {
    for cond in [
        r#"[ -s "$A" ] && curl -s "$B""#,
        r#"cat "$A" | grep -q "x""#,
        r#"grep -q "$(cat x)" "$A""#,
        r#"curl -s "$B""#,
    ] {
        let plain = format!("x=1; until {cond}; do sleep 5; done");
        for cmd in [in_double(&plain), in_double(&in_double(&plain)), plain] {
            assert!(!file_watching_loop(&cmd), "{cmd}");
        }
    }
}

// `script` as a shell's input by a here-document, its word unquoted, written so that the shell it is handed to reads `script`.
fn in_body(word: &str, script: &str) -> String {
    let mut body = script.to_owned();
    for c in ['\\', '$', '`'] {
        body = body.replace(c, &format!("\\{c}"));
    }
    format!("bash <<{word}\n{body}\n{word}")
}

// Catches a ceiling in an unquoted here-document's body whose elapsed time the outer shell works out before the loop runs, a constant 0
// that never fires: each command is run with the clock's start set where only the loop's own shell sees it.
// Asserts WAIT_BOUNDED_BY_PRODUCER.wait_ceiling.
// Asserts WAIT_BOUNDED_BY_PRODUCER.clause_escaped.
#[test]
fn a_ceiling_in_an_expanded_here_document_is_worked_out_by_the_loops_own_shell() {
    for script in [
        "KARO_WAIT_T0=1; until false; do exit 7; done",
        "KARO_WAIT_T0=1; while true; do exit 7; done",
        "KARO_WAIT_T0=1; for i in 1; do exit 7; done",
    ] {
        let one = in_body("E", script);
        for cmd in [
            in_body("F", &one),
            in_double(&one),
            in_single(&one),
            in_body("F", &in_double(script)),
            in_body("F", &in_single(script)),
            one.replacen("bash <<E", "cat <<-E | bash", 1),
            one.replacen("bash <<E", "bash <<'E'", 1),
            one.replacen("bash <<E", "bash <<\\E", 1),
            format!("bash -c \"$(cat <<E\n{script}\nE\n)\""),
            // a body, a here-string or a shift before it opens nothing round it
            format!("cat > /dev/null <<E; cat > /dev/null <<'F'\n8\" $(echo ')')\nEE\nE\nit's\nF\n{one}"),
            format!("cat <<<G > /dev/null; : $((1<<2)) \"$((1<<2))\" $( (echo a) )\n{one}"),
            format!("bash <<F\n: $((1<<2)) \"it's\" \\\n8\n{script}\nF"),
            // the word behind blanks ends no body, and behind tabs a dashed one alone
            format!("bash <<F\n: \"\n  F\n\tF\n\"\n{script}\nF"),
            format!("bash <<-F\n: \"\n  F\n\"\n{script}\n\tF"),
            one,
        ] {
            let ceiled = add_ceiling(&cmd, 60).unwrap();
            let (out, err) = codes_under("bash", &[ceiled.clone()]);
            assert_eq!((codes(&out), err.as_str()), (vec![4], ""), "{ceiled}");
        }
    }
}

// Catches a clause escaped in a here-document's `$(...)`, which the outer shell runs itself, and a watched file's variable escaped where
// that shell expands it.
// Asserts WAIT_BOUNDED_BY_PRODUCER.proof_of_life.
// Asserts WAIT_BOUNDED_BY_PRODUCER.clause_escaped.
#[test]
fn a_clause_in_an_expanded_here_document_keeps_what_the_outer_shell_runs() {
    let run = "bash <<E\necho '$(KARO_WAIT_T0=1; until false; do exit 7; done)'\nE";
    let (_, out, err) = run_under("bash", &add_ceiling(run, 60).unwrap());
    assert!(out.starts_with("WAIT TIMED OUT"), "{out}{err}");
    let watch = "F=/tmp/no-such.log; bash <<E\nuntil [ -s \"$F\" ]; do sleep 5; done\nE";
    let inner = in_body(
        "E",
        "F=/tmp/no-such.log; until [ -s \"$F\" ]; do sleep 5; done",
    );
    let sought = in_body(
        "E",
        &in_double(
            "F=/tmp/no-such.log; until grep -q \"a b\" \"$F\" 2>/dev/null; do sleep 5; done",
        ),
    );
    for cmd in [watch, &inner, &sought] {
        assert!(file_watching_loop(cmd), "{cmd}");
        let proof = proof_of_life(cmd, "! echo").unwrap();
        let (rc, out, _) = run_under("bash", &proof);
        assert_eq!((rc, out.as_str()), (3, "/tmp/no-such.log\n"), "{proof}");
    }
}

// Catches `'it'\''s ...'` read unlike the shell, so that a `|` of the quoted text is read as a pipe of the condition.
#[test]
fn a_pipe_inside_a_word_with_a_quote_in_it_is_neutralized() {
    let got = super::cond_grammar(r"grep -q 'it'\''s a|b' f");
    assert_eq!(got.as_deref(), Some(r"grep -q it\'s ab f"));
}
