use super::{combine, invoked, invoked_for_real, targets, values, values_for_real};

fn set(items: &[&str]) -> std::collections::BTreeSet<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn a_target_is_invoked_at_a_command_position_never_mentioned() {
    assert_eq!(targets("make done"), set(&["done"]));
    assert_eq!(
        targets("cd x && make -s FULL=1 test-file FILE=a"),
        set(&["test-file"])
    );
    assert_eq!(
        targets("timeout 60 make quick; $(MAKE) done"),
        set(&["done", "quick"])
    );
    assert_eq!(targets("echo 'make done'"), set(&[]));
    assert_eq!(targets("cat <<EOF\nmake done\nEOF"), set(&[]));
    assert_eq!(targets("grep make done"), set(&[]));
}

// `setsid` is a word that runs the command after it, a `bash -lc` string is run, and a goal-less make runs the default goal; a
// `grep -c` pattern or a heredoc with words after its delimiter is a mention.
#[test]
fn setsid_bash_lc_and_a_goal_less_make_are_invocations() {
    assert_eq!(invoked("setsid make static"), ["static"]);
    assert_eq!(invoked("setsid --fork make -s done"), ["done"]);
    assert_eq!(invoked("bash -lc \"make x\""), ["x"]);
    assert_eq!(invoked("make"), [".DEFAULT_GOAL"]);
    assert_eq!(invoked("make -j4 > log 2>&1 &"), [".DEFAULT_GOAL"]);
    assert_eq!(
        invoked("cd x && make; make done"),
        [".DEFAULT_GOAL", "done"]
    );
    assert!(invoked("grep -c \"make static\" log").is_empty());
    assert!(invoked("cat <<'EOF' > n.md\nmake static\nEOF").is_empty());
    assert!(invoked("echo make").is_empty());
}

// Asserts GATE_RUNS_WHOLE_SUITE.quick_folded.
// Asserts GATE_RUNS_WHOLE_SUITE.unsure_left_alone.
#[test]
fn quick_beside_done_becomes_doc_checks() {
    assert_eq!(
        combine("make quick && make done").as_deref(),
        Some("make doc-checks && make done")
    );
    assert_eq!(
        combine("make quick done").as_deref(),
        Some("make doc-checks done")
    );
    assert_eq!(
        combine("make quick done; echo ok").as_deref(),
        Some("make doc-checks done; echo ok")
    );
    assert_eq!(combine("make done"), None);
    assert_eq!(combine("make quick"), None);
    assert_eq!(combine(""), None);
    assert_eq!(
        combine("make quick && make done  # GATE_OK: both on purpose"),
        None
    );
    // another gate's longer token, or the token only mentioned, turns no rewrite off
    for before in [
        "export REVIEW_GATE_OK=\"the files all ran\"",
        "echo \"GATE_OK\"",
    ] {
        assert_eq!(
            combine(&format!("{before}; make quick; make done")),
            Some(format!("{before}; make doc-checks; make done"))
        );
    }
    assert_eq!(
        combine("make quick done  # REVIEW_GATE_OK: the files all ran").as_deref(),
        Some("make doc-checks done  # REVIEW_GATE_OK: the files all ran")
    );
    // a make behind a quoted value of several words is not taken apart, whatever the value is given to
    assert_eq!(combine("WHY=\"two words\" make quick done"), None);
    assert_eq!(combine("make quick && cat <<EOF\nx\nEOF\nmake done"), None);
    assert_eq!(
        combine("make -C done quick && make done"),
        Some("make -C done doc-checks && make done".to_owned())
    );
    assert_eq!(combine("make -C quick done"), None);
    assert_eq!(combine("(make quick && make done"), None);
    assert_eq!(combine("make quick-run quick done"), None);
    assert_eq!(combine("timeout 5 make quick && make done"), None);
    // a backgrounded quick is left alone; a redirect's `&` is not a background
    assert_eq!(combine("make quick & make done"), None);
    assert_eq!(
        combine("make quick 2>&1 && make done").as_deref(),
        Some("make doc-checks 2>&1 && make done")
    );
}

// Each case through the one detector ([`invoked`]) and its set ([`targets`]); the event log's `make_target` is held to the same
// cases by its own crate (`karo_event_log`).
#[test]
fn t02_every_form_yields_its_targets_through_every_reader() {
    for (cmd, want) in karo_os::testkit::T02_CASES {
        assert_eq!(invoked(cmd), want, "{cmd}");
        assert_eq!(targets(cmd), set(want), "{cmd}");
    }
}

