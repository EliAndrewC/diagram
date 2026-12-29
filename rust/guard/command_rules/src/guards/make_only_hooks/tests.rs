// The guard's verdicts, its rewrites and its refusals.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::wrapped::{lay, recipes, split_segment, target_name, words, wrapped_modules, Token};
use super::writes::classify;
use super::{classify_at, decide, judge, makefile_for, re, wrapped, Ctx};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

mod guard_writes;
mod own_build;

const MAKEFILE: &str = "pack-audit: ## x\n\t@$(RUN).tools.pack_audit $(ARGS)\n# note\nci-status:\n\t$(RUN).ci status $(if $(ROUTE),--route,)\nengine-key:\n\t$(RUN).ci engine-key $(or $(REF),HEAD)\nswitches:\n\t@$(UNBUILT) $(SWITCH) show\nmulti:\n\t$(RUN).x a\n\t$(RUN).x b\nnot-run:\n\t@echo hi\nexp: export X=1\n\tignored\nVAR = 1\n\tstray\nci-status:\n\t\n";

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
        ("make quick -f /tmp/x", "foreign-makefile"),
        ("make --eval='x: ; ls' x", "foreign-makefile"),
        (
            "make --eval='x: ; ls' x # GUARD_EDIT_OK: foreign-makefile one variable of the Makefile read",
            "guard-edit-ok",
        ),
        ("make -C /tmp/x y", "ok"),
        ("bash tests/hooks/test-scratch-sweep-hooks.sh", "ok"),
        ("make apply-edits FROM=$(readlink -f a)", "ok"),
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
        v("~/.cache/x/release/karo-guard --only y PreToolUse"),
        "bare-binary"
    );
    // the tools' own build profile
    assert_eq!(v("~/.cache/x/tool/karo-gate --version"), "bare-binary");
    assert_eq!(v("target/release/hamlet pool/x.spec.json"), "bare-binary");
    // the checks' and the browser's own programs
    assert_eq!(v("~/.cache/x/tool/karo-rust test --crate y"), "bare-binary");
    assert_eq!(v("~/.cache/x/tool/l7r-browser serve"), "bare-binary");
    assert_eq!(v("scripts/gates/karo-gate.sh browser crop x"), "ok");
    assert_eq!(v("ls rust/browser/src/l7r-browser-notes"), "ok");
    // the embedder's program
    assert_eq!(
        v("~/.cache/x/tool/l7r-embed serve --cache c"),
        "bare-binary"
    );
    assert_eq!(v("l7r-embed serve"), "bare-binary");
    assert_eq!(v("scripts/gates/karo-gate.sh embed serve --cache c"), "ok");
    assert_eq!(v("ls rust/embed/src/l7r-embed.md"), "ok");
    // the building-map engine's program, which `karo-gate.sh building-maps` builds and runs
    assert_eq!(
        v("~/.cache/x/tool/l7r-building-maps building-programs --check"),
        "bare-binary"
    );
    assert_eq!(v("l7r-building-maps --version"), "bare-binary");
    assert_eq!(
        v("scripts/gates/karo-gate.sh building-maps building-programs"),
        "ok"
    );
    assert_eq!(v("ls rust/building_maps/src/l7r-building-maps.md"), "ok");
    // a project's own programs, which `karo-gate.sh project` builds and runs: by hand one could record a review's verdict
    assert_eq!(
        v("~/.cache/x/tool/karo-shop-stock reviews prereq verdict --unit u"),
        "bare-binary"
    );
    assert_eq!(v("karo-shop-stock count"), "bare-binary");
    assert_eq!(v("cat rust/shop/stock/src/lib.rs"), "ok");
    // a folder of that form is no program
    assert_eq!(v("~/.cache/karo-shop-stock/run.sh a"), "ok");
    assert_eq!(v("ls /tmp/karo-shop-stock"), "ok");
    assert_eq!(v("hamlet x"), "bare-binary");
    // a path through a command substitution runs the binary all the same
    assert_eq!(v("$(pwd)/tool/karo-guard --version"), "bare-binary");
    assert_eq!(v("cd /a && $(pwd)/karo-guard x"), "bare-binary");
    assert_eq!(v("tool/karo-guard x"), "bare-binary");
    // a substitution's path only named runs nothing: its `(` is no command position past `)`
    assert_eq!(v("ls $(pwd)/tool/karo-guard"), "ok");
    assert_eq!(v("echo $(pwd)/karo-guard"), "ok");
    assert_eq!(v("test -x $(pwd)/tool/karo-guard && echo y"), "ok");
    assert_eq!(v("cat x | grep $(whoami)/hamlet"), "ok");
    assert_eq!(v("b=$(pwd)/tool/karo-guard"), "ok");
    assert_eq!(v("scripts/hooks/karo-guard.sh --version"), "ok");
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
        "for d in ~/.cache/l7r-cargo-target/*/; do b=$d/tool/karo-guard; [ -e $b ] && stat -c %.Y $b; done",
        "b=~/.cache/x/tool/karo-gate",
        "export B=/x/release/hamlet; ls -l $B",
        "[ -x ~/.cache/x/tool/karo-rust ] && stat ~/.cache/x/tool/karo-rust",
        "b=~/.cache/x/tool/karo-guard; echo $bx",
    ] {
        assert_eq!(v(cmd), "ok", "{cmd}");
    }
    for cmd in [
        "b=~/.cache/x/tool/karo-guard; $b --only y PreToolUse",
        "for d in a b; do b=$d/tool/karo-gate; \"$b\" --version; done",
        "B=/x/release/hamlet; ${B} pool/x.spec.json",
        "b=~/x/l7r-embed; [ -e $b ] && $b serve",
        "X=1 ~/.cache/x/tool/karo-guard --version",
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
        karo_queue::builder_queue::repairs::rest_line("0123456789abcdef0123456789abcdef01234567");
    assert_eq!(v(&line), "ok", "{line}");
    assert_eq!(classify_at(&line, "/karo/.clones/karo-backlog-t1"), "ok");
    assert_eq!(
        v("/home/x/.cache/karo/tool/karo-gate land --carry --no-commit --stacked \"\" 0123"),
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

// A recipe that opens with `$(UNBUILT)` is read as the same recipe without it, through `$(RUN)` and `$(SWITCH)` alike: unread, the guard
// would say that no make target wraps the entry point.
#[test]
fn a_recipe_that_runs_unbuilt_wraps_its_entry_point_all_the_same() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.entry_point_rewritten.
    let unbuilt = "ci-status:\n\t@$(UNBUILT) $(RUN).ci status $(ARGS)\nswitches:\n\t@$(UNBUILT) $(SWITCH) show\nother:\n\t$(UNBUILT) echo hi\n";
    assert_eq!(
        wrapped_modules(unbuilt),
        wrapped_modules(&unbuilt.replace("$(UNBUILT) ", ""))
    );
    for (cmd, want) in [
        (
            "python3 -m l7r.diagram.ci status --route",
            "make ci-status ARGS=\"--route\"",
        ),
        ("python3 -m l7r.diagram.switches show", "make switches"),
    ] {
        assert_eq!(wrapped(cmd, unbuilt).as_deref(), Ok(want));
    }
}

// The scan names the target the pattern it replaced named, on each of this repository's Makefile lines and on each near miss.
#[test]
fn a_target_line_is_read_as_the_pattern_read_it() {
    let pattern = re(r"^([a-z][\w-]*):(?!=)");
    let makefile =
        karo_text::makefile::text(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")).unwrap();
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

fn world(tag: &str) -> karo_os::tempdir::Held<PathBuf> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-makeonly-{tag}"));
    std::fs::write(d.join("a.py"), "x").unwrap();
    // the targets stand in a file the Makefile includes (S1813)
    std::fs::create_dir_all(d.join("scripts/make")).unwrap();
    std::fs::write(d.join("scripts/make/x.mk"), MAKEFILE).unwrap();
    std::fs::write(d.join("Makefile"), "include $(MAKE_PARTS)x.mk\n").unwrap();
    let held = d.canonicalize().unwrap();
    // the world stands for a project tree: under the temp directory a guard file's name would be scratch
    karo_text::env::set("CLONE_MAIN", &held);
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
        (
            "sed -i s/a/b/ Makefile",
            "a trailing comment, not inside the text written",
        ),
        (
            "cd .settings && cp /tmp/x switches.toml",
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
        "make guard-edit FILE=<the guard file> WHY=\"<reason: 2+ words, 8+ characters>\", then the Edit tool",
        "<command>  # GUARD_EDIT_OK: <reason: 2+ words, 8+ characters>",
        "(a trailing comment, not inside the text written)\nThe Makefile and scripts/make/ take the first alone.",
        "rust/gate/crates/trials/work-budget.json takes the comment alone, and never for a figure",
        "`make budget-change PHASE=<stage> TO=<ops> WORDS=\"<the GM's words>\"` (a first budget: `make budget-set`)",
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
    karo_os::testkit::git::run(&d.to_string_lossy(), &["init", "-q"]);
    std::fs::create_dir_all(d.join("sub")).unwrap();
    std::fs::create_dir_all(d.join("scripts/make")).unwrap();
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
        "perl -e 'open(F, \">\", \"Make\" . \"file\")'".to_owned(),
        "for f in a.py Makefile; do sed -i s/a/b/ $f; done".to_owned(),
        "sed -i s/a/b/ scripts/make/gate.mk".to_owned(),
        "cd scripts/make && printf x >> gate.mk".to_owned(),
        "python3 -c \"open('scripts/make/gate.mk','w').write('x')\"".to_owned(),
        // a path joined from pieces, no literal of which names the file
        "python3 -c \"D='scripts/make/'; open(D+'gate.mk','w').write('x')\"".to_owned(),
    ] {
        for comment in ["# GUARD_EDIT_OK: a reason here", "# GUARD_EDIT_OK"] {
            let got = run(&format!("{cmd} {comment}"), &d);
            let said = refused(&got, "a shell write of the Makefile");
            assert!(said, "{cmd} {comment}: {got:?}");
        }
    }
    // a comment that is no escape does not hide the write
    let noted = run("cp /tmp/x Makefile # a note", &d);
    assert!(refused(&noted, "a GUARD FILE written"), "{noted:?}");
    for cmd in [
        "sed -i s/a/b/ sub/Makefile",
        "sed -i s/a/b/ sub/x.mk",
        "grep -n x scripts/make/gate.mk",
        "sed -i s/a/b/ rust/gate/crates/trials/work-budget.json",
        "sed -i s/a/b/ scripts/x-hooks.sh",
        "python3 -c \"G='rust/guard/'; open(G+'command_rules/src/lib.rs','w').write('x')\"",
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
        ("tool/karo-gate x", "bare-binary"),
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
        "# GUARD_EDIT_OK: bare-cargo <reason: 2+ words, 8+ characters>"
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
    let log = karo_os::tempdir::TempDir::new("escape-log");
    karo_text::env::set("GUARD_LOG_DIR", &*log);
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
    const CHILD: &str = "KARO_MAKE_ONLY_QUOTE_IN_TIME";
    let cmd = format!(
        "python3 -m l7r.diagram.tools.x; echo it's {}",
        "\\n".repeat(40)
    );
    if std::env::var_os(CHILD).is_some() {
        let d = world("in-time");
        println!("T113 answered {:?}", run(&cmd, &d));
        return;
    }
    let (passed, said) = karo_os::testkit::passes_in_time(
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
        karo_text::regex::build(r#"(?s)(?<!-c )(?<!-c\t)(["'])(?:\\.|(?!\1).)*\1"#).unwrap();
    let pieces = [
        "\"", "'", "\\", "a", "-c ", "-c\t", "-", "c", " ", "\n", "é",
    ];
    for text in karo_os::testkit::texts_by(&pieces, 3) {
        let found: Vec<(usize, usize)> = pattern
            .find_iter(&text)
            .map_while(Result::ok)
            .map(|m| (m.start(), m.end() - 1))
            .collect();
        assert_eq!(super::run_string_quotes(&text), found, "{text:?}");
    }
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

// Would catch a path bound to a name read as the program run: a test binary started with `CARGO=<path>` in its environment was refused as
// a cargo run (2026-12-28T10:45:59Z). What the words after such a binding run is still read.
#[test]
fn a_program_s_path_bound_to_a_name_is_no_run() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.cargo_refused.
    for cmd in [
        "env CARGO=$HOME/.cargo/bin/cargo CARGO_TARGET_DIR=$D/b7 timeout 110 $exe --skip e2e",
        "CARGO=/x/cargo ls a",
        "export CARGO=/x/cargo RUSTC=/x/rustc",
        "C=$(pwd)/cargo ls",
        "RUSTFMT=/x/rustfmt ls a",
        "env RUSTFMT=$HOME/.cargo/bin/rustfmt $exe a.rs",
    ] {
        assert_eq!(v(cmd), "ok", "{cmd}");
    }
    for (cmd, want) in [
        ("CARGO=/x/cargo cargo build", "bare-cargo"),
        ("env CARGO=/x/cargo timeout 9 /x/cargo test", "bare-cargo"),
        ("C=/x/cargo; ~/.cargo/bin/cargo doc", "bare-cargo"),
        ("$(pwd)/bin/cargo build", "bare-cargo"),
        ("RUSTFMT=/x/rustfmt /x/rustfmt a.rs", "bare-rustfmt"),
        ("ls a.rs | xargs ~/.cargo/bin/rustfmt", "bare-rustfmt"),
    ] {
        assert_eq!(v(cmd), want, "{cmd}");
    }
}

// Would catch a list of the subcommands refused, which lets through each one it leaves out: any word after cargo is refused, an alias, an
// option or a variable too, but for the questions that compile and format nothing.
#[test]
fn every_cargo_subcommand_is_refused_but_a_question() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.cargo_refused.
    for cmd in [
        "cargo doc --no-deps",
        "cargo install ripgrep",
        "cargo update -p serde",
        "cargo fix --allow-dirty",
        "cargo clean",
        "cargo rustc --lib",
        "cargo t",
        "cargo -q build",
        "cargo --locked --offline build",
        "cargo +nightly -Z unstable-options build",
        "cargo --config tree build",
        "cargo $sub",
        "cargo \\\n  build",
        "cargo metadata --offline > /tmp/m.json; cargo doc",
        "cargo tree && cargo update",
        "cargo trees",
        "cargo tree-of-mine",
    ] {
        assert_eq!(v(cmd), "bare-cargo", "{cmd}");
    }
    for cmd in [
        "cargo metadata --offline --format-version 1",
        "(cd rust && cargo tree --offline -i karo_queue)",
        "timeout 100 ~/.cargo/bin/cargo --version",
        "cargo +nightly -V",
        "cargo --offline -q metadata",
        "cargo pkgid|cat",
        "cargo locate-project; cargo version",
        "cargo help build",
        "cargo --list",
        "cargo",
        "cargo | head",
        "cargo\nls",
        "which cargo rustc",
        "sudo apt-get install -y cargo rustc",
        "grep -rn 'cargo doc' docs",
    ] {
        assert_eq!(v(cmd), "ok", "{cmd}");
    }
}

// A heredoc, its delimiters and its body, is blanked at its own length, whatever word its delimiter is; the command around it, the
// opener's own words with it, stands.
#[test]
fn the_mask_blanks_a_heredoc_at_its_length() {
    for (opener, end) in [
        ("'EOF'", "EOF"),
        ("'END-MSG'", "END-MSG"),
        ("EOF.1", "EOF.1"),
        ("\\EOF", "EOF"),
    ] {
        let body = format!("python3 -m x\n{end}");
        let masked = super::masked(&format!("cat <<{opener} > f\n{body}\nls"));
        let (at, rest) = (" ".repeat(2 + opener.len()), " ".repeat(body.len()));
        assert_eq!(masked, format!("cat {at} > f\n{rest}\nls"));
    }
}

// Every pattern here on the command position is built as one engine: a boundary or a lookaround in it makes it over a hundred, at every
// hook call that reaches it. What such a boundary said is still read: a longer word is another word, and the doubled variable is found
// after `$(MAKE)` as after make.
#[test]
fn the_patterns_on_a_command_position_are_whole_and_still_end_at_a_word() {
    for pattern in [
        &super::ENTRY_MODULE,
        &super::CARGO,
        &super::RUSTFMT,
        &super::BINARY,
        &super::MAKE_ARGS,
        &super::AT_MAKE,
        &super::AT_OVERRIDE,
    ] {
        let text = pattern.as_str();
        assert!(karo_text::regex::whole(text), "{text}");
    }
    for (cmd, want) in [
        ("cargo tests", "bare-cargo"),
        ("cargo test;ls", "bare-cargo"),
        ("rustfmt.sh a.rs", "ok"),
        ("ls a.rs | xargs -r rustfmt", "bare-rustfmt"),
        ("ls a.rs | xargs -n 1 rustfmt", "bare-rustfmt"),
        ("myxargs rustfmt", "ok"),
        ("tool/karo-guard.sh x", "ok"),
        ("tool/karo-guard", "bare-binary"),
        ("b=x/karo-guard c=y/karo-gate; $c", "bare-binary"),
        ("b=x/karo-guard; $bc", "ok"),
        ("make;make a Q=1 Q=2", "make-dup-var:Q"),
        ("make a Q=1;make b Q=2", "ok"),
        ("makes a Q=1 Q=2", "ok"),
        ("make a; $(MAKE)b Q=1 Q=2", "make-dup-var:Q"),
        ("maker REF_OK=1", "ok"),
    ] {
        assert_eq!(v(cmd), want, "{cmd}");
    }
}

// Catches `'it'\''s ...'` read unlike the shell, so that a word of the quoted text is taken for a command; and a `-c` string's
// closing quote paired with a later one, which blanked the commands between the two.
#[test]
fn the_mask_reads_quotes_as_the_shell_does() {
    assert_eq!(
        super::masked(r"echo 'it'\''s cargo test'"),
        r"echo     \'              "
    );
    assert_eq!(
        super::masked(r"bash -c 'x' && cargo 'y'"),
        r"bash -c 'x' && cargo    "
    );
}
