// A check outlives the call that asked for it: a call's whole process group killed, as the harness stops one, while its check stands
// at a gate the test opens.

use std::fmt::Write as _;
use std::io::{BufRead, BufReader, Read};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use super::{ask, built, knobs, left, put, shell, World, CHECK};
use l7r_base::signal::{send, Target, SIGKILL, SIGTERM};

// A tree whose check says `one`, waits for the gate, says `two` apart and ends red.
fn gated(tag: &str) -> World {
    let w = built(tag);
    let base = w.base.display();
    let stands = l7r_base::poll::stands(&w.base);
    let recipe = format!(
        "builder-checks:\n\t@echo ran >> {base}/count; echo one; until [ -e {base}/gate ] || ! {stands}; do sleep 0.05; done; echo two >&2; echo ended >> {base}/ends; exit 1\n"
    );
    put(&w.tree.join("Makefile"), &recipe);
    w
}

impl World {
    // The PATH of the world's calls, its own `bin` first: a stand-in for a tool is put there, and none is most tests' case.
    fn path(&self) -> String {
        let path = std::env::var("PATH").unwrap();
        format!("{}/bin:{path}", self.base.display())
    }
}

// The check asked as the guard leaves it, in a group of its own, its run's looks `watch` seconds apart.
fn start(w: &World, watch: &str) -> Child {
    start_of(w, CHECK, watch)
}

fn start_of(w: &World, cmd: &str, watch: &str) -> Child {
    let mut call = Command::new("bash");
    for name in knobs() {
        call.env_remove(name);
    }
    call.args(["-c", &left(w, cmd)])
        .current_dir(&w.tree)
        .env("L7R_LAST_RUN_WATCH_S", watch)
        .env("PATH", w.path())
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("MAKEFLAGS")
        .env_remove("MAKELEVEL")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .spawn()
        .unwrap()
}

// The first line `call` prints: its check is under way.
fn first(call: &mut Child) -> String {
    let mut line = String::new();
    let mut out = BufReader::new(call.stdout.as_mut().unwrap());
    out.read_line(&mut line).unwrap();
    line
}

// `call`'s group sent `sig`, and the call gone: what it said on stderr.
fn cut(mut call: Child, sig: i32) -> String {
    assert!(send(Target::Group(call.id()), sig));
    call.wait().unwrap();
    let mut said = String::new();
    let mut err = call.stderr.take().unwrap();
    err.read_to_string(&mut said).unwrap();
    said
}

fn lines(w: &World, name: &str) -> usize {
    let text = std::fs::read_to_string(w.base.join(name)).unwrap_or_default();
    text.lines().count()
}

// Whether `done` came true within 30 s.
fn within(done: impl Fn() -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(30);
    while !done() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(50));
    }
    done()
}

// How many of the tree's runs came to their end: those whose worker wrote its `rc`.
fn finished(w: &World) -> usize {
    let live = l7r_event_log::guards::event_log_hooks::own_git_dir(&w.tree).join("last-run/live");
    let dirs = std::fs::read_dir(live).into_iter().flatten().flatten();
    dirs.filter(|d| d.path().join("rc").is_file()).count()
}

// Whether a process still works in `tree`.
fn busy(tree: &Path) -> bool {
    let procs = std::fs::read_dir("/proc").into_iter().flatten().flatten();
    procs
        .filter_map(|p| std::fs::read_link(p.path().join("cwd")).ok())
        .any(|at| at == tree)
}

// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
#[test]
fn a_cut_call_s_check_goes_on_and_the_same_command_follows_it_to_its_end() {
    let w = gated("last-run-cut-call");
    for sig in [SIGKILL, SIGTERM] {
        let mut call = start(&w, "30");
        assert_eq!(first(&mut call), "one\n");
        let said = cut(call, sig);
        assert_eq!(said.contains("its check goes on"), sig == SIGTERM, "{said}");
    }
    let last = start(&w, "30");
    put(&w.base.join("gate"), "");
    let out = last.wait_with_output().unwrap();
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("one\ntwo\nmake: "));
    assert_eq!(out.status.code(), Some(2));
    assert_eq!((lines(&w, "count"), lines(&w, "ends")), (1, 1));
    let told = format!("{:?}", ask(&w, "PostToolUse", "a1", CHECK));
    assert!(told.contains("`make builder-checks` (exit 2, run 2"));
}

