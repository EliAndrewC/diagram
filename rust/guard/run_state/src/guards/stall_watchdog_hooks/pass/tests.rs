// One pass on fixtures: git repositories in memory, the registry's pid this process, a recording stand-in for tmux.
// `tests/hooks/test-stall-watchdog-hooks.sh` runs the guard as a hook.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{
    asking_gm, clone_of, host_pane, human, in_retry_wait, input_empty, judge, lane_works,
    live_sessions, now, resume_command, run_pass, unfinished, whole, Paths, BUILDER_MAKES,
};
use karo_os::testkit::{git::run, held_clone, program, says};

fn git(dir: &Path, args: &[&str]) {
    assert!(run(&dir.to_string_lossy(), args).ok(), "{args:?}");
}

struct World {
    root: karo_os::tempdir::TempDir,
    clone: PathBuf,
    p: Paths,
}

// A mirror on main, a clone of it, an empty registry and projects, and a fake tmux.
fn world(tag: &str) -> World {
    let root = karo_os::tempdir::TempDir::new(&format!("guard-pass-{tag}"));
    let (mirror, clone) = (root.join("mirror"), root.join("clone"));
    for d in [
        &mirror,
        &root.join("sessions"),
        &root.join("projects/p"),
        &mirror.join(karo_text::session_claims::DIR),
        &root.join("tree/scripts/hooks"),
    ] {
        std::fs::create_dir_all(d).unwrap();
    }
    git(&mirror, &["init", "-q", "-b", "main"]);
    git(&mirror, &["commit", "-q", "--allow-empty", "-m", "one"]);
    held_clone(&mirror, &clone);
    let r = root.to_path_buf();
    let base = r.clone();
    program("tmux", move |_, words| match words {
        ["display", "-p", "-t", pane, _] => {
            let tty = base.join(format!("tty-{pane}"));
            std::fs::write(&tty, "").unwrap();
            says(0, &tty.to_string_lossy())
        }
        ["capture-pane", ..] => says(
            0,
            &std::fs::read_to_string(base.join("screen")).unwrap_or_default(),
        ),
        ["send-keys", ..] => {
            let sent = std::fs::read_to_string(base.join("sent")).unwrap_or_default();
            std::fs::write(base.join("sent"), format!("{sent}{}\n", words.join(" "))).unwrap();
            says(0, "")
        }
        _ => panic!("a tmux call this stand-in does not know: {words:?}"),
    });
    let mut p = Paths::from_env(&|_| None);
    // most passes here read the real `/proc`: no process of this machine is to be named as left behind
    p.leak_age = 1e15;
    p.sessions = r.join("sessions");
    p.projects = r.join("projects");
    p.state = r.join("state");
    p.mirror = r.join("mirror");
    World { root, clone, p }
}

impl World {
    // A live registry entry (this process's pid), claimed by the clone, last active `age` seconds ago.
    fn session(&self, sid: &str, extra: &Value, age: u64) -> Value {
        let mut e = json!({"pid": std::process::id(), "sessionId": sid, "name": format!("name-{sid}"), "kind": "interactive", "status": "idle"});
        for (k, v) in extra.as_object().unwrap() {
            e[k.as_str()] = v.clone();
        }
        std::fs::write(self.p.sessions.join(format!("{sid}.json")), e.to_string()).unwrap();
        std::fs::write(
            self.p.mirror.join(karo_text::session_claims::DIR).join(sid),
            self.clone.to_string_lossy().as_bytes(),
        )
        .unwrap();
        let t = self.root.join(format!("projects/p/{sid}.jsonl"));
        std::fs::write(
            &t,
            "{\"type\":\"assistant\",\"message\":{\"content\":[]}}\n",
        )
        .unwrap();
        let f = std::fs::File::options().write(true).open(&t).unwrap();
        f.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(age))
            .unwrap();
        e
    }

    fn dirty(&self) {
        std::fs::write(self.clone.join("work.txt"), "x").unwrap();
    }

    fn screen(&self, input: &str) {
        let rule = "─".repeat(20);
        std::fs::write(
            self.root.join("screen"),
            format!("out\n{rule}\n{input}\n{rule}\nstatus\n"),
        )
        .unwrap();
    }

    fn sent(&self) -> String {
        std::fs::read_to_string(self.root.join("sent")).unwrap_or_default()
    }
}

#[test]
fn the_paths_come_from_the_environment() {
    let p = Paths::from_env(&|k| match k {
        "HOME" => Some("/h".to_owned()),
        "STALL_AFTER" => Some("5".to_owned()),
        "STALL_LONG_RUN" => Some("9".to_owned()),
        "STALL_BUILDER_RUN" => Some("11".to_owned()),
        "STALL_DRYRUN" => Some("1".to_owned()),
        "STALL_MIRROR" => Some("/m".to_owned()),
        _ => None,
    });
    assert!(
        p.sessions == Path::new("/h/.claude/sessions")
            && p.mirror == Path::new("/m")
            && p.proc == Path::new("/proc")
            && p.dry
    );
    assert!((p.stall_after - 5.0).abs() < 1e-9 && p.tmux == ["tmux"]);
    assert!((p.long_run - 9.0).abs() < 1e-9 && (p.builder_run - 11.0).abs() < 1e-9);
    assert_eq!(human(7200), "2h00m");
    assert_eq!(human(600), "10m");
}

