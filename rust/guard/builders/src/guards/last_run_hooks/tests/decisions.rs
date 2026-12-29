// What `last-run.sh` decides, asked on values: one `bash` a test sources the real script, which then starts nothing, and calls its
// decisions with the readings - the code, the locks, the pauses, git - given as shell functions of the test's own. What git and the
// kernel really say is `e2e`'s.

use karo_os::tempdir::TempDir;

// What `body` prints in an empty directory, the script sourced ahead of it. Its environment is a PATH alone, so no knob of the check
// these tests run in is one of theirs.
fn told(tag: &str, body: &str) -> String {
    let dir = TempDir::new(&format!("last-run-{tag}"));
    let script = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../scripts/gates/last-run.sh"
    );
    let out = std::process::Command::new("bash")
        .args(["--norc", "-c", &format!("source '{script}'\n{body}")])
        .current_dir(dir.path())
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap())
        .output()
        .unwrap();
    let said = String::from_utf8(out.stdout).unwrap();
    format!("{said}{}", String::from_utf8_lossy(&out.stderr))
}

// Each line `body` prints beside the line expected of it.
fn check(tag: &str, body: &str, expected: &[&str]) {
    let said = told(tag, body);
    assert_eq!(said.lines().collect::<Vec<_>>(), expected);
}

// Catches a goal that may write, a flag that runs nothing or reads other rules, or a new run asked for by name, answered from an old
// run; and a hand-in begun beside another goal, which would hold it to its call.
// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
// Asserts CHECK_OUTLIVES_ITS_CALL.hand_in_followed.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.last_output_answers.
#[test]
fn the_words_say_what_is_kept_what_is_make_s_own_and_what_is_refused() {
    check(
        "words",
        r#"
        of() { read_words "$@"; echo "$how|$goals|$at|$own|$crates|$hand|$other"; }
        of builder-checks CRATE='a b'
        CRATE=c of rust-test RUST_OWN=HEAD
        of -C /t rust-test
        of -sk --no-print-directory --directory=/t -j 2 rust-test
        of -C/t -j rust-test --jobs=3 -j4 --jobs 5
        of -k rust-test builder-checks FRESH=
        of builder-done T=T06 FRESH=1
        for words in '' 'rust-test other' '-f Makefile rust-test' '-n rust-test' 'rust-test FRESH=1' '--file=x rust-test' 'CRATE=a'; do
          read_words $words; echo "$how"
        done
        of builder-done builder-checks T=T06
        of other builder-done T=T06
        "#,
        &[
            "check|builder-checks|.||a b||",
            "check|rust-test|.|HEAD|c||",
            "check|rust-test|/t||||",
            "check|rust-test|/t||||",
            "check|rust-test|/t||||",
            "check|rust-test builder-checks|.||||",
            "check|builder-done|.|||1|",
            "make",
            "make",
            "make",
            "make",
            "make",
            "make",
            "make",
            "refused|builder-done|.|||1|builder-checks",
            "refused||.|||1|other",
        ],
    );
}

// One guard's suite is followed and never kept; what records, bundles or drops a wording must be make's own, or a second verdict in the
// same words would be answered and never written.
// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
#[test]
fn a_guard_s_suite_is_followed_and_its_target_s_other_forms_are_make_s_own() {
    check(
        "guard-suite",
        r#"
        of() { read_words "$@"; echo "$how|$unkept"; }
        of guard-messages SUITE=shell-check-hooks
        of guard-messages SUITE=a BUNDLE= KEY=
        of guard-messages
        of guard-messages SUITE=
        for w in KEY=k BUNDLE=1 PRUNE=1 REHEAD=1; do of guard-messages SUITE=a $w; done
        BUNDLE=1 of guard-messages SUITE=a
        of rust-test BUNDLE=1
        "#,
        &[
            "check|1", "check|1", "make|", "make|", "make|", "make|", "make|", "make|", "make|",
            "check|",
        ],
    );
}

