// The decider on the suite's shapes; `tests/hooks/test-main-tree-hooks.sh` drives the hook itself.

use std::path::Path;

use serde_json::json;

use super::{decide, judge, mirror};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

// The develop branch layout (`testkit::new_layout`): the checkout `karo` - the mirror - holding the common directory, its trees
// `.worktrees/coordinator` and `.worktrees/b1`, and the registry naming the coordinator's, which every session with an id resolves
// to. Answers the checkout and the coordinator's tree.
fn tree(
    tag: &str,
) -> (
    karo_os::tempdir::Held<std::path::PathBuf>,
    std::path::PathBuf,
) {
    karo_os::log::quiet();
    let d = karo_os::testkit::new_layout(&format!("guard-mt-{tag}"), true);
    let coordinator = d.join(".worktrees/coordinator");
    (d, coordinator)
}

fn run(cmd: &str, dir: &Path, main: &Path, sid: &str) -> Vec<Answer> {
    let input = json!({"session_id": sid, "cwd": dir.to_string_lossy(), "tool_name": "Bash", "tool_input": {"command": cmd}});
    let mut s = Session::from_input(&input);
    s.main_seam = Some(main.to_string_lossy().into_owned());
    judge(
        &Event {
            name: "PreToolUse".to_owned(),
            input,
        },
        &s,
        Some(dir),
        "/h",
    )
}

// Asserts SESSION_WRITES_IN_OWN_TREE.write_moved.
#[test]
fn a_write_standing_in_the_mirror_is_moved_to_the_clone() {
    let (m, c) = tree("move");
    let got = run("git commit -q", &m, &m, "sid");
    assert!(
        matches!(&got[..], [Answer::Rewrite(v), Answer::Notice(n)] if v["command"] == format!("cd {} && git commit -q", c.display()) && n.contains("standing in"))
    );
    assert!(run("ls", &m, &m, "sid").is_empty());
    assert!(run("", &m, &m, "sid").is_empty());
}

// Asserts SESSION_WRITES_IN_OWN_TREE.named_refused.
// Asserts SESSION_WRITES_IN_OWN_TREE.unmovable_refused.
#[test]
fn naming_the_mirror_and_an_unresolvable_clone_are_refused() {
    let (m, _c) = tree("refuse");
    let named = run(&format!("git -C {} commit", m.display()), &m, &m, "sid");
    assert!(
        matches!(&named[..], [Answer::Refuse(w)] if w.contains("names a path inside the mirror"))
    );
    // the registry answers every session id, so the one left unresolved is a session with none
    let unclaimed = run("git commit", &m, &m, "");
    assert!(matches!(&unclaimed[..], [Answer::Refuse(w)] if w.contains("cannot be resolved")));
}

// Asserts SESSION_WRITES_IN_OWN_TREE.escape_reasoned.
#[test]
fn main_tree_ok_stands_aside_with_a_reason_and_refuses_without() {
    let (m, _c) = tree("escape");
    assert!(run(
        "git commit  # MAIN_TREE_OK: render-sync by hand",
        &m,
        &m,
        "sid"
    )
    .is_empty());
    assert!(
        matches!(&run("git commit  # MAIN_TREE_OK", &m, &m, "sid")[..], [Answer::Refuse(w)] if w.contains("MAIN_TREE_OK with no reason"))
    );
}

// Asserts SESSION_WRITES_IN_OWN_TREE.landing_judged.
#[test]
fn the_mirror_is_the_main_checkout_from_any_tree() {
    let (m, c) = tree("mirror");
    std::fs::create_dir_all(c.join("x")).unwrap();
    assert_eq!(mirror(&c.join("x")), Some(m.to_path_buf()));
    assert_eq!(mirror(&m.join(".worktrees/b1")), Some(m.to_path_buf()));
    assert_eq!(mirror(&m), Some(m.to_path_buf()));
    assert_eq!(mirror(Path::new("/")), None);
    let none = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "tool_input": {"command": "git commit"}}),
    };
    assert!(judge(
        &none,
        &Session::from_input(&json!({})),
        Some(Path::new("/")),
        "/h"
    )
    .is_empty());
    assert!(decide(&none, &Session::from_input(&json!({}))).len() <= 1);
}

