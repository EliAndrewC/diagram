// The decider over a fixture checkout; the suite (`tests/hooks/test-guard-file-hooks.sh`) drives the binary.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{decide, judge, now_from, permit_reason, read_context, TOKEN};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;
use karo_os::testkit::git;

pub(super) fn world(tag: &str) -> karo_os::tempdir::Held<PathBuf> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-gf-{tag}"));
    std::fs::create_dir_all(d.join("scripts/hooks")).unwrap();
    std::fs::create_dir_all(d.join("specs/x")).unwrap();
    std::fs::create_dir_all(d.join("tests")).unwrap();
    let (keep, d) = {
        let canon = d.canonicalize().unwrap();
        (d, canon)
    };
    git::run(&d.to_string_lossy(), &["init", "-q"]);
    std::fs::write(d.join("Makefile"), "all:\n").unwrap();
    // `CLONE_MAIN` makes this world a project tree. It lies under the temp directory, where a guard file's name would
    // otherwise be scratch and not held.
    karo_text::env::set("CLONE_MAIN", &d);
    keep.hold(d)
}

fn edit(file: &str, new: &str) -> Vec<Answer> {
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Edit", "tool_input": {"file_path": file, "new_string": new, "old_string": ""}}),
    };
    judge(&e, &Session::from_input(&e.input), 1000.0)
}

// The hazards of a text as a refusal shows them.
fn recipe_hazards(text: &str) -> Vec<String> {
    super::shown(super::recipe_hazards(text))
}

pub(super) fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

pub(super) fn p(d: &Path, rel: &str) -> String {
    d.join(rel).to_string_lossy().into_owned()
}

#[test]
fn a_guard_is_refused_with_no_marker_and_passes_with_a_reason() {
    // Asserts GUARD_EDIT_STATES_REASON.reason_stated.
    // Asserts GUARD_EDIT_STATES_REASON.files_held.
    // Asserts GUARD_EDIT_STATES_REASON.budget_by_its_targets.
    let d = world("guard");
    let hook = p(&d, "scripts/hooks/a-hooks.sh");
    assert!(refused(
        &edit(&hook, "x"),
        "is a GUARD, not ordinary source"
    ));
    assert!(refused(
        &edit(&p(&d, ".claude/settings.json"), "x"),
        "make guard-edit FILE="
    ));
    assert!(refused(&edit(&p(&d, "tests/rolls.py"), "x"), "GUARD"));
    assert!(refused(
        &edit(&p(&d, ".settings/switches.toml"), "x"),
        "GUARD"
    ));
    // The work budgets take no permit (`make guard-edit` refuses the file): the refusal names their writer.
    // Both files are held by their folder's new name as by its old one.
    for dir in ["docs/settings", ".settings"] {
        let budget = edit(&p(&d, &format!("{dir}/work-budget.json")), "x");
        assert!(refused(&budget, "make budget-change PHASE="));
        assert!(!matches!(&budget[..], [Answer::Refuse(t)] if t.contains("make guard-edit FILE=")));
    }
    let moved = edit(&p(&d, ".settings/switches.toml"), "x");
    assert!(refused(&moved, "make guard-edit FILE="));
    assert!(edit(&hook, "GUARD_EDIT_OK: it fired on correct work").is_empty());
    assert!(refused(&edit(&hook, "GUARD_EDIT_OK"), "with no reason"));
    assert!(edit(&p(&d, "tests/hooks/test-a-hooks.sh"), "x").is_empty());
    assert!(edit(&p(&d, "notes.md"), "GUARD_EDIT_OK").is_empty());
}

// Catches an edit around an old marker, or a Write of a file holding one, passing with no reason of its own.
#[test]
fn a_marker_that_already_stood_is_no_reason_for_a_new_edit() {
    // Asserts GUARD_EDIT_STATES_REASON.reason_stated.
    let d = world("old-marker");
    let hook = p(&d, "scripts/hooks/a-hooks.sh");
    let old = "# GUARD_EDIT_OK: an earlier edit's reason\n";
    std::fs::write(&hook, format!("{old}a\n")).unwrap();
    let ask = |tool: &str, input: Value| {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": tool, "tool_input": input}),
        };
        judge(&e, &Session::from_input(&e.input), 1000.0)
    };
    let swap = |new: &str| {
        ask(
            "Edit",
            json!({"file_path": hook, "old_string": format!("{old}a"), "new_string": new}),
        )
    };
    let write = |new: &str| ask("Write", json!({"file_path": hook, "content": new}));
    assert!(refused(
        &swap(&format!("{old}b")),
        "put a new GUARD_EDIT_OK in the edit"
    ));
    assert!(refused(&write(&format!("{old}b\n")), "is a GUARD"));
    let own = format!("{old}# GUARD_EDIT_OK: this edit's own reason\nb");
    assert!(swap(&own).is_empty());
    assert!(write(&own).is_empty());
    assert!(refused(
        &swap(&format!("{old}# GUARD_EDIT_OK\nb")),
        "with no reason"
    ));
    let row = json!({"file": hook, "reason": "a live permit", "at": 900.0});
    std::fs::write(d.join(".git/karo-guard-permits.jsonl"), format!("{row}\n")).unwrap();
    assert!(swap(&format!("{old}b")).is_empty());
}