// A fake `/proc`: each process's `stat` (its parent the fourth field), `comm` and NUL-joined `cmdline`.
fn proc(dir: &std::path::Path, pid: u32, parent: u32, comm: &str, cmdline: &[&str]) {
    let at = dir.join(pid.to_string());
    std::fs::create_dir_all(&at).unwrap();
    let stat = format!("{pid} ({comm}) S {parent} 1 1 0\n");
    std::fs::write(at.join("stat"), stat).unwrap();
    std::fs::write(at.join("comm"), format!("{comm}\n")).unwrap();
    std::fs::write(at.join("cmdline"), cmdline.join("\0") + "\0").unwrap();
}

// The run a Phase line names is the outermost make's first goal.
#[test]
fn the_run_is_the_outermost_make_s_first_goal() {
    let d = karo_os::tempdir::TempDir::new("make-proc");
    let p = d.path();
    proc(p, 40, 1, "bash", &["bash"]);
    let outer_make = ["make", "land-batch", "F=451", "NOTE=two words", "T=T1"];
    proc(p, 30, 40, "make", &outer_make);
    proc(p, 20, 30, "make", &["make", "-C", "x", "inner"]);
    proc(p, 10, 20, "karo-gate", &["karo-gate", "land"]);
    let outer = super::outermost_goal(p, 10);
    assert_eq!(outer.as_deref(), Some("land-batch"));
    // a goal-less make, no make at all, no such process
    proc(p, 31, 40, "make", &["make", "F=451"]);
    proc(p, 11, 31, "karo-gate", &["karo-gate", "land"]);
    proc(p, 12, 40, "karo-gate", &["karo-gate", "land"]);
    let none = [11, 12, 99].map(|pid| super::outermost_goal(p, pid));
    assert_eq!(none, [None, None, None]);
    // a make with no goal is a run all the same
    let runs = [11, 12, 99].map(|pid| super::outermost(p, pid));
    assert_eq!(runs, [Some(31), None, None]);
}

// Would catch a process's own run, kept from its first reading, that differs from what `/proc` says, or that is given for another
// place where its pid stands too.
#[test]
fn a_process_s_own_run_is_kept_and_answers_for_no_other_place() {
    let (real, own) = (std::path::Path::new("/proc"), std::process::id());
    let read = super::goal_above(real, own);
    for _ in 0..2 {
        assert_eq!(super::outermost_goal(real, own), read);
    }
    let d = karo_os::tempdir::TempDir::new("make-proc-own");
    let p = d.path();
    let make = own + 1;
    proc(p, make, 1, "make", &["make", "of-this-place"]);
    proc(p, own, make, "karo-gate", &["karo-gate"]);
    let other = super::outermost_goal(p, own);
    assert_eq!(other.as_deref(), Some("of-this-place"));
}

// A running make's goals are its goal words alone: a gate named in a variable's text, a flag's value or another program is none
// (S1218: a task-add whose TITLE spoke of the gate held a write in its tree).
#[test]
fn a_running_make_s_goals_are_never_its_variables_text() {
    let goals = |words: &[&str]| super::running_goals((words.join("\0") + "\0").as_bytes());
    let some = |words: &[&str]| Some(words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>());
    let title = "TITLE=A gate (make done; make --no-print-directory done) is read";
    assert_eq!(goals(&["make", "task-add", title]), some(&["task-add"]));
    // text before the goal, with shell marks in it, hides no goal after it
    let before = ["/usr/bin/gmake", "-j", "4", "NOTE=a;b", title, "done"];
    assert_eq!(goals(&before), some(&["done"]));
    assert_eq!(
        goals(&["make", "-C", "a done b", "quick", "done"]),
        some(&["quick", "done"])
    );
    assert_eq!(goals(&["make", "F=451"]), some(&[]));
    assert_eq!(goals(&["make done"]), some(&["done"]));
    for none in [&["bash", "-c", "make done"][..], &[""], &[" "]] {
        assert_eq!(goals(none), None, "{none:?}");
    }
}

