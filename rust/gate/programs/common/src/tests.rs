// What every program does alike - its verbs answered, another refused by the program's name, the command line read as bytes, a moved
// task's arguments read where it moved.

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt as _;

use karo_gate_core::Reply;

use super::{cli, cli_at, cli_os};

fn mine(args: &[String]) -> Option<Reply> {
    (args.first().map(String::as_str) == Some("mine")).then(|| Reply {
        stdout: args.join(" "),
        stderr: String::new(),
        code: 0,
    })
}

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn a_program_answers_its_verbs_and_refuses_another_by_its_name() {
    let _none = karo_gate_core::ci::fixtures::no_repo("program-verbs");
    assert_eq!(
        cli("karo-gate-x", &words(&["mine", "a"]), &mine).stdout,
        "mine a"
    );
    let other = cli("karo-gate-x", &words(&["theirs"]), &mine);
    assert_eq!(
        (other.code, other.stderr.as_str()),
        (2, "karo-gate-x: no subcommand theirs\n")
    );
    assert!(cli("karo-gate-x", &[], &mine)
        .stderr
        .contains("(none given)"));
}

#[test]
fn the_command_line_as_bytes() {
    let _none = karo_gate_core::ci::fixtures::no_repo("program-verbs");
    let os = |a: &[&str]| a.iter().map(OsString::from).collect::<Vec<_>>();
    assert_eq!(cli_os("p", &os(&["mine"]), &mine).stdout, "mine");
    // too few words for `log guard`
    let few = cli_os("p", &os(&["log", "guard"]), &mine).code;
    assert_eq!(few, 2);
    let mut bad = os(&["mine"]);
    bad.push(OsString::from_vec(vec![0xff]));
    let r = cli_os("p", &bad, &mine);
    assert_eq!(
        (r.code, r.stderr.contains("p: an argument is not UTF-8")),
        (101, true)
    );
}

#[test]
fn a_moved_task_is_read_where_it_moved() {
    let _none = karo_gate_core::ci::fixtures::no_repo("program-verbs");
    let root = karo_os::tempdir::TempDir::new("program-moved");
    std::fs::create_dir_all(root.join("specs")).unwrap();
    std::fs::write(
        root.join(karo_records::features::moved::MAP),
        "477 T241\t489 T7\t2026-12-17\n",
    )
    .unwrap();
    let echo = |a: &[String]| {
        Some(Reply {
            stdout: a.join(" "),
            stderr: String::new(),
            code: 0,
        })
    };
    let r = cli_at("p", &words(&["tick", "477", "T241"]), &root, &echo);
    assert_eq!(r.stdout, "tick 489 T7");
    assert!(r.stderr.starts_with("tick: F=477 T=T241 moved"));
    assert_eq!(
        cli_at("p", &words(&["tick", "1", "T1"]), &root, &echo).stdout,
        "tick 1 T1"
    );
}

// The close check every program hands the state rule: a feature whose only open box is the GM review owes its report, and what the
// project lists as owed. Catches a feature read closed that the project's own check would keep open.
// Asserts FEATURE_CLOSES_WITH_REPORT.every_route_asks.
#[test]
fn the_close_check_asks_the_project_too() {
    let _none = karo_gate_core::ci::fixtures::no_repo("program-verbs");
    let root = karo_os::tempdir::TempDir::new("program-close-owed");
    let d = root.join("specs/open/features/200-a");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("spec.md"), "# A\n").unwrap();
    std::fs::write(d.join("tasks.md"), "- [x] T1 a\n- [ ] GM review\n").unwrap();
    assert_eq!(
        super::close_owed(&d).unwrap(),
        ["200-a has no report.md - `make feature-report F=200 WRITE=1` writes it (FR-009)"]
    );
    let list = root.join(".settings/project/tasks.toml");
    std::fs::create_dir_all(list.parent().unwrap()).unwrap();
    std::fs::write(root.join("owed.sh"), "echo '[[\"a claim\"]]'\n").unwrap();
    let line = format!("close-owed = \"sh {}/owed.sh\"\n", root.display());
    std::fs::write(&list, line).unwrap();
    let owed = super::close_owed(&d).unwrap();
    assert!(owed.iter().any(|o| o.contains("a claim")), "{owed:?}");
}

// `main` ends its process on the reply: this test's own binary run again as the program, its line printed and its exit code taken.
#[test]
fn main_prints_the_reply_and_ends_the_process_on_its_code() {
    const CHILD: &str = "KARO_GATE_PROGRAM_MAIN_CHILD";
    let own = "tests::main_prints_the_reply_and_ends_the_process_on_its_code";
    if std::env::var_os(CHILD).is_some() {
        super::main("karo-gate-x", &|_| {
            Some(Reply {
                stdout: "said\n".to_owned(),
                stderr: "warned\n".to_owned(),
                code: 7,
            })
        });
    }
    let mut child = std::process::Command::new(std::env::current_exe().unwrap());
    child.args(["--exact", own, "--nocapture"]).env(CHILD, "1");
    let out = karo_gate_core::spawn::output(&mut child).unwrap();
    assert_eq!(out.status.code(), Some(7));
    assert!(String::from_utf8_lossy(&out.stdout).contains("said\n"));
    assert!(String::from_utf8_lossy(&out.stderr).contains("warned\n"));
}

mod door;
