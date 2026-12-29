// The launch: the floor's flags, the write cap at launch, every kind of queue item, the detached start, and the command line's refusals
// and raises. The queue's own loop is `work/tests.rs`; neither starts a real session.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::{
    admit, brief_feature, cli, command, detach, floor_flags, launch, new_item, plan, uuid4,
    Admitted, Ctx, Stop, WAIT,
};
use crate::escape_log;

pub(super) fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

pub(super) fn executable(path: &Path, text: &str) {
    // written by `install` (`core::write_executable`), never this process: a file it wrote itself can be "Text file busy" when run while
    // another test thread's fork holds it open
    put(path, "");
    l7r_gate_core::write_executable(path, text);
}

// A tree `<checkout>/.worktrees/me` of the develop branch layout ([`crate::tests::layout_tree`]) with the three prompt files, its record
// holding questions 0001-0003 (no real pointer: a scratch record).
pub(super) fn tree(d: &Path) -> String {
    let (_, root) = crate::tests::layout_tree(d, "me");
    put(
        &root.join("docs/instructions/append-system-prompt.md"),
        "the standing authorization\n",
    );
    put(
        &root.join("docs/instructions/any-session.md"),
        "every session's rules\n",
    );
    put(
        &root.join("docs/instructions/page-session-rules.md"),
        "  the rules  \n",
    );
    for n in ["0001", "0002", "0003"] {
        put(&root.join(format!("research/questions/{n}-q.html")), "");
    }
    root.to_string_lossy().into_owned()
}

// The main checkout of [`tree`]'s tree, which holds the git common directory its sessions' logs are made in.
pub(super) fn checkout(root: &str) -> &str {
    root.trim_end_matches("/.worktrees/me")
}

pub(super) fn ctx<'a>(root: &str, escape: &'a escape_log::Env<'a>) -> Ctx<'a> {
    Ctx {
        root: root.to_owned(),
        name: "me".to_owned(),
        extra: vec!["--model".to_owned(), "opus".to_owned()],
        cwd: "/".to_owned(),
        escape,
    }
}

fn says(write: bool, blocks: &str) -> Admitted {
    Admitted {
        write,
        blocks: blocks.to_owned(),
    }
}

pub(super) fn write_brief(n: usize) -> String {
    let items: String = (0..n)
        .flat_map(|i| ["- A".to_owned(), (10 + i).to_string(), " item\n".to_owned()])
        .collect();
    format!("# brief\nBlocks: none\n\n## Your items\n{items}")
}

#[test]
fn the_floor_s_flags_exclude_both_root_files_and_append_the_rules() {
    let d = l7r_gate_core::ci::fixtures::scratch("runner-floor");
    let root = tree(&d);
    let flags = floor_flags(&format!("{root}/"), None);
    let main = checkout(&root);
    assert_eq!(
        &flags[..4],
        [
            "--disable-slash-commands",
            "--strict-mcp-config",
            "--tools",
            "Bash,Read,Edit,Write,Grep,Glob,Agent,WebFetch,WebSearch"
        ]
    );
    // the main checkout's CLAUDE.md is excluded beside the tree's: it stands above the tree and would load with it
    assert_eq!(
        flags[5],
        format!("{{\"claudeMdExcludes\": [\"{main}/CLAUDE.md\", \"{root}/CLAUDE.md\"]}}")
    );
    assert_eq!(
        flags[6..],
        [
            "--append-system-prompt".to_owned(),
            "the standing authorization\n\nevery session's rules\n\nthe rules".to_owned()
        ]
    );
    // a tree of before the files moved gives them from their old place
    let at = Path::new(&root);
    std::fs::create_dir(at.join("scripts")).unwrap();
    std::fs::rename(at.join("docs/instructions"), at.join("scripts/container")).unwrap();
    assert_eq!(floor_flags(&root, None)[6..], flags[6..]);
    assert_eq!(floor_flags("/plain", Some("")).len(), 6);
    assert_eq!(
        floor_flags("/plain", None)[5],
        "{\"claudeMdExcludes\": [\"/plain/CLAUDE.md\"]}"
    );
    let id = uuid4();
    assert_eq!((id.len(), &id[14..15]), (36, "4"));
    assert!(matches!(&id[19..20], "8" | "9" | "a" | "b"));
}

