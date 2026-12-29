// A Bash call that starts a script, before and after it runs, over a repository held in memory.

use std::path::Path;
use std::time::{Duration, SystemTime};

use serde_json::json;

use super::super::judge;
use super::super::tests::{p, refused, world};
use super::text;
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;
use karo_os::testkit::git;

use karo_text::settings_file::SWITCHES;

// The project's table of time budgets, as its settings name it.
fn budgets() -> &'static str {
    karo_paths::guard_files::places().last().unwrap()
}

const SOURCE: &str = "rust/guard/shared/held_git/src/state.rs";

// A world whose guard source, Makefile, switches and an ordinary file are committed.
fn committed(tag: &str) -> karo_os::tempdir::Held<std::path::PathBuf> {
    let d = world(tag);
    for f in [SOURCE, SWITCHES, budgets(), "scripts/plain.sh"] {
        std::fs::create_dir_all(d.join(f).parent().unwrap()).unwrap();
        std::fs::write(d.join(f), "old\n").unwrap();
    }
    let at = d.to_string_lossy();
    git::run(&at, &["add", "-A"]);
    git::run(&at, &["commit", "-q", "-m", "base"]);
    d
}

fn event(name: &str, d: &Path, cmd: &str) -> Event {
    let id = format!("toolu_{}", d.file_name().unwrap().to_string_lossy());
    Event {
        name: name.to_owned(),
        input: json!({"tool_name": "Bash", "tool_use_id": id, "cwd": d.join("specs/x"), "tool_input": {"command": cmd}}),
    }
}

fn ask(name: &str, d: &Path, cmd: &str) -> Vec<Answer> {
    let e = event(name, d, cmd);
    judge(&e, &Session::from_input(&e.input), 1000.0)
}

// `file` written `secs` seconds from now, so that no clock's grain decides a test.
fn write(d: &Path, file: &str, body: &str, secs: i64) {
    std::fs::write(d.join(file), body).unwrap();
    let by = Duration::from_secs(secs.unsigned_abs());
    let at = if secs < 0 {
        SystemTime::now() - by
    } else {
        SystemTime::now() + by
    };
    let f = std::fs::File::options()
        .write(true)
        .open(d.join(file))
        .unwrap();
    f.set_modified(at).unwrap();
}

// The whole call: judged before, `run` its script, judged after.
fn during(d: &Path, cmd: &str, run: impl FnOnce()) -> Vec<Answer> {
    for a in ask("PreToolUse", d, cmd) {
        let Answer::OnPass(w) = a else {
            panic!("{a:?}")
        };
        (w.apply)(&w.with);
    }
    run();
    ask("PostToolUse", d, cmd)
}

// A call whose script writes `writes`.
fn call(d: &Path, cmd: &str, writes: &[&str]) -> Vec<Answer> {
    during(d, cmd, || {
        for f in writes {
            write(d, f, "new\n", 10);
        }
    })
}

// The command of 491 T56, 2026-12-24T13:12:48Z, cut to one of its writes, its tree one that is not there: the shell route passed it, its path built from variables. It reads
// such a join since S2099, so the path is made here by `%`, which it does not read.
const RECORDED: &str = "cat > /tmp/491-t56-edit4.py <<'E'\nR='/karo/.worktrees/b0/rust/'\nH='%sguard/shared/held_git/src/' % R\ndef sub(f,a,b,n=1):\n    s=open(f).read(); assert s.count(a)==n,(f,a,s.count(a)); open(f,'w').write(s.replace(a,b))\nsub(H+'state.rs','old','new')\nE\npython3 /tmp/491-t56-edit4.py";