// Asserts STALLED_SESSION_MARKED.stall_shape.
#[test]
fn only_a_live_registry_entry_counts() {
    let w = world("live");
    w.session("here", &json!({}), 0);
    let dir = &w.p.sessions;
    std::fs::write(
        dir.join("dead.json"),
        json!({"pid": 2_147_483_000u32, "sessionId": "d"}).to_string(),
    )
    .unwrap();
    std::fs::write(
        dir.join("text.json"),
        json!({"pid": "not-a-pid", "sessionId": "t"}).to_string(),
    )
    .unwrap();
    std::fs::write(
        dir.join("noid.json"),
        json!({"pid": std::process::id()}).to_string(),
    )
    .unwrap();
    std::fs::write(dir.join("list.json"), "[1]").unwrap();
    std::fs::write(dir.join("bad.json"), "{").unwrap();
    std::fs::write(dir.join("note.txt"), "").unwrap();
    std::fs::write(dir.join(".hidden.json"), "{}").unwrap();
    assert_eq!(
        live_sessions(&w.p)
            .iter()
            .map(|e| e["sessionId"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>(),
        ["here"]
    );
}

// Asserts STALLED_SESSION_MARKED.stall_shape.
#[test]
fn a_pending_question_is_read_from_the_transcripts_end() {
    let w = world("ask");
    let t = w.root.join("t.jsonl");
    let say = |body: &str| {
        std::fs::write(&t, body).unwrap();
        asking_gm(&t)
    };
    let ask_rec = json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "name": "AskUserQuestion"}]}});
    assert!(say(&format!(
        "{ask_rec}\n{{bad\n{}\n",
        json!({"type": "system"})
    )));
    assert!(!say(&format!(
        "{ask_rec}\n{}\n",
        json!({"type": "user", "message": {"content": "answer"}})
    )));
    assert!(!say(&format!(
        "{}\n",
        json!({"type": "assistant", "message": {"content": "text"}})
    )));
    assert!(!say(&format!(
        "{}\n",
        json!({"type": "assistant", "message": "not an object"})
    )));
    assert!(!asking_gm(&w.root.join("missing")));
}

// Asserts STALLED_SESSION_MARKED.stall_shape.
#[test]
fn the_clone_is_the_claim_else_the_cwds_and_never_the_mirror() {
    let w = world("clone");
    let e = json!({"sessionId": "none", "cwd": w.clone.to_string_lossy()});
    assert_eq!(
        clone_of(&w.p, &e),
        w.clone.canonicalize().unwrap().to_string_lossy()
    );
    assert_eq!(clone_of(&w.p, &json!({"sessionId": "none"})), "");
    let m = json!({"sessionId": "none", "cwd": w.p.mirror.to_string_lossy()});
    assert_eq!(clone_of(&w.p, &m), "");
    std::fs::write(
        w.p.mirror.join(karo_text::session_claims::DIR).join("c"),
        "/claimed\n",
    )
    .unwrap();
    assert_eq!(clone_of(&w.p, &json!({"sessionId": "c"})), "/claimed");
    // a claim written before the map moved (503 T53), then a map the setting names
    let old = w.p.mirror.join(karo_text::session_claims::OLD_DIR);
    std::fs::create_dir_all(&old).unwrap();
    std::fs::write(old.join("o"), "/before").unwrap();
    assert_eq!(clone_of(&w.p, &json!({"sessionId": "o"})), "/before");
    let mut set = w.p;
    set.clones = Some(old);
    assert_eq!(clone_of(&set, &json!({"sessionId": "o"})), "/before");
    assert_eq!(clone_of(&set, &json!({"sessionId": "c"})), "");
}

// Asserts STALLED_SESSION_MARKED.stall_shape.
#[test]
fn unfinished_work_is_named() {
    let w = world("work");
    let c = w.clone.to_string_lossy().into_owned();
    assert_eq!(unfinished(&w.p, &c), "");
    w.dirty();
    git(&w.clone, &["add", "."]);
    git(&w.clone, &["commit", "-q", "-m", "x"]);
    assert_eq!(unfinished(&w.p, &c), "commits not on main");
    // under the tiers `staging` is asked, and work it holds is finished though main lacks it
    git(&w.p.mirror, &["update-ref", "refs/heads/staging", "HEAD"]);
    assert_eq!(unfinished(&w.p, &c), "commits not handed in");
    git(&w.p.mirror, &["fetch", "-q", &c, "HEAD"]);
    let head = run(&c, &["rev-parse", "HEAD"]).out;
    git(
        &w.p.mirror,
        &["update-ref", "refs/heads/staging", head.trim()],
    );
    assert_eq!(unfinished(&w.p, &c), "");
    git(&w.p.mirror, &["update-ref", "-d", "refs/heads/staging"]);
    w.dirty();
    std::fs::write(w.clone.join("more"), "").unwrap();
    let fake = w.root.join("proc/500");
    std::fs::create_dir_all(&fake).unwrap();
    std::fs::write(fake.join("comm"), "make\n").unwrap();
    std::fs::write(fake.join("cmdline"), "make\0done\0").unwrap();
    std::os::unix::fs::symlink(&w.clone, fake.join("cwd")).unwrap();
    let w = World {
        p: Paths {
            proc: w.root.join("proc"),
            ..w.p
        },
        ..w
    };
    assert_eq!(
        unfinished(&w.p, &c),
        "uncommitted changes, commits not on main, a live make"
    );
}