// Asserts AGENT_SHARED_PROMPT_IN_FILE.unchanging_first. Catches a session that writes the user's CLAUDE.md fresh in its first message, one
// that has it twice, and one that loses it.
#[test]
fn a_session_has_the_user_s_file_in_its_system_prompt_and_not_in_its_message() {
    let d = l7r_gate_core::ci::fixtures::scratch("runner-user-file");
    let root = tree(&d);
    let home = d.join("home").to_string_lossy().into_owned();
    let var = |k: &str| (k == "HOME").then(|| home.clone());
    let esc = escape_log::Env {
        var: &var,
        cwd: PathBuf::from(&root),
        command: "runner".to_owned(),
    };
    let after = |flag: &str| {
        let cmd = command(&ctx(&root, &esc), "/b.md", "s");
        cmd[cmd.iter().position(|a| a == flag).unwrap() + 1].clone()
    };
    let user = format!("{home}/.claude/CLAUDE.md");
    // no such file: nothing is excluded for it
    assert!(!after("--settings").contains(&user));
    put(Path::new(&user), "the user's rules\n");
    assert!(after("--settings").contains(&user));
    assert_eq!(
        after("--append-system-prompt"),
        "the user's rules\n\nthe standing authorization\n\nevery session's rules\n\nthe rules"
    );
}

#[test]
fn the_write_cap_admits_refuses_or_lets_a_reason_through() {
    let d = l7r_gate_core::ci::fixtures::scratch("runner-admit");
    let root = tree(&d);
    let logs = d.join("log").to_string_lossy().into_owned();
    let vars: HashMap<&str, String> = [("GUARD_LOG_DIR", logs.clone())].into_iter().collect();
    let var = |k: &str| vars.get(k).cloned();
    let esc = escape_log::Env {
        var: &var,
        cwd: PathBuf::from(&root),
        command: "runner".to_owned(),
    };
    let c = ctx(&root, &esc);
    let b = |name: &str, text: &str| {
        let p = format!("{root}/specs/open/features/1-x/briefs/{name}");
        put(Path::new(&p), text);
        p
    };
    assert_eq!(
        admit(&c, &b("w.md", &write_brief(2)), None),
        Ok(says(true, "none"))
    );
    assert_eq!(
        admit(
            &c,
            &b("c.md", "<!-- page-load: kind=check -->\nBlocks: 451 T9"),
            None
        ),
        Ok(says(false, "451 T9"))
    );
    let five = b("five-write.md", &write_brief(5));
    let got = admit(&c, &five, None);
    let refused = matches!(&got, Err(Stop::Refused(why)) if why.starts_with("five-write.md: it assigns 5 questions"));
    assert!(refused);
    assert_eq!(
        admit(&c, "/no/such.md", None),
        Err(Stop::Refused("/no/such.md: no such brief".to_owned()))
    );
    assert_eq!(
        admit(&c, &b("r.md", "## Your items\n- \n"), None),
        Err(Stop::Raised(
            "IndexError: list index out of range".to_owned()
        ))
    );
    let with = |reason: &'static str| {
        let vars: HashMap<&str, String> = [
            ("GUARD_LOG_DIR", logs.clone()),
            ("WRITE_CAP_OK", reason.to_owned()),
        ]
        .into_iter()
        .collect();
        vars
    };
    let good = with("a deliberate larger load");
    let var = |k: &str| good.get(k).cloned();
    let esc = escape_log::Env {
        var: &var,
        cwd: PathBuf::from(&root),
        command: "runner".to_owned(),
    };
    assert_eq!(
        admit(&ctx(&root, &esc), &five, None),
        Ok(says(true, "none"))
    );
    let thin = with("x");
    let var = |k: &str| thin.get(k).cloned();
    let esc = escape_log::Env {
        var: &var,
        cwd: PathBuf::from(&root),
        command: "runner".to_owned(),
    };
    let got = admit(&ctx(&root, &esc), &five, None);
    let refused = matches!(&got, Err(Stop::Refused(why)) if why.starts_with("five-write.md: WRITE_CAP_OK needs a REASON"));
    assert!(refused);
    assert_eq!(std::fs::read_dir(&logs).unwrap().count(), 2);
}

