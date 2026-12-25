// The guard's verdicts, its rewrites and its refusals.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::{
    classify, classify_at, decide, judge, lay, makefile_for, re, recipes, split_segment,
    target_name, words, wrapped, wrapped_modules, Ctx, Token,
};
use l7r_base::session::Session;
use l7r_hooks::protocol::{Answer, Event};

const MAKEFILE: &str = "pack-audit: ## x\n\t@$(RUN).tools.pack_audit $(ARGS)\n# note\nci-status:\n\t$(RUN).ci status $(if $(ROUTE),--route,)\nengine-key:\n\t$(RUN).ci engine-key $(or $(REF),HEAD)\nswitches:\n\t$(SWITCH) show\nmulti:\n\t$(RUN).x a\n\t$(RUN).x b\nnot-run:\n\t@echo hi\nexp: export X=1\n\tignored\nVAR = 1\n\tstray\nci-status:\n\t\n";

mod forms;
mod programs;

fn v(cmd: &str) -> String {
    classify(cmd)
}

#[test]
fn each_verdict_has_its_shape() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.makefile_own.
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.cargo_refused.
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.prompt_answered.
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.variable_once.
    for (cmd, want) in [
        ("", "ok"),
        ("make quick", "ok"),
        ("make -f /tmp/x y", "foreign-makefile"),
        ("python3 -m l7r.diagram.tools.x", "engine-entry-point"),
        ("cargo test", "bare-cargo"),
        ("~/.cargo/bin/cargo clippy", "bare-cargo"),
        ("make done FULL=1 REF_WHY=x", "inline-override"),
        ("REF_OK=1 make maps", "inline-override"),
        ("echo REF_OK=1", "ok"),
        ("make x Q=1 Q=2", "make-dup-var:Q"),
        ("make x Q=1 R=2", "ok"),
        ("sed -i s/a/b/ scripts/hooks/a-hooks.sh", "guard-write"),
        ("cat > .claude/settings.json", "guard-write"),
        ("tee Makefile", "guard-write"),
        ("sed -i s/a/b/ tests/hooks/test-a-hooks.sh", "ok"),
        ("x = Path('Makefile').write_text(y)", "guard-write"),
        (
            "open('scripts/hooks/a-hooks.sh', 'a').write(x)",
            "guard-write",
        ),
        ("p = Path('Makefile')\np.write_text(x)", "guard-write"),
        ("p = 'Makefile'\nopen(p, 'w')", "guard-write"),
        ("p = 'Makefile'\nopen(p)", "ok"),
        ("make done 2> /tmp/log", "ok"),
        ("ls # GUARD_EDIT_OK: a reason here", "guard-edit-ok"),
    ] {
        assert_eq!(v(cmd), want, "{cmd}");
    }
}

// A pytest run has no make target to be routed to, and a command that only names one is no run, so the guard judges neither.
#[test]
fn a_pytest_command_or_mention_is_left_alone() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_by_target.
    for cmd in [
        "pytest -q",
        "python3 -m pytest tests/a/test_b.py -k x",
        "x | pytest -q",
        "grep -c \"a|pytest\" f.txt",
        "python3 -I -c 'print(\"pytest\")'",
    ] {
        assert_eq!(v(cmd), "ok", "{cmd}");
    }
}

#[test]
fn a_replacements_binary_is_refused_and_its_wrapper_is_not() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.binary_refused.
    assert_eq!(
        v("~/.cache/x/release/l7r-guard --only y PreToolUse"),
        "bare-binary"
    );
    // the tools' own build profile
    assert_eq!(v("~/.cache/x/tool/l7r-gate --version"), "bare-binary");
    assert_eq!(v("target/release/hamlet pool/x.spec.json"), "bare-binary");
    // the checks' and the browser's own programs
    assert_eq!(v("~/.cache/x/tool/l7r-rust test --crate y"), "bare-binary");
    assert_eq!(v("~/.cache/x/tool/l7r-browser serve"), "bare-binary");
    assert_eq!(v("scripts/gates/l7r-gate.sh browser crop x"), "ok");
    assert_eq!(v("ls rust/browser/src/l7r-browser-notes"), "ok");
    // the embedder's program
    assert_eq!(
        v("~/.cache/x/tool/l7r-embed serve --cache c"),
        "bare-binary"
    );
    assert_eq!(v("l7r-embed serve"), "bare-binary");
    assert_eq!(v("scripts/gates/l7r-gate.sh embed serve --cache c"), "ok");
    assert_eq!(v("ls rust/embed/src/l7r-embed.md"), "ok");
    // the building-map engine's program, which `l7r-gate.sh mode-a` builds and runs
    assert_eq!(
        v("~/.cache/x/tool/l7r-mode-a building-programs --check"),
        "bare-binary"
    );
    assert_eq!(v("l7r-mode-a --version"), "bare-binary");
    assert_eq!(
        v("scripts/gates/l7r-gate.sh mode-a building-programs"),
        "ok"
    );
    assert_eq!(v("ls rust/mode_a/src/l7r-mode-a.md"), "ok");
    assert_eq!(v("hamlet x"), "bare-binary");
    // a path through a command substitution runs the binary all the same
    assert_eq!(v("$(pwd)/tool/l7r-guard --version"), "bare-binary");
    assert_eq!(v("cd /a && $(pwd)/l7r-guard x"), "bare-binary");
    assert_eq!(v("tool/l7r-guard x"), "bare-binary");
    // a substitution's path only named runs nothing: its `(` is no command position past `)`
    assert_eq!(v("ls $(pwd)/tool/l7r-guard"), "ok");
    assert_eq!(v("echo $(pwd)/l7r-guard"), "ok");
    assert_eq!(v("test -x $(pwd)/tool/l7r-guard && echo y"), "ok");
    assert_eq!(v("cat x | grep $(whoami)/hamlet"), "ok");
    assert_eq!(v("b=$(pwd)/tool/l7r-guard"), "ok");
    assert_eq!(v("scripts/hooks/l7r-guard.sh --version"), "ok");
    assert_eq!(v("git log --grep hamlet"), "ok");
    assert_eq!(v("make hamlet SPEC=x"), "ok");
}

// A binary's path only named - bound to a variable, tested, read by `stat` - runs nothing, as in a loop over the targets' file times. A
// bound name run at a command position is the binary run.
#[test]
fn a_binary_s_path_named_and_not_run_is_let_through() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.mention_passes.
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.binary_refused.
    for cmd in [
        "for d in ~/.cache/l7r-cargo-target/*/; do b=$d/tool/l7r-guard; [ -e $b ] && stat -c %.Y $b; done",
        "b=~/.cache/x/tool/l7r-gate",
        "export B=/x/release/hamlet; ls -l $B",
        "[ -x ~/.cache/x/tool/l7r-rust ] && stat ~/.cache/x/tool/l7r-rust",
        "b=~/.cache/x/tool/l7r-guard; echo $bx",
    ] {
        assert_eq!(v(cmd), "ok", "{cmd}");
    }
    for cmd in [
        "b=~/.cache/x/tool/l7r-guard; $b --only y PreToolUse",
        "for d in a b; do b=$d/tool/l7r-gate; \"$b\" --version; done",
        "B=/x/release/hamlet; ${B} pool/x.spec.json",
        "b=~/x/l7r-embed; [ -e $b ] && $b serve",
        "X=1 ~/.cache/x/tool/l7r-guard --version",
    ] {
        assert_eq!(v(cmd), "bare-binary", "{cmd}");
    }
}

