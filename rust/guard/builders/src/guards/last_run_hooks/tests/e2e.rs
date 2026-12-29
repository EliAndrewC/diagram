// The five tests kept on real processes and the real `git` (491 plan D4): what `decisions` hands in as values is what these make happen.
// A call's whole process group is killed, as the harness stops one, while its check stands at a gate the test opens.

use std::io::{BufRead, BufReader, Read};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};

use super::{ask, left, put, CHECK, HAND};
use crate::guards::builder_confine_hooks::tests::{real_world, World};
use karo_base::poll;
use karo_event_log::guards::event_log_hooks::own_git_dir;
use karo_os::signal::{send, Target, SIGKILL, SIGTERM};
use karo_os::testkit::write_executable;

// A pool tree holding the real stand-in and a Makefile whose `goals` count their run, do `first`, say `one`, wait for the gate and do
// `then`.
fn gated(tag: &str, goals: &str, first: &str, then: &str) -> World {
    let w = real_world(tag, &["T06"], "");
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../scripts/gates");
    for f in ["last-run.sh", "last-run/make"] {
        let to = w.tree.join("scripts/gates").join(f);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        // written by a child, never this process: the call starts `make` itself, and a parallel test's fork can hold a file this
        // process wrote open, its start then "Text file busy" and the call ended with no `one` said (the likely cause of check-3953, not seen there)
        let text = std::fs::read_to_string(here.join(f)).unwrap();
        write_executable(&to, &text);
    }
    let (base, stands) = (w.base.display(), poll::stands(&w.base));
    // the event log's writer, which keeps the words it was given
    let gate = format!("#!/bin/sh\necho \"$*\" >> {base}/logged\n");
    write_executable(&w.tree.join("scripts/gates/karo-gate.sh"), &gate);
    let recipe = format!(
        "{goals}:\n\t@echo ran >> {base}/count; {first}; echo one; until [ -e {base}/gate ] || ! {stands}; do sleep 0.05; done; {then}\n"
    );
    put(&w.tree.join("Makefile"), &recipe);
    w
}

// `cmd` as a shell of its own group runs it in the tree. Its environment is a PATH alone and the pauses of the run it begins, so no knob
// of the check these tests run in is one of theirs.
fn call(w: &World, cmd: &str) -> Command {
    let mut call = Command::new("bash");
    call.args(["--norc", "-c", cmd])
        .current_dir(&w.tree)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap())
        .env("KARO_LAST_RUN_WATCH_S", "0.1")
        .env("KARO_LAST_RUN_LOOK_S", "0.1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    call
}

// `cmd` begun, its output read as far as `one`: its check stands at the gate.
fn begun(w: &World, cmd: &str) -> Child {
    let mut child = call(w, cmd).spawn().unwrap();
    let mut lines = BufReader::new(child.stdout.as_mut().unwrap()).lines();
    // a make asked with -C says first which directory it enters
    let stands = lines.any(|l| l.unwrap() == "one");
    assert!(stands, "{}{}", said(&mut child), child.wait().unwrap());
    child
}

// What `call`, ended, said on stderr.
fn said(call: &mut Child) -> String {
    call.wait().unwrap();
    let mut said = String::new();
    let mut err = call.stderr.take().unwrap();
    err.read_to_string(&mut said).unwrap();
    said
}

// `call`'s group sent `sig`, and the call gone: what it said on stderr.
fn cut(mut call: Child, sig: i32) -> String {
    assert!(send(Target::Group(call.id()), sig));
    said(&mut call)
}

fn text(out: &[u8]) -> String {
    String::from_utf8_lossy(out).into_owned()
}

fn ended(w: &World, cmd: &str) -> Output {
    call(w, cmd).output().unwrap()
}

fn runs(w: &World) -> usize {
    let count = std::fs::read_to_string(w.base.join("count")).unwrap_or_default();
    count.lines().count()
}

fn open(w: &World) {
    put(&w.base.join("gate"), "");
}

// Whether `done` came true within 30 s.
fn within(done: impl Fn() -> bool) -> bool {
    let tries = 1500;
    (0..tries).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        done()
    })
}