// Asserts STALLED_SESSION_MARKED.retry_wait_exempt.
#[test]
fn a_retry_wait_exempts_only_a_live_current_queue() {
    let mut w = world("retry");
    let dir = w.clone.join(".git/page-sessions");
    std::fs::create_dir_all(&dir).unwrap();
    let log = dir.join("run-a.log");
    std::fs::write(
        &log,
        "started s x\nfailed s rc=1 - waiting 15 min (reset), then resuming\n\n",
    )
    .unwrap();
    std::fs::write(dir.join("other.txt"), "").unwrap();
    let c = w.clone.to_string_lossy().into_owned();
    let proc = w.root.join("proc");
    let at = proc.join("4242");
    std::fs::create_dir_all(&at).unwrap();
    std::fs::create_dir_all(proc.join("self")).unwrap();
    w.p.proc = proc;
    let t = now();
    assert!(!in_retry_wait(&w.p, &c, "s", t));
    // an argv of another program, and a process that only names the log, exempt nothing
    for loose in [
        format!(
            "python3\0page_session_runner.py\0--work\0{}\0",
            log.display()
        ),
        format!(
            "bash\0-c\0sleep 600\0karo-gate\0page-session\0--work\0r\0n\0[]\0[]\0{}\0",
            log.display()
        ),
    ] {
        std::fs::write(at.join("cmdline"), loose).unwrap();
        assert!(!in_retry_wait(&w.p, &c, "s", t));
    }
    let argv = format!(
        "/home/u/.cache/l7r-cargo-target/x/tool/karo-gate\0page-session\0--work\0/r\0n\0[]\0[]\0{}\0",
        log.display()
    );
    // the runner started by the area's own program too, as a tree with edited tools runs it (501 T45)
    for argv in [argv.replace("tool/karo-gate", "tool/karo-gate-rest"), argv] {
        std::fs::write(at.join("cmdline"), argv).unwrap();
        assert!(in_retry_wait(&w.p, &c, "s", t));
    }
    assert!(!in_retry_wait(&w.p, &c, "other", t));
    assert!(!in_retry_wait(&w.p, &c, "s", t + 3600.0));
    std::fs::write(&log, "started s x\nsome other line\n").unwrap();
    assert!(!in_retry_wait(&w.p, &c, "s", t));
}

// Asserts STALLED_SESSION_MARKED.host_tab_marked.
#[test]
fn a_stall_lands_on_its_own_pane_else_its_hosts() {
    let mut w = world("host");
    let c = w.clone.to_string_lossy().into_owned();
    let own = json!({"tmux": "@1.%3"});
    assert_eq!(host_pane(&w.p, &own, &[], &c), ("%3".to_owned(), true));
    let host = json!({"sessionId": "disp", "tmux": "@1.%9"});
    let parker = json!({"sessionId": "park", "tmux": "@1.%8", "parkedJobId": "job"});
    let at = w.root.join("proc/77");
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("environ"), "A=1\0KARO_DISPATCHER=disp\0").unwrap();
    w.p.proc = w.root.join("proc");
    let headless = json!({"sessionId": "h", "pid": 77});
    let regs = [host, parker.clone()];
    assert_eq!(
        host_pane(&w.p, &headless, &regs, &c),
        ("%9".to_owned(), false)
    );
    let bg = json!({"sessionId": "b", "jobId": "job", "pid": "78"});
    assert_eq!(host_pane(&w.p, &bg, &regs, &c), ("%8".to_owned(), false));
    std::fs::write(
        w.p.mirror.join(karo_text::session_claims::DIR).join("near"),
        &c,
    )
    .unwrap();
    let near = json!({"sessionId": "near", "kind": "interactive", "tmux": "@1.%7"});
    let lone = json!({"sessionId": "l"});
    assert_eq!(
        host_pane(&w.p, &lone, &[near], &c),
        ("%7".to_owned(), false)
    );
    assert_eq!(
        host_pane(&w.p, &lone, &[parker], &c),
        (String::new(), false)
    );
}

// Asserts STALLED_SESSION_MARKED.stall_shape.
#[test]
fn what_is_not_a_stall() {
    let w = world("not");
    let e = w.session("s", &json!({}), 7200);
    let t = now();
    assert!(judge(&w.p, &json!({"sessionId": "never"}), t).is_none());
    assert!(judge(&w.p, &e, t).is_none());
    w.dirty();
    assert_eq!(
        judge(&w.p, &e, t).map(|s| s.what).as_deref(),
        Some("uncommitted changes")
    );
    assert!(judge(&w.p, &json!({"sessionId": "s", "status": "waiting"}), t).is_none());
    assert!(judge(&w.p, &e, t - 7000.0).is_none());
    let ask_rec = json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "name": "AskUserQuestion"}]}});
    std::fs::write(w.root.join("projects/p/s.jsonl"), format!("{ask_rec}\n")).unwrap();
    assert!(judge(&w.p, &e, now() + 7200.0).is_none());
    std::fs::write(w.root.join("projects/p/s.jsonl"), "{}\n").unwrap();
    std::fs::remove_file(w.p.mirror.join(karo_text::session_claims::DIR).join("s")).unwrap();
    assert!(judge(&w.p, &json!({"sessionId": "s", "cwd": "/"}), now() + 7200.0).is_none());
    std::fs::create_dir_all(w.root.join("projects/p/q/subagents")).unwrap();
    std::fs::write(w.root.join("projects/p/q/subagents/agent-1.jsonl"), "").unwrap();
    std::fs::write(w.root.join("projects/p/q/subagents/note.txt"), "").unwrap();
    std::fs::write(w.root.join("projects/p/q.jsonl"), "").unwrap();
    assert!(judge(&w.p, &json!({"sessionId": "q"}), now()).is_none());
}