// Each line an integrate repair's rest file holds (`repairs::rest_line`) is one its brief tells the builder to run in the tree, so the
// guard must let it through; the same work written as the gate binary's own line is refused.
#[test]
fn each_line_of_a_repair_s_rest_file_is_let_through() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_by_target.
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.binary_refused.
    let line =
        l7r_queue::builder_queue::repairs::rest_line("0123456789abcdef0123456789abcdef01234567");
    assert_eq!(v(&line), "ok", "{line}");
    assert_eq!(
        classify_at(&line, "/diagram/.clones/diagram-backlog-t1"),
        "ok"
    );
    assert_eq!(
        v("/home/x/.cache/l7r/tool/l7r-gate land --carry --no-commit --stacked \"\" 0123"),
        "bare-binary"
    );
}

#[test]
fn the_segment_ends_at_an_unquoted_separator() {
    assert_eq!(
        split_segment(" a 'b;c' \"d\\\"e\" ; f"),
        (" a 'b;c' \"d\\\"e\" ", "; f")
    );
    assert_eq!(split_segment("a\\;b"), ("a\\;b", ""));
    assert_eq!(split_segment("&x"), ("", "&x"));
    assert_eq!(split_segment("a 2>&1"), ("a 2>&1", ""));
    assert_eq!(
        words(" a 'b c'\t\"d\"  "),
        [
            ("a".to_owned(), "a".to_owned()),
            ("'b c'".to_owned(), "b c".to_owned()),
            ("\"d\"".to_owned(), "d".to_owned())
        ]
    );
}

#[test]
fn an_entry_point_a_target_wraps_is_rewritten() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.entry_point_rewritten.
    let ok = |c: &str| wrapped(c, MAKEFILE).unwrap();
    assert_eq!(
        ok("python3 -m l7r.diagram.ci status --route"),
        "make ci-status ROUTE=1"
    );
    assert_eq!(
        ok("python3 -m l7r.diagram.ci status 2>&1 | grep x"),
        "make ci-status 2>&1 | grep x"
    );
    assert_eq!(
        ok("( cd s && python3 -m l7r.diagram.ci engine-key w 2>&1 | head )"),
        "( cd s && make engine-key REF=w 2>&1 | head )"
    );
    assert_eq!(
        ok("python3 -m l7r.diagram.ci engine-key"),
        "make engine-key"
    );
    assert_eq!(
        ok("python3 -m l7r.diagram.tools.pack_audit wip/x.svg"),
        "make pack-audit ARGS=\"wip/x.svg\""
    );
    assert_eq!(
        ok("python3 -m l7r.diagram.tools.pack_audit"),
        "make pack-audit"
    );
    assert_eq!(ok("python3 -m l7r.diagram.switches show"), "make switches");
    let why = |c: &str| wrapped(c, MAKEFILE).unwrap_err();
    assert_eq!(why("ls"), "no engine entry point");
    assert!(why("python3 -m l7r.diagram.none x").contains("`ci` -> `make ci-status`"));
    assert_eq!(
        why("python3 -m l7r.diagram.ci state"),
        "`make ci-status` cannot carry these arguments"
    );
    assert_eq!(
        why("python3 -m l7r.diagram.ci status 'a b'"),
        "the quoted argument 'a b'"
    );
    let quoted = "python3 -m l7r.diagram.tools.pack_audit a$b";
    assert_eq!(
        why(quoted),
        "`make pack-audit` cannot carry these arguments"
    );
    assert_eq!(lay(&["--x".to_owned()], &[Token::Or("V".to_owned())]), None);
}

#[test]
fn the_recipes_are_read_as_make_writes_them() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.entry_point_rewritten.
    let all = recipes(MAKEFILE);
    assert!(all.iter().any(|(t, l)| t == "multi" && l.len() == 2));
    assert!(!all.iter().any(|(t, _)| t == "exp"));
    let table = wrapped_modules(MAKEFILE);
    assert!(table.contains_key("switches") && !table.contains_key("x"));
}

// The scan names the target the pattern it replaced named, on each of this repository's Makefile lines and on each near miss.
#[test]
fn a_target_line_is_read_as_the_pattern_read_it() {
    let pattern = re(r"^([a-z][\w-]*):(?!=)");
    let makefile = include_str!("../../../../../../Makefile");
    let near = [
        "a:",
        "a:=1",
        "a::=1",
        "a :",
        "A:",
        "_a:",
        "a_b-c2: d",
        "a.b:",
        "a%: b",
        "a",
        "",
        ":",
        "é:",
        "aé: b",
    ];
    let mut found = 0;
    for line in makefile.lines().chain(near) {
        let want = pattern
            .captures(line)
            .unwrap()
            .map(|c| c.get(1).unwrap().as_str());
        assert_eq!(target_name(line), want, "{line}");
        found += usize::from(want.is_some());
    }
    assert!(found > 100, "{found}");
}

// A guard file bound to a name counts by the write through that name, and by the path's end wherever the path starts.
#[test]
fn a_name_bound_to_a_guard_file_is_judged_by_the_write_through_it() {
    let judged = |body: &str| super::write_via_name(body);
    assert!(judged("p = Path('a/b/Makefile')\np.write_text('x')"));
    assert!(judged("p='.claude/settings.json'; open(p, 'w')"));
    assert!(judged("p='x-hooks.sh'; open(p, mode='a')"));
    assert!(!judged("p='x-hooks.sh'; open(p)"));
    assert!(!judged("p='x-hooks.sh'; open(q, 'w')"));
    assert!(!judged("p='x-hooks.sh'; print(p)"));
    assert!(!judged("p='x.sh'; p.write_text('x')"));
}

fn world(tag: &str) -> l7r_base::tempdir::Held<PathBuf> {
    l7r_base::log::quiet();
    let d = l7r_base::tempdir::TempDir::new(&format!("guard-makeonly-{tag}"));
    std::fs::write(d.join("a.py"), "x").unwrap();
    std::fs::write(d.join("Makefile"), MAKEFILE).unwrap();
    let held = d.canonicalize().unwrap();
    // the world stands for a project tree: under the temp directory a guard file's name would be scratch
    l7r_base::env::set("CLONE_MAIN", &held);
    d.hold(held)
}

fn run(cmd: &str, d: &Path) -> Vec<Answer> {
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "cwd": d, "tool_input": {"command": cmd, "description": "kept"}}),
    };
    judge(
        &e,
        &Session::from_input(&e.input),
        &Ctx {
            tree: d.to_path_buf(),
            here: d.to_path_buf(),
        },
    )
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