// A green asked again with its crates in another order, or one named twice, must not run whole again; a value make itself works out is
// read as it was typed.
// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.last_output_answers.
#[test]
fn crates_in_another_order_or_named_twice_are_the_same_ask() {
    check(
        "order",
        r#"
        hand=''
        for crates in 'b a  c' 'a b c' 'c b a b' '$(word 2,b a)'; do in_order "$crates"; echo; done
        hand=1; in_order 'b a'; echo
        hand=''
        knobs() { [ -z "${CRATE:-}" ] || echo CRATE; }
        PWD=/t
        asked_as rust-test CRATE='b a'
        CRATE='b a' asked_as rust-test
        "#,
        &[
            "a b c",
            "a b c",
            "a b c",
            "$(word 2,b a)",
            "b a",
            "/t",
            "rust-test",
            "CRATE=a\\ b",
            "/t",
            "rust-test",
            "CRATE=a\\ b",
        ],
    );
}

// A builder the runner starts carries the launcher's own names for its binary, set anew at each `karo-gate.sh` call, and `make
// rust-test` exports its fresh-run knob empty: neither is another check. The escape the plan review's asks read is.
// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.last_output_answers.
#[test]
fn the_launcher_s_own_variables_are_no_knob_of_a_check() {
    check(
        "knobs",
        r#"
        export KARO_GATE_BUILD=x KARO_GATE_FRESH=/b KARO_GATE_STARTED=/b KARO_GATE_TREE=t KARO_GATE_KEPT=k KARO_RUST_FRESH='' OTHER=1
        knobs
        export KARO_GATE_OWN_BUILD=1 KARO_RUST_FRESH=1 KARO_TESTS_X=1 BUILDER_COVER=1 DEFER_FORM_OK=why ONLY=x CRATE=a RUST_OWN=r
        echo $(knobs)
        "#,
        &["BUILDER_COVER CRATE DEFER_FORM_OK KARO_GATE_OWN_BUILD KARO_RUST_FRESH KARO_TESTS_X ONLY RUST_OWN"],
    );
}

// The brief of the next builder quotes it.
// Asserts CHECK_OUTLIVES_ITS_CALL.resumed_builder_told.
#[test]
fn the_command_is_told_as_it_can_be_asked_again() {
    check(
        "command",
        r#"
        knobs() { [ -z "${BUILDER_COVER:-}" ] || echo BUILDER_COVER; }
        top=$PWD
        BUILDER_COVER=1 command_asked builder-checks 'CRATE=b a'
        cd /
        command_asked -C .. rust-test
        "#,
        &[
            "BUILDER_COVER=1 make builder-checks 'CRATE=b a'",
            "cd / && make -C .. rust-test",
        ],
    );
}

// The words of a hand-in are its own alone, a message exported among them: a knob another version of the script wrote is dropped.
// Asserts CHECK_OUTLIVES_ITS_CALL.hand_in_followed.
#[test]
fn a_hand_in_s_words_hold_what_was_exported_for_it_and_no_knob_of_a_check() {
    check(
        "hand-words",
        r#"
        hand=1
        export MSG=$'a\n\nDecisions: none' BUILDER_LINT=1 KARO_GATE_STARTED=1
        PWD=/t
        asked_as builder-done T=T06
        printf 'T=T06\nKARO_GATE_STARTED=1\nCRATE=a\n' | hand_words
        "#,
        &[
            "/t",
            "builder-done",
            "T=T06",
            "MSG=a",
            "",
            "Decisions: none",
            "T=T06",
        ],
    );
}

// The hand-in's apply onto staging may lay another version of the script in the tree, whose names differ: the next ask finds its run by
// what it says, the newest of two, and one in other words is refused only while one is under way.
// Asserts CHECK_OUTLIVES_ITS_CALL.hand_in_followed.
#[test]
fn a_hand_in_is_found_by_its_own_words_and_one_in_other_words_while_it_lives() {
    check(
        "hands",
        r#"
        lives() { [[ " $live " == *" ${1##*/} "* ]]; }
        asked='T=T06' live=''
        mkdir -p live/check live/old live/new live/other
        own_hand_in live
        printf 'T=T06\nKARO_GATE_STARTED=1\n' > live/old/hand
        echo T=T06 > live/new/hand
        echo T=T07 > live/other/hand
        touch -d 2026-01-01 live/old/hand
        own_hand_in live
        other_hand_in live live/new
        echo living
        live='new other'
        other_hand_in live live/new
        "#,
        &["live/none", "live/new", "living", "T=T07"],
    );
}