#[test]
fn the_root_makefile_takes_no_marker_and_a_permit_stands_an_hour() {
    // Asserts GUARD_EDIT_STATES_REASON.makefile_permit_only.
    // Asserts GUARD_EDIT_STATES_REASON.permit_an_hour.
    let d = world("permit");
    std::fs::create_dir_all(d.join("scripts/make")).unwrap();
    assert!(refused(
        &edit(
            &p(&d, "scripts/make/gate.mk"),
            "GUARD_EDIT_OK: a reason here"
        ),
        "which take none"
    ));
    let root = p(&d, "Makefile");
    assert!(refused(
        &edit(&root, "GUARD_EDIT_OK: a reason here"),
        "which take none"
    ));
    // Its refusal offers no marker, which it does not take.
    let plain = edit(&root, "x");
    assert!(refused(&plain, "make the same edit again. Put"));
    assert!(!refused(&plain, "GUARD_EDIT_OK"));
    let rows = format!(
        "{}\n{}\n",
        json!({"file": root, "reason": "the older one", "at": 100.0}),
        json!({"file": root, "reason": "the live one", "at": 900.0})
    );
    std::fs::write(d.join(".git/karo-guard-permits.jsonl"), rows).unwrap();
    assert_eq!(permit_reason(&root, 1000.0), "the live one");
    assert_eq!(permit_reason(&root, 900.0 + 3601.0), "");
    assert!(edit(&root, "x").is_empty());
    let write = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Write", "tool_input": {"file_path": root, "content": "all:\nGUARD_EDIT_OK: new one\n"}}),
    };
    assert!(refused(
        &judge(&write, &Session::from_input(&write.input), 1000.0),
        "which take none"
    ));
    assert_eq!(permit_reason("/no/such/x", 1.0), "");
    assert_eq!(permit_reason(&d.to_string_lossy(), 1.0), "");
    assert!((now_from(Some("5".to_owned())) - 5.0).abs() < 1e-6);
    assert!(now_from(None) > 1.0);
    std::fs::write(d.join(".git/karo-guard-permits.jsonl"), "not json\n").unwrap();
    assert_eq!(permit_reason(&root, 1000.0), "");
}

#[test]
fn a_recipe_comment_that_would_run_is_refused_on_any_makefile() {
    // Asserts RECIPE_COMMENT_NEVER_RUNS.comment_runs_nothing.
    // Asserts RECIPE_COMMENT_NEVER_RUNS.no_escape.
    // Asserts RECIPE_COMMENT_NEVER_RUNS.safe_forms_pass.
    let d = world("hazard");
    let sub = p(&d, "specs/x/Makefile");
    assert!(refused(
        &edit(&sub, "\t: \"see `make x`\""),
        "COMMAND SUBSTITUTION"
    ));
    assert!(refused(
        &edit(&p(&d, "a.mk"), "\t@: \"key $$(git)\""),
        "There is no escape token"
    ));
    assert_eq!(
        recipe_hazards("a\n\t: \"`b`\"\n\t: 'c `d`'\n# `e`\n\t: \"\\`f\\`\"").len(),
        1
    );
    assert_eq!(recipe_hazards("x\n\t: \"`b`\""), ["2: : \"`b`\""]);
}

#[test]
fn a_read_of_a_guard_is_told_for_free() {
    // Asserts GUARD_EDIT_STATES_REASON.told_on_read.
    let d = world("read");
    let read = |path: &str| {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Read", "tool_input": {"file_path": path}}),
        };
        judge(&e, &Session::from_input(&e.input), 1.0)
    };
    assert!(
        matches!(&read(&p(&d, "Makefile"))[..], [Answer::Notice(t)] if t.contains("the project's Makefile"))
    );
    std::fs::create_dir_all(d.join("scripts/make")).unwrap();
    assert!(
        matches!(&read(&p(&d, "scripts/make/gate.mk"))[..], [Answer::Notice(t)] if t.contains("the project's Makefile"))
    );
    assert!(
        matches!(&read(&p(&d, "tests/rolls.py"))[..], [Answer::Notice(t)] if t.contains("docs/process/TEST_COST_EARNED/") && !t.contains("roll-audit"))
    );
    assert!(
        matches!(&read(&p(&d, "scripts/a-hooks.sh"))[..], [Answer::Notice(t)] if t.contains("This is a GUARD file"))
    );
    // A Read of a shell guard's script is told it is a guard file.
    assert!(
        matches!(&read(&p(&d, "scripts/hooks/a-hooks.sh"))[..], [Answer::Notice(t)] if t.contains("This is a GUARD file"))
    );
    assert!(read(&p(&d, "notes.md")).is_empty());
    assert!(read(&p(&d, "specs/x/Makefile")).is_empty());
    assert_eq!(read_context("/r/scripts/tests/hooks/test-a-hooks.sh"), None);
}

#[test]
fn an_input_with_no_file_passes() {
    let d: Value = json!({"tool_name": "Edit"});
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: d,
    };
    assert!(decide(&e, &Session::from_input(&e.input)).is_empty());
}