#[test]
fn each_refusal_names_what_to_run() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_by_target.
    let d = world("refuse");
    for (cmd, words) in [
        ("make x Q=1 Q=2", "sets Q twice"),
        ("cargo test", "make rust-test"),
        ("hamlet x", "make hamlet SPEC="),
        ("make -f x y", "from the repository root"),
        ("python3 -m l7r.diagram.none", "no make target wraps"),
        ("REF_OK=1 make x", "answer the prompt"),
        ("sed -i s/a/b/ Makefile", "a marker INSIDE the text written"),
        (
            "cd docs/settings && cp /tmp/x switches.json",
            "make guard-edit FILE=",
        ),
    ] {
        assert!(refused(&run(cmd, &d), words), "{cmd}");
    }
    assert!(run("ls", &d).is_empty());
}

// The guard-file refusal says its route and its escape once: no history, and no trailer repeating the trailing comment its route
// already gives.
#[test]
fn the_guard_file_refusal_says_its_route_once() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let d = world("guard-write-words");
    let got = run("sed -i s/a/b/ Makefile", &d);
    for kept in [
        "BLOCKED: a GUARD FILE written from a shell command.",
        "make guard-edit FILE=<the guard file> WHY=\"<reason>\", then the Edit tool",
        "<command>  # GUARD_EDIT_OK: <reason, 2+ words>",
        "a marker INSIDE the text written does not count. The root Makefile takes the first alone.",
        "docs/settings/work-budget.json takes the comment alone, and never for a figure",
        "`make budget-change PHASE=<stage> TO=<ops> WORDS=\"<the GM's words>\"` (a first budget: `make budget-set`, its arguments in `make help`)",
    ] {
        assert!(refused(&got, kept), "{kept}: {got:?}");
    }
    // the loop above showed the answer to be a refusal, so a phrase not found here is absent from its text
    for gone in [
        "ungated-sibling",
        "hour:383@4",
        "already holds old ones",
        "If this fired on correct work",
    ] {
        assert!(!refused(&got, gone), "{gone}: {got:?}");
    }
}

// A write is resolved from where the command starts: the event's `cwd`, else the guard's own directory.
#[test]
fn a_relative_write_is_resolved_from_where_the_command_starts() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let d = world("here");
    let at = |cwd: &str, here: &Path| {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Bash", "cwd": cwd, "tool_input": {"command": "cat > settings.json < /tmp/x"}}),
        };
        let ctx = Ctx {
            tree: d.to_path_buf(),
            here: here.to_path_buf(),
        };
        refused(
            &judge(&e, &Session::from_input(&e.input), &ctx),
            "GUARD FILE",
        )
    };
    let claude = d.join(".claude");
    assert!(at(&claude.to_string_lossy(), &d));
    assert!(at("", &claude));
    assert!(!at("", &d));
}

#[test]
fn the_rewrites_and_the_escape() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.entry_point_rewritten.
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.fault_escaped.
    let d = world("rewrite");
    assert!(run("pytest tests/a/test_b.py -q", &d).is_empty());
    let got = run("python3 -m l7r.diagram.ci status", &d);
    assert!(
        matches!(&got[..], [Answer::Rewrite(v), Answer::Notice(n)] if v["command"] == "make ci-status" && n.contains("`python3 -m l7r.diagram.ci` was rewritten to `make ci-status`"))
    );
    assert!(run(
        "sed -i s/a/b/ scripts/x-hooks.sh # GUARD_EDIT_OK: it fired on correct work",
        &d
    )
    .is_empty());
    assert!(refused(
        &run("sed -i s/a/b/ scripts/x-hooks.sh # GUARD_EDIT_OK", &d),
        "with no reason"
    ));
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "tool_input": {"command": "ls"}}),
    };
    assert!(decide(&e, &Session::from_input(&e.input)).is_empty());
    let none = Event {
        name: "PreToolUse".to_owned(),
        input: json!({}),
    };
    assert!(decide(&none, &Session::from_input(&none.input)).is_empty());
}

// The root Makefile's shell write is refused whatever comment ends the command, in each form the guard can place; a Makefile below the
// root, another guard file, a read, a copy in scratch and a write it cannot place still pass on the comment.
#[test]
fn no_comment_passes_a_shell_write_of_the_root_makefile() {
    // Asserts GUARD_EDIT_STATES_REASON.makefile_permit_only.
    let d = world("root-makefile");
    l7r_base::testkit::git::run(&d.to_string_lossy(), &["init", "-q"]);
    std::fs::create_dir_all(d.join("sub")).unwrap();
    std::fs::write(d.join("w.py"), "open('Makefile', 'w').write('x')\n").unwrap();
    let full = d.join("Makefile").display().to_string();
    for cmd in [
        "sed -i s/a/b/ Makefile".to_owned(),
        "cd sub && printf x >> ../Makefile".to_owned(),
        format!("cp /tmp/x {full}"),
        "python3 -c \"open('Makefile','w').write('x')\"".to_owned(),
        "python3 w.py".to_owned(),
        "bash -c 'sed -i s/a/b/ Makefile'".to_owned(),
        "perl -e 'open(F, \">\", \"Makefile\")'".to_owned(),
        "for f in a.py Makefile; do sed -i s/a/b/ $f; done".to_owned(),
    ] {
        for comment in ["# GUARD_EDIT_OK: a reason here", "# GUARD_EDIT_OK"] {
            let got = run(&format!("{cmd} {comment}"), &d);
            let said = refused(&got, "a shell write of the root Makefile");
            assert!(said, "{cmd} {comment}: {got:?}");
        }
    }
    // a comment that is no escape does not hide the write
    let noted = run("cp /tmp/x Makefile # a note", &d);
    assert!(refused(&noted, "a GUARD FILE written"), "{noted:?}");
    for cmd in [
        "sed -i s/a/b/ sub/Makefile",
        "sed -i s/a/b/ docs/settings/work-budget.json",
        "sed -i s/a/b/ scripts/x-hooks.sh",
        "grep -n x Makefile",
        "chmod 644 Makefile",
        "cp Makefile /tmp/522-copy/Makefile",
        "sed -i s/a/b/ $F/Makefile",
        "python3 a.py",
        "bash -c 'ls Makefile'",
        "python3 -c \"t = open('Makefile').read(); open('out.txt', 'w').write(t)\"",
        "perl -e 'print 1' Makefile",
    ] {
        let got = run(&format!("{cmd} # GUARD_EDIT_OK: a reason here"), &d);
        assert!(got.is_empty(), "{cmd}: {got:?}");
    }
}

#[test]
fn the_makefile_is_the_trees_the_command_runs_in() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.entry_point_rewritten.
    let d = world("makefile");
    std::fs::create_dir_all(d.join("sub")).unwrap();
    let tree = world("makefile-tree");
    std::fs::write(tree.join("Makefile"), "from the tree").unwrap();
    assert_eq!(
        makefile_for(&d.join("sub").to_string_lossy(), &tree),
        MAKEFILE
    );
    assert_eq!(makefile_for("", &tree), "from the tree");
    assert_eq!(makefile_for("/", &tree), "from the tree");
}