// A session silent for hours whose workflow's agent wrote a moment ago is at work.
// Asserts STALLED_SESSION_MARKED.stall_shape.
#[test]
fn a_session_whose_workflow_writes_is_not_stalled() {
    let w = world("workflow");
    let e = w.session("s", &json!({}), 7200);
    w.dirty();
    assert!(judge(&w.p, &e, now()).is_some());
    let run = w.root.join("projects/p/s/subagents/workflows/wf_1");
    std::fs::create_dir_all(&run).unwrap();
    std::fs::write(run.join("agent-1.jsonl"), "").unwrap();
    assert!(judge(&w.p, &e, now()).is_none());
}

// Asserts STALLED_SESSION_MARKED.nudged_in_own_pane.
#[test]
fn the_input_line_must_be_the_bare_prompt() {
    let w = world("input");
    assert!(!input_empty(&w.p, "%1"));
    w.screen("❯ ");
    assert!(input_empty(&w.p, "%1"));
    w.screen("❯ half a sentence");
    assert!(!input_empty(&w.p, "%1"));
    w.screen("❯\ntwo lines");
    assert!(!input_empty(&w.p, "%1"));
}

// Asserts STALLED_SESSION_MARKED.host_tab_marked.
#[test]
fn the_resume_command_names_a_page_sessions_brief() {
    let w = world("resume");
    let e = json!({"sessionId": "s", "cwd": "/w"});
    let c = w.clone.to_string_lossy().into_owned();
    assert_eq!(resume_command(&e, &c), "cd /w && claude --resume s");
    assert_eq!(
        resume_command(&json!({"sessionId": "s"}), &c),
        format!("cd {c} && claude --resume s")
    );
    std::fs::create_dir_all(w.clone.join(".git/page-sessions")).unwrap();
    std::fs::write(
        w.clone.join(".git/page-sessions/index.txt"),
        "other b\ns the-brief.md\n",
    )
    .unwrap();
    assert_eq!(
        resume_command(&e, &c),
        "make page-session BRIEF=\"resume:s:the-brief.md\""
    );
}

// Asserts STALLED_SESSION_MARKED.tab_marked.
// Asserts STALLED_SESSION_MARKED.nudged_in_own_pane.
#[test]
fn a_pass_marks_rings_and_nudges_once_per_stall() {
    let w = world("pass");
    w.dirty();
    w.session("s", &json!({"tmux": "@1.%1"}), 7200);
    w.screen("❯ ");
    let said = run_pass(&w.p, now());
    assert!(
        said.len() == 1
            && said[0].contains("stalled name-s (s) idle 12")
            && said[0].contains("marked %1 (own); nudged")
            && !said[0].contains("resume")
    );
    let tty = std::fs::read_to_string(w.root.join("tty-%1")).unwrap();
    assert!(tty.contains("STALLED 2h00m - name-s\u{7}\u{7}"));
    assert!(
        w.sent()
            .contains("send-keys -t %1 -l watchdog (feature 295)")
            && w.sent().contains("send-keys -t %1 Enter")
    );
    std::fs::remove_file(w.root.join("sent")).unwrap();
    assert_eq!(run_pass(&w.p, now()).len(), 1);
    let tty = std::fs::read_to_string(w.root.join("tty-%1")).unwrap();
    assert!(!tty.ends_with("\u{7}\u{7}") && w.sent().is_empty());
    assert_eq!(
        std::fs::read_to_string(w.p.state.join("log"))
            .unwrap()
            .lines()
            .count(),
        2
    );
}

// Asserts STALLED_SESSION_MARKED.host_tab_marked.
#[test]
fn a_paneless_stall_is_logged_and_a_dry_run_touches_nothing() {
    let mut w = world("paneless");
    w.dirty();
    w.session("s", &json!({"name": ""}), 7200);
    let said = run_pass(&w.p, now());
    assert!(
        said[0].contains("stalled clone (s)")
            && said[0].contains("no tab, logged only; resume: cd ")
    );
    w.p.dry = true;
    let before = std::fs::read_to_string(w.p.state.join("log")).unwrap();
    assert!(run_pass(&w.p, now())[0].starts_with("would mark  (s) idle 12"));
    assert_eq!(
        std::fs::read_to_string(w.p.state.join("log")).unwrap(),
        before
    );
}