// The code read as each of `codes` in turn, `red` a read that fails.
const READINGS: &str = r#"
    code() {
      local now rest
      { read -r now; mapfile -t rest; } < codes
      printf '%s\n' "${rest[@]}" > codes
      [ "$now" != red ] || return 1
      echo "$now"
    }
    sleep() { slept=" after $1 s"; }
"#;

// A git call that fails on a busy machine must not pass for code that moved; a rewrite of the checks' own under way is looked at again;
// and an ask's own reading is its first look, never made twice, and its second where that cannot be read.
// Asserts CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone.
#[test]
fn a_run_s_code_has_moved_only_where_two_looks_or_the_ask_say_so() {
    let body = r#"
        mkdir run
        of() {
          echo "$1" > run/state; printf '%s\n' $2 > codes; slept=''
          if stands run "${3:-}"; then echo "stands$slept"; else echo "moved$slept"; fi
        }
        of old old
        of old 'new old'
        of old 'new new'
        of old 'red red'
        of old 'new red'
        of old new old
        of old red new
        of old old new
        of old new new
        of unread new
    "#;
    check(
        "stands",
        &format!("{READINGS}{body}"),
        &[
            "stands",
            "stands after 2 s",
            "moved after 2 s",
            "stands",
            "stands after 2 s",
            "stands",
            "moved after 2 s",
            "stands after 2 s",
            "moved after 2 s",
            "stands",
        ],
    );
}

// The checks say their own rewrite of the code once: a read that fails there is tried again, or it is not known what the run checks.
// Asserts CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone.
#[test]
fn the_state_a_check_says_is_read_three_times_before_it_is_unread() {
    let body = r#"
        state() { code; }
        for reads in 'x' 'red x' 'red red x' 'red red red x'; do
          printf '%s\n' $reads > codes; slept=''
          state_said; echo "$?$slept"
        done
    "#;
    check(
        "state",
        &format!("{READINGS}{body}"),
        &[
            "x",
            "0",
            "x",
            "0 after 1 s",
            "x",
            "0 after 1 s",
            "1 after 1 s",
        ],
    );
}