// Catches a page session started with nobody told which task waits on it, which `make task-time` then books as holding up nothing.
#[test]
fn a_brief_that_names_no_waiter_is_refused_at_launch_and_takes_the_session_s_before_it() {
    let d = l7r_gate_core::ci::fixtures::scratch("runner-waiter");
    let root = tree(&d);
    let esc = escape_log::Env {
        var: &unset_var,
        cwd: PathBuf::from(&root),
        command: String::new(),
    };
    let c = ctx(&root, &esc);
    let b = format!("{root}/b.md");
    let mut out = String::new();
    for line in ["", "Blocks: <feature> T<n>", "Blocks: the page's landing"] {
        put(
            Path::new(&b),
            &format!("<!-- page-load: kind=check -->\n{line}\n"),
        );
        let got = plan(&c, "/p", std::slice::from_ref(&b), &mut out);
        let said = matches!(&got, Err(Stop::Refused(why)) if why.starts_with("b.md: it does not say which task waits on its result. ")
            && why.contains("`Blocks: standalone S<n>`") && why.contains("else `Blocks: none`. A brief written for no one task: BLOCKS="));
        assert!(said, "{line}");
        // the session it goes on from says it
        assert_eq!(admit(&c, &b, Some("451 T9")), Ok(says(false, "451 T9")));
        // one started before the rule goes on, its waiter unknown
        let resumed = plan(&c, "/p", &[format!("resume:s1:{b}")], &mut out).unwrap();
        assert_eq!(resumed[0]["blocks"], "");
    }
    // or the start says it, in a form that can be booked
    for (given, want) in [("507 T10", Some("507 T10")), ("T10", None), ("", None)] {
        let var = |k: &str| (k == super::BLOCKS).then(|| given.to_owned());
        let esc = escape_log::Env {
            var: &var,
            cwd: PathBuf::from(&root),
            command: String::new(),
        };
        let got = plan(&ctx(&root, &esc), "/p", std::slice::from_ref(&b), &mut out).ok();
        assert_eq!(got.as_ref().and_then(|q| q[0]["blocks"].as_str()), want);
    }
    // a session started so is resumed with the waiter it was started with, by a command that does not say it
    let var = |k: &str| (k == super::BLOCKS).then(|| "507 T10".to_owned());
    let esc = escape_log::Env {
        var: &var,
        cwd: PathBuf::from(&root),
        command: String::new(),
    };
    let made = plan(&ctx(&root, &esc), "/p", std::slice::from_ref(&b), &mut out).unwrap();
    let again = format!("resume:{}:{b}", made[0]["sid"].as_str().unwrap());
    let resumed = plan(&c, "/p", &[again], &mut out).unwrap();
    assert_eq!(resumed[0]["blocks"], "507 T10");
    // where it cannot be kept, no session starts
    let log = made[0]["log"].as_str().unwrap();
    std::fs::remove_file(Path::new(log).join(super::KEPT)).unwrap();
    std::fs::create_dir(Path::new(log).join(super::KEPT)).unwrap();
    assert!(matches!(super::kept(log, "none"), Err(Stop::Raised(_))));
    // its own line stands before that of the session before it
    put(
        Path::new(&b),
        "<!-- page-load: kind=check -->\nBlocks: standalone S7\n",
    );
    assert_eq!(
        admit(&c, &b, Some("451 T9")),
        Ok(says(false, "standalone S7"))
    );
    let made = plan(&c, "/p", std::slice::from_ref(&b), &mut out).unwrap();
    assert_eq!(made[0]["blocks"], "standalone S7");
}