// Asserts STALLED_SESSION_MARKED.host_tab_marked.
#[test]
fn a_tab_that_cannot_be_found_and_a_host_tab() {
    let w = world("hosttab");
    w.dirty();
    program("tmux", |_, _| says(0, ""));
    w.session("own", &json!({"tmux": "@1.%2"}), 7200);
    assert!(run_pass(&w.p, now())
        .iter()
        .any(|l| l.contains("stalled name-own (own)") && l.contains("no tab")));
    let tty = w.root.join("tty");
    program("tmux", move |_, _| {
        std::fs::write(&tty, "").unwrap();
        says(0, &tty.to_string_lossy())
    });
    w.session("bg", &json!({"jobId": "j"}), 7200);
    w.session("parker", &json!({"tmux": "@1.%4", "parkedJobId": "j"}), 0);
    assert!(run_pass(&w.p, now())
        .iter()
        .any(|l| l.contains("stalled name-bg (bg)") && l.contains("marked %4 (host)")));
    assert!(run_pass(
        &Paths {
            sessions: w.root.join("none"),
            ..w.p
        },
        now()
    )
    .is_empty());
}

// A `/proc` holding one process, started `age` seconds ago.
fn process(w: &mut World, pid: &str, argv0: &str, cwd: &Path, age: u64) {
    let proc = w.root.join("proc");
    let dir = proc.join(pid);
    std::fs::create_dir_all(&dir).unwrap();
    let at = whole(now());
    std::fs::write(
        proc.join("stat"),
        format!("cpu 1\nbtime {}\n", at - 100_000),
    )
    .unwrap();
    std::fs::write(dir.join("cmdline"), format!("{argv0}\0static\0")).unwrap();
    let ticks = (100_000 - age) * 100;
    std::fs::write(
        dir.join("stat"),
        format!("{pid} (x y) S 1 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 {ticks}\n"),
    )
    .unwrap();
    let link = dir.join("cwd");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(cwd, &link).unwrap();
    w.p.proc = proc;
}

// Asserts STALLED_SESSION_MARKED.long_make_told.
#[test]
fn a_long_make_in_the_clone_is_told_once_even_to_a_session_that_is_talking() {
    let mut w = world("long");
    w.session("s", &json!({"tmux": "@1.%1"}), 1);
    let clone = w.clone.clone();
    process(&mut w, "7", "make", &clone.join("sub"), 2000);
    process(&mut w, "8", "/usr/bin/make", &clone, 7000);
    w.screen("❯ typing");
    assert!(run_pass(&w.p, now()).is_empty());
    w.screen("❯ ");
    let said = run_pass(&w.p, now());
    assert!(
        said.len() == 1
            && said[0].contains("long run name-s (s): /usr/bin/make static (pid 8) 1h56m")
    );
    assert!(w
        .sent()
        .contains("watchdog: `/usr/bin/make static` (pid 8) has been running 1h56m"));
    assert!(std::fs::read_to_string(w.root.join("tty-%1"))
        .unwrap()
        .ends_with("\u{7}\u{7}"));
    std::fs::remove_file(w.root.join("sent")).unwrap();
    assert!(run_pass(&w.p, now()).is_empty() && w.sent().is_empty());
}

// Asserts STALLED_SESSION_MARKED.long_make_told.
#[test]
fn only_a_make_inside_the_clone_past_the_limit_counts() {
    let mut w = world("long-not");
    w.session("s", &json!({"tmux": "@1.%1"}), 1);
    w.screen("❯ ");
    let (clone, other) = (w.clone.clone(), w.root.join("mirror"));
    process(&mut w, "7", "make", &clone, 60);
    process(&mut w, "8", "make", &other, 7000);
    process(&mut w, "9", "cargo", &clone, 7000);
    assert!(run_pass(&w.p, now()).is_empty());
    std::fs::write(w.root.join("proc/stat"), "cpu 1\n").unwrap();
    assert!(run_pass(&w.p, now()).is_empty());
}

// Catches a builder's slow check told as stuck at the bound sized on gate runs (S1432), and one that is stuck never told: each of the
// four makes is passed over at 1h56m and told past two hours, and a make beside it keeps the gate's bound.
// Asserts STALLED_SESSION_MARKED.long_make_told.
#[test]
fn a_builder_s_own_make_is_told_past_two_hours_alone() {
    let mut w = world("long-builder");
    w.session("s", &json!({}), 1);
    let clone = w.clone.clone();
    for (n, target) in BUILDER_MAKES.iter().enumerate() {
        for (age, told) in [(7000, false), (7300, true)] {
            // a pid of its own each time, as a make told once is not told again
            let pid = format!("{}", 10 + 2 * n + usize::from(told));
            process(&mut w, &pid, "make", &clone, age);
            let dir = w.root.join("proc").join(&pid);
            std::fs::write(dir.join("cmdline"), format!("make\0{target}\0CRATE=a b\0")).unwrap();
            let said = run_pass(&w.p, now());
            assert_eq!(said.len(), usize::from(told), "{target} {age}: {said:?}");
            std::fs::remove_dir_all(&dir).unwrap();
        }
    }
    process(&mut w, "7", "make", &clone, 2000);
    assert!(run_pass(&w.p, now())[0].contains("make static (pid 7) 33m"));
}