// Catches a script's write of a guard file that no reading of the command saw, passed with no word.
#[test]
fn a_guard_file_a_script_changed_with_no_reason_is_told_after_it() {
    karo_project::testkit::shop();
    // Asserts GUARD_EDIT_STATES_REASON.script_judged_after.
    let d = committed("after-told");
    assert_eq!(
        crate::guards::make_only_hooks::classify_at(RECORDED, "/karo"),
        "ok"
    );
    assert!(refused(&call(&d, RECORDED, &[SOURCE]), &p(&d, SOURCE)));
    // said once: the mark went with it
    assert!(ask("PostToolUse", &d, RECORDED).is_empty());
    // a script that failed after its write is judged too
    let e = ask("PreToolUse", &d, RECORDED);
    let [Answer::OnPass(w)] = e.as_slice() else {
        panic!("{e:?}")
    };
    (w.apply)(&w.with);
    write(&d, SOURCE, "newer\n", 10);
    assert!(refused(
        &ask("PostToolUseFailure", &d, RECORDED),
        &p(&d, SOURCE)
    ));
    // a new file is told as a changed one is
    let new = "rust/guard/shared/held_git/src/new.rs";
    write(&d, SOURCE, "old\n", 0);
    assert!(refused(&call(&d, "bash /tmp/x.sh", &[new]), &p(&d, new)));
}

// Catches a reason already given being asked for again, and the Makefile passed on a comment it does not take.
#[test]
fn a_reason_in_the_command_or_a_permit_passes_a_script() {
    karo_project::testkit::shop();
    // Asserts GUARD_EDIT_STATES_REASON.script_judged_after.
    // Asserts GUARD_EDIT_STATES_REASON.makefile_permit_only.
    let d = committed("after-reason");
    let with = |why: &str| format!("python3 /tmp/e.py  # GUARD_EDIT_OK{why}");
    assert!(call(&d, &with(": the scripts learn a new option"), &[SOURCE]).is_empty());
    assert!(refused(&call(&d, &with(""), &[SOURCE]), &p(&d, SOURCE)));
    let both = call(
        &d,
        &with(": the scripts learn a new option"),
        &[SOURCE, "Makefile"],
    );
    assert!(refused(&both, &p(&d, "Makefile")));
    assert!(!refused(&both, &p(&d, SOURCE)));
    let row = json!({"file": p(&d, SOURCE), "reason": "a live one", "at": 900.0});
    std::fs::write(d.join(".git/karo-guard-permits.jsonl"), format!("{row}\n")).unwrap();
    write(&d, "Makefile", "all:\n", 0);
    assert!(call(&d, "python3 /tmp/e.py", &[SOURCE]).is_empty());
}

// Catches a script blamed for what it did not do to a guard file.
#[test]
fn a_file_the_script_did_not_change_is_not_told() {
    karo_project::testkit::shop();
    // Asserts GUARD_EDIT_STATES_REASON.script_judged_after.
    let d = committed("after-free");
    let run = "python3 /tmp/e.py";
    // changed before the call; an ordinary file; a file written as its commit holds it
    write(&d, SOURCE, "earlier\n", -60);
    assert!(call(&d, run, &["scripts/plain.sh"]).is_empty());
    write(&d, SOURCE, "old\n", 10);
    assert!(call(&d, run, &[]).is_empty());
    // the switches or the budgets a make target of the same command wrote, but not a source beside them
    let made = format!("{run} && make tiers");
    for file in [SWITCHES, budgets()] {
        assert!(call(&d, &made, &[file]).is_empty(), "{file}");
        assert!(refused(&call(&d, run, &[file]), &p(&d, file)), "{file}");
    }
    assert!(refused(&call(&d, &made, &[SOURCE]), &p(&d, SOURCE)));
    // no script or no id, no mark; no repository, a mark with no tree in it
    assert!(call(&d, "sed -n 1,5p x", &[SOURCE]).is_empty());
    let mut e = event("PreToolUse", &d, run);
    e.input["tool_use_id"] = json!("");
    assert!(judge(&e, &Session::from_input(&e.input), 1.0).is_empty());
    let mut e = event("PreToolUse", &d, run);
    e.input["cwd"] = json!("/");
    let got = judge(&e, &Session::from_input(&e.input), 1.0);
    assert!(matches!(got.as_slice(), [Answer::OnPass(w)] if w.with["was"] == json!([])));
    // a Read is told before it alone
    let read = Event {
        name: "PostToolUse".to_owned(),
        input: json!({"tool_name": "Read", "tool_input": {"file_path": p(&d, SOURCE)}}),
    };
    assert!(judge(&read, &Session::from_input(&read.input), 1.0).is_empty());
}

