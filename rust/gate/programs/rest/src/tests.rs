// The rest program's verbs, each asked through its command line.

use super::cli;
use std::path::Path;

fn ask(a: &[&str]) -> super::Reply {
    cli(&a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>())
}

fn said(stdout: &str, stderr: &str, code: i32) -> super::Reply {
    super::Reply {
        stdout: stdout.to_owned(),
        stderr: stderr.to_owned(),
        code,
    }
}

// Every verb the program names has its arm, and a verb of another area has none.
#[test]
fn every_verb_named_has_its_arm_and_no_other() {
    for verb in super::VERBS {
        assert!(super::arm(verb).is_some(), "{verb}");
    }
    for other in [
        "lane",
        "land",
        "task-add",
        "check",
        "measure",
        "reviews",
        "--version",
        "x",
    ] {
        assert!(super::arm(other).is_none(), "{other}");
    }
    assert!(super::dispatch(&[]).is_none());
    assert_eq!(
        ask(&["lane"]).stderr,
        "karo-gate-rest: no subcommand lane\n"
    );
}

// The state rule asks the close check that the program hands it: a feature whose only open box is the GM review, and that owes its close
// check (here, its report), reads in progress.
#[test]
fn the_state_rule_asks_the_close_check_the_program_hands_it() {
    let _none = karo_gate_core::ci::fixtures::no_repo("program-verbs");
    let root = karo_os::tempdir::TempDir::new("gate-rest-close-owed");
    let d = root.join("specs/open/features/200-a");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("spec.md"), "# A\n").unwrap();
    std::fs::write(d.join("tasks.md"), "- [x] T1 a\n- [ ] GM review\n").unwrap();
    let at = d.to_string_lossy().into_owned();
    let r = ask(&["open-features", "--state", &at]);
    assert_eq!(r.stdout, "in progress\n", "{}", r.stderr);
}

// `make plan-delta` and `make decide` run the push's spec lint over the feature's every changed file, both reported together; a red lint
// withholds the verb's dispatch prompt; another verb, or a feature that names no directory, asks no lint.
// Asserts SPEC_LINTED_BEFORE_REVIEW.run_before_round.
#[test]
fn plan_delta_and_decide_run_the_spec_lint_over_the_feature() {
    let _none = karo_gate_core::ci::fixtures::no_repo("program-verbs");
    let root = karo_os::tempdir::TempDir::new("gate-linted-plan");
    std::fs::create_dir_all(root.join("specs/open/features/200-a-feature")).unwrap();
    let words = |w: &[&str]| w.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let asked = std::cell::RefCell::new(Vec::new());
    let red = |a: &[String], _: &Path| {
        asked.borrow_mut().push(a.join(" "));
        said(
            "specs/open/features/200-a-feature/research.md:3: the figure '40 s' carries no\n",
            "",
            1,
        )
    };
    let green = |_: &[String], _: &Path| said("", "", 0);
    let prompt = |_: &[String], _: &Path| said("PROMPT\n", "", 0);
    let refused = |_: &[String], _: &Path| said("", "decide: refused - PLANWHY\n", 2);
    let r = super::linted_plan(&words(&["delta", "200"]), &root, &prompt, &red);
    assert_eq!((r.code, r.stdout.as_str()), (1, ""));
    assert!(r.stderr.contains("'40 s'") && r.stderr.ends_with("run make plan-delta again\n"));
    assert!(
        asked.borrow()[0].starts_with("spec-lint --delta ")
            && asked.borrow()[0].ends_with("specs/open/features/200-a-feature")
    );
    let r = super::linted_plan(&words(&["decide", "200", "T01"]), &root, &refused, &red);
    assert_eq!(r.code, 1);
    assert!(
        r.stderr.starts_with("decide: refused - PLANWHY\n")
            && r.stderr.contains("'40 s'")
            && r.stderr.contains("make decide again")
    );
    let r = super::linted_plan(&words(&["decide", "200", "T01"]), &root, &refused, &green);
    assert_eq!(
        (r.code, r.stderr.as_str()),
        (2, "decide: refused - PLANWHY\n")
    );
    let r = super::linted_plan(&words(&["delta", "200"]), &root, &prompt, &green);
    assert_eq!((r.code, r.stdout.as_str()), (0, "PROMPT\n"));
    asked.borrow_mut().clear();
    assert_eq!(
        super::linted_plan(&words(&["section", "200", "T01"]), &root, &prompt, &red).code,
        0
    );
    assert_eq!(
        super::linted_plan(&words(&["delta", "999"]), &root, &prompt, &red).code,
        0
    );
    assert!(asked.borrow().is_empty());
    assert_eq!(ask(&["plan"]).code, 2);
}