// A check that waits on a gate must not wait for ever once the test that would open it is gone.
#[test]
fn a_check_whose_test_is_gone_ends_and_leaves_no_process() {
    let w = gated("last-run-cut-gone");
    let at = w.base.display().to_string();
    let mut call = start(&w, "30");
    assert_eq!(first(&mut call), "one\n");
    cut(call, SIGKILL);
    assert!(l7r_base::poll::named(&at));
    drop(w);
    assert!(within(|| !l7r_base::poll::named(&at)));
}

// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
#[test]
fn a_check_that_ended_after_its_call_was_cut_is_answered_from_its_output() {
    let w = gated("last-run-cut-kept");
    let mut call = start(&w, "30");
    assert_eq!(first(&mut call), "one\n");
    cut(call, SIGKILL);
    put(&w.base.join("gate"), "");
    assert!(within(|| finished(&w) == 1));
    let (text, runs) = shell(&w, CHECK);
    assert!(text.starts_with("one\ntwo\nmake: ") && runs == 1);
}

// Asserts CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone.
#[test]
fn a_cut_call_s_check_whose_code_moved_is_stopped_by_the_next_ask() {
    let w = gated("last-run-cut-moved");
    let mut call = start(&w, "30");
    assert_eq!(first(&mut call), "one\n");
    cut(call, SIGKILL);
    put(&w.tree.join("rust/new.rs"), "fn x() {}\n");
    let mut next = start(&w, "30");
    assert_eq!(first(&mut next), "one\n");
    put(&w.base.join("gate"), "");
    assert_eq!(next.wait().unwrap().code(), Some(2));
    // the new run alone came to its end
    assert_eq!((lines(&w, "count"), lines(&w, "ends")), (2, 1));
}

// Asserts CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone.
#[test]
fn a_check_no_call_follows_stops_itself_once_its_code_moved() {
    let w = gated("last-run-cut-watch");
    let mut call = start(&w, "0.2");
    assert_eq!(first(&mut call), "one\n");
    cut(call, SIGKILL);
    assert!(busy(&w.tree));
    put(&w.tree.join("rust/new.rs"), "fn x() {}\n");
    assert!(within(|| !busy(&w.tree)));
    assert_eq!((finished(&w), lines(&w, "ends")), (0, 0));
}

// Asserts CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone.
#[test]
fn a_check_another_call_follows_is_left_to_make_where_the_code_moved() {
    let w = gated("last-run-followed");
    let mut call = start(&w, "0.2");
    assert_eq!(first(&mut call), "one\n");
    put(&w.tree.join("rust/new.rs"), "fn x() {}\n");
    let mut next = start(&w, "30");
    assert_eq!(first(&mut next), "one\n");
    put(&w.base.join("gate"), "");
    assert_eq!(next.wait().unwrap().code(), Some(2));
    assert_eq!(call.wait().unwrap().code(), Some(2));
    assert_eq!((lines(&w, "count"), lines(&w, "ends")), (2, 2));
}

// What the checks read as text alone: a plan section, a process note, a crate's own notes.
const TEXTS: [&str; 3] = [
    "specs/494-x/plan.md",
    "docs/process/x.md",
    "rust/a/CLAUDE.md",
];

// A builder writes a figure into its plan while the check runs, and its call is cut: the same command must not start the check over.
// Asserts CHECK_OUTLIVES_ITS_CALL.unread_edit_stops_no_run.
#[test]
fn a_cut_call_s_check_is_followed_where_only_text_moved() {
    let w = gated("last-run-cut-text");
    let mut call = start(&w, "0.2");
    assert_eq!(first(&mut call), "one\n");
    cut(call, SIGKILL);
    for text in TEXTS {
        put(&w.tree.join(text), "a figure\n");
    }
    // five looks of the run's own watch
    std::thread::sleep(Duration::from_secs(1));
    let mut next = start(&w, "0.2");
    assert_eq!(first(&mut next), "one\n");
    put(&w.base.join("gate"), "");
    let out = next.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert_eq!((lines(&w, "count"), lines(&w, "ends")), (1, 1));
    // a red is told as it ended, its text said to have moved
    assert!(String::from_utf8_lossy(&out.stderr).contains("moved since it began"));
}