// Asserts STALLED_SESSION_MARKED.long_make_told.
#[test]
fn a_long_make_with_no_pane_is_logged_and_a_dry_run_only_says_so() {
    let mut w = world("long-paneless");
    w.session("s", &json!({}), 1);
    let clone = w.clone.clone();
    process(&mut w, "7", "make", &clone, 7000);
    w.p.dry = true;
    assert_eq!(
        run_pass(&w.p, now()),
        ["would warn name-s of make static (pid 7)"]
    );
    assert!(!w.p.state.join("s.long-run").exists());
    w.p.dry = false;
    assert!(run_pass(&w.p, now())[0].contains("long run name-s (s)"));
    assert_eq!(
        std::fs::read_to_string(w.p.state.join("s.long-run")).unwrap(),
        "7"
    );
    std::fs::remove_file(w.p.mirror.join(karo_text::session_claims::DIR).join("s")).unwrap();
    std::fs::remove_file(w.p.state.join("s.long-run")).unwrap();
    assert!(run_pass(&w.p, now()).is_empty());
}

// Asserts STALLED_SESSION_MARKED.own_lane_wait_exempt.
#[test]
fn the_session_waiting_on_its_clone_s_live_lane_runner_is_exempt_and_nothing_else_is() {
    let mut w = world("lane");
    let e = w.session("s", &json!({}), 7200);
    // a second session of the same clone, another process: the coordinator's wait never exempts it
    let other = w.session("o", &json!({"pid": 999_999}), 7200);
    w.dirty();
    let proc = w.root.join("proc");
    let at = proc.join("4343");
    std::fs::create_dir_all(&at).unwrap();
    std::fs::create_dir_all(proc.join("self")).unwrap();
    w.p.proc = proc;
    let t = now();
    let me = u64::from(std::process::id());
    let common = w.clone.join(".git");
    let c = w.clone.to_string_lossy().into_owned();
    assert!(!lane_works(&w.p, &c, Some(me)));
    // the session's `make lane-wait`: the wait 4344, its shell 4345, the session's own process above them
    let waits = w.p.proc.join("4344");
    let shell = w.p.proc.join("4345");
    std::fs::create_dir_all(&waits).unwrap();
    std::fs::create_dir_all(&shell).unwrap();
    std::fs::write(waits.join("cmdline"), "/x/karo-gate\0lane\0wait\0").unwrap();
    std::fs::write(waits.join("stat"), "4344 (karo-gate (x)) S 4345 1 1\n").unwrap();
    std::fs::write(shell.join("stat"), format!("4345 (bash) S {me} 1 1\n")).unwrap();
    std::os::unix::fs::symlink(w.clone.join("sub"), waits.join("cwd")).unwrap();
    // the runner of another clone, a process that only names the directory, and a runner with words after its own exempt nothing
    for loose in [
        "/x/karo-gate\0lane\0--work\0/elsewhere/.git\0".to_owned(),
        format!("bash\0-c\0karo-gate lane --work\0{}\0", common.display()),
        format!("/x/karo-gate\0lane\0status\0{}\0", common.display()),
        format!("/x/karo-gate\0lane\0--work\0{}\0more\0", common.display()),
    ] {
        std::fs::write(at.join("cmdline"), loose).unwrap();
        assert!(!lane_works(&w.p, &c, Some(me)));
        assert!(judge(&w.p, &e, t).is_some());
    }
    let argv = format!(
        "/home/u/.cache/l7r-cargo-target/x/tool/karo-gate\0lane\0--work\0{}\0",
        common.display()
    );
    // the runner and the wait by the lane's own program too (501 T45)
    let area = argv.replace("tool/karo-gate", "tool/karo-gate-lane");
    std::fs::write(at.join("cmdline"), area).unwrap();
    std::fs::write(waits.join("cmdline"), "/x/karo-gate-lane\0lane\0wait\0").unwrap();
    assert!(lane_works(&w.p, &c, Some(me)));
    std::fs::write(waits.join("cmdline"), "/x/karo-gate\0lane\0wait\0").unwrap();
    std::fs::write(at.join("cmdline"), &argv).unwrap();
    assert!(lane_works(&w.p, &c, Some(me)));
    assert!(judge(&w.p, &e, t).is_none());
    // the session's `make watchdog`, its one wake-up now, by either program; and the check tier's runner, alone alive
    let check = format!(
        "/x/karo-gate\0lane\0--work\0--tier\0check\0{}\0",
        common.display()
    );
    for (watch, runner) in [
        ("/x/karo-gate\0lane\0watchdog\0", &argv),
        ("/x/karo-gate-lane\0lane\0watchdog\0", &argv),
        ("/x/karo-gate\0lane\0watchdog\0", &check),
        ("/x/karo-gate\0lane\0wait\0", &check),
    ] {
        std::fs::write(waits.join("cmdline"), watch).unwrap();
        std::fs::write(at.join("cmdline"), runner).unwrap();
        assert!(lane_works(&w.p, &c, Some(me)), "{watch} {runner}");
        assert!(judge(&w.p, &e, t).is_none());
        assert!(judge(&w.p, &other, t).is_some());
    }
    // the check tier's runner of another clone
    let away = "/x/karo-gate\0lane\0--work\0--tier\0check\0/elsewhere/.git\0";
    std::fs::write(at.join("cmdline"), away).unwrap();
    assert!(!lane_works(&w.p, &c, Some(me)));
    std::fs::write(at.join("cmdline"), &argv).unwrap();
    // the other session of the clone, and an entry with no pid, are judged while the coordinator waits
    assert!(judge(&w.p, &other, t).is_some());
    assert!(!lane_works(&w.p, &c, None));
    // a clone that names no git tree: its `<clone>/.git`, which no runner works on
    let nowhere = w.root.join("nowhere").to_string_lossy().into_owned();
    assert!(!lane_works(&w.p, &nowhere, Some(me)));
    // a chain that reaches init, a parent with no stat, and a cycle never reach the session
    for parent in ["1", "4346", "4344"] {
        let line = format!("4345 (bash) S {parent} 1 1\n");
        std::fs::write(shell.join("stat"), line).unwrap();
        assert!(!lane_works(&w.p, &c, Some(me)), "{parent}");
    }
    std::fs::write(shell.join("stat"), format!("4345 (bash) S {me} 1 1\n")).unwrap();
    // a wait elsewhere, or with other words, exempts nothing; nor the runner alone
    for (wait, cwd) in [
        ("/x/karo-gate\0lane\0wait\0", Path::new("/elsewhere")),
        ("/x/karo-gate\0lane\0wait\0more\0", w.clone.as_path()),
        ("/x/karo-gate\0lane\0status\0", w.clone.as_path()),
        ("/x/karo-gate\0lane\0watchdog\0", Path::new("/elsewhere")),
        ("/x/karo-gate\0lane\0watchdog\0stop\0", w.clone.as_path()),
    ] {
        std::fs::write(waits.join("cmdline"), wait).unwrap();
        std::fs::remove_file(waits.join("cwd")).unwrap();
        std::os::unix::fs::symlink(cwd, waits.join("cwd")).unwrap();
        assert!(!lane_works(&w.p, &c, Some(me)));
    }
    std::fs::remove_dir_all(&waits).unwrap();
    assert!(!lane_works(&w.p, &c, Some(me)));
    assert!(judge(&w.p, &e, t).is_some());
}