// The token is a guard file's permit too, so a comment written for an edit passes no run beside it: each rule is passed by its own name.
#[test]
fn an_edit_s_comment_passes_no_run_beside_it() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.fault_escaped.
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.cargo_refused.
    for (cmd, rule) in [
        (
            "(timeout 175 cargo check --workspace 2>&1 | tail -5)",
            "bare-cargo",
        ),
        ("rustfmt a.rs", "bare-rustfmt"),
        ("tool/l7r-gate x", "bare-binary"),
        ("make -f /tmp/x y", "foreign-makefile"),
        ("python3 -m l7r.diagram.tools.x", "engine-entry-point"),
        ("REF_OK=1 make maps", "inline-override"),
        ("make x Q=1 Q=2", "make-dup-var"),
    ] {
        let told = |why: &str| v(&format!("{cmd} # GUARD_EDIT_OK{why}"));
        // the plain words of the rules, met in an edit's reason, name none
        for why in [
            ": T36 the cargo, rustfmt, binary, Makefile and override text",
            "",
            &format!(": {rule}"),
            &format!(": {rule} now"),
        ] {
            assert!(told(why).starts_with(rule), "{cmd} {why}: {}", told(why));
        }
        assert_eq!(
            told(&format!(": {rule} it is a scratch crate")),
            "guard-edit-ok"
        );
        // a comment that names it stands beside an edit's own
        let two = format!("sed -i s/a/b/ x # GUARD_EDIT_OK: an edit's reason\n{cmd} # GUARD_EDIT_OK: {rule} it is a scratch crate");
        assert_eq!(v(&two), "guard-edit-ok", "{two}");
    }
    // the two builds of 2026-12-24: the comment on the edit above the build, or on its heredoc's line
    for cmd in [
        "cat > /tmp/a.py <<'E'\nx\nE\npython3 /tmp/a.py # GUARD_EDIT_OK: 498 T24 the queue's readers\n(timeout 175 cargo check --workspace 2>&1 | tail -5)",
        "python3 - <<'E' # GUARD_EDIT_OK: 519 T36 the imports the rewrite left\nx = 1\nE\ncd rust; (timeout 165 cargo check --workspace --offline > /tmp/a 2>&1)",
    ] {
        assert_eq!(v(cmd), "bare-cargo", "{cmd}");
    }
    // one rule named leaves the other
    assert_eq!(
        v("cargo test; rustfmt a.rs # GUARD_EDIT_OK: bare-cargo it is a scratch crate"),
        "bare-rustfmt"
    );
    // a comment runs nothing, with the token or without
    assert_eq!(
        v("ls # GUARD_EDIT_OK: the pattern (cargo test) reads"),
        "guard-edit-ok"
    );
    assert_eq!(v("ls # then; cargo test"), "ok");
    let d = world("named");
    assert!(refused(
        &run("cargo test", &d),
        "# GUARD_EDIT_OK: bare-cargo <reason, 2+ words>"
    ));
    assert!(run(
        "cargo test # GUARD_EDIT_OK: bare-cargo it is a scratch crate",
        &d
    )
    .is_empty());
}

#[test]
fn an_escape_is_recorded_with_its_reason() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.fault_escaped.
    let d = world("recorded");
    // its own guard log: the crate's shared one can be emptied under it by a child run of this test binary
    let log = l7r_base::tempdir::TempDir::new("escape-log");
    l7r_base::env::set("GUARD_LOG_DIR", &*log);
    let why = "it fired on correct work";
    assert!(run(
        &format!("sed -i s/a/b/ scripts/x-hooks.sh # GUARD_EDIT_OK: {why}"),
        &d
    )
    .is_empty());
    let texts: Vec<String> = std::fs::read_dir(&*log)
        .unwrap()
        .flatten()
        .map(|f| std::fs::read_to_string(f.path()).unwrap())
        .collect();
    assert_eq!(texts.len(), 1);
    assert!(texts[0].contains(why) && texts[0].contains("guard-edit-ok"));
}

#[test]
fn text_being_stored_names_a_guard_without_writing_one() {
    assert_eq!(
        v("cat >> /tmp/p.py <<'EOF'\n(root / 'scripts' / 'x-hooks.sh').write_text('y')\nEOF"),
        "ok"
    );
    assert_eq!(v("tee /tmp/p.py <<'EOF'\nopen('Makefile', 'w')\nEOF"), "ok");
    assert_eq!(
        v("cat > /tmp/p <<\"EOF\"\nopen('Makefile', 'w')\nEOF"),
        "ok"
    );
    assert_eq!(v("cat > /tmp/p <<\\EOF\nopen('Makefile', 'w')\nEOF"), "ok");
    assert_eq!(
        v("cat > /tmp/p <<EOF\nopen('Makefile', 'w')\nEOF"),
        "guard-write"
    );
    assert_eq!(
        v("python3 - <<'EOF'\n(root / 'x-hooks.sh').write_text('y')\nEOF"),
        "guard-write"
    );
    assert_eq!(v("cat >> Makefile <<'EOF'\nx\nEOF"), "guard-write");
    assert_eq!(
        v("cat <<'EOF' | python3\nopen('Makefile', 'w')\nEOF"),
        "guard-write"
    );
    assert_eq!(
        v("cat > /tmp/x.py <<'EOF'\nopen('Makefile', 'w')\nEOF\npython3 /tmp/x.py"),
        "guard-write"
    );
    assert_eq!(v("cat <<'EOF'\nopen('Makefile', 'w')\nEOF"), "ok");
    assert_eq!(
        v("S=/tmp/a; cat >> $S/p.py <<'EOF'\n('x-hooks.sh').write_text('y')\nEOF"),
        "ok"
    );
    assert_eq!(
        v("cat > /tmp/x.py <<'EOF' && python3 /tmp/x.py\nopen('Makefile', 'w')\nEOF"),
        "guard-write"
    );
    assert_eq!(
        v("cat > /tmp/g_1.py <<'EOF'\nopen('Makefile', 'w')\nEOF\npython3 /tmp/g_*.py"),
        "guard-write"
    );
}