#[test]
fn make_guard_edit_grants_a_guard_file_with_a_reason_and_only_that() {
    // Asserts GUARD_EDIT_STATES_REASON.permit_an_hour.
    let dir = karo_os::tempdir::TempDir::new("guard-permit");
    std::fs::create_dir_all(dir.join("scripts/hooks")).unwrap();
    git::run(&dir.to_string_lossy(), &["init", "-q"]);
    let hook = dir.join("scripts/hooks/x-hooks.sh");
    std::fs::write(&hook, "").unwrap();
    let readme = dir.join("notes.md");
    std::fs::write(&readme, "").unwrap();
    let path = |p: &std::path::Path| p.to_str().unwrap().to_owned();
    let grant =
        |file: &str, why: &str| super::cli(&["grant".to_owned(), file.to_owned(), why.to_owned()]);
    assert_eq!(super::cli(&["grant".to_owned()]).code, 2);
    assert_eq!(
        super::cli(&["nope".to_owned(), "a".to_owned(), "b".to_owned()]).code,
        2
    );
    assert!(grant(&path(&readme), "a reason for it")
        .stderr
        .contains("is not a guard file"));
    assert!(grant(&path(&hook), "x")
        .stderr
        .contains("two words and eight characters"));
    let done = grant(&path(&hook), "adding a case to it");
    assert_eq!(done.code, 0);
    assert!(
        done.stdout.contains("may be edited until")
            && done.stdout.ends_with("- adding a case to it\n")
    );
    let real = hook.canonicalize().unwrap();
    let real = real.to_str().unwrap();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs_f64();
    assert_eq!(super::permit_reason(real, now), "adding a case to it");
    assert_eq!(super::permit_reason(real, now + 7200.0), "");
    assert_eq!(grant(&path(&hook), "a second reason here").code, 0);
    let store = dir.join(".git/karo-guard-permits.jsonl");
    assert_eq!(std::fs::read_to_string(&store).unwrap().lines().count(), 2);
    assert!(super::live_rows(&store, now + 7200.0).is_empty());
    std::fs::write(&store, "not json\n").unwrap();
    assert!(super::live_rows(&store, now).is_empty());
    assert!(
        super::grantable("/r/scripts/hooks/pair-hooks.sh")
            && !super::grantable("/r/tests/hooks/test-pair-hooks.sh")
    );
    assert_eq!(super::real_path("/no/such/file"), "/no/such/file");
}