// The coordinator's backgrounded `make lane-wait` runs as long as the lane owes it nothing, by design, so the long-run warning passes
// it over whether or not the lane's runner lives - and only it: a long `make static` beside it is still told.
// Asserts STALLED_SESSION_MARKED.long_make_told.
#[test]
fn a_long_make_lane_wait_is_not_told_while_the_session_s_lane_works() {
    let mut w = world("long-lane");
    w.session("s", &json!({"tmux": "@1.%1"}), 1);
    w.screen("❯ ");
    let clone = w.clone.clone();
    let me = std::process::id();
    process(&mut w, "7", "make", &clone, 7000);
    std::fs::write(w.root.join("proc/7/cmdline"), "make\0lane-wait\0").unwrap();
    // the runner of the clone and the session's own wait
    let (runner, waits) = (w.p.proc.join("4343"), w.p.proc.join("4344"));
    std::fs::create_dir_all(&runner).unwrap();
    std::fs::create_dir_all(&waits).unwrap();
    let argv = format!(
        "/x/karo-gate\0lane\0--work\0{}\0",
        clone.join(".git").display()
    );
    std::fs::write(runner.join("cmdline"), argv).unwrap();
    std::fs::write(waits.join("cmdline"), "/x/karo-gate\0lane\0wait\0").unwrap();
    std::fs::write(waits.join("stat"), format!("4344 (karo-gate) S {me} 1 1\n")).unwrap();
    std::os::unix::fs::symlink(&clone, waits.join("cwd")).unwrap();
    assert!(run_pass(&w.p, now()).is_empty());
    // another long make beside it is told, the wait passed over though it is the older
    process(&mut w, "8", "make", &clone, 5000);
    let said = run_pass(&w.p, now());
    assert!(said.len() == 1 && said[0].contains("make static (pid 8)"));
    std::fs::remove_dir_all(w.p.proc.join("8")).unwrap();
    // the runner gone (an idle lane between batches), the wait is still passed over: it returns only on an owed action, a dead runner
    // over an open batch among them, so its length says nothing
    std::fs::remove_dir_all(&runner).unwrap();
    std::fs::remove_dir_all(&waits).unwrap();
    assert!(run_pass(&w.p, now()).is_empty());
}

// The coordinator's backgrounded `make watchdog` runs until the lane owes the session an action or it finds the session idle over work,
// by design, so the long-run warning passes it over as it does `make lane-wait` - a long `make static` beside it still told.
// Asserts STALLED_SESSION_MARKED.long_make_told.
#[test]
fn a_long_make_watchdog_is_not_told() {
    let mut w = world("long-watchdog");
    w.session("s", &json!({"tmux": "@1.%1"}), 1);
    w.screen("❯ ");
    let clone = w.clone.clone();
    process(&mut w, "7", "make", &clone, 7000);
    std::fs::write(w.root.join("proc/7/cmdline"), "make\0-C\0/c\0watchdog\0").unwrap();
    assert!(run_pass(&w.p, now()).is_empty());
    process(&mut w, "8", "make", &clone, 5000);
    let said = run_pass(&w.p, now());
    assert!(said.len() == 1 && said[0].contains("make static (pid 8)"));
    let argv = |words: &[&str]| words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
    assert!(super::watchdog_make(&argv(&["make", "-s", "watchdog", ""])));
    assert!(!super::watchdog_make(&argv(&["make", "watchdog-stop"])));
    // an empty argv (a process whose cmdline read empty) is no make at all
    assert!(!super::watchdog_make(&[]));
}