// The spec lint and the plan's verb share one reader a call, so a file both read is read once; the hold ends with the call.
#[test]
fn the_lint_and_the_plan_share_one_reader_a_call() {
    let root = karo_os::tempdir::TempDir::new("gate-linted-held");
    std::fs::create_dir_all(root.join("specs/open/features/200-a-feature")).unwrap();
    let file = root.join("specs/open/features/200-a-feature/tasks.md");
    std::fs::write(&file, "# Tasks\n").unwrap();
    let words = |w: &[&str]| w.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let lint = |_: &[String], _: &Path| {
        let _ = karo_base::held::read(&file);
        said("", "", 0)
    };
    let plan = |_: &[String], _: &Path| said(&karo_base::held::text(&file), "", 0);
    let _ = karo_base::held::reads();
    let r = super::linted_plan(&words(&["decide", "200", "T01"]), &root, &plan, &lint);
    assert_eq!((r.code, r.stdout.as_str()), (0, "# Tasks\n"));
    assert_eq!(karo_base::held::reads().get(&file), Some(&1));
    let _ = karo_base::held::read(&file);
    assert_eq!(karo_base::held::reads().get(&file), Some(&1));
}

#[test]
fn the_doors_read_stdin_to_its_end() {
    let _none = karo_gate_core::ci::fixtures::no_repo("program-verbs");
    assert_eq!(ask(&["escape"]).code, 2);
    // the differential runner's usage refusal, reached before any log or file
    assert!(ask(&["diff-run"])
        .stderr
        .contains("the cases file is required"));
    // a feature's findings are a crate's of the gate, where the record's verbs are the project's
    assert!(ask(&["record", "found"])
        .stderr
        .contains("record found list|close"));
    // the process claims' command is their own crate's: it knows no `gate`
    assert!(ask(&["claims", "gate", "--kind", "process"])
        .stderr
        .contains("invalid choice: 'gate'"));
    assert_eq!(ask(&["open-features", "--bogus"]).code, 2);
}

// Each authoring tool refuses an empty command line by its exit 2.
#[test]
fn the_authoring_tools_are_subcommands() {
    let _none = karo_gate_core::ci::fixtures::no_repo("program-verbs");
    for verb in ["claim", "patch"] {
        assert_eq!(ask(&[verb]).code, 2, "{verb}");
    }
    assert_eq!(ask(&["patch", "--selftest"]).code, 0);
    let dir = karo_os::tempdir::TempDir::new("gate-cli-docs");
    assert_eq!(ask(&["make-docs", dir.to_str().unwrap()]).code, 2);
    // the tree the wrapper names, or the directory here where there is no repository
    let named = std::env::var_os("KARO_GATE_TREE").unwrap_or(".".into());
    assert_eq!(super::gate_tree(), Path::new(&named));
}

// Catches a verb of the project's answered by the gate, its words changed on the way, the list of another tree than the tools' read, and a
// program that ran to no answer taken as one: a review gate that read a map as drawn from nothing would let its delta by.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn a_verb_of_the_project_s_is_handed_to_its_listed_program_and_none_is_a_failure() {
    let root = karo_os::tempdir::TempDir::new("rest-handed");
    let asked = |name: &str| super::handed(name, &["two words".to_owned()], &root);
    let none =
        "karo-gate pool: the project lists no command `pool` in .settings/project/commands.toml\n";
    assert_eq!(asked("pool"), said("", none, 2));
    std::fs::create_dir_all(root.join(".settings/project")).unwrap();
    let script = "test \"$1 $2\" = 'index two words' || exit 9\npwd > \"$0.at\"\nexit 3\n";
    let program = root.join("program.sh");
    std::fs::write(&program, script).unwrap();
    let list = format!(
        "pool = \"sh {} index\"\nclaims = \"no-such-program-here\"\n",
        program.display()
    );
    std::fs::write(root.join(".settings/project/commands.toml"), list).unwrap();
    assert_eq!(asked("pool"), said("", "", 3));
    // it runs where the caller stands, not at the top of the tools' tree
    let at = std::fs::read_to_string(root.join("program.sh.at")).unwrap();
    assert_eq!(Path::new(at.trim_end()), super::here());
    for name in ["claims", "record"] {
        let failed = asked(name);
        assert_eq!((failed.code, failed.stdout.as_str()), (2, ""));
        assert!(failed.stderr.starts_with(&format!("karo-gate {name}: ")));
    }
}