#[test]
fn a_session_s_command_and_its_feature() {
    let d = l7r_gate_core::ci::fixtures::scratch("runner-command");
    let root = tree(&d);
    let esc = escape_log::Env {
        var: &unset_var,
        cwd: PathBuf::from(&root),
        command: String::new(),
    };
    let c = ctx(&root, &esc);
    let cmd = command(&c, "specs/open/features/2-y/b.md", "sid-1");
    assert_eq!(&cmd[..2], ["claude", "-p"]);
    assert!(cmd[2].starts_with("You are a fresh session started to do the work ONE brief describes. Read /specs/open/features/2-y/b.md first"));
    // the page session works in a pages tree, as `page-session-rules.md` says
    assert!(cmd[2].contains("Commit in this tree as you finish each part"));
    assert_eq!(
        &cmd[3..9],
        [
            "-n",
            "me",
            "--session-id",
            "sid-1",
            "--permission-mode",
            "bypassPermissions"
        ]
    );
    assert_eq!(
        &cmd[cmd.len() - 4..],
        ["--model", "opus", "--output-format", "json"]
    );
    assert_eq!(
        brief_feature("/r/specs/open/features/449-x/briefs/b.md", "/"),
        "specs/open/features/449-x"
    );
    // the same under `specs/open/features/`
    assert_eq!(
        brief_feature("/r/specs/open/features/449-x/briefs/b.md", "/"),
        "specs/open/features/449-x"
    );
    assert_eq!(brief_feature("/r/specs/b.md", "/"), "");
    assert_eq!(brief_feature("/r/b.md", "/"), "");
    let made = new_item(&c, "/b.md", &says(true, "none")).unwrap();
    assert!(Path::new(made["log"].as_str().unwrap()).is_dir());
    assert_eq!(
        (made["brief"].as_str(), made["write"].as_bool()),
        (Some("/b.md"), Some(true))
    );
    put(&d.join("plain/.git"), "");
    let broken = ctx(&d.join("plain").to_string_lossy(), &esc);
    assert!(matches!(
        new_item(&broken, "/b.md", &says(true, "none")),
        Err(Stop::Raised(_))
    ));
    // a git directory whose `page-sessions` is a file: the log directory cannot be made
    put(&d.join("filed/.git/page-sessions"), "");
    let filed = ctx(&d.join("filed").to_string_lossy(), &esc);
    assert!(matches!(
        new_item(&filed, "/b.md", &says(true, "none")),
        Err(Stop::Raised(_))
    ));
}