// make spelled by its path, behind a `\` or after a wrapper is make; a program whose name only ends in make is not.
#[test]
fn make_is_read_however_it_is_spelled() {
    for cmd in [
        "/usr/bin/make static",
        "\\make static",
        "command make static",
        "command -p /usr/bin/make static",
        "env make static",
        "exec make static",
        "nice make static",
        "builtin make static",
        "time make static",
        "sudo make static",
        "sudo -E \\make static",
        "ls && exec ./make static",
        "/usr/bin/env make static",
        "\\sudo /usr/bin/nice -n 5 /usr/bin/make static",
        "/usr/bin/timeout 60 make static",
    ] {
        assert_eq!(invoked(cmd), ["static"], "{cmd}");
    }
    for cmd in [
        "/tmp/mymake static",
        "mymake static",
        "ls /usr/bin/make static",
        "/tmp/make.sh static",
        "/tmp/make/run static",
        "/tmp/myenv make static",
        "command -v make",
        "command -V make static",
        "X=/opt/make static",
        "X=/opt/timeout 5 make static",
        "X=/opt/karo-gate.sh rust test",
        "ls /usr/bin/env make static",
    ] {
        assert_eq!(invoked(cmd), Vec::<String>::new(), "{cmd}");
    }
}

// GNU time's own options are read past as `timeout`'s are: `/usr/bin/time -f "WALL %e s" make done` runs the gate.
#[test]
fn time_with_its_options_runs_the_make_after_it() {
    for (cmd, want) in [
        (
            "/usr/bin/time -f \"WALL %e s\" make done > log 2>&1",
            "done",
        ),
        (
            "COVERAGE_CORE=sysmon /usr/bin/time -f '%e' make done",
            "done",
        ),
        ("time -o t.log -a make static", "static"),
        ("/usr/bin/time -v make static", "static"),
        ("/usr/bin/time --format=%e make static", "static"),
        ("/usr/bin/time --output t.log make static", "static"),
        ("time -p make static", "static"),
    ] {
        assert_eq!(invoked(cmd), [want], "{cmd}");
    }
    // the format a `-f` takes is its value, never a make
    assert!(invoked("/usr/bin/time -f make ls").is_empty());
}

// The command position and the call pattern hold nothing the library splits a pattern at, so each is built as one engine: with one
// lookahead in it, the call's was 141 engines and five times the instructions of a hook's reading of a make command.
#[test]
fn the_command_position_is_built_as_one_engine() {
    assert!(karo_text::regex::whole(super::POS));
    assert!(karo_text::regex::whole(super::CALL.as_str()));
}

// time's options are told apart letter by letter: `-f`, `-o`, `--format` and `--output` take the next word as their value, which is
// never the make, and every other option, one that only begins as they do among them, is passed over alone.
#[test]
fn time_s_value_options_are_told_from_the_options_that_begin_as_they_do() {
    for option in ["-f", "-o", "--format", "--output"] {
        let (bare, valued) = (
            invoked(&format!("time {option} make done")),
            invoked(&format!("time {option} x make done")),
        );
        assert!(bare.is_empty(), "{option}");
        assert_eq!(valued, ["done"], "{option}");
    }
    let mut others: Vec<String> = ["-p", "--", "-format", "--x", "--formats", "--output1"]
        .map(str::to_owned)
        .to_vec();
    for word in ["--format", "--output"] {
        for cut in 3..word.len() {
            others.extend([word[..cut].to_owned(), format!("{}_", &word[..cut])]);
        }
    }
    for option in others {
        let goals = invoked(&format!("time {option} make done"));
        assert_eq!(goals, ["done"], "{option}");
    }
}

// The character that ends a make opens the next command where it can, and a wrapper is passed by its path or behind a `\`.
#[test]
fn a_call_that_ends_at_a_separator_leaves_it_to_the_next() {
    assert_eq!(
        invoked("make;make a|make b"),
        [super::DEFAULT_GOAL, "a", "b"]
    );
    assert_eq!(invoked("(make)&make a"), [super::DEFAULT_GOAL, "a"]);
    assert_eq!(invoked("make\nmake a"), [super::DEFAULT_GOAL, "a"]);
    for wrapped in [
        "/usr/bin/env make a",
        "\\nice -n 5 make a",
        "\\x/timeout 5 ./y/nohup make a",
    ] {
        assert_eq!(invoked(wrapped), ["a"], "{wrapped}");
    }
    assert!(invoked("/usr/bin/builtin make a").is_empty() && invoked("x/ls make a").is_empty());
}