// A `python3 -c` that only reads is not a write where the shell stands, and refusing one would stop a session with no clone to move it
// to; a program that writes, a redirect, a `tee`, and a program that runs the tree's own code are still writes.
// Asserts SESSION_WRITES_IN_OWN_TREE.program_judged.
#[test]
fn a_python_read_standing_in_the_mirror_is_not_a_write_and_a_python_write_still_is() {
    let (m, _c) = tree("pyread");
    let read = "SP=/tmp/sp; python3 -c \"\ndata = open('$SP/x.html','rb').read()\nfor enc in ['utf-8','cp932']:\n    print(enc, len(data.decode(enc, 'replace')))\n\"";
    assert!(run(read, &m, &m, "").is_empty(), "a read refused");
    for read in [
        "python3 -c 'import json; print(json.load(open(\"a.json\", encoding=\"utf-8\"))[\"k\"])'",
        "python3 -c \"import sys,json; print(json.load(sys.stdin).get('x'))\"",
        "python3 -c 'print(1)'",
    ] {
        assert!(run(read, &m, &m, "").is_empty(), "{read}");
    }
    std::fs::create_dir_all(m.join("karo")).unwrap();
    let refused = |c: &str| matches!(&run(c, &m, &m, "")[..], [Answer::Refuse(w)] if w.contains("cannot be resolved"));
    for write in [
        "python3 -c \"open('o.txt','w').write('x')\"",
        "python3 -c \"open('o.txt', mode='a')\"",
        "python3 -c \"m = 'w'; open('o.txt', m)\"",
        "python3 -c \"import pathlib; pathlib.Path('o').write_text('x')\"",
        "python3 -c \"import os; os.remove('f')\"",
        "python3 -c \"print('$(rm f)')\"",
        "python3 -c 'print(1)' > out.txt",
        "python3 -c 'print(1)' | tee out.txt",
        "python3 -c 'import karo'",
        "python3 -c 'from . import x'",
        // a `cd` to a place the walk cannot read; `cd $UNSET` is no such case, since the name is empty and it goes home, as in bash
        "cd $(somewhere) && python3 -c 'import json'",
        "python3 -c print",
        // the heredoc writes, refused by its own body (the `-c` read beside it is no write)
        "python3 - <<'PY'\nimport pathlib\np = pathlib.Path('hm.py'); p.write_text('x')\nPY\npython3 -c 'print(1)'",
        // a heredoc rewrites a module, a `-c` checks it parses
        "python3 - <<'PYEOF'\nimport pathlib\np=pathlib.Path('f.py')\np.write_text(p.read_text())\nPYEOF\npython3 -c \"import ast,sys; ast.parse(open('f.py').read()); print('parses ok')\"",
    ] {
        assert!(refused(write), "{write}");
    }
}

// The rows of `tests/hooks/fixtures/python-stdin-rows.json`: each one's corpus and number, its command and where it was typed,
// `@MIRROR@` made `main`'s path as the replays make `/karo`.
fn corpus_rows(main: &Path) -> Vec<(String, String, Option<String>)> {
    let kept = include_str!("../../../../../../tests/hooks/fixtures/python-stdin-rows.json");
    let v: serde_json::Value = serde_json::from_str(kept).unwrap();
    let main = main.to_string_lossy();
    let swap = |s: &str| s.replace("@MIRROR@", &main);
    v["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            let text = |k: &str| row[k].as_str();
            let from = text("from").unwrap().to_owned();
            (from, swap(text("command").unwrap()), text("cwd").map(swap))
        })
        .collect()
}