// Catches the project's switches answered by the gate itself, their answer changed on the way, and a program that gave none taken as an
// answer: `map-skip` read as 0 from it would skip a step that is to run.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn the_switches_are_the_project_s_listed_command_and_none_is_a_failure() {
    let root = karo_os::tempdir::TempDir::new("rest-switches");
    let words = ["state".to_owned(), "port".to_owned()];
    let asked = || super::switches(&words, &root);
    let none = "karo-gate switches: the project lists no command `switches` in .settings/project/commands.toml\n";
    assert_eq!(asked(), said("", none, 2));
    // the idle mark is the gate's own: a project with no switches has it all the same
    let idle = super::switches(&["idle".to_owned()], &root);
    assert!(!idle.stderr.contains("lists no command"), "{}", idle.stderr);
    let list = |line: &str| {
        std::fs::create_dir_all(root.join(".settings/project")).unwrap();
        std::fs::write(root.join(".settings/project/commands.toml"), line).unwrap();
    };
    list("switches = \"echo the\"\n");
    assert_eq!(asked(), said("the state port\n", "", 0));
    list("switches = \"false\"\n");
    assert_eq!(asked(), said("", "", 1));
    list("switches = \"no-such-program-here\"\n");
    let unstarted = asked();
    assert_eq!(unstarted.code, 2);
    assert!(unstarted.stderr.contains("could not be started"));
}

#[test]
fn the_stamp_and_the_delta_are_subcommands() {
    let _none = karo_gate_core::ci::fixtures::no_repo("program-verbs");
    assert_eq!(ask(&["delta", "nonsense"]).code, 2);
    // outside a repository nothing can be fresh
    assert_eq!(ask(&["stamp", "--fresh"]).code, 1);
    assert_eq!(ask(&["state", "nonsense"]).code, 2);
    assert_eq!(ask(&["ci", "nonsense"]).code, 2);
    assert!([0, 1].contains(&ask(&["github-token"]).code));
    assert_eq!(ask(&["push-checks"]).code, 2);
    assert!(
        super::cache_off(Some("1"))
            && !super::cache_off(Some("0"))
            && !super::cache_off(Some(""))
            && !super::cache_off(None)
    );
    assert_eq!(ask(&["push-gate"]).code, 2);
    assert_eq!(ask(&["lock"]).code, 2);
    assert_eq!(ask(&["own-make"]).code, 2);
}

#[test]
fn content_ids_answers_each_file_and_names_what_it_cannot_read() {
    let _none = karo_gate_core::ci::fixtures::no_repo("program-verbs");
    let dir = karo_os::tempdir::TempDir::new("gate-cli");
    std::fs::write(dir.join("a.txt"), "x\n").unwrap();
    std::fs::write(dir.join("b.py"), "y = 1\n").unwrap();
    let names = |n: &[&str]| n.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let done = super::content_ids(&names(&["a.txt"]), &dir);
    assert_eq!(
        done.stdout,
        "a.txt 587be6b4c3f93f93c489c0111bba5596147a26cb\n"
    );
    let unread = super::content_ids(&names(&["no-such"]), &dir).stderr;
    assert!(unread.contains("cannot read no-such"));
    // a `.py` file's id is its git blob id, as every file's is but a `.rs` file's
    let python = super::content_ids(&names(&["b.py"]), &dir).stdout;
    let blob = super::codeid::git_blob_id(b"y = 1\n");
    assert_eq!(python, format!("b.py {blob}\n"));
    assert_eq!(ask(&["content-ids"]).code, 0);
}

// Every other arm reaches its command line, a word it does not know refused there: that of the project's own program, or that there is none.
#[test]
fn each_other_arm_reaches_its_command() {
    let _none = karo_gate_core::ci::fixtures::no_repo("program-verbs");
    for verb in [
        "cohort",
        "record",
        "registry",
        "impl-check",
        "claims",
        "tunables",
        "research-backlog",
        "page-session",
        "brief-load",
        "research-claims",
        "pool",
        "coord",
        "arbiter",
        "checks-close",
        "gm-review",
        "close-check",
        "log",
        "rust",
        "find",
    ] {
        assert_ne!(ask(&[verb, "--no-such-word"]).code, 0, "{verb}");
    }
    assert_ne!(ask(&["json-field"]).code, 0);
    assert_eq!(ask(&["word-origin"]).code, 2);
    // the usage of the project's own program, or that there is none
    assert_eq!(ask(&["dispatch-dropped"]).code, 2);
}