// Each call of a goal gives its own value: one reading that stopped at the first call, or took a separator into the value, would let a
// guard judge one reply and pass the next (522 T46).
#[test]
fn every_call_of_a_goal_gives_its_value() {
    for (cmd, given) in [
        (
            "make apply-edits FROM=a && make apply-edits FROM=b",
            vec!["a", "b"],
        ),
        (
            "make apply-edits FROM=a;make apply-edits FROM=b&&ls",
            vec!["a", "b"],
        ),
        (
            "make apply-edits FROM=a\n(make -s apply-edits FROM=b)",
            vec!["a", "b"],
        ),
        (
            "make apply-edits FROM=\"a b\" SKIP=2; make apply-edits FROM='c;d'",
            vec!["a b", "c;d"],
        ),
        ("make apply-edits FROM=\"$D\"/r.md", vec!["$D/r.md"]),
        ("make apply-edits \\\n  FROM=a", vec!["a"]),
        ("make FROM=a apply-edits", vec!["a"]),
        ("ls;FROM=a make apply-edits", vec!["a"]),
        ("FROM=a make apply-edits FROM=b FROM=c", vec!["c"]),
        ("bash -c 'make apply-edits FROM=a'", vec!["a"]),
        (
            "scripts/gates/karo-gate.sh rust test; make apply-edits FROM=a",
            vec!["a"],
        ),
    ] {
        assert_eq!(values(cmd, "apply-edits", "FROM"), given, "{cmd}");
    }
}

// A call with no value and another goal's give none, nor does a mention in a string or a heredoc, whose last line may end in a
// backslash.
#[test]
fn a_mention_or_another_goal_gives_no_value() {
    for cmd in [
        "make quick FROM=a",
        "make apply-edits",
        "make apply-edits XFROM=a",
        "make quick FROM=a; echo apply-edits",
        "echo make apply-edits FROM=a",
        "make task-add TITLE='run make apply-edits FROM=a'",
        "make task-add TITLE=\"run; make apply-edits FROM='a'\"",
        "cat > n <<'EOF'\nmake apply-edits FROM=a \\\nEOF",
    ] {
        assert!(values(cmd, "apply-edits", "FROM").is_empty(), "{cmd}");
    }
}

// A value after many `make` words is read in steps that grow with the text: the pattern `values` builds has nothing the library
// backtracks over, as `CALL` has none, and a call's words are read once, up to its own end. A pattern that tried each `make` to its
// segment's end took the square of their count.
#[test]
fn a_value_after_many_makes_is_read_without_trying_each() {
    let cmd = format!("{}; make apply-edits MANY=r.md", "make x ".repeat(1_000));
    assert_eq!(values(&cmd, "apply-edits", "MANY"), ["r.md"]);
    let built = karo_text::regex::BUILT.lock().unwrap().clone();
    let own: Vec<_> = built.iter().filter(|p| p.contains("MANY=")).collect();
    assert!(!own.is_empty() && own.iter().all(|p| karo_text::regex::whole(p)));
    assert!(karo_text::regex::whole(super::CALL.as_str()));
}

// A dry run runs no target for real, wherever its flag stands, and frees no real run beside it; a flag's own argument that holds an `n`
// is no `-n`. Read wrongly one way a guard refuses a call that does nothing, the other way it passes a full check.
#[test]
fn a_dry_run_is_told_from_a_real_one() {
    for (cmd, real) in [
        ("make -n static", vec![]),
        ("make -C /t -n static 2>/dev/null | grep x", vec![]),
        ("make static -sn", vec![]),
        ("make --dry-run static", vec![]),
        ("make --just-print static", vec![]),
        ("make static --recon", vec![]),
        ("make -q static", vec![]),
        ("make --question static", vec![]),
        ("bash -c 'make static -n'", vec![]),
        ("make -n", vec![]),
        ("make -n static; make static", vec!["static"]),
        ("make static && make -n done", vec!["static"]),
        ("make -Cnotes static", vec!["static"]),
        ("make -f new.mk -s static", vec!["static"]),
        ("make --no-print-directory static", vec!["static"]),
        ("nice -n 5 make static", vec!["static"]),
        ("make -n static; karo-gate.sh rust test", vec!["rust-test"]),
    ] {
        assert_eq!(invoked_for_real(cmd), real, "{cmd}");
    }
}

// Each real call of a goal answers for itself: a call with no value is None beside one that gives it, and a dry run is left out.
#[test]
fn each_real_call_of_a_goal_says_its_value_or_none() {
    let some = |s: &str| Some(s.to_owned());
    for (cmd, given) in [
        ("make hooks-test SUITE=a", vec![some("a")]),
        ("make hooks-test SUITE=\"a\"", vec![some("a")]),
        ("make hooks-test SUITE=", vec![some("")]),
        ("make hooks-test", vec![None]),
        (
            "make hooks-test SUITE=a && make hooks-test",
            vec![some("a"), None],
        ),
        ("make -n hooks-test SUITE=a; make hooks-test", vec![None]),
        ("make static", vec![]),
    ] {
        assert_eq!(values_for_real(cmd, "hooks-test", "SUITE"), given, "{cmd}");
    }
}