#[test]
fn the_storing_target_is_a_plain_word_and_the_terminator_is_as_bash_reads_it() {
    let body = "open('Makefile', 'w')";
    assert_eq!(
        v(&format!("cat > >(bash) <<'EOF'\n{body}\nEOF")),
        "guard-write"
    );
    assert_eq!(
        v(&format!("tee >(bash) >/dev/null <<'EOF'\n{body}\nEOF")),
        "guard-write"
    );
    assert_eq!(
        v(&format!("cat > $(mktemp) <<'EOF'\n{body}\nEOF")),
        "guard-write"
    );
    assert_eq!(
        v(&format!("S=$(pwn); cat > $S/x <<'EOF'\n{body}\nEOF")),
        "guard-write"
    );
    assert_eq!(v(&format!("tee -a /tmp/a $S/b <<'EOF'\n{body}\nEOF")), "ok");
    assert_eq!(
        v(&format!("PATH=/x; cat > /tmp/f <<'EOF'\n{body}\nEOF")),
        "guard-write"
    );
    assert_eq!(
        v(&format!("LD_PRELOAD=/x; cat > /tmp/f <<'EOF'\n{body}\nEOF")),
        "guard-write"
    );
    assert_eq!(
        v(&format!(
            "work_dir=/x; S=/y; cat > $S/f <<'EOF'\n{body}\nEOF"
        )),
        "ok"
    );
    assert_eq!(v(&format!("cat <<'EOF' > ${{S}}/x\n{body}\nEOF\n")), "ok");
    assert_eq!(v(&format!("cat > /tmp/x <<-'EOF'\n{body}\n\tEOF")), "ok");
    assert_eq!(
        v(&format!("cat > /tmp/x <<'EOF'\n{body}\n\tEOF")),
        "guard-write"
    );
    assert_eq!(
        v(&format!("cat > /tmp/x <<'EOF'\na\nEOF\n{body}\nEOF")),
        "guard-write"
    );
    assert_eq!(
        v(&format!("cat > /tmp/x <<-'EOF'\na\n\tEOF\n{body}\nEOF")),
        "guard-write"
    );
}

// A guard file read, named in stored text, or a file that is not a guard written, is left alone. `review-gate.sh` and its suite are
// among the last: neither is on the guard list (`guard_file_hooks::held`).
#[test]
fn a_guard_file_read_or_mentioned_and_a_non_guard_written_are_left_alone() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for cmd in [
        "cp Makefile /tmp/x",
        "cp scripts/hooks/a-hooks.sh /tmp/x",
        "grep -n x Makefile > /tmp/out",
        "sed -n 1,5p Makefile",
        "cat .claude/settings.json | head",
        "diff docs/settings/switches.json /tmp/x > /tmp/d",
        "cat > /tmp/notes <<'EOF'\nMakefile docs/settings/switches.json\nEOF",
        "sed -i s/a/b/ tests/hooks/test-a-hooks.sh",
        "python3 - <<'EOF'\nprint(open('Makefile').read())\nEOF",
        "cd docs/settings && cat switches.json > /tmp/x",
        "chmod +x scripts/hooks/a-hooks.sh",
        "echo 'sed -i s/a/b/ Makefile'",
        "make guard-edit FILE=Makefile WHY=\"a reason here\"",
        "python3 - <<'EOF'\np='rust/guard/src/guards/make_only_hooks/tests.rs'; s=open(p).read()\nopen(p,'w').write(s)\nEOF",
        "python3 -c \"open('rust/guard/src/shared/tests/tree.rs','w').write('x')\"",
        "python3 -c \"open('rust/guard/src/guards/tests.rs','w').write('x')\"",
        "cd /x && python3 - <<'EOF'\np='scripts/gates/review-gate.sh'; s=open(p).read()\nopen(p,'w').write(s)\nEOF",
        "cd /x && python3 - <<'EOF'\np='tests/hooks/test-review-gate.sh'; s=open(p).read()\nopen(p,'w').write(s)\nEOF",
        "cat > scripts/gates/review-gate.sh <<'EOF'\nx\nEOF",
        "cd .claude && cat > settings.local.json <<'EOF'\nx\nEOF",
        "cd tests/hooks && cat > test-a-hooks.sh <<'EOF'\nx\nEOF",
        // the dispatcher's suite is no dispatcher, nor is a hooks suite's scratch directory the launcher
        "python3 - <<'EOF'\np='tests/hooks/test-l7r-guard.sh'; s=open(p).read()\nopen(p,'w').write(s)\nEOF",
        "sed -i s/a/b/ tests/hooks/test-l7r-guard.sh",
        "echo x > /tmp/l7r-hooks-suite-pair-hooks.sh-1/x",
    ] {
        assert_eq!(v(cmd), "ok", "{cmd}");
    }
}

#[test]
fn the_guards_own_sources_are_guard_writes_from_the_shell_but_their_tests_are_not() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    // the walk judges by `guard_file_hooks::held`
    for cmd in [
        "sed -i s/a/b/ rust/guard/src/guards/make_only_hooks.rs",
        "cat > scripts/hooks/l7r-guard.sh <<'EOF'\nx\nEOF",
        "cat > scripts/hooks/l7r-hook <<'EOF'\nx\nEOF",
        "cat > scripts/hooks/l7r-kept.sh <<'EOF'\nx\nEOF",
        "python3 - <<'EOF'\np='scripts/hooks/l7r-hook'; s=open(p).read()\nopen(p,'w').write(s)\nEOF",
        "cd rust/guard && cat >> Cargo.toml <<'EOF'\nx\nEOF",
        "cd rust/guard/src/shared && tee tree.rs",
        "cd rust/guard/shared/src && tee tree.rs",
        "sed -i s/a/b/ rust/guard/shared/base/src/env.rs",
        "cd rust/guard/shared && cat >> Cargo.toml <<'EOF'\nx\nEOF",
        // a piece of the split shared crate
        "cd rust/guard/shared/queue/src && tee handout.rs",
        "cd rust/guard/shared/queue && cat >> Cargo.toml <<'EOF'\nx\nEOF",
        "sed -i s/a/b/ rust/guard/shared/hooks/src/guards/house_style_words.tsv",
        // a family of the split guard crate
        "cd rust/guard/session/src/guards && tee wake_calls_hooks.rs",
        "cd rust/guard/tree_rules && cat >> Cargo.toml <<'EOF'\nx\nEOF",
        "sed -i s/a/b/ rust/guard/run_state/src/guards/pair_hooks.rs",
        // four more families
        "cd rust/guard/command_rules/src/guards && tee no_poll_hooks.rs",
        "cd rust/guard/upkeep && cat >> Cargo.toml <<'EOF'\nx\nEOF",
        "cd rust/guard/builders/src/guards && tee pool_idle_hooks.rs",
        "cd rust/guard/questions && cat >> Cargo.toml <<'EOF'\nx\nEOF",
    ] {
        assert_eq!(v(cmd), "guard-write", "{cmd}");
    }
    for cmd in [
        "cat >> rust/guard/src/guards/make_only_hooks/tests.rs <<'EOF'\nx\nEOF",
        "cd rust/guard/src/shared/tests && tee tree.rs",
        "cd rust/guard/shared/lane/src/context && tee tests.rs",
        "cd rust/guard/questions/src/guards/wake_calls_hooks && tee tests.rs",
        "grep -n held rust/guard/src/guards/guard_file_hooks.rs",
    ] {
        assert_eq!(v(cmd), "ok", "{cmd}");
    }
}