// A Python program run from stdin is judged by its body as a `-c` program is: the three corpus rows here, each a `-c` read beside a
// heredoc that only reads, run as typed, and a heredoc that writes is refused by its own body.
// Asserts SESSION_WRITES_IN_OWN_TREE.program_judged.
#[test]
fn a_python_program_run_from_stdin_is_judged_by_its_body() {
    let (m, _c) = tree("pystdin");
    let refused = |c: &str| matches!(&run(c, &m, &m, "")[..], [Answer::Refuse(_)]);
    let rows = corpus_rows(&m);
    let (reads, writes) = rows.split_at(3);
    for (from, cmd, at) in reads {
        let here = at.clone().map_or(m.clone(), std::path::PathBuf::from);
        std::fs::create_dir_all(&here).unwrap();
        let ran = run(cmd, &here, &m, "").is_empty();
        assert!(ran, "{from} refused");
    }
    let ms = m.to_string_lossy().into_owned();
    assert_eq!(writes.len(), 2);
    for (from, cmd, _) in writes {
        let w = karo_tree_walk::tree::walk_judged(cmd, Some(ms.as_str()), &ms, "/h");
        let by: Vec<&str> = w
            .targets
            .iter()
            .filter(|t| t.how == "shell")
            .map(|t| t.segment.as_str())
            .collect();
        let heredocs = !by.is_empty()
            && by
                .iter()
                .all(|s| s.starts_with("python3 -") && s.contains("<<BODY"));
        assert!(heredocs, "{from}: {by:?}");
        assert!(refused(cmd), "{from}");
    }
    // heredocs that write with no `-c` beside them: refused by their own bodies
    for write in [
        "python3 - <<'PY'\nimport pathlib\np = pathlib.Path('hm.py'); p.write_text('x')\nPY",
        "python3 <<EOF\nopen('o.txt', 'w').write('x')\nEOF",
    ] {
        assert!(refused(write), "{write}");
    }
}

// The mirror is the main checkout the layout resolver names, never the tree the hook stands in, whose `.git` is a file. A write
// standing in a builder's tree runs as typed; naming the mirror from there is still refused.
// Asserts SESSION_WRITES_IN_OWN_TREE.landing_judged.
// Asserts SESSION_WRITES_IN_OWN_TREE.named_refused.
#[test]
fn standing_in_a_builders_tree_a_write_runs_and_naming_the_mirror_is_refused() {
    let (d, coordinator) = tree("layout");
    let b1 = d.join(".worktrees/b1");
    std::fs::create_dir_all(b1.join("rust")).unwrap();
    for at in [&b1, &b1.join("rust"), &coordinator, &d] {
        assert_eq!(mirror(at), Some(d.to_path_buf()), "{at:?}");
    }
    let got = run("git commit -q", &b1, &d, "sid");
    assert!(got.is_empty(), "{got:?}");
    let got = run(&format!("git -C {} commit", d.display()), &b1, &d, "sid");
    let refused =
        matches!(&got[..], [Answer::Refuse(w)] if w.contains("names a path inside the mirror"));
    assert!(refused, "{got:?}");
}

// The close-out's runner writes its replies under the common directory's `karo-close-out/`, so a write or a `cd` there is neither refused
// as naming the mirror nor moved to the session's tree. Git's own files there are the mirror's still.
// Asserts SESSION_WRITES_IN_OWN_TREE.records_outside.
#[test]
fn the_records_in_the_common_directory_are_no_part_of_the_mirror() {
    let (m, _c) = tree("records");
    let out = m.join(".git/karo-close-out");
    let o = out.display();
    let write = format!(
        "mkdir -p {o} && cat > {o}/485-T136-drift1.md <<'TEXT'\nprocess-drift: 36 claims\nTEXT"
    );
    assert!(run(&write, &m, &m, "sid").is_empty(), "{write}");
    std::fs::create_dir_all(&out).unwrap();
    let cd = format!("cd {o}; printf 'x\\n' > 485-T136-format3-new.md");
    let got = run(&cd, &m, &m, "sid");
    assert!(got.is_empty(), "{got:?}");
    let head = format!("echo x > {}/.git/HEAD", m.display());
    assert!(matches!(
        &run(&head, &m, &m, "sid")[..],
        [Answer::Refuse(_)]
    ));
}