// How many of the tree's runs came to their end: those whose worker wrote its `rc`.
fn finished(w: &World) -> usize {
    let live = own_git_dir(&w.tree).join("last-run/live");
    let dirs = std::fs::read_dir(live).into_iter().flatten().flatten();
    dirs.filter(|d| d.path().join("rc").is_file()).count()
}

// Kept: a session of its own that outlives its call's group is the kernel's to show. The check goes on, the same words follow it from its
// first line to its end, its output answers the next grep, and the guard tells it.
// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
// Asserts CHECK_OUTLIVES_ITS_CALL.resumed_builder_told.
#[test]
fn a_cut_call_s_check_goes_on_is_followed_to_its_end_and_answers_the_next_ask() {
    let w = gated(
        "last-run-cut",
        "builder-checks",
        ":",
        "echo two >&2; exit 1",
    );
    let cmd = left(&w, CHECK);
    for sig in [SIGKILL, SIGTERM] {
        let said = cut(begun(&w, &cmd), sig);
        assert_eq!(said.contains("its check goes on"), sig == SIGTERM, "{said}");
    }
    let last = begun(&w, &cmd);
    open(&w);
    let out = last.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    // a call that joins a run has both its streams on one
    assert!(text(&out.stdout).starts_with("two\nmake: "));
    // nothing moved since it began, so nothing says that anything did
    assert_eq!(text(&out.stderr), "");
    // the followed end is told, then the kept output's, though a pipe hid most of it
    let told = format!("{:?}", ask(&w, "PostToolUse", "a1", CHECK));
    assert!(told.contains("`make builder-checks` (exit 2, run 2"));
    let out = ended(&w, &left(&w, &format!("{CHECK} 2>&1 | grep two")));
    assert_eq!((text(&out.stdout).as_str(), runs(&w)), ("two\n", 1));
    let told = format!("{:?}", ask(&w, "PostToolUse", "a1", CHECK));
    assert!(told.contains("(exit 2, run 2") && told.contains("/last-run/"));
    let last = text(&ended(&w, "bash scripts/gates/last-run.sh --last 0").stdout);
    let words: Vec<&str> = last.trim_end().split('\t').collect();
    assert_eq!([words[0], words[1]], ["builder-checks", "2"]);
    assert_eq!([words[3], words[5]], ["stands", CHECK]);
    // the one run of the four calls logged its own time around make, each span with its start first
    // Asserts GATE_TIME_ATTRIBUTED.parts_with_total.
    let log = || std::fs::read_to_string(w.base.join("logged")).unwrap_or_default();
    assert!(within(|| log().ends_with('\n')));
    let line = log();
    let mut words: Vec<&str> = line.split_whitespace().collect();
    // the processor seconds of each, more than none since each read the tree by git
    assert_eq!(words.remove(9), "--cpu", "{line}");
    let cpu = words.remove(9).split(',').map(|s| s.parse::<f64>());
    assert!(cpu.map(Result::unwrap).all(|s| s > 0.0), "{line}");
    let whose = ["--src", "gate", "--make", "builder-checks"];
    assert_eq!(
        (line.lines().count(), &words[5..9]),
        (1, &whose[..]),
        "{line}"
    );
    let spans: Vec<Vec<&str>> = words[9..].iter().map(|s| s.split(':').collect()).collect();
    assert_eq!(
        [spans[0][0], spans[1][0]],
        ["run-start", "run-keep"],
        "{line}"
    );
    let at =
        [spans[0][1], spans[0][2], spans[1][1], spans[1][2]].map(|t| t.parse::<f64>().unwrap());
    assert!(at.is_sorted(), "{line}");
}

// Kept: the watch, its locks and its signal are the kernel's. A run no call follows ends itself once its code moved, and leaves no process.
// Asserts CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone.
#[test]
fn a_run_no_call_follows_ends_itself_once_its_code_moved() {
    let w = gated("last-run-watch", "builder-checks", ":", "exit 1");
    let at = w.base.display().to_string();
    cut(begun(&w, &left(&w, CHECK)), SIGKILL);
    assert!(poll::named(&at));
    put(&w.tree.join("rust/new.rs"), "fn x() {}\n");
    assert!(within(|| !poll::named(&at)));
    assert_eq!((finished(&w), runs(&w)), (0, 1));
}