// A Python program run from a script file is read as one run from stdin is - the command's own heredoc that writes its path, else the
// file as it stands at the call - so a script that writes a guard file is a guard write, and one that only reads a guard file, or whose
// path is computed or absent, is left alone.
#[test]
fn a_script_file_that_writes_a_guard_file_is_a_guard_write() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let d = l7r_base::tempdir::TempDir::new("make-only-t02");
    let s = d.display().to_string();
    let edit = "p='scripts/hooks/l7r-hook'; s=open(p).read()\nopen(p,'w').write(s)";
    std::fs::write(d.join("edit.py"), edit).unwrap();
    std::fs::write(
        d.join("read.py"),
        "print(open('scripts/hooks/l7r-hook').read())",
    )
    .unwrap();
    let join = "import pathlib\nroot = pathlib.Path('.')\nhook = (root / 'scripts' / 'house-style-hooks.sh').read_text()\nif \"gm-request.md\" in hook: pass\nopen('/tmp/t45-o', 'w').write(hook)";
    std::fs::write(d.join("join.py"), join).unwrap();
    let argv = "import subprocess\nold = ['scripts/hooks/l7r-guard.sh', '--only', 'x']\nsubprocess.run(old, input='{}')";
    for cmd in [
        format!("python3 {s}/edit.py"),
        format!("cat > {s}/fresh.py <<'EOF'\n{edit}\nEOF\npython3 {s}/fresh.py"),
    ] {
        assert_eq!(v(&cmd), "guard-write", "{cmd}");
    }
    for cmd in [
        format!("python3 {s}/read.py"),
        format!("cat > {s}/fresh2.py <<'EOF'\nprint(open('Makefile').read())\nEOF\npython3 {s}/fresh2.py"),
        "python3 $S/walk.py".to_owned(),
        format!("python3 {s}/absent.py"),
        // a guard file read through a join, and an argument list run, from a script file
        format!("python3 {s}/join.py"),
        format!("cat > {s}/join2.py <<'EOF'\n{join}\nEOF\npython3 {s}/join2.py"),
        format!("cat > {s}/argv.py <<'EOF'\n{argv}\nEOF\npython3 {s}/argv.py"),
    ] {
        assert_eq!(v(&cmd), "ok", "{cmd}");
    }
}

// What the interpreter readers must leave alone: a tee or a copy outside the guard files, a Python program that reads a guard file
// (where the shell stands in a guard directory too), one that reads a guard file and writes elsewhere, a shell or Perl body that only
// reads, a loop writing scratch.
#[test]
fn reads_and_writes_elsewhere_through_an_interpreter_are_left_alone() {
    for cmd in [
        "echo x | tee /tmp/t33/out.txt",
        "cp rust/guard/src/guards/make_only_hooks.rs /tmp/x",
        "cd rust/guard/src/guards && python3 -c \"print(open('make_only_hooks.rs').read()[:5])\"",
        "cd rust/guard/src/guards && python3 - <<'EOF'\nprint(open('make_only_hooks.rs').read())\nEOF",
        "python3 - <<'EOF'\nimport json\nd = json.load(open('.claude/settings.json'))\nprint(d)\nEOF",
        "python3 - <<'EOF'\ns = open('rust/guard/src/guards/make_only_hooks.rs').read()\nopen('/tmp/x', 'w').write(s)\nEOF",
        "python3 - <<'EOF'\nfrom pathlib import Path\nt = Path('Makefile').read_text()\nPath('/tmp/targets').write_text(t)\nEOF",
        "bash -c 'grep -n x Makefile'",
        "bash <<'EOF'\ncat Makefile > /tmp/x\nEOF",
        "for f in a b; do echo $f > /tmp/$f; done",
        "for f in Makefile docs/settings/switches.json; do wc -l $f; done",
        "perl -ne 'print' Makefile",
        "sh -c 'echo hi'",
        // a hook run by subprocess, and a hook payload that names a file
        "python3 - <<'EOF'\nimport subprocess\nsubprocess.run(['scripts/hooks/a-hooks.sh', 'pretool'], input='{}', text=True)\nEOF",
        "cd /tmp && python3 -c \"import json; print(json.dumps({'file_path': '/x/scripts/hooks/gate-hooks.sh'}))\"",
    ] {
        assert_eq!(v(cmd), "ok", "{cmd}");
    }
}

// A bare `rustfmt` formats outside make. Its refusal, and a bare cargo's, name `make format FILE=` / `CRATE=`, never a bare
// `make format`, which rewrites every crate.
#[test]
fn a_bare_rustfmt_is_refused_naming_the_scoped_format() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.cargo_refused.
    for cmd in [
        "rustfmt rust/guard/src/guards/x.rs",
        "rustfmt --check rust/guard/src/lib.rs",
        "~/.cargo/bin/rustfmt --edition 2021 a.rs",
        "cd rust && rustfmt guard/src/lib.rs",
        "git diff --name-only | xargs rustfmt",
        "find rust -name '*.rs' -exec rustfmt {} +",
    ] {
        assert_eq!(v(cmd), "bare-rustfmt", "{cmd}");
    }
    for cmd in [
        "grep -rn rustfmt Makefile",
        "which rustfmt",
        "rustup component add rustfmt",
        "echo 'rustfmt a.rs'",
        "make format FILE=rust/guard/src/lib.rs",
        "rustfmt --version",
        "cat <<'EOF' > /tmp/n\nrustfmt a.rs\nEOF",
    ] {
        assert_eq!(v(cmd), "ok", "{cmd}");
    }
    let d = std::env::temp_dir();
    for (cmd, rule) in [
        ("rustfmt a.rs", "bare-rustfmt"),
        ("cargo fmt", "bare-cargo"),
    ] {
        let got = run(cmd, &d);
        let named =
            refused(&got, "make format FILE=<path>") && refused(&got, "make format CRATE=<dir>");
        assert!(named, "{rule}: {got:?}");
        assert!(!refused(&got, "make format (rustfmt)"), "{rule}: {got:?}");
    }
}

// A quote that nothing closes, forty escapes after it, behind an engine entry point: a backtracking pattern in place of the scan would
// try 2^40 readings and never answer. Judged in a child under a deadline.
#[test]
fn an_unclosed_quote_after_an_entry_point_is_judged_in_time() {
    const CHILD: &str = "L7R_MAKE_ONLY_QUOTE_IN_TIME";
    let cmd = format!(
        "python3 -m l7r.diagram.tools.x; echo it's {}",
        "\\n".repeat(40)
    );
    if std::env::var_os(CHILD).is_some() {
        let d = world("in-time");
        println!("T113 answered {:?}", run(&cmd, &d));
        return;
    }
    let (passed, said) = l7r_base::testkit::passes_in_time(
        "guards::make_only_hooks::tests::an_unclosed_quote_after_an_entry_point_is_judged_in_time",
        CHILD,
        30,
    );
    assert!(passed, "the guard did not answer in 30 s: {said}");
    let refused = said.contains("no make target wraps `l7r.diagram.tools.x`");
    assert!(refused, "{said}");
}