// Catches the two builders' commands of 2026-12-23 that went into the common directory for their own report and were moved to `<tree>/.git`,
// a file, where the `cd` fails; and a write of git's own files there let pass, or moved to where it cannot run.
// Asserts SESSION_WRITES_IN_OWN_TREE.records_outside.
// Asserts SESSION_WRITES_IN_OWN_TREE.unmovable_refused.
#[test]
fn a_program_in_the_common_directory_is_judged_by_what_it_writes() {
    let (m, _c) = tree("records-by-program");
    let (git, d) = (m.join(".git"), m.display());
    let on = |body: &str| format!("python3 -I - <<'E'\n{body}\nE");
    let report = on("p='karo-reports/5-T56.md'; s=open(p).read()\nassert 'a b' in s\nopen(p,'w').write(s.replace('a b','c'))\np='karo-handoffs/5-T56.md'\nopen(p,'a').write(\"- `git x`\\n\")");
    assert!(run(&format!("cd {d}/.git && {report}"), &m, &m, "sid").is_empty());
    assert!(run(&report, &git, &m, "sid").is_empty());
    let refused = |cmd: &str, at: &Path| {
        let got = run(cmd, at, &m, "sid");
        assert!(matches!(&got[..], [Answer::Refuse(_)]), "{cmd}: {got:?}");
    };
    for body in [
        "open('HEAD','w').write('x')",
        "open('karo-a/b','w'); open(q,'w')",
        "import os; os.remove('karo-a/b')",
    ] {
        refused(&format!("cd {d}/.git; {}", on(body)), &m);
        refused(&on(body), &git);
    }
}

// Catches a session stopped as it writes or clears its own tree's log in that tree's git directory, as `make guard-log
// GUARD=main-tree` shows from 2026-12-17 to 2026-12-26, and git's own files there let go with them.
// Asserts SESSION_WRITES_IN_OWN_TREE.records_outside.
#[test]
fn a_trees_logs_in_its_git_directory_are_no_part_of_the_mirror() {
    let (m, c) = tree("tree-logs");
    let own = m.join(".git/worktrees/b1");
    std::fs::create_dir_all(&own).unwrap();
    let g = own.display();
    for passes in [
        format!("make record > {g}/out.txt 2>&1"),
        format!("L={g}/496-t18-kept && mkdir -p $L && echo x > $L/all3.log"),
        format!("rm {g}/karo-rest"),
        format!("rm -rf {g}/compiled-code"),
    ] {
        let got = run(&passes, &c, &m, "sid");
        assert!(got.is_empty(), "{passes}: {got:?}");
    }
    for held in [
        format!("rm {g}/index.lock"),
        format!("echo x > {g}/HEAD"),
        format!("rm -rf {g}/*"),
        format!("rm -rf {g}"),
    ] {
        let got = run(&held, &c, &m, "sid");
        assert!(matches!(&got[..], [Answer::Refuse(_)]), "{held}: {got:?}");
    }
}

fn edit(tool: &str, key: &str, file: &Path, here: Option<&Path>) -> Vec<Answer> {
    let input = json!({"session_id": "sid", "tool_name": tool, "tool_input": {key: file.to_string_lossy(), "content": "MAIN_TREE_OK: a word in the file"}});
    let s = Session::from_input(&input);
    let event = Event {
        name: "PreToolUse".to_owned(),
        input,
    };
    judge(&event, &s, here, "/h")
}

// Catches a file tool's call that changes the mirror unrefused, whichever tool, however the path is spelled and wherever the shell
// stands, and a refusal that sends a builder to another tree than its own.
// Asserts SESSION_WRITES_IN_OWN_TREE.named_refused.
#[test]
fn a_file_tool_naming_a_mirror_file_is_refused_and_sent_to_the_own_tree() {
    let (m, c) = tree("edit");
    let b1 = m.join(".worktrees/b1");
    for (tool, key) in [
        ("Edit", "file_path"),
        ("Write", "file_path"),
        ("NotebookEdit", "notebook_path"),
    ] {
        for (here, to) in [
            (Some(b1.join("rust")), &b1),
            (Some(m.to_path_buf()), &c),
            (Some("/tmp".into()), &c),
            (None, &c),
        ] {
            let got = edit(tool, key, &m.join("docs/x.md"), here.as_deref());
            let route = format!("Edit it in your tree: {}/docs/x.md\n", to.display());
            let sent = matches!(&got[..], [Answer::Refuse(w)] if w.contains(&route));
            assert!(sent, "{tool} {here:?}: {got:?}");
        }
    }
    for spelled in [".worktrees/b1/../../f", ".git/HEAD", "./f"] {
        let got = edit("Edit", "file_path", &m.join(spelled), Some(&b1));
        assert!(matches!(&got[..], [Answer::Refuse(_)]), "{spelled}");
    }
}