// The command of 503 T66, 2026-12-26T10:05Z, cut to its sweep: the shell route passes it, since the variable's files are a search's.
const SWEEP: &str = "F=$(git grep -l 'docs/settings' -- rust scripts clippy.toml tests/hooks)\nsed -i 's#docs/settings#.settings#g' $F";

// Catches a guard file rewritten by a sweep that names none, passed with no word; and a sweep over other files told of.
#[test]
fn a_guard_file_a_sweep_rewrote_unnamed_is_told_after_it() {
    karo_project::testkit::shop();
    // Asserts GUARD_EDIT_STATES_REASON.script_judged_after.
    let d = committed("after-sweep");
    let route = crate::guards::make_only_hooks::classify_at(SWEEP, "/karo");
    assert_eq!(route, "ok");
    assert!(call(&d, SWEEP, &["scripts/plain.sh"]).is_empty());
    assert!(refused(&call(&d, SWEEP, &["Makefile"]), &p(&d, "Makefile")));
    write(&d, "Makefile", "all:\n", 0);
    let reasoned = format!("{SWEEP}  # GUARD_EDIT_OK: the settings folder moved");
    assert!(call(&d, &reasoned, &[SOURCE]).is_empty());
}

// Catches a guard file that an unpacked archive or a patch put in place passed with no word, though the archive gave it its old date.
#[test]
fn a_guard_file_an_archive_or_a_patch_holds_is_told_after_it() {
    karo_project::testkit::shop();
    // Asserts GUARD_EDIT_STATES_REASON.script_judged_after.
    let d = committed("after-archive");
    for cmd in ["tar -xf /x/a.tar", "unzip /x/a.zip", "git apply /x/p"] {
        write(&d, "Makefile", "old\n", -9000);
        let got = during(&d, cmd, || write(&d, "Makefile", "new\n", -5000));
        assert!(refused(&got, &p(&d, "Makefile")), "{cmd}");
    }
    let reasoned = "git apply /x/p  # GUARD_EDIT_OK: the option is taken out";
    assert!(during(&d, reasoned, || write(&d, SOURCE, "new\n", -5000)).is_empty());
    assert!(during(&d, "tar -tf /x/a.tar", || write(&d, SOURCE, "a\n", -5000)).is_empty());
}

// Catches a message that lists every file of a long run, or leaves the rest unfindable.
#[test]
fn the_message_names_five_files_and_counts_a_long_rest() {
    // Asserts GUARD_EDIT_STATES_REASON.script_judged_after.
    let many: Vec<String> = (0..20)
        .map(|n| format!("/t/rust/guard/src/f{n}.rs"))
        .collect();
    let said = text(&["/t"], &many);
    assert!(
        said.contains("f4.rs\n  and 15 more, among those of:\n    git -C /t status --short")
            && !said.contains("f5.rs")
    );
    // a rest shorter than the command that lists it is named whole
    let said = text(&["/t"], &many[..7]);
    assert!(said.contains("f6.rs\n\nFor each") && !said.contains("more, among"));
}

// Catches a guard deleted, or changed and committed by the same command, with no word; and one gone before the command, or a commit whose
// message gives its reason, laid to the script.
#[test]
fn a_guard_file_deleted_or_committed_by_the_command_is_told() {
    karo_project::testkit::shop();
    // Asserts GUARD_EDIT_STATES_REASON.script_judged_after.
    let d = committed("after-gone");
    let run = "python3 /tmp/e.py";
    let gone = || std::fs::remove_file(d.join(SOURCE)).unwrap();
    assert!(refused(&during(&d, run, gone), &p(&d, SOURCE)));
    assert!(call(&d, run, &[]).is_empty());
    let at = d.to_string_lossy();
    let commit = |body: &str, message: &str| {
        write(&d, SOURCE, body, 10);
        git::run(&at, &["add", "-A"]);
        git::run(&at, &["commit", "-q", "-m", message]);
    };
    assert!(refused(
        &during(&d, run, || commit("one\n", "a change")),
        &p(&d, SOURCE)
    ));
    let reasoned = "a change\n\nGUARD_EDIT_OK: the guard learns a form";
    assert!(during(&d, run, || commit("two\n", reasoned)).is_empty());
    // a commit made long before the command and brought by it, as a merge brings one
    let old = || git::dated(Some(1_000_000_000), || commit("three\n", "a change"));
    assert!(during(&d, run, old).is_empty());
}