// The real Makefile's own words for a hand-in's hold, which its recipe opens by.
fn held() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let makefile = karo_text::makefile::text(&root).unwrap();
    let recipe = makefile.split("\nbuilder-done:").nth(1).unwrap();
    assert!(recipe
        .lines()
        .any(|l| l.starts_with("\t@$(HELD_HAND_IN); ")));
    // with where its scripts stand, which the tools' own repository gives a name
    let named = ["HELD_HAND_IN = ", "TOOLS_AT ?= "];
    let lines = makefile.lines();
    let held: Vec<&str> = lines
        .filter(|l| named.iter().any(|n| l.starts_with(n)))
        .collect();
    held.join("\n")
}

// Kept: the words and the environment of the make above are read from `/proc`. A hand-in the guard never saw is held from its recipe,
// followed by the same words asked with `-C` from beside the tree though it moved the tree's code, its end told once, and what it
// starts is not marked as held.
// Asserts CHECK_OUTLIVES_ITS_CALL.hand_in_followed.
#[test]
fn a_hand_in_the_guard_never_saw_is_held_and_followed_by_the_same_words() {
    let moves = "mkdir -p rust; echo x >> rust/applied.rs";
    let mark = "echo \"$$MSG, mark $${KARO_HAND_IN_HELD-none}\"; exit 1";
    let w = gated("last-run-hand", "builder-done", moves, mark);
    let makefile = std::fs::read_to_string(w.tree.join("Makefile")).unwrap();
    let recipe = makefile.replacen("\t@", "\t@$(HELD_HAND_IN); ", 1);
    put(&w.tree.join("Makefile"), &format!("{}\n{recipe}", held()));
    let said = cut(begun(&w, HAND), SIGTERM);
    assert!(said.contains("the hand-in goes on") && !said.contains("kill"));
    let name = w.tree.file_name().unwrap().to_string_lossy();
    let beside = HAND.replace("make ", &format!("cd .. && make -C {name} "));
    cut(begun(&w, &beside), SIGKILL);
    open(&w);
    assert!(within(|| finished(&w) == 1));
    let told = ended(&w, &left(&w, HAND));
    assert!(text(&told.stdout).contains("\na subject, mark none\n"));
    assert_eq!((told.status.code(), runs(&w)), (Some(2), 1));
    ended(&w, HAND);
    assert_eq!(runs(&w), 2);
}

// Kept: the second ask is the script started over by itself, over a check's real rewrite of its own code. The run follows on by the code
// it left, and its green, over a plan written meanwhile, is asked once more and kept.
// Asserts CHECK_OUTLIVES_ITS_CALL.unread_edit_stops_no_run.
#[test]
fn a_followed_green_whose_text_moved_is_asked_once_more_and_kept_for_the_code_it_left() {
    // the checks' own rewrite as `karo-gate rust format` says it (`own_writes.rs`)
    let own = "[ -e made.rs ] || { echo x > made.rs; bash scripts/gates/last-run.sh --state > $$KARO_LAST_RUN_STATE; }";
    let then = "cat specs/open/features/494-x/plan.md";
    let w = gated("last-run-green", "builder-checks", own, then);
    let plan = w.tree.join("specs/open/features/494-x/plan.md");
    put(&plan, "old\n");
    let cmd = left(&w, CHECK);
    cut(begun(&w, &cmd), SIGKILL);
    put(&plan, "new\n");
    let next = begun(&w, &cmd);
    open(&w);
    let out = next.wait_with_output().unwrap();
    assert_eq!((out.status.code(), runs(&w)), (Some(0), 2));
    assert!(text(&out.stderr).contains("asked once more"));
    let kept = ended(&w, &cmd);
    assert_eq!((text(&kept.stdout).as_str(), runs(&w)), ("one\nnew\n", 2));
}