// Asserts CHECK_OUTLIVES_ITS_CALL.unread_edit_stops_no_run.
#[test]
fn a_followed_green_whose_text_moved_is_asked_once_more_for_what_reads_it() {
    let w = gated("last-run-green-text");
    let make = std::fs::read_to_string(w.tree.join("Makefile")).unwrap();
    put(
        &w.tree.join("Makefile"),
        &make.replace("exit 1", "cat specs/494-x/plan.md"),
    );
    put(&w.tree.join("specs/494-x/plan.md"), "old\n");
    let mut call = start(&w, "30");
    assert_eq!(first(&mut call), "one\n");
    cut(call, SIGKILL);
    put(&w.tree.join("specs/494-x/plan.md"), "new\n");
    let mut next = start(&w, "30");
    assert_eq!(first(&mut next), "one\n");
    put(&w.base.join("gate"), "");
    let out = next.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    // the first run came to its end, its greens kept; the second read the text as it stands, and is the one kept
    assert_eq!((lines(&w, "count"), lines(&w, "ends")), (2, 2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("asked once more"));
    let (text, runs) = shell(&w, CHECK);
    // its stdout and stderr are kept by a `tee` each, so which of their last lines stands last is not fixed
    let kept = text.lines().any(|l| l == "new") && !text.contains("old");
    assert!(kept && runs == 2, "{text}");
}

// Asserts CHECK_OUTLIVES_ITS_CALL.unread_edit_stops_no_run.
#[test]
fn a_setting_is_no_text() {
    let w = gated("last-run-cut-setting");
    let mut call = start(&w, "0.2");
    assert_eq!(first(&mut call), "one\n");
    cut(call, SIGKILL);
    put(&w.tree.join("docs/settings/x.json"), "{}\n");
    assert!(within(|| !busy(&w.tree)));
    assert_eq!((finished(&w), lines(&w, "ends")), (0, 0));
}

// The one wait the harness cuts nothing of (`common.md`): the check under `timeout`, asked again until it ends.
// Asserts CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted.
#[test]
fn a_check_asked_under_timeout_again_and_again_is_one_run() {
    let w = gated("last-run-timeout");
    // cut at any point of it, before its check began too: a busy machine's call may say nothing in its time
    shell(&w, &format!("timeout 2 {CHECK}"));
    put(&w.base.join("gate"), "");
    let (text, runs) = shell(&w, &format!("timeout 60 {CHECK}; echo $?"));
    assert!(text.ends_with("\n2") && runs == 1, "{text}");
}

// Four crates: `b` builds on `a` and `d`, `c` stands apart. A check of `a` reads `b`, built on it, and `d`, which `b` builds on.
// Asserts CHECK_OUTLIVES_ITS_CALL.unread_edit_stops_no_run.
#[test]
fn a_crate_the_check_does_not_read_stops_no_run() {
    // `c` twice: its check still working at the next ask, and ended by then with no call to read it
    for (edited, stands, ended) in [
        ("c", true, false),
        ("c", true, true),
        ("b", false, false),
        ("d", false, false),
    ] {
        let w = gated(&format!("last-run-crate-{edited}-{ended}"));
        for (name, on) in [("a", ""), ("b", "a d"), ("c", ""), ("d", "")] {
            let deps: String = on.split_whitespace().fold(String::new(), |mut folded, d| {
                let _ = writeln!(folded, "{d} = {{ path = \"../{d}\" }}");
                folded
            });
            let manifest = format!("[package]\nname = \"{name}\"\n\n[dependencies]\n{deps}");
            put(&w.tree.join(format!("rust/{name}/Cargo.toml")), &manifest);
        }
        let mut call = start(&w, "0.2");
        assert_eq!(first(&mut call), "one\n");
        cut(call, SIGKILL);
        let source = w.tree.join(format!("rust/{edited}/src/lib.rs"));
        put(&source, "fn x() {}\n");
        if stands {
            std::thread::sleep(Duration::from_secs(1));
            if ended {
                put(&w.base.join("gate"), "");
                assert!(within(|| finished(&w) == 1));
            }
            let mut next = start(&w, "0.2");
            assert_eq!(first(&mut next), "one\n");
            put(&w.base.join("gate"), "");
            assert_eq!(next.wait().unwrap().code(), Some(2));
            let runs = (lines(&w, "count"), lines(&w, "ends"));
            assert_eq!(runs, (1, 1), "ended first: {ended}");
            // read once, it answers no second ask: what moved may have mended it
            if ended {
                assert_eq!(shell(&w, CHECK).1, 2);
            }
        } else {
            assert!(within(|| !busy(&w.tree)), "{edited}");
            assert_eq!((finished(&w), lines(&w, "ends")), (0, 0), "{edited}");
        }
    }
}

mod hand_in;
mod plan_review;
mod unread;