// Catches a script's write in a tree that the command moves into, or that its script names, passed since it started in another.
#[test]
fn a_tree_the_command_or_its_script_names_is_looked_at() {
    karo_project::testkit::shop();
    // Asserts GUARD_EDIT_STATES_REASON.script_judged_after.
    let (d, other) = (committed("after-here"), committed("after-there"));
    karo_text::env::set("CLONE_MAIN", other.parent().unwrap());
    let there = other.to_string_lossy();
    let change = |body: &'static str| {
        let other = &other;
        move || write(other, SOURCE, body, 10)
    };
    let script = p(&d, "specs/x/e.py");
    std::fs::write(&script, format!("R='{there}/rust/'\n")).unwrap();
    for (cmd, body) in [
        (format!("cd {there} && python3 e.py"), "a\n"),
        (format!("python3 e.py {there}/docs"), "b\n"),
        ("python3 e.py".to_owned(), "c\n"),
    ] {
        let got = during(&d, &cmd, change(body));
        assert!(refused(&got, &p(&other, SOURCE)), "{cmd}");
    }
    // a path in the repository's own directory names no tree, and a tree nothing names is not looked at
    std::fs::write(&script, "x\n").unwrap();
    let note = format!("python3 e.py {there}/.git/note");
    assert!(during(&d, &note, change("d\n")).is_empty());
}

// Catches a recipe comment that would run what it names written by a shell: spelled in the command, which could go on to run it, or known
// only from the file a script left. A safe form, a command that writes no Makefile and one that only prints such a line pass.
#[test]
fn a_shell_write_of_a_recipe_comment_that_would_run_is_refused() {
    karo_project::testkit::shop();
    // Asserts RECIPE_COMMENT_NEVER_RUNS.shell_write_read.
    let d = committed("after-comment");
    let runs = "\t: \"see `make b`\"";
    for cmd in [
        format!("cat >> scripts/make/a.mk <<'E'\na:\n{runs}\nE"),
        "python3 - <<'E'\nsub('Makefile','a:','a:\\n\\t: \\\"see `make b`\\\"\\n')\nE".to_owned(),
    ] {
        let said = ask("PreToolUse", &d, &cmd);
        assert!(refused(&said, "BLOCKED: this command puts a"), "{cmd}");
    }
    for cmd in [
        format!("cat >> a.txt <<'E'\n{runs}\nE"),
        format!("grep -n '{runs}' Makefile"),
        "cat >> Makefile <<'E'\na:\n\t: 'see `make b`'\nE".to_owned(),
        "tee a.mk <<'E'\na:\nE".to_owned(),
    ] {
        assert!(!refused(&ask("PreToolUse", &d, &cmd), "BLOCKED"), "{cmd}");
    }
    // no word of the command shows it, and a reason given does not pass it
    for cmd in [
        "python3 /tmp/e.py  # GUARD_EDIT_OK: a target of its own",
        "cp /tmp/m Makefile",
    ] {
        write(&d, "Makefile", "all:\n", -60);
        let left = during(&d, cmd, || {
            write(&d, "Makefile", &format!("a:\n{runs}\n"), 10);
        });
        // the reason owed for the file is told beside it
        assert!(refused(&left[..1], "This command has put a"), "{cmd}");
        assert!(refused(&left[1..], "GUARD FILES were changed"), "{cmd}");
    }
}