#[test]
fn the_plan_admits_first_then_makes_each_item() {
    let d = l7r_gate_core::ci::fixtures::scratch("runner-plan");
    let root = tree(&d);
    let main = checkout(&root);
    let esc = escape_log::Env {
        var: &unset_var,
        cwd: PathBuf::from(&root),
        command: String::new(),
    };
    let c = ctx(&root, &esc);
    let w = format!("{root}/w.md");
    put(Path::new(&w), &write_brief(1));
    let chk = format!("{root}/c.md");
    put(
        Path::new(&chk),
        "<!-- page-load: kind=check -->\nBlocks: none",
    );
    let projects = d.join("projects").to_string_lossy().into_owned();
    put(
        &d.join("projects/old-sid.jsonl"),
        "{\"type\": \"queue-operation\", \"operation\": \"enqueue\", \"content\": \"<task-notification>r</task-notification>\"}\n",
    );
    let items: Vec<String> = [
        &w,
        &format!("then:{root}/plan.sh"),
        &format!("resume:old-sid:{chk}"),
        &format!("resume:new:{w}"),
        &w,
    ]
    .map(ToOwned::to_owned)
    .to_vec();
    let mut out = String::new();
    let queue = plan(&c, &projects, &items, &mut out).unwrap();
    assert_eq!(queue.len(), 5);
    assert_eq!(queue[1]["then"], format!("{root}/plan.sh"));
    assert_eq!(
        (queue[2]["sid"].as_str(), queue[2]["write"].as_bool()),
        (Some("old-sid"), Some(false))
    );
    assert_eq!(queue[2]["cmd"][5], "--resume");
    assert!(queue[2]["cmd"][2]
        .as_str()
        .unwrap()
        .contains(&format!("{main}/.git/page-sessions/old-sid/returned.md")));
    assert!(!queue[3]["cmd"][2].as_str().unwrap().contains("returned"));
    assert_eq!(queue[3]["write"], true);
    let sid = queue[0]["sid"].as_str().unwrap();
    // the tree's `.git` is a FILE: each session's log is made in the checkout's common directory, where the event log's booking reads the
    // index
    assert!(out.starts_with(&format!(
        "page-session: w.md\n  session:    {sid}\n  transcript: {projects}/{sid}.jsonl\n  log:        {main}/.git/page-sessions/{sid}\n\
         page-session: then plan.sh - the sessions it plans are listed in .git/page-sessions/index.txt\npage-session: resume old-sid (c.md)\n"
    )));
    let five = format!("{root}/five.md");
    put(Path::new(&five), &write_brief(5));
    let mut out = String::new();
    assert!(matches!(
        plan(&c, &projects, &[w.clone(), five], &mut out),
        Err(Stop::Refused(_))
    ));
    assert_eq!(out, "");
    let bad = plan(&c, &projects, &["resume:nocolon".to_owned()], &mut out);
    assert_eq!(
        bad,
        Err(Stop::Raised(
            "ValueError: not enough values to unpack (expected 2, got 1)".to_owned()
        ))
    );
    put(&d.join("plain/.git"), "");
    let broken = ctx(&d.join("plain").to_string_lossy(), &esc);
    assert!(matches!(
        plan(&broken, &projects, &[format!("resume:s:{w}")], &mut out),
        Err(Stop::Raised(_))
    ));
    // a git directory whose `page-sessions` is a file: the resumed session's log directory cannot be made
    put(&d.join("filed/.git/page-sessions"), "");
    let filed = ctx(&d.join("filed").to_string_lossy(), &esc);
    assert!(matches!(
        plan(&filed, &projects, &[format!("resume:s:{w}")], &mut out),
        Err(Stop::Raised(_))
    ));
    let ro = d.join("ro");
    let ro_root = ro.to_string_lossy().into_owned();
    std::fs::create_dir_all(ro.join(".git/page-sessions/s/returned.md")).unwrap();
    put(&d.join("projects/s.jsonl"), "{\"type\": \"queue-operation\", \"operation\": \"enqueue\", \"content\": \"<task-notification>r</task-notification>\"}\n");
    let ro_ctx = ctx(&ro_root, &esc);
    assert!(matches!(
        plan(&ro_ctx, &projects, &[format!("resume:s:{w}")], &mut out),
        Err(Stop::Raised(_))
    ));
}

#[test]
fn the_queue_is_started_detached_with_its_own_command_line() {
    let d = l7r_gate_core::ci::fixtures::scratch("runner-detach");
    let root = d.to_string_lossy().into_owned();
    let seen = d.join("argv");
    let exe = d.join("fake-gate");
    executable(
        &exe,
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$PWD\" \"$@\" > {}\n",
            seen.display()
        ),
    );
    detach("setsid", &exe, &root, &["a".to_owned(), "b c".to_owned()]).unwrap();
    // Waited for in a closure that always runs at least once: a `while` body the detached child outran would go unreached, and the
    // crate's line coverage would fail by timing alone.
    let _ = (0..500).find(|_| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        seen.is_file()
    });
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert_eq!(
        std::fs::read_to_string(&seen).unwrap(),
        format!("{root}\npage-session\n--work\na\nb c\n")
    );
    assert!(detach("/no/such/setsid", &exe, &root, &[])
        .unwrap_err()
        .starts_with("/no/such/setsid: "));
}