// Kept: what a repository's change does to the code's hash and to that of what stands beside it is git's to say. `decisions` takes both
// as given. One shell sources the script and names what moved after each change.
// Asserts CHECK_OUTLIVES_ITS_CALL.unread_edit_stops_no_run.
// Asserts CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone.
#[test]
fn what_git_says_moves_the_code_or_what_stands_beside_it() {
    let w = real_world("last-run-readings", &["T06"], "");
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../scripts/gates/last-run.sh");
    let steps = r#"
        g() { git -c user.name=t -c user.email=t@t "$@"; }
        read_words rust-test RUST_OWN=theirs
        was_code='' was_side=''
        moved() {
          local c s said=''
          c=$(code) && s=$(side) || { echo "$1: unread"; return; }
          [ "$c" = "$was_code" ] || said=' code'
          [ "$s" = "$was_side" ] || said="$said beside"
          was_code=$c was_side=$s
          echo "$1:${said:- nothing}"
        }
        mkdir -p rust/a specs .settings
        echo a > rust/a/old.rs; g add .; g commit -qm x; echo b > rust/a/old.rs; echo plan > specs/plan.md
        g branch -f develop HEAD~1
        moved start
        g config core.abbrev 14; moved 'names spelled longer'
        echo c > rust/a/old.rs; moved 'a file edited'
        echo n > rust/a/new.rs; moved 'a file added'
        g add rust/a/new.rs; moved 'the file staged'
        chmod +x rust/a/new.rs; moved 'its mode'
        mkdir "rust/a b"; echo n > "rust/a b/c d.rs"; echo n > "rust/a b/é.rs"; moved 'files in a new directory'
        echo m > "rust/a b/c d.rs"; moved 'one of them edited'
        rm rust/a/old.rs; moved 'a file gone'
        g checkout -q HEAD rust/a/old.rs; echo c > rust/a/old.rs; moved 'the file back'
        ln -s rust/a way; moved 'a link to a folder added'
        moved 'the link again'
        ln -sfn specs way; moved 'the link led elsewhere'
        ln -sfn gone way; moved 'the link led nowhere'
        echo n > out.log; moved 'a log added'
        echo n > .settings/x.json; moved 'a setting'
        echo figure > specs/plan.md; moved 'a plan'
        g branch -f develop HEAD; moved 'the base'
        g branch theirs HEAD~1; moved 'the base named'
        aside rust/a; moved 'a crate set apart'
        echo d > rust/a/old.rs; moved 'an edit there'
        g add .; g commit -qm y; moved 'all committed'
        g checkout -qb ours; echo o > rust/z.rs; g add .; g commit -qm o; g checkout -q -; echo t > rust/z.rs; g add .; g commit -qm t
        moved 'two more commits'
        g merge -q ours > merged 2>&1; rm merged; moved 'a conflict'
        echo both > rust/z.rs; moved 'the conflict resolved'
        g add rust/z.rs; moved 'and staged'
        git() { return 128; }; moved 'a git that fails'
    "#;
    let body = format!("source '{}'\n{steps}", script.display());
    let out = ended(&w, &body);
    let said = format!("{}{}", text(&out.stdout), text(&out.stderr));
    let expected = [
        "start: code beside",
        "names spelled longer: nothing",
        "a file edited: code",
        "a file added: code",
        "the file staged: nothing",
        "its mode: code",
        "files in a new directory: code",
        "one of them edited: code",
        "a file gone: code",
        "the file back: code",
        "a link to a folder added: code",
        "the link again: nothing",
        "the link led elsewhere: code",
        "the link led nowhere: code",
        "a log added: nothing",
        "a setting: code",
        "a plan: beside",
        "the base: beside",
        "the base named: beside",
        "a crate set apart: code beside",
        "an edit there: beside",
        "all committed: code beside",
        "two more commits: code beside",
        "a conflict: code",
        "the conflict resolved: code",
        "and staged: nothing",
        "a git that fails: unread",
    ];
    assert_eq!(said.lines().collect::<Vec<_>>(), expected);
}