// The scan finds the strings the pattern built here finds, on every text of up to 3 pieces and a spread of longer ones: a double and a
// single quote, a backslash, a letter, `-c `, `-c` and a tab, a dash, a `c`, a space, a newline and a character of two bytes.
#[test]
fn the_mask_finds_the_quoted_strings_the_pattern_found() {
    let pattern =
        l7r_base::regex::build(r#"(?s)(?<!-c )(?<!-c\t)(["'])(?:\\.|(?!\1).)*\1"#).unwrap();
    let pieces = [
        "\"", "'", "\\", "a", "-c ", "-c\t", "-", "c", " ", "\n", "é",
    ];
    for text in l7r_base::testkit::texts_by(&pieces, 3) {
        let found: Vec<(usize, usize)> = pattern
            .find_iter(&text)
            .map_while(Result::ok)
            .map(|m| (m.start(), m.end() - 1))
            .collect();
        assert_eq!(super::mask_quotes(&text), found, "{text:?}");
    }
}

// A guard file's name written in scratch is no guard write: a literal `/tmp` place, a `$(mktemp -d)` one, a copy of
// `docs/settings/work-budget.json` into a `$(mktemp -d ...)` preview, a scratch copy of a guard source, quoted or not, and a Python
// program's write standing in scratch. The same write is still judged by its name in a project tree, under a prefix nothing places
// (`$CLAUDE_PROJECT_DIR`, read as unassigned), and beside a write the walk cannot place or cannot see (a `find -exec`'s).
#[test]
fn a_guard_files_name_written_in_scratch_is_no_guard_write() {
    // Asserts GUARD_EDIT_STATES_REASON.scratch_free.
    for cmd in [
        "printf x > /tmp/q/Makefile",
        "T=$(mktemp -d); git init -q $T; printf 'all:\\n' > $T/Makefile",
        "S=$(mktemp -d /tmp/t226/preview.XXXX); mkdir -p $S/dev; cp docs/settings/work-budget.json $S/docs/settings/work-budget.json",
        "cd /tmp/q && sed -i s/a/b/ Makefile",
        "cp /tmp/x /tmp/t42/src/rust/guard/src/guards/a.rs",
        "printf 'all:\\n' > /tmp/q/Makefile",
        "sed -i 's/a/b/' /tmp/q/Makefile",
        "echo \"x\" > /tmp/q/Makefile 2>&1",
        "if true; then printf 'x' > /tmp/q/Makefile 2>/dev/null; fi",
        "echo x &>/tmp/q/Makefile",
        "cd /tmp/q && sed -i '491s|a = 0;|b|' rust/guard/src/guards/a_hooks.rs && sed -n 489,493p rust/guard/src/guards/a_hooks.rs",
        "cd /tmp/q && python3 -c \"import json;d=json.load(open('docs/settings/switches.json'));json.dump(d,open('docs/settings/switches.json','w'))\"",
    ] {
        let got = v(cmd);
        assert_eq!(got, "ok", "{cmd}");
    }
    for cmd in [
        "printf x > /diagram/.clones/s/Makefile",
        "echo x > $CLAUDE_PROJECT_DIR/Makefile",
        "F=$(ls); sed -i s/a/b/ $F/Makefile",
        "printf x > /tmp/q/Makefile; F=$(ls); sed -i s/a/b/ $F/Makefile",
        "cp Makefile /tmp/q/Makefile; ls | xargs sed -i s/a/b/ Makefile",
        "cp Makefile /tmp/q/Makefile; ls | xargs sed -i 's/a/b/' Makefile",
        "sed -i 's/a/b/' /tmp/q/Makefile; F=$(ls); sed -i 's/a/b/' $F/Makefile",
        "sed -i s/a/b/ /tmp/q/Makefile; cd $X && sed -i s/a/b/ Makefile",
        "cd /tmp/q && python3 -c \"open('Makefile','w')\"; ls | xargs python3 -c \"open('Makefile','w')\"",
        "python3 -c \"open('Makefile','w').write('x')\"",
        "cd /tmp/q && python3 -c \"import os; os.chdir('/diagram/.clones/s'); open('Makefile','w')\"",
        "cd /tmp/q && python3 - <<'EOF'\nimport os; os.chdir('/diagram/.clones/s'); open('Makefile','w')\nEOF",
        "cd /tmp/q && CDPATH=/diagram/.clones cd s && printf x > Makefile",
        "cd /tmp/q && CDPATH=/diagram/.clones cd s && cp /tmp/x Makefile",
        "cd /tmp/q && CDPATH=/diagram/.clones cd s && python3 -c \"open('Makefile','w')\"",
    ] {
        let got = v(cmd);
        assert_eq!(got, "guard-write", "{cmd}");
    }
}

// A write into a scratch git worktree of a project repository is a guard write, since its commits reach that repository: the worktree
// on disk, its `.git` pointer read, and one the command itself makes, which no pointer shows yet, so a command naming a `worktree add`
// is judged by the file's name alone. Scratch beside it stays scratch.
#[test]
fn a_write_into_a_project_repositorys_worktree_in_scratch_is_a_guard_write() {
    // Asserts GUARD_EDIT_STATES_REASON.scratch_free.
    let d = world("worktree");
    let place = l7r_base::tempdir::TempDir::new("guard-makeonly-worktree-place");
    let s = place.canonicalize().unwrap();
    l7r_base::env::set("TMPDIR", std::env::temp_dir());
    std::fs::create_dir_all(d.join(".git/worktrees/w")).unwrap();
    std::fs::write(d.join(".git/worktrees/w/commondir"), "../..").unwrap();
    std::fs::create_dir_all(s.join("wt")).unwrap();
    std::fs::write(
        s.join("wt/.git"),
        format!("gitdir: {}/.git/worktrees/w\n", d.display()),
    )
    .unwrap();
    let w = s.join("wt").display().to_string();
    for cmd in [
        format!("printf x > {w}/Makefile"),
        format!("cp /tmp/x {w}/rust/guard/src/guards/a.rs"),
        format!("cd {w} && sed -i s/a/b/ Makefile"),
        format!("cd {w} && python3 -c \"open('Makefile','w')\""),
        "git -C /diagram/.clones/s worktree add --detach /tmp/q HEAD && printf x > /tmp/q/Makefile"
            .to_owned(),
    ] {
        let got = v(&cmd);
        assert_eq!(got, "guard-write", "{cmd}");
    }
    let beside = v(&format!("printf x > {}/Makefile", s.display()));
    assert_eq!(beside, "ok");
}

// A walked write named like a guard file that is none (a `GUARD_NAMES` suffix, not `named`) clears only the text pattern's hit on its
// own statement, never one beside it that the walk cannot see or place. Were the whole command cleared,
// `echo x > /tmp/q/rolls.py; find . -name Makefile -exec sed -i s/a/b/ Makefile \;` would pass.
#[test]
fn a_name_like_a_guard_files_clears_only_its_own_write() {
    let missed: Vec<(&str, &str)> = [
        "cp a /tmp/q/settings.json; ls | xargs sed -i s/a/b/ .claude/settings.json",
        "cp a web/settings.json; ls | xargs sed -i s/a/b/ .claude/settings.json",
        "printf x > web/settings.json; F=$(ls); sed -i s/a/b/ $F/.claude/settings.json",
        "echo x > /tmp/q/rolls.py; find . -name Makefile -exec sed -i s/a/b/ Makefile \\;",
        "cd /tmp/q && CDPATH=/diagram/.clones cd s && cp a web/settings.json; ls | xargs sed -i s/a/b/ .claude/settings.json",
    ]
    .map(|cmd| (cmd, "guard-write"))
    .into_iter()
    .chain(
        [
        "printf x > web/settings.json",
        "sed -i s/a/b/ web/settings.json",
        "echo x | tee web/settings.json",
        "cp a /tmp/q/settings.json; sed -i s/a/b/ web/settings.json",
        "echo x > /tmp/q/rolls.py && sed -i s/a/b/ /tmp/q/settings.json",
        ]
        .map(|cmd| (cmd, "ok")),
    )
    .filter(|(cmd, want)| v(cmd) != *want)
    .collect();
    assert_eq!(missed, Vec::<(&str, &str)>::new());
}

// A scratch write of a guard file's name is no guard write however long its statement: the hit pairs with the segment whole, so its last
// word, the path, is not lost to the walk's 120-character cut, which a long `TMPDIR` alone can reach. A long statement into a project
// tree stays a guard write.
#[test]
fn a_scratch_write_past_the_segments_cut_is_no_guard_write() {
    let deep = format!("/tmp/{}", "d".repeat(130));
    for cmd in [
        format!("printf x > {deep}/Makefile"),
        format!("sed -i s/a/b/ {deep}/Makefile"),
        format!("cp /tmp/x {deep}/rust/guard/src/guards/a.rs"),
    ] {
        assert!(cmd.chars().count() > 120);
        let got = v(&cmd);
        assert_eq!(got, "ok", "{cmd}");
    }
    let tree = v(&format!(
        "printf x > /diagram/.clones/s/{}/../Makefile",
        "d".repeat(130)
    ));
    assert_eq!(tree, "guard-write");
}

// `cargo` by its path, behind a `\` or behind `command`, `exec`, `sudo` or `builtin` is a bare cargo run.
#[test]
fn cargo_is_read_however_it_is_spelled() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.cargo_refused.
    for cmd in [
        "/usr/bin/cargo test",
        "$HOME/.cargo/bin/cargo build",
        "\\cargo test",
        "command cargo test",
        "exec cargo build",
        "sudo -E cargo test",
        "builtin cargo test",
        "bash -c 'cargo check -q'",
    ] {
        assert_eq!(v(cmd), "bare-cargo", "{cmd}");
    }
    assert_eq!(v("/tmp/mycargo test"), "ok");
}