// Asserts STALLED_SESSION_MARKED.long_make_told.
#[test]
fn a_make_lane_wait_is_its_one_target_past_flags_and_assignments() {
    let argv = |words: &[&str]| words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
    for yes in [
        &["make", "lane-wait", ""][..],
        &["/usr/bin/make", "-s", "LANE_WAIT_POLL_S=2", "lane-wait"],
        &["make", "-C", "/c", "lane-wait"],
        // the flags and their values in any order, a long valued flag's too
        &["make", "-C", "/c", "-s", "lane-wait", ""],
        &["make", "-s", "-C", "/c", "lane-wait"],
        &["make", "--directory", "/c", "-s", "lane-wait"],
    ] {
        assert!(super::lane_wait_make(&argv(yes)));
    }
    for no in [
        &[][..],
        &["make", "lane-wait", "static"],
        &["make", "lane"],
        &["make", "-s", "/c", "lane-wait"],
        &["cargo", "lane-wait"],
    ] {
        assert!(!super::lane_wait_make(&argv(no)));
    }
}

// Asserts STALLED_SESSION_MARKED.long_make_told.
#[test]
fn a_make_wait_for_is_the_conditional_waiter() {
    let argv = |words: &[&str]| words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
    for yes in [
        &["make", "wait-for", "COND=on-develop:483 T38", ""][..],
        &["make", "-C", "/c", "-s", "wait-for", "OWED=3"],
    ] {
        assert!(super::waiter_make(&argv(yes)));
    }
    for no in [
        &["make", "lane-wait"][..],
        &["make", "wait-for", "static"],
        // `make owe` records its item and returns, so a long one is a stall
        &["make", "owe", "NOTE=x", "WHEN=landed:483 T38"],
        &["cargo", "wait-for"],
        &[],
    ] {
        assert!(!super::waiter_make(&argv(no)));
    }
}

// In the develop branch layout the coordinator's tree is a worktree of the main checkout, its `.git` a file, and the lane's runner works
// on the one common directory, `<main checkout>/.git` (the layout resolver's word, never `<tree>/.git`) - so the session waiting on it
// there is exempt as it is in a plain clone.
// Asserts STALLED_SESSION_MARKED.own_lane_wait_exempt.
#[test]
fn in_the_develop_branch_layout_the_lane_runner_of_the_main_checkout_s_common_directory_exempts_its_waiting_session(
) {
    let mut w = world("lane-layout");
    let tree = w.p.mirror.join(".worktrees/coordinator");
    git(
        &w.p.mirror,
        &["worktree", "add", "-q", "--detach", &tree.to_string_lossy()],
    );
    let proc = w.root.join("proc");
    std::fs::create_dir_all(proc.join("self")).unwrap();
    w.p.proc = proc;
    let me = u64::from(std::process::id());
    let (runner, waits) = (w.p.proc.join("4343"), w.p.proc.join("4344"));
    std::fs::create_dir_all(&runner).unwrap();
    std::fs::create_dir_all(&waits).unwrap();
    let work = |common: &Path| format!("/x/karo-gate\0lane\0--work\0{}\0", common.display());
    std::fs::write(waits.join("cmdline"), "/x/karo-gate\0lane\0wait\0").unwrap();
    std::fs::write(waits.join("stat"), format!("4344 (karo-gate) S {me} 1 1\n")).unwrap();
    std::os::unix::fs::symlink(&tree, waits.join("cwd")).unwrap();
    let t = tree.to_string_lossy().into_owned();
    std::fs::write(runner.join("cmdline"), work(&w.p.mirror.join(".git"))).unwrap();
    assert!(lane_works(&w.p, &t, Some(me)));
    // a runner named for the tree's own `.git` (a file, no common directory) exempts nothing
    std::fs::write(runner.join("cmdline"), work(&tree.join(".git"))).unwrap();
    assert!(!lane_works(&w.p, &t, Some(me)));
}

// A headless session (`claude -p`, the registry's `entrypoint` `sdk-cli`) names in its `tmux` the pane it was started from, never a pane
// of its own. It is logged, never marked on that pane, which someone else works in, and never nudged there.
// Asserts STALLED_SESSION_MARKED.host_tab_marked.
#[test]
fn a_headless_session_is_never_marked_on_the_pane_it_inherited() {
    let w = world("inherited");
    let c = w.clone.to_string_lossy().into_owned();
    let sdk = json!({"sessionId": "b", "entrypoint": "sdk-cli", "tmux": "0:@0.%0"});
    assert_eq!(host_pane(&w.p, &sdk, &[], &c), (String::new(), false));
    // nor is its inherited pane a host's for another session of its tree
    std::fs::write(
        w.p.mirror.join(karo_text::session_claims::DIR).join("b"),
        &c,
    )
    .unwrap();
    let near = json!({"sessionId": "b", "kind": "interactive", "entrypoint": "sdk-cli", "tmux": "0:@0.%0"});
    let lone = json!({"sessionId": "l"});
    assert_eq!(host_pane(&w.p, &lone, &[near], &c), (String::new(), false));
    w.dirty();
    w.session(
        "b",
        &json!({"entrypoint": "sdk-cli", "tmux": "0:@0.%0", "name": "b1-db"}),
        7200,
    );
    w.screen("❯ ");
    let said = run_pass(&w.p, now());
    let logged = said.len() == 1
        && said[0].contains("stalled b1-db (b)")
        && said[0].contains("no tab, logged only; resume: ");
    assert!(logged, "{said:?}");
    assert!(!w.root.join("tty-%0").exists() && w.sent().is_empty());
}