// The Makefiles git tracks under `root`: the names `judge` reads, a `Makefile` or a `.mk`.
fn tracked_makefiles(root: &str) -> Vec<String> {
    let tracked = std::process::Command::new("git")
        .args(["-C", root, "ls-files", "--"])
        .args(["Makefile", "*/Makefile", "*.mk"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&tracked.stdout)
        .lines()
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_scan_lists_every_makefile_the_guard_reads() {
    // Asserts RECIPE_COMMENT_NEVER_RUNS.tree_scanned.
    let d = karo_os::tempdir::TempDir::new("guard-gf-scan-list");
    std::fs::create_dir_all(d.join("specs/x")).unwrap();
    for name in [
        "Makefile",
        "a.mk",
        "specs/x/b.mk",
        "specs/x/Makefile",
        "notes.md",
    ] {
        std::fs::write(d.join(name), "x:\n").unwrap();
    }
    let root = d.to_string_lossy().into_owned();
    // The scan asks the real git, not the test kit's in memory.
    for args in [["init", "-q"], ["add", "-A"]] {
        let mut real = std::process::Command::new("git");
        assert!(real
            .args(["-C", &root])
            .args(args)
            .status()
            .unwrap()
            .success());
    }
    std::fs::write(d.join("untracked.mk"), "x:\n").unwrap();
    assert_eq!(
        tracked_makefiles(&root),
        ["Makefile", "a.mk", "specs/x/Makefile", "specs/x/b.mk"]
    );
}

// Catches an Edit judged by its new text alone: a fragment inside a comment holds no `: "` of its own.
#[test]
fn an_edit_inside_a_recipe_comment_is_judged_by_the_file_it_leaves() {
    // Asserts RECIPE_COMMENT_NEVER_RUNS.comment_runs_nothing.
    // Asserts RECIPE_COMMENT_NEVER_RUNS.no_escape.
    // Asserts RECIPE_COMMENT_NEVER_RUNS.safe_forms_pass.
    let d = world("fragment");
    let file = p(&d, "specs/x/a.mk");
    let made = |disk: &str, old: &str, new: &str, all: bool| {
        std::fs::write(&file, disk).unwrap();
        let input =
            json!({"file_path": file, "old_string": old, "new_string": new, "replace_all": all});
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Edit", "tool_input": input}),
        };
        judge(&e, &Session::from_input(&e.input), 1000.0)
    };
    let one = "x:\n\t: \"see test-full\"\n\techo test-full\n";
    let bad = "x:\n\t: \"see `a`\"\n\techo b\n";
    let later = "x:\n\ttrue; \\\n\t: \"`a`\"; \\\n\techo\n";
    let fires = [
        (one, "test-full", "`make test-full`", false, "2: "),
        // GUARD_EDIT_OK opens nothing.
        (
            one,
            "see",
            "GUARD_EDIT_OK: a good reason $$(git)",
            false,
            "2: ",
        ),
        ("x:\n\t: \"a \\\n\tb\"\n", "b", "`b`", false, "2: "),
        // The mark that made the comment safe is taken away.
        ("x:\n\t: \"a \\`b\\`\"\n", "\\`", "`", true, "2: "),
        ("x:\n\t: 'a `b`'\n", "'", "\"", true, "2: "),
        // One added after another that stood already, and a second copy of that one.
        (bad, "echo b", ": \"`c`\"", false, "3: "),
        (bad, "echo b", ": \"see `a`\"", false, "3: "),
        // The same beside it on its own line, a continued one too.
        (bad, "`a`\"", "`a`\"; : \"see `a`\"", false, "2: "),
        (later, "echo", "echo; : \"`a`\"", false, "4: "),
        // A fragment in a comment that does not open its line.
        ("x:\n\ttrue; : \"a b\"\n", "b", "`b`", false, "2: "),
        // A comment that would run already, given other words and still running.
        (bad, "see", "read", false, "2: "),
        // The tool would find nothing to replace, so the new text is judged alone.
        (one, "absent", "\t: \"`c`\"", false, "1: "),
    ];
    for (disk, old, new, all, line) in fires {
        assert!(refused(&made(disk, old, new, all), &format!("\n\n{line}")));
    }
    let safe = [
        (one, "see test-full", "see \\`make test-full\\`", false),
        // The same kind of fragment outside any recipe comment.
        (one, "echo test-full", "echo `date`", false),
        ("x:\n\t: 'see a'\n", "a", "`a`", false),
        // A comment that would run and stood already: mended, or moved by an edit elsewhere.
        (bad, "`a`", "a", false),
        (bad, "x:\n", "y:\n\techo\nx:\n", false),
        (later, "true", "false", false),
    ];
    for (disk, old, new, all) in safe {
        assert!(made(disk, old, new, all).is_empty(), "{old} -> {new}");
    }
}

#[test]
fn a_recipe_comment_is_read_to_whichever_line_its_string_closes_on() {
    // Asserts RECIPE_COMMENT_NEVER_RUNS.comment_runs_nothing.
    let fires = [
        "x:\n\t: \"see \\\n\t`make x`\"\n",
        "x:\n\t: \"see `make x` \\\n\tand more\" ; \\\n\techo\n",
        "x:\n\t@: \"one \\\n\ttwo \\\n\t$$(git) three\"\n",
        // The string opens on the line after the colon.
        "x:\n\t: \\\n\t\"see `make x`\"\n",
        // The shell joins the two halves of a substitution.
        "x:\n\t: \"see $$\\\n\t(git)\"\n",
        // An Edit's new text that stops inside the string.
        "x:\n\t: \"see `make x` \\\n",
        "x:\n\t: \"see `make x` and",
        // Three backslashes: an escaped one, then a continuation.
        "x:\n\t: \"see \\\\\\\n\t`make x`\"\n",
        // Under .ONESHELL a string crosses lines with no backslash.
        ".ONESHELL:\n\t: \"see\n\t`make x`\"\n",
    ];
    for text in fires {
        let found = recipe_hazards(text);
        assert!(found.len() == 1 && found[0].starts_with("2: "));
    }
    let d = world("later-line");
    assert!(refused(
        &edit(&p(&d, "a.mk"), fires[0]),
        "COMMAND SUBSTITUTION"
    ));
}

#[test]
fn a_comment_over_several_lines_that_runs_nothing_passes() {
    // Asserts RECIPE_COMMENT_NEVER_RUNS.safe_forms_pass.
    let safe = [
        "x:\n\t: \"see \\\n\t\\`make x\\` and \\$$(git)\"\n",
        "x:\n\t: 'see \\\n\t`make x`'\n",
        // The substitution stands in the command after the comment.
        "x:\n\t: \"a note \\\n\ton x\" ; \\\n\techo \"$$(date)\"\n",
        // The shell runs none of a string its command never closes, and the next line is another command.
        "x:\n\t: \"see `make x`\n\techo\n",
        // Two backslashes end the line: no continuation.
        "x:\n\t: \"see \\\\\n\techo `date`\"\n",
        // Under .ONESHELL the recipe ends at the next line with no tab.
        ".ONESHELL:\nx:\n\t: \"see\ny:\n\techo `date`\"\n",
    ];
    for text in safe {
        assert_eq!(recipe_hazards(text), Vec::<String>::new());
    }
}

#[test]
fn a_recipe_comment_is_found_wherever_in_its_recipe_it_stands() {
    // Asserts RECIPE_COMMENT_NEVER_RUNS.comment_runs_nothing.
    let fires = [
        "\t-: \"`b`\"",
        "\t+: \"`b`\"",
        "\t@-+ : \"`b`\"",
        "\t- @: \"`b`\"",
        "\ttrue; : \"`b`\"",
        "\ttrue && : \"$$(b)\"",
        "\tfalse || : \"$${b}\"",
        "\ttrue | : \"`b`\"",
        "\ttrue & : \"`b`\"",
        "\tif true; then : \"`b`\"; fi",
        "\tfor x in a; do : \"`b`\"; done",
        "\t! : \"`b`\"",
        "\t{ : \"`b`\"; }",
        "\t(: \"`b`\")",
        "\t(true); : \"`b`\"",
        "\tA=1 : \"`b`\"",
        "\tA=\"$$(c d)\"e : \"`b`\"",
        "\tcase a in a) : \"`b`\";; esac",
        "\tx=$$(case a in a) true;; esac; : \"`b`\")",
        "\techo \"$$(: \"`b`\")\"",
        "\techo `: \"$$(b)\"`",
        "\t$(Q): \"`b`\"",
        "\t$(call run,$(X)) ; : \"`b`\"",
        "\t${Q} : \"`b`\"",
        "\techo $@ $$x \\; '; \"' \"a \\\" $$y\" $${z:-'}'\"}\"} a#b; : \"`b`\"",
        "\techo \"$${z:-it's}\" \\\u{e9}; : \"`b`\"",
        "x: ; : \"`b`\"",
        "x y: z; @true; : \"`b`\"",
    ];
    for line in fires {
        assert_eq!(recipe_hazards(line), [format!("1: {}", line.trim())]);
    }
    // The line told is the comment's own, once.
    let later = "x:\n\ttrue; \\\n\t  : \"`b`\"; \\\n\techo; : \"`b`\"; : \"`c`\"\n";
    let told: Vec<String> = recipe_hazards(later)
        .iter()
        .filter_map(|h| h.split(':').next().map(str::to_owned))
        .collect();
    assert_eq!(told, ["3", "4"]);
    let shell = ".ONESHELL:\nx:\n\ttrue # it's\n\ttrue; : \"`b`\"\n";
    assert_eq!(recipe_hazards(shell), ["4: true; : \"`b`\""]);
    // A `define` a recipe can use whole, its lines tabbed or not.
    let canned = "define A\n@: \"`b`\"\ntrue; \\\n: \"`b`\"\n\ttrue; : \"`b`\"\nendef\noverride define B =\ntrue; : \"`b`\"\nendef\nC = a; : \"`b`\"";
    let told: Vec<String> = recipe_hazards(canned)
        .iter()
        .filter_map(|h| h.split(':').next().map(str::to_owned))
        .collect();
    assert_eq!(told, ["2", "4", "5", "8"]);
    // An Edit's new text that begins inside a string, or partway through a command.
    let inside = "\tand so'; \\\n\t: \"`b`\"";
    assert_eq!(recipe_hazards(inside), ["2: : \"`b`\""]);
    let partway = "done; \\\n\ttrue; : \"`b`\"";
    assert_eq!(recipe_hazards(partway), ["2: true; : \"`b`\""]);
    let d = world("later-in-a-command");
    let edit = edit(&p(&d, "a.mk"), fires[4]);
    assert!(refused(&edit, "COMMAND SUBSTITUTION"));
}

#[test]
fn a_quoted_colon_and_a_substitution_meant_to_run_are_no_recipe_comment() {
    // Asserts RECIPE_COMMENT_NEVER_RUNS.safe_forms_pass.
    let safe = [
        "\techo '; : \"`b`\"'",
        "\techo \"; : \"`b`",
        "\techo : \"`b`\"",
        "\ttrue # ; : \"`b`\"",
        "\ttrue; : \"\\`b\\` \\$$(c)\"",
        "\ttrue; : '`b`'",
        "\ttrue; : \"a note\"; echo \"$$(date)\"",
        "\ttrue; :; echo \"`b`\"",
        "\techo $${x:-; : \"`b`\"}",
        "\techo $(call f,; : \"`b`\")",
        "\techo $(unclosed ; : \"`b`\"",
        "\t",
        "\ttrue \\",
        "\techo $",
        "X = a ; : \"`b`\"",
        "# x: ; : \"`b`\"",
    ];
    for line in safe {
        assert_eq!(recipe_hazards(line), Vec::<String>::new());
    }
}

#[test]
fn no_recipe_comment_in_the_repository_would_run() {
    // Asserts RECIPE_COMMENT_NEVER_RUNS.tree_scanned.
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../..");
    let names = tracked_makefiles(root);
    assert!(names.iter().any(|n| n == "Makefile"));
    let bad: Vec<String> = names
        .iter()
        .flat_map(|n| recipe_hazards(&std::fs::read_to_string(format!("{root}/{n}")).unwrap()))
        .collect();
    assert_eq!(bad, Vec::<String>::new());
    // The scan reaches the Makefile's comments that stand after a `;`: given a backtick, each line holding one is told.
    let text = karo_text::makefile::text(std::path::Path::new(root)).unwrap();
    let text = text.replace("; : \"", "; : \"`b` ");
    let told = recipe_hazards(&text);
    let later: Vec<&str> = text.lines().filter(|l| l.contains("; : \"`b`")).collect();
    assert_eq!(told.len(), later.len());
    assert!(later.iter().zip(&told).all(|(l, t)| t.ends_with(l.trim())));
}

// PROCESS: GUARD_EDIT_STATES_REASON.makefile_permit_only
// Each line of the Makefile `file` that holds the marker, as `file:line`.
fn marked_lines(file: &str, text: &str) -> Vec<String> {
    let lines = text.lines().enumerate();
    lines
        .filter(|(_, l)| l.contains(TOKEN))
        .map(|(i, _)| format!("{file}:{}", i + 1))
        .collect()
}

#[test]
fn no_marker_stands_in_the_makefile_or_its_pieces() {
    // Asserts GUARD_EDIT_STATES_REASON.makefile_permit_only.
    // Catches a marker that got past the guards: a shell write they could not place on the file.
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../..");
    let mut names = tracked_makefiles(root);
    names.retain(|n| karo_text::makefile::holds(n));
    assert!(names.iter().any(|n| n == "Makefile"));
    assert!(names.iter().any(|n| n == "scripts/make/gate.mk"));
    let read = |n: &String| std::fs::read_to_string(format!("{root}/{n}")).unwrap();
    let found: Vec<String> = names
        .iter()
        .flat_map(|n| marked_lines(n, &read(n)))
        .collect();
    // To mend: take the marker out, by `make guard-edit FILE=<the file> WHY="<reason>"` and the Edit tool.
    assert_eq!(found, Vec::<String>::new());
    let planted = "a:\n\t: \"GUARD_EDIT_OK: a reason\"\nb:\n# GUARD_EDIT_OK\n";
    assert_eq!(
        marked_lines("Makefile", planted),
        ["Makefile:2", "Makefile:4"]
    );
}

#[test]
fn the_recipe_detector_fires_on_each_hazard_and_passes_each_safe_form() {
    // Asserts RECIPE_COMMENT_NEVER_RUNS.comment_runs_nothing.
    // Asserts RECIPE_COMMENT_NEVER_RUNS.safe_forms_pass.
    let fires = [
        "\t: \"GUARD_EDIT_OK: feature 207 - `make test-full` is the gate's test phase\" ; \\",
        "\t@: \"see `make help`\"",
        "\t: \"the key is $$(git rev-parse HEAD) here\"",
        "\t: \"a brace form $${HOME} too\"",
    ];
    let safe = [
        "\t: \"GUARD_EDIT_OK: feature 207 - make test-full is the gate's test phase\" ; \\",
        "\t: \"the target is \\`make done\\`\"",
        "\t: \"make runs \\$$(MAKE) sub-invocations even under -n\" ; \\",
        "\t: 'GUARD_EDIT_OK: `make done` in single quotes is inert'",
        "# `make done` in a hash comment is make's, never the shell's",
        "\t@echo \"$$(date) runs on purpose - a command, not a comment\"",
        "\t: \"a make-level $(VAR) is expanded by make, not the shell\"",
    ];
    assert!(fires.iter().all(|l| recipe_hazards(l).len() == 1));
    assert!(safe.iter().all(|l| recipe_hazards(l).is_empty()));
    let text = format!("target:\n{}\n{}\n{}\n", safe[0], fires[0], fires[2]);
    let lines: Vec<String> = recipe_hazards(&text)
        .iter()
        .filter_map(|h| h.split(':').next().map(str::to_owned))
        .collect();
    assert_eq!(lines, ["3", "4"]);
}

#[test]
fn the_guards_own_sources_are_held_and_granted_but_not_their_tests() {
    // Asserts GUARD_EDIT_STATES_REASON.files_held.
    // Asserts GUARD_EDIT_STATES_REASON.permit_an_hour.
    // Every guard source, the crate manifests and the dispatcher script.
    for held in [
        "/r/rust/guard/src/guards/make_only_hooks.rs",
        "/r/rust/guard/src/shared/tree.rs",
        // The guards' shared crates: their sources, their manifests and their data files.
        "/r/rust/guard/shared/records/src/tree.rs",
        "/r/rust/guard/shared/Cargo.toml",
        "/r/rust/guard/shared/queue/Cargo.toml",
        "/r/rust/guard/shared/hooks/src/guards/house_style_words.tsv",
        // The guard crate's families.
        "/r/rust/guard/questions/src/guards/wake_calls_hooks.rs",
        "/r/rust/guard/run_state/Cargo.toml",
        "/r/rust/guard/src/main.rs",
        "/r/rust/guard/Cargo.toml",
        "/r/rust/guard/src/agent_model_rule.txt",
        "/r/rust/guard/src/guards/house_style_words.tsv",
        "/r/scripts/hooks/karo-guard.sh",
        // The hook entries' launcher.
        "/r/scripts/hooks/karo-hook",
    ] {
        assert!(super::held(held), "{held} is held");
        assert!(super::grantable(held), "{held} is granted");
        assert!(read_context(held).is_some(), "{held} is told on a Read");
    }
    for loose in [
        "/r/rust/guard/src/guards/make_only_hooks/tests.rs",
        "/r/rust/guard/src/guards/tests.rs",
        "/r/rust/guard/src/shared/tests/tree.rs",
        "/r/rust/guard/shared/lane/src/context/tests.rs",
        "/r/rust/guard/src/guards/tests/words.tsv",
        "/r/tests/hooks/test-make-only-hooks.sh",
        "/r/rust/other/src/lib.rs",
        "/r/scripts/hooks/karo-hooks-suite-x",
        "/r/scripts/karo-hook",
    ] {
        assert!(!super::held(loose), "{loose} is not held");
        assert!(!super::grantable(loose), "{loose} is not granted");
        assert_eq!(read_context(loose), None);
    }
}

// A guard file's name in scratch - under `/tmp` or `$TMPDIR`, where `$(mktemp -d)` places a directory - is no guard
// file, so its edit passes. The same name in a project tree, through a scratch link into one, or in a place nothing
// marks as scratch (`/Makefile`, where the walk puts `$UNSET/Makefile`; `~/.claude/settings.json`, which holds the
// user's own hooks) is held.
#[test]
fn a_guard_file_name_in_scratch_is_not_held_but_one_in_a_project_tree_is() {
    karo_project::testkit::shop();
    // Asserts GUARD_EDIT_STATES_REASON.scratch_free.
    let d = world("scratch");
    let place = karo_os::tempdir::TempDir::new("guard-gf-scratch-place");
    let s = place.canonicalize().unwrap();
    karo_text::env::set("TMPDIR", std::env::temp_dir());
    std::os::unix::fs::symlink(&*d, s.join("link")).unwrap();
    let freed = [
        p(&s, "Makefile"),
        p(&s, "rust/gate/crates/trials/work-budget.json"),
        p(&s, "rust/guard/src/guards/a.rs"),
        "/tmp/tmp.XXXXXXXXXX/rust/gate/crates/trials/work-budget.json".to_owned(),
        // where `/tmp/karo-check` leads
        "/karo/.git/karo-tmp-kept/karo-check/one/Makefile".to_owned(),
    ];
    let got: Vec<bool> = freed.iter().map(|f| super::held(f)).collect();
    assert_eq!(got, [false; 5], "{freed:?}");
    let home = karo_text::env::var("HOME");
    let kept = [
        p(&d, "Makefile"),
        p(&s, "link/Makefile"),
        "/Makefile".to_owned(),
        "/rust/shop/budgets.json".to_owned(),
        format!("{home}/.claude/settings.json"),
        "/r/scripts/hooks/a-hooks.sh".to_owned(),
    ];
    let got: Vec<bool> = kept.iter().map(|f| super::held(f)).collect();
    assert_eq!(got, [true; 6], "{kept:?}");
    let passed = edit(&p(&s, "Makefile"), "x");
    assert!(passed.is_empty(), "{passed:?}");
    let refused_here = refused(&edit(&p(&s, "link/Makefile"), "x"), "is a GUARD");
    assert!(refused_here);
}

// A guard's source and the Makefile's pieces in a builder's tree are free until the hand-in asks their reason. Catches the freedom reaching a
// hook entry or a setting, a file that only ends as a piece does, another tree's guards, or, through `..`, a tree beside the builder's.
#[test]
fn a_guards_source_or_a_makefile_in_a_builders_tree_is_held_by_the_hand_in_alone() {
    // Asserts GUARD_EDIT_STATES_REASON.builders_source_at_hand_in.
    let b = "/karo/.worktrees/b6";
    for free in [
        "rust/guard/src/lib.rs",
        "rust/guard/session/Cargo.toml",
        "rust/guard/shared/lane/src/tiers.rs",
        "Makefile",
        "scripts/make/a.mk",
    ] {
        for tree in [b, "/karo/.worktrees/light2"] {
            let file = format!("{tree}/{free}");
            assert!(!super::held(&file), "{file}");
            assert!(karo_paths::guard_files::named(&file), "{file}");
        }
    }
    for kept in [
        "/web/Makefile",
        "/../coordinator/Makefile",
        "/../../scripts/make/a.mk",
        "/scripts/hooks/karo-guard.sh",
        "/.claude/settings.json",
        "/.settings/switches.toml",
        "/../coordinator/rust/guard/src/lib.rs",
    ] {
        assert!(super::held(&format!("{b}{kept}")), "{kept}");
    }
    for tree in [
        "/karo",
        "/karo/.worktrees/coordinator",
        "/karo/.worktrees/land",
    ] {
        for name in ["rust/guard/src/lib.rs", "Makefile", "scripts/make/a.mk"] {
            let file = format!("{tree}/{name}");
            assert!(super::held(&file), "{file}");
        }
    }
    assert!(super::held(
        "rust/guard/x/.worktrees/b6/rust/guard/src/lib.rs"
    ));
}

// Catches a marker let into a Makefile because its tree is a builder's, where no reason is asked at the edit.
#[test]
fn a_builders_makefile_takes_an_edit_with_no_reason_and_still_no_marker() {
    // Asserts GUARD_EDIT_STATES_REASON.makefile_permit_only.
    // Asserts GUARD_EDIT_STATES_REASON.builders_source_at_hand_in.
    let d = world("builders-makefile");
    let at = d.join(".worktrees/b6");
    std::fs::create_dir_all(at.join("scripts/make")).unwrap();
    karo_os::testkit::git::run(&at.to_string_lossy(), &["init", "-q"]);
    for name in ["Makefile", "scripts/make/a.mk"] {
        let file = p(&at, name);
        assert!(edit(&file, "x").is_empty(), "{name}");
        let marked = edit(&file, "GUARD_EDIT_OK: a reason here");
        assert!(refused(&marked, "which take none"), "{name}");
    }
}

// `$TMPDIR` is scratch where it names a place of its own - not `/`, the home directory or a place holding it - and a
// project tree under it stays one.
#[test]
fn tmpdir_is_scratch_only_where_it_is_a_place_of_its_own() {
    // Asserts GUARD_EDIT_STATES_REASON.scratch_free.
    let d = world("tmpdir");
    karo_text::env::set("TMPDIR", "/var/t87-scratch");
    let away = super::held("/var/t87-scratch/tmp.XXXXXXXXXX/Makefile");
    assert!(!away);
    let home = karo_text::env::var("HOME");
    for wide in ["/".to_owned(), home.clone(), "/home".to_owned()] {
        karo_text::env::set("TMPDIR", &wide);
        let kept = super::held(&format!("{home}/x/Makefile"));
        assert!(kept, "TMPDIR={wide}");
    }
    karo_text::env::set("TMPDIR", &*d);
    let inside = super::held(&p(&d, "tmp.XXXXXXXXXX/Makefile"));
    assert!(inside);
    let relative = super::held("x/Makefile");
    assert!(relative);
}

// A git worktree in scratch whose common git dir is a project repository's is a project tree, since its commits reach
// that repository, so a guard file's name in it is held: the pointer git writes, a relative one read from its own
// directory, and one whose `commondir` cannot be read, held where it points. A worktree of scratch's own repository,
// and that repository, stay scratch.
#[test]
fn a_worktree_in_scratch_of_a_project_repository_is_held() {
    // Asserts GUARD_EDIT_STATES_REASON.scratch_free.
    let d = world("worktree");
    let place = karo_os::tempdir::TempDir::new("guard-gf-worktree-place");
    let s = place.canonicalize().unwrap();
    karo_text::env::set("TMPDIR", std::env::temp_dir());
    let name = d.file_name().unwrap().to_string_lossy().into_owned();
    for (common, pointed) in [
        (d.join(".git/worktrees/w"), "../.."),
        (s.join("repo/.git/worktrees/x"), "../.."),
    ] {
        std::fs::create_dir_all(&common).unwrap();
        std::fs::write(common.join("commondir"), pointed).unwrap();
    }
    let pointers = [
        ("wt", p(&d, ".git/worktrees/w")),
        ("rel", format!("../../{name}/.git/worktrees/w")),
        ("dangling", p(&d, ".git/worktrees/gone")),
        ("own", p(&s, "repo/.git/worktrees/x")),
    ];
    for (dir, gitdir) in &pointers {
        std::fs::create_dir_all(s.join(dir)).unwrap();
        std::fs::write(s.join(dir).join(".git"), format!("gitdir: {gitdir}\n")).unwrap();
    }
    let files = [
        "wt/Makefile",
        "wt/rust/guard/src/guards/a.rs",
        "rel/Makefile",
        "dangling/Makefile",
        "own/Makefile",
        "repo/Makefile",
    ];
    let got: Vec<bool> = files.iter().map(|f| super::held(&p(&s, f))).collect();
    assert_eq!(got, [true, true, true, true, false, false], "{files:?}");
}

// A guard file's name in no repository - a scratch copy, or a place no repository holds - is refused its permit with
// the reason, and nothing is written: joined onto git's empty answer, the store's name would be a stray
// `karo-guard-permits.jsonl` in the shell's directory, where no reader looks.
#[test]
fn a_guard_file_in_no_repository_is_refused_its_permit_and_nothing_is_written() {
    // Asserts GUARD_EDIT_STATES_REASON.permit_an_hour.
    let place = karo_os::tempdir::TempDir::new("guard-gf-norepo");
    let s = place.canonicalize().unwrap();
    karo_text::env::set("TMPDIR", std::env::temp_dir());
    let copy = s.join("rust/guard/src/guards/make_only_hooks/script.rs");
    std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
    std::fs::write(&copy, "").unwrap();
    let stray = std::env::current_dir()
        .unwrap()
        .join("karo-guard-permits.jsonl");
    let grant = |file: &str| {
        super::cli(&[
            "grant".to_owned(),
            file.to_owned(),
            "a reason for the copy".to_owned(),
        ])
    };
    let scratch = grant(copy.to_str().unwrap());
    let nowhere = grant("/no-repository-t04/scripts/hooks/x-hooks.sh");
    let wrote = stray.exists();
    let _ = std::fs::remove_file(&stray);
    assert!(!wrote, "a permit was written to {}", stray.display());
    let (a, b) = (&scratch.stderr, &nowhere.stderr);
    assert_eq!((scratch.code, nowhere.code), (2, 2), "{a} {b}");
    let told = a.contains("in no repository") && a.contains("need no permit");
    assert!(told, "{a}");
    let told = b.contains("in no repository") && b.contains("GUARD_EDIT_OK");
    assert!(told, "{b}");
    assert!(!s.join("karo-guard-permits.jsonl").exists());
}

// A Read of a guard file's name that the scratch rule frees is told nothing, since its edit passes; the same name in a
// project tree, through a scratch link into one, or in a scratch worktree of a project repository is still told it is a
// guard file.
#[test]
fn a_read_of_a_scratch_copy_of_a_guard_file_is_told_nothing() {
    // Asserts GUARD_EDIT_STATES_REASON.told_on_read.
    // Asserts GUARD_EDIT_STATES_REASON.scratch_free.
    let d = world("read-scratch");
    let place = karo_os::tempdir::TempDir::new("guard-gf-read-scratch-place");
    let s = place.canonicalize().unwrap();
    karo_text::env::set("TMPDIR", std::env::temp_dir());
    std::os::unix::fs::symlink(&*d, s.join("link")).unwrap();
    std::fs::create_dir_all(s.join("wt")).unwrap();
    std::fs::create_dir_all(d.join(".git/worktrees/w")).unwrap();
    std::fs::write(d.join(".git/worktrees/w/commondir"), "../..").unwrap();
    std::fs::write(
        s.join("wt/.git"),
        format!("gitdir: {}\n", p(&d, ".git/worktrees/w")),
    )
    .unwrap();
    let freed = [
        p(&s, "rust/guard/shared/records/src/tree.rs"),
        p(&s, "scripts/hooks/a-hooks.sh"),
        p(&s, "tests/rolls.py"),
        "/tmp/t83/fix/rust/guard/shared/records/src/tree.rs".to_owned(),
    ];
    let got: Vec<bool> = freed.iter().map(|f| read_context(f).is_some()).collect();
    assert_eq!(got, [false; 4], "{freed:?}");
    let kept = [
        p(&d, "scripts/hooks/a-hooks.sh"),
        p(&d, "rust/guard/src/guards/a.rs"),
        p(&s, "link/scripts/hooks/a-hooks.sh"),
        p(&s, "wt/rust/guard/src/guards/a.rs"),
        "/r/scripts/hooks/a-hooks.sh".to_owned(),
    ];
    let got: Vec<bool> = kept.iter().map(|f| read_context(f).is_some()).collect();
    assert_eq!(got, [true; 5], "{kept:?}");
}

// The edit hook, the permit's grant and the Read reminder read the one list (`named`), so a file the hook holds is
// never refused the permit its refusal names. The work budgets stay ungranted: their writers are the budget targets.
#[test]
fn every_file_the_hook_holds_is_granted_and_told_on_a_read() {
    karo_project::testkit::shop();
    // Asserts GUARD_EDIT_STATES_REASON.files_held.
    // Asserts GUARD_EDIT_STATES_REASON.permit_an_hour.
    // Asserts GUARD_EDIT_STATES_REASON.told_on_read.
    // Asserts GUARD_EDIT_STATES_REASON.budget_by_its_targets.
    for held in [
        "/r/docs/settings/switches.toml",
        "/r/.settings/switches.toml",
        "/r/scripts/hooks/a-hooks.sh",
        "/r/.claude/settings.json",
        "/r/tests/rolls.py",
        "/r/rust/guard/src/lib.rs",
    ] {
        assert!(super::named(held), "{held} is held");
        assert!(super::grantable(held), "{held} is granted");
        assert!(read_context(held).is_some(), "{held} is told on a Read");
    }
    let budget = "/r/rust/shop/budgets.json";
    assert!(super::named(budget) && !super::grantable(budget));
    assert_eq!(read_context(budget), None);
    for gone in [
        "/r/dev/switches.json",
        "/r/rust/gate/crates/tree/ratchets.json",
    ] {
        assert!(!super::grantable(gone), "{gone} is not granted");
        assert_eq!(read_context(gone), None);
    }
}