// The Python patterns read a program's code, not its string literals: a program that writes a plan and whose replacement text quotes
// `open('Makefile','w')` inside a double-quoted string names a guard file without writing one. The same calls as code, a literal that is
// the path of the write, and a mention beside a real write stay refused.
#[test]
fn a_python_write_quoted_in_a_programs_string_is_no_guard_write() {
    let plan = "p='specs/451-time-retro-and-efficiency/plan.md'\ns=open(p).read()";
    let mut got = Vec::new();
    for body in [
        "s=s.replace('x', \"a probe, open('Makefile','w') inside\")",
        "s=s.replace('x', \"Path('Makefile').write_text('y') as text\")",
        "s=s.replace('x', \"m = 'Makefile'; open(m, 'w')\")",
        "s=s.replace('x', '''a probe, open(\"Makefile\",\"w\")''')",
        "s=s.replace('x', \"\"\"\nm = 'docs/settings/switches.json'\nm.write_text('y')\n\"\"\")",
        "s=s.replace('x', \"a \\\" open('Makefile','w')\")",
        "s=s.replace('x', 'y')  # not open('Makefile','w')",
    ] {
        let cmd = format!("python3 - <<'EOF'\n{plan}\n{body}\nopen(p,'w').write(s)\nEOF");
        got.push((v(&cmd), "ok", cmd));
    }
    for body in [
        "open('Makefile','w').write('x')",
        "open( \"Makefile\" , mode='w')",
        "from pathlib import Path\nPath('Makefile').write_text('x')",
        "m = 'Makefile'\nopen(m, 'w')",
        "m = 'docs/settings/switches.json'\nm.write_text('y')",
        "s=s.replace('x', \"open('Makefile','w')\")\nopen('Makefile','w').write(s)",
        // a string the line ends before it closes is read to the line's end, as Python reads it, and one the program never closes to its end
        "s='unclosed\nopen('Makefile','w')",
        "open('Makefile','w')\ns='''never closed",
    ] {
        let cmd = format!("python3 - <<'EOF'\n{plan}\n{body}\nEOF");
        got.push((v(&cmd), "guard-write", cmd));
    }
    let wrong: Vec<_> = got.iter().filter(|(v, want, _)| v != want).collect();
    assert_eq!(wrong, Vec::<&(String, &str, String)>::new());
}

// A heredoc, its delimiters and its body, is blanked at its own length; the command around it stands.
#[test]
fn the_mask_blanks_a_heredoc_at_its_length() {
    let doc = "<<'EOF'\npython3 -m x\nEOF";
    let masked = super::masked(&format!("cat {doc}\nls"));
    assert_eq!(masked, format!("cat {}\nls", " ".repeat(doc.len())));
}

// Every pattern here on the command position is built as one engine: a boundary or a lookaround in it makes it over a hundred, at every
// hook call that reaches it. What such a boundary said is still read: a longer word is another word, and the doubled variable is found
// after `$(MAKE)` as after make.
#[test]
fn the_patterns_on_a_command_position_are_whole_and_still_end_at_a_word() {
    for pattern in [
        &super::FOREIGN,
        &super::ENTRY_MODULE,
        &super::CARGO,
        &super::RUSTFMT,
        &super::BINARY,
        &super::MAKE_ARGS,
        &super::AT_MAKE,
        &super::AT_OVERRIDE,
    ] {
        let text = pattern.as_str();
        assert!(l7r_base::regex::whole(text), "{text}");
    }
    for (cmd, want) in [
        ("cargo tests", "ok"),
        ("cargo test;ls", "bare-cargo"),
        ("rustfmt.sh a.rs", "ok"),
        ("ls a.rs | xargs -r rustfmt", "bare-rustfmt"),
        ("myxargs rustfmt", "ok"),
        ("tool/l7r-guard.sh x", "ok"),
        ("tool/l7r-guard", "bare-binary"),
        ("b=x/l7r-guard c=y/l7r-gate; $c", "bare-binary"),
        ("b=x/l7r-guard; $bc", "ok"),
        ("make;make a Q=1 Q=2", "make-dup-var:Q"),
        ("make a Q=1;make b Q=2", "ok"),
        ("makes a Q=1 Q=2", "ok"),
        ("make a; $(MAKE)b Q=1 Q=2", "make-dup-var:Q"),
        ("maker REF_OK=1", "ok"),
    ] {
        assert_eq!(v(cmd), want, "{cmd}");
    }
}