// Catches a run started over though it stands, one answered though its code moved, one stopped under the call that reads it, and an end
// told twice.
// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
// Asserts CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone.
#[test]
fn an_ask_follows_tells_leaves_stops_or_begins_by_how_the_last_run_stands() {
    check(
        "pick",
        r#"
        lives() { [[ $is == *live* ]]; }
        followed() { [[ $is == *read-by-a-call* ]]; }
        stands() { [[ $is != *moved* ]]; }
        of() {
          is=$1 again=${2:-} run=${1// /-}; echo code > "$run/state"
          [[ $is != *ended* ]] || echo 2 > "$run/rc"
          [[ $is != *given* ]] || : > "$run/given"
          [[ $is != *unread* ]] || echo unread > "$run/state"
          printf '%s: ' "$is${again:+, asked again}"; pick "$run" code
        }
        mkdir none live live-unread live-moved live-moved-read-by-a-call ended ended-moved ended-given ended-unread
        of none
        of live
        of 'live unread'
        of 'live moved'
        of 'live moved read-by-a-call'
        of ended
        of 'ended moved'
        of 'ended given'
        of 'ended unread'
        of ended 1
        of live 1
        "#,
        &[
            "none: new",
            "live: follow",
            "live unread: follow",
            "live moved: stop",
            "live moved read-by-a-call: left",
            "ended: over",
            "ended moved: stop",
            "ended given: new",
            "ended unread: new",
            "ended, asked again: new",
            "live, asked again: follow",
        ],
    );
}

// The run's own watch ends it only where no call follows it and its code moved, and never signals group 0 or 1.
// Asserts CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone.
#[test]
fn a_run_is_stopped_only_unread_and_moved_and_by_its_own_group() {
    check(
        "stopped",
        r#"
        kill() { echo "kill $*"; }
        [ "$(type -t kill)" = function ] || exit
        mkdir run
        flock() { return "$held"; }
        lives() { [ -n "$live" ]; }
        live=1 held=0
        for pid in 0 1 -5 x ''; do echo "$pid" > run/pid; stopped run; done
        echo 99999999 > run/pid
        live=''; stopped run
        live=1; echo ends; stopped run
        held=1; echo holds on; stopped run
        stopped() { echo stopped; }
        followed() { return "$by"; }
        stands() { return "$still"; }
        echo looks
        by=0 still=1; looked run
        by=1 still=0; looked run
        by=1 still=1; looked run
        "#,
        &[
            "ends",
            "kill -TERM -- -99999999",
            "holds on",
            "kill -TERM -- -99999999",
            "kill -KILL -- -99999999",
            "looks",
            "stopped",
        ],
    );
}

// A green over text that moved is asked once more, since something in the check may read it; a red is told as it ended.
// Asserts CHECK_OUTLIVES_ITS_CALL.unread_edit_stops_no_run.
#[test]
fn a_followed_end_is_told_by_what_moved_beside_its_code() {
    check(
        "told",
        r#"
        mkdir run; echo code > run/state; echo text > run/beside
        side() { echo "$now"; }
        now=text; told_as run 0; told_as run 2
        now=other; told_as run 0; told_as run 2
        echo unread > run/state; told_as run 0
        "#,
        &["whole", "whole", "green", "red", "unread"],
    );
}

// Catches a green `builder-checks` that already asked the moved documents again run a second time over the same files, as 38 of 174 tasks
// met it on 2026-12-28; and the same word taken for a red, for another goal's green, or from a script that says no green stands.
// The last row is of a project with none of our scripts, whose answer is the script's beside this one.
// Asserts CHECK_OUTLIVES_ITS_CALL.unread_edit_stops_no_run.
// Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
#[test]
fn a_followed_green_kept_for_the_files_as_they_stand_is_not_asked_again() {
    check(
        "answered",
        r#"
        mkdir -p run scripts/gates; echo code > run/state; echo text > run/beside
        side() { echo other; }
        says() { echo "[ \"\$1\" = stands ] && echo '$1'" > scripts/gates/builder-green.sh; }
        goals=builder-checks
        told_as run 0
        says stands; told_as run 0; told_as run 2
        goals=rust-test; told_as run 0
        goals=builder-checks; says 0a1b2c; told_as run 0
        says stands; mkdir kept; mv scripts/gates/* kept/; beside=$PWD/kept; told_as run 0
        "#,
        &["green", "whole", "red", "green", "green", "whole"],
    );
}

// A run cut, or one whose tree moved under it, must answer no later ask.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.last_output_answers.
#[test]
fn a_run_is_kept_for_the_code_it_left_unless_it_was_cut_or_its_tree_moved() {
    check(
        "kept-by",
        r#"
        mkdir run; echo fine > run/part; echo code > run/state; echo text > run/beside
        key() { printf '%s+%s' "$1" "$2"; }
        hand='' unkept='' c=code s=text
        of() { printf '%s: ' "$1"; kept_by run "$2" "$c" "$s"; echo; }
        of green 0; of red 2; of signal 143
        c=new; of 'code moved' 0; c=code
        s=new; of 'text moved' 0; s=text
        hand=1; of hand-in 0; hand=''
        unkept=1; of "a guard's suite" 0; unkept=''
        echo 'make: *** [Makefile:2: x] Terminated' > run/part; of cut 2
        echo fine > run/part; : > run/state; c=''; of 'no state' 0; c=code
        echo code > run/state; rm run/beside; s=''; of 'nothing beside' 0
        "#,
        &[
            "green: code+text",
            "red: code+text",
            "signal: ",
            "code moved: ",
            "text moved: ",
            "hand-in: ",
            "a guard's suite: ",
            "cut: ",
            "no state: ",
            "nothing beside: ",
        ],
    );
}

// The kept output is printed with its run's exit, and said to the guard once a call; the escape and a hand-in are never answered so. A
// red, a hand-in's too, leaves a line of its own, that of an output asked for again named apart.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.last_output_answers.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.red_output_given_whole.
#[test]
fn a_kept_output_answers_with_its_exit_and_leaves_the_guard_a_line() {
    check(
        "kept",
        r#"
        store=. k=K id=toolu_1 again='' hand='' goals=rust-test
        (kept); echo "none: $?"
        echo two FAILED > K.log; echo 2 > K.rc
        touch -d 2026-01-02T03:04:05Z K.log
        (kept); echo "$?"
        cat said-toolu_1
        again=1; (kept); echo "again: $?"
        hand=1; said 2 K.log; mapfile -t lines < said-toolu_1; echo ${#lines[@]}
        goals=builder-done; red red 0 K.log; red red 1 K.log; id=''; red red 1 K.log; tail -n +3 said-toolu_1
        "#,
        &[
            "none: 0",
            "two FAILED",
            "2",
            "rust-test\t2\t2026-01-02T03:04:05Z\t./K.log",
            "read\trust-test\t2\t2026-01-02T03:04:05Z\t./K.log",
            "again: 0",
            "2",
            "red\tbuilder-done\t1\t2026-01-02T03:04:05Z\tK.log",
        ],
    );
}

// The outputs past the newest are dropped, oldest first, each with what stands beside it, and none while they are few.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.last_output_answers.
#[test]
fn the_oldest_outputs_past_the_kept_count_are_dropped() {
    check(
        "drop",
        r#"
        KEEP=2
        drop_old .; ls
        for n in 3 1 4 2; do for f in $n.log $n.rc $n.ran; do echo > $f; touch -d "2026-01-0$n" $f; done; done
        drop_old .; echo *
        drop_old .; echo *
        "#,
        &["3.log 3.ran 3.rc 4.log 4.ran 4.rc"; 2],
    );
}

// The two steps' processor time is the shell's and its programs', and a gate built before it knew the word writes the lines without it.
// Asserts GATE_TIME_ATTRIBUTED.parts_with_total.
#[test]
fn a_run_s_own_steps_are_logged_with_their_processor_time() {
    check(
        "logged",
        r#"
        times() { printf '0m0.010s 0m0,004s\n1m2.500s 0m0.000s\n'; }
        spent at; echo "$ms"
        top=$PWD at=. goals='rust-test decide' beside=$PWD/kept
        logged 1,2 a; echo "no gate: $?"
        mkdir -p scripts/gates
        gate() { printf '#!/bin/sh\necho "$*"\n%s\n' "$1" > scripts/gates/karo-gate.sh; chmod +x scripts/gates/karo-gate.sh; }
        gate 'exit 0'; logged 62514,7 a b | sed "s,$top,TOP,"
        gate 'case "$*" in *--cpu*) exit 2; esac'; logged 62514,7 a b | sed "s,$top,TOP,"
        gate 'echo "told $KARO_PROJECT_TREE"'; mv scripts/gates kept; (logged 1,2 a) | sed "s,$top,TOP,"
        "#,
        &[
            "62514",
            "no gate: 0",
            "measure event-log phase --root TOP --src gate --make rust-test --cpu 62.514,0.007 a b",
            "measure event-log phase --root TOP --src gate --make rust-test --cpu 62.514,0.007 a b",
            "measure event-log phase --root TOP --src gate --make rust-test a b",
            "measure event-log phase --root TOP --src gate --make rust-test --cpu 0.001,0.002 a",
            "told TOP",
        ],
    );
}

// The run's pid is waited for without a program a look, and a run that ended with none written is waited for no longer.
// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
#[test]
fn a_run_s_pid_is_waited_for_while_it_lives() {
    check(
        "pid",
        r#"
        mkdir run gone
        lives() { echo asked >> asks; [ "$1" = run ]; }
        (read -rt 0.2 < <(:; exec sleep 1); echo 77 > run/pid) &
        pid_of run; echo "$pid"
        pid_of gone; echo "none: $pid"
        mapfile -t asks < asks; echo "${#asks[@]}"
        "#,
        &["77", "none: ", "2"],
    );
}

// Catches a tree handed on at the same commit given the plan-review answer of the task it held before, since T= may be left out.
// Asserts BUILDER_TREES_FROM_POOL.task_left_out.
// Asserts EXPENSIVE_RUN_NOT_REPEATED.last_output_answers.
#[test]
fn a_plan_review_asked_in_the_same_words_is_another_once_the_tree_is_held_for_another_task() {
    check(
        "held-for",
        r#"
        mkdir -p git/worktrees/b1; echo ../.. > git/worktrees/b1/commondir
        dir=$PWD/git/worktrees/b1 top=/t/b1 hand=''
        pool() { echo '{"trees":[{"tree":"/t/b2","feature":"9","tasks":["T9"]},{"tree":"/t/b1","feature":"9","tasks":["'$1'"]}]}' > git/builder-pool.json; }
        goals=decide
        asked_as decide | tail -n +2
        pool T1; asked_as decide | tail -n +2
        pool T2; asked_as decide | tail -n +2
        echo "$PWD/git" > git/worktrees/b1/commondir; asked_as decide | tail -n +2
        goals=rust-test; asked_as rust-test | tail -n +2
        "#,
        &[
            "decide",
            "decide",
            r#"["9",["T1"]]"#,
            "decide",
            r#"["9",["T2"]]"#,
            "decide",
            r#"["9",["T2"]]"#,
            "rust-test",
        ],
    );
}

// `b` builds on `a` and `d`; `c` stands apart; `a/in` stands in a directory of its own under `a`. A check of `a` reads `b`, built on it,
// and `d`, which `b` builds on; a `rust-test` of it reads `a` alone.
// Asserts CHECK_OUTLIVES_ITS_CALL.unread_edit_stops_no_run.
#[test]
fn a_crate_the_check_neither_names_nor_builds_is_set_apart() {
    check(
        "apart",
        r#"
        mkdir -p rust/a/in rust/b rust/c rust/d
        for name in a c d a/in; do printf '[package]\nname = "x"\n' > "rust/$name/Cargo.toml"; done
        printf '[package]\nname = "b"\n[dependencies]\na = { path = "../a" }\nd = { path = "../d" }\n' > rust/b/Cargo.toml
        printf '[workspace]\n' > rust/Cargo.toml
        all=$(printf '%s\n' rust/Cargo.toml rust/a/Cargo.toml rust/a/in/Cargo.toml rust/b/Cargo.toml rust/c/Cargo.toml rust/d/Cargo.toml rust/gone/Cargo.toml)
        of() { goals=$1 crates=$2; echo "$1 $2:"; apart_of <<< "$all"; }
        of builder-checks a
        of rust-test rust/a
        of rust-test a/in
        of builder-checks 'c gone'
        of builder-checks ''
        echo none; apart_of < /dev/null
        "#,
        &[
            "builder-checks a:",
            "rust/a/in",
            "rust/c",
            "rust-test rust/a:",
            "rust/a/in",
            "rust/b",
            "rust/c",
            "rust/d",
            "rust-test a/in:",
            "rust/b",
            "rust/c",
            "rust/d",
            "builder-checks c gone:",
            "builder-checks :",
            "none",
        ],
    );
}

// What the checks read as text alone stands beside the code: a plan section, a process note, a crate's own notes. A setting does not,
// nor does a file placed nowhere, nor one whose name has another character where a placed one has its dot: an awk that reads the escape
// out of the pattern takes any character there, and warns on the answer (main r720).
// Asserts CHECK_OUTLIVES_ITS_CALL.unread_edit_stops_no_run.
#[test]
fn a_file_is_code_unless_it_is_placed_beside_it() {
    check(
        "among",
        r#"
        aside rust/c
        files=$(printf '%s\n' specs/x/plan.md docs/process/x.md rust/a/CLAUDE.md rust/a/guide/1.md rust/c/src/lib.rs .settings/x.json rust/cc/lib.rs rust/a/x.md rust/a/CLAUDE-md rust/a/guide/1-md new Makefile)
        echo beside:; among "${BESIDE[@]}" <<< "$files"
        echo settings:; among .settings <<< "$files"
        echo code:; among "${CODE[@]}" <<< "$files"
        "#,
        &[
            "beside:",
            "specs/x/plan.md",
            "docs/process/x.md",
            "rust/a/CLAUDE.md",
            "rust/a/guide/1.md",
            "rust/c/src/lib.rs",
            "settings:",
            ".settings/x.json",
            "code:",
            ".settings/x.json",
            "rust/cc/lib.rs",
            "rust/a/x.md",
            "rust/a/CLAUDE-md",
            "rust/a/guide/1-md",
            "new",
            "Makefile",
        ],
    );
}

// A first tier's check stands before a later part of one that is green, never before a red; one from before the time asked is another
// task's, and one whose words were never written down is passed over.
// Asserts CHECK_OUTLIVES_ITS_CALL.resumed_builder_told.
#[test]
fn the_last_kept_check_is_the_first_tier_s_or_a_later_red() {
    check(
        "last",
        r#"
        for run in 'part rust-test 0' 'whole builder-checks 2' 'later rust-test 0' 'red rust-test 2'; do
          read -r name goal rc <<< "$run"
          echo "$goal" > "$name.ran"; echo "$rc" > "$name.rc"
        done
        of() { last_of "$@"; echo "${found:-none}"; }
        of 0
        of 0 '1100.5 part.rc' '1101.5 torn.rc'
        of 0 '1300.5 later.rc' '1100.5 part.rc' '1200.5 whole.rc'
        of 0 '1300.5 later.rc' '1400.5 red.rc' '1200.5 whole.rc'
        of 1201.9 '1300.5 later.rc' '1200.5 whole.rc'
        "#,
        &["none", "part.rc", "whole.rc", "red.rc", "later.rc"],
    );
}

// The brief of the next builder rests on it: a check told as standing over code that moved would be handed in unchecked.
// Asserts CHECK_OUTLIVES_ITS_CALL.resumed_builder_told.
#[test]
fn the_last_kept_check_is_told_with_its_exit_and_whether_the_code_stands() {
    check(
        "last-said",
        r#"
        both() { printf '%s\n' "$c" "$s"; }
        printf '%s\n' rust-test code text 'make rust-test ONLY=x' > a.ran
        echo 1 > a.rc; touch -d 2026-01-02T00:00:01Z a.rc
        c=code s=text; last_said a.rc
        s=new; last_said a.rc
        c=new; last_said a.rc
        both() { return 1; }; last_said a.rc
        "#,
        &[
            "rust-test\t1\t2026-01-02T00:00:01Z\tstands\ta.log\tmake rust-test ONLY=x",
            "rust-test\t1\t2026-01-02T00:00:01Z\tbeside\ta.log\tmake rust-test ONLY=x",
            "rust-test\t1\t2026-01-02T00:00:01Z\tmoved\ta.log\tmake rust-test ONLY=x",
            "rust-test\t1\t2026-01-02T00:00:01Z\tmoved\ta.log\tmake rust-test ONLY=x",
        ],
    );
}

// A stand-in that took itself alone off the PATH would find another tree's as its make, and follow the run it is in. The words a make was
// started with are the hand-in's without its name and its -C, however that is spelled.
// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
#[test]
fn every_tree_s_stand_in_leaves_the_path_and_a_make_s_words_leave_its_directory() {
    check(
        "path",
        r#"
        (PATH=/a/scripts/gates/last-run:/bin:/b/scripts/gates/last-run/:/c/last-run; bare_path; echo)
        for given in 'make builder-done T=T06' 'make -C ../b10 builder-done T=T06' 'make --directory=x -Cy builder-done T=T06' 'make --directory x builder-done T=T06'; do
          make_words $given; echo "${words[*]}"
        done
        "#,
        &[
            "/bin:/c/last-run",
            "builder-done T=T06",
            "builder-done T=T06",
            "builder-done T=T06",
            "builder-done T=T06",
        ],
    );
}