// Catches correct work stopped: a tree's file, the records every tree writes in the common directory, a scratch file, and a call that
// names no file.
// Asserts SESSION_WRITES_IN_OWN_TREE.landing_judged.
// Asserts SESSION_WRITES_IN_OWN_TREE.records_outside.
#[test]
fn a_file_tool_naming_a_tree_a_record_or_a_scratch_file_passes() {
    let (m, c) = tree("edit-ok");
    // a repository with no registry, the shell standing in it: its files are its own
    let scratch = m.join(".worktrees/b1/scratch");
    std::fs::create_dir_all(scratch.join(".git")).unwrap();
    assert!(edit("Edit", "file_path", &scratch.join("f"), Some(&scratch)).is_empty());
    for file in [
        c.join("f"),
        m.join(".worktrees/b1/f"),
        m.join(".git/karo-reports/526-T04.md"),
        m.join(".git/page-sessions/s/continue.md"),
        "/tmp/f".into(),
        "".into(),
    ] {
        let got = edit("Write", "file_path", &file, Some(&m));
        assert!(got.is_empty(), "{file:?}: {got:?}");
    }
    let bare = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Edit"}),
    };
    assert!(judge(&bare, &Session::from_input(&bare.input), None, "/h").is_empty());
}

// Catches a scratch repository taken for the mirror, inside a tree or outside the project: its own writes refused or moved (2026-12-20,
// an `rm -rf` of one in a builder's tree), and a write that names the mirror passed from there.
// Asserts SESSION_WRITES_IN_OWN_TREE.landing_judged.
// Asserts SESSION_WRITES_IN_OWN_TREE.named_refused.
// Asserts SESSION_WRITES_IN_OWN_TREE.write_moved.
#[test]
fn a_scratch_repository_s_writes_are_its_own_and_the_mirror_is_held_from_it() {
    let (m, c) = tree("scratch");
    let outside = karo_os::testkit::dir("guard-mt-outside");
    let bare = outside.join("bare");
    std::fs::create_dir_all(&bare).unwrap();
    let inside = m.join(".worktrees/b1/494-t96-x");
    let apart = outside.join("clone");
    for d in [&inside, &apart] {
        std::fs::create_dir_all(d.join(".git")).unwrap();
    }
    karo_text::env::set("KARO_GUARD_TREE", m.as_os_str());
    for at in [&inside, &apart, &bare] {
        // the session as the hook has it, no seam naming the mirror
        let said = |cmd: &str| {
            let input = json!({"session_id": "sid", "cwd": at.to_string_lossy(), "tool_name": "Bash", "tool_input": {"command": cmd}});
            let s = Session::from_input(&input);
            let name = "PreToolUse".to_owned();
            judge(&Event { name, input }, &s, Some(at), "/h")
        };
        for own in [format!("rm -rf {}", at.display()), "git commit -q".into()] {
            let got = said(&own);
            assert!(got.is_empty(), "{at:?} {own}: {got:?}");
        }
        let got = said(&format!("echo x > {}/x", m.display()));
        let refused =
            matches!(&got[..], [Answer::Refuse(w)] if w.contains("names a path inside the mirror"));
        assert!(refused, "{at:?}: {got:?}");
        let got = said(&format!("cd {} && git commit -q", m.display()));
        let moved = matches!(&got[..], [Answer::Rewrite(v), ..] if v["command"].as_str().is_some_and(|t| t.contains(&*c.to_string_lossy())));
        assert!(moved, "{at:?}: {got:?}");
    }
    karo_text::env::unset("KARO_GUARD_TREE");
}