#[test]
fn the_launch_refuses_raises_or_starts_and_prints_the_wait() {
    let d = l7r_gate_core::ci::fixtures::scratch("runner-launch");
    let root = tree(&d);
    let esc = escape_log::Env {
        var: &unset_var,
        cwd: PathBuf::from(&root),
        command: String::new(),
    };
    let exe = d.join("fake-gate");
    executable(&exe, "#!/bin/sh\nexit 0\n");
    let a = |w: &[&str]| w.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert!(launch(&a(&["r", "n"]), &exe, &esc, "setsid")
        .stderr
        .contains("ValueError: not enough values"));
    assert!(launch(&a(&["r", "n", "p", "x"]), &exe, &esc, "setsid")
        .stderr
        .contains("'--' is not in list"));
    let five = format!("{root}/five.md");
    put(Path::new(&five), &write_brief(5));
    let refused = launch(&a(&[&root, "me", "/p", "--", &five]), &exe, &esc, "setsid");
    assert_eq!(refused.code, 2);
    assert!(refused
        .stderr
        .starts_with("page-session: REFUSED, nothing started - five.md: it assigns 5 questions"));
    assert_eq!(
        launch(
            &a(&[&root, "me", "/p", "--", "resume:x"]),
            &exe,
            &esc,
            "setsid"
        )
        .code,
        1
    );
    // a queue of `then:` steps alone makes no session directory, so the run log has none to sit in, and the launch ends with an error
    let bare = d.join("bare").to_string_lossy().into_owned();
    assert!(launch(
        &a(&[&bare, "me", "/p", "--", "then:/x.sh"]),
        &exe,
        &esc,
        "setsid"
    )
    .stderr
    .contains("run-"));
    // a git directory with no `page-sessions` yet: the run log's own file cannot be created
    std::fs::create_dir_all(d.join("gitonly/.git")).unwrap();
    let gitonly = d.join("gitonly").to_string_lossy().into_owned();
    let no_log = launch(
        &a(&[&gitonly, "me", "/p", "--", "then:/x.sh"]),
        &exe,
        &esc,
        "setsid",
    );
    assert!(no_log.stderr.contains("run-"));
    let w = format!("{root}/w.md");
    put(Path::new(&w), &write_brief(1));
    let failed = launch(
        &a(&[&root, "me", "/p", "--", &w]),
        &exe,
        &esc,
        "/no/such/setsid",
    );
    assert_eq!(failed.code, 1);
    let ok = launch(
        &a(&[&root, "me", "/p", "--model", "opus", "--", &w]),
        &exe,
        &esc,
        "setsid",
    );
    assert_eq!(ok.code, 0, "{}", ok.stderr);
    let run_log = ok
        .stdout
        .lines()
        .last()
        .unwrap()
        .split("'^ALL DONE' ")
        .nth(1)
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    assert!(Path::new(run_log).is_file());
    assert!(ok.stdout.contains("page-session: started - each result.json is written when its session ends, and the next session begins\n"));
    assert!(ok
        .stdout
        .ends_with(&format!("{}\n", WAIT.replace("{run_log}", run_log))));
    assert!(WAIT.contains("POLL_OK='a detached page-session queue the harness cannot track'"));
}

#[test]
fn the_command_line_s_work_form() {
    let d = l7r_gate_core::ci::fixtures::scratch("runner-cli");
    let root = tree(&d);
    let esc = escape_log::Env {
        var: &unset_var,
        cwd: PathBuf::from(&root),
        command: String::new(),
    };
    let exe = Path::new("/bin/true");
    let a = |w: &[&str]| w.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(cli(&a(&["only-two", "x"]), exe, &esc, Vec::new()).code, 1);
    assert_eq!(cli(&a(&["--work", "r"]), exe, &esc, Vec::new()).code, 1);
    let stop = cli(&a(&["--stop", "pages"]), exe, &esc, Vec::new());
    assert!(stop.stderr.contains("NOT STOPPED - REASON="));
    assert!(cli(
        &a(&["--work", &root, "me", "[", "[]", "/l"]),
        exe,
        &esc,
        Vec::new()
    )
    .stderr
    .contains("JSONDecodeError"));
    let log = d.join("run.log").to_string_lossy().into_owned();
    assert_eq!(
        cli(
            &a(&["--work", &root, "me", "[]", "[]", &log]),
            exe,
            &esc,
            Vec::new()
        )
        .code,
        0
    );
    assert_eq!(
        std::fs::read_to_string(&log).unwrap(),
        "ruled rc=0\nfiled rc=0\nALL DONE\n"
    );
    assert_eq!(
        cli(
            &a(&["--work", &root, "me", "[]", "[]", "/no/such/run.log"]),
            exe,
            &esc,
            Vec::new()
        )
        .code,
        1
    );
}

pub(super) fn unset_var(_: &str) -> Option<String> {
    None
}
