//! The decider on the suite's shapes (`tests/hooks/test-main-tree-hooks.sh`, replayed through the shim, is the verdict).

use std::path::Path;

use serde_json::json;

use super::{decide, judge, mirror};
use crate::protocol::{Answer, Event};
use crate::shared::session::Session;

fn tree(
    tag: &str,
) -> (
    crate::shared::tempdir::Held<std::path::PathBuf>,
    std::path::PathBuf,
) {
    crate::shared::log::quiet();
    let root = crate::shared::tempdir::TempDir::new(&format!("guard-mt-{tag}"));
    let d = root.join("diagram");
    let clone = d.join(".clones/mine");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    std::fs::create_dir_all(clone.join(".git")).unwrap();
    std::fs::create_dir_all(d.join(".clones/.session-clones")).unwrap();
    std::fs::write(
        d.join(".clones/.session-clones/sid"),
        clone.to_string_lossy().as_bytes(),
    )
    .unwrap();
    (root.hold(d), clone)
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

#[test]
fn naming_the_mirror_and_an_unresolvable_clone_are_refused() {
    let (m, _c) = tree("refuse");
    let named = run(&format!("git -C {} commit", m.display()), &m, &m, "sid");
    assert!(
        matches!(&named[..], [Answer::Refuse(w)] if w.contains("names a path inside the mirror"))
    );
    let unclaimed = run("git commit", &m, &m, "nobody");
    assert!(matches!(&unclaimed[..], [Answer::Refuse(w)] if w.contains("cannot be resolved")));
}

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

#[test]
fn the_mirror_is_the_work_trees_top_cut_at_its_clones() {
    let (m, c) = tree("mirror");
    assert_eq!(mirror(&c.join("x")), Some(m.to_path_buf()));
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

/// 451 T31: a `python3 -c` that only reads is not a write where the shell stands - the T15 replay's
/// `python3 -c "data = open('$SP/x.html','rb').read() ..."` was refused with no clone to move it to - while a program that
/// writes, a redirect, a `tee`, and a program that runs the tree's own code are still writes.
#[test]
fn a_python_read_standing_in_the_mirror_is_not_a_write_and_a_python_write_still_is() {
    let (m, _c) = tree("pyread");
    let read = "SP=/tmp/sp; python3 -c \"\ndata = open('$SP/x.html','rb').read()\nfor enc in ['utf-8','cp932']:\n    print(enc, len(data.decode(enc, 'replace')))\n\"";
    assert!(run(read, &m, &m, "nobody").is_empty(), "a read refused");
    for read in [
        "python3 -c 'import json; print(json.load(open(\"a.json\", encoding=\"utf-8\"))[\"k\"])'",
        "python3 -c \"import sys,json; print(json.load(sys.stdin).get('x'))\"",
        "python3 -c 'print(1)'",
    ] {
        assert!(run(read, &m, &m, "nobody").is_empty(), "{read}");
    }
    std::fs::create_dir_all(m.join("l7r")).unwrap();
    let refused = |c: &str| matches!(&run(c, &m, &m, "nobody")[..], [Answer::Refuse(w)] if w.contains("cannot be resolved"));
    for write in [
        "python3 -c \"open('o.txt','w').write('x')\"",
        "python3 -c \"open('o.txt', mode='a')\"",
        "python3 -c \"m = 'w'; open('o.txt', m)\"",
        "python3 -c \"import pathlib; pathlib.Path('o').write_text('x')\"",
        "python3 -c \"import os; os.remove('f')\"",
        "python3 -c \"print('$(rm f)')\"",
        "python3 -c 'print(1)' > out.txt",
        "python3 -c 'print(1)' | tee out.txt",
        "python3 -c 'import l7r'",
        "python3 -c 'from . import x'",
        // a `cd` the walk cannot read (451 T79: `cd $UNSET`, empty, goes home, as bash does)
        "cd $(somewhere) && python3 -c 'import json'",
        "python3 -c print",
        // window#61's shape: the heredoc writes, refused by its own body since T42 (the `-c` read beside it is no write)
        "python3 - <<'PY'\nimport pathlib\np = pathlib.Path('hm.py'); p.write_text('x')\nPY\npython3 -c 'print(1)'",
        // parse#72's: a heredoc rewrites a module, a `-c` checks it parses
        "python3 - <<'PYEOF'\nimport pathlib\np=pathlib.Path('f.py')\np.write_text(p.read_text())\nPYEOF\npython3 -c \"import ast,sys; ast.parse(open('f.py').read()); print('parses ok')\"",
    ] {
        assert!(refused(write), "{write}");
    }
}

/// One corpus row's command (`tests/hooks/fixtures`), the mirror's path `/diagram` made `main`'s as the replays make it.
fn corpus_row(file: &str, n: usize, main: &Path) -> (String, Option<String>) {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/hooks/fixtures/");
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(format!("{dir}{file}")).unwrap()).unwrap();
    let swap = |s: &str| {
        crate::shared::regex::build(r#"(?<![\w./-])/diagram(?=/|[\s"';&|):]|$)"#)
            .unwrap()
            .replace_all(s, main.to_string_lossy().as_ref())
            .into_owned()
    };
    let row = v.get("rows").or_else(|| v.get("commands")).unwrap()[n].clone();
    let cmd = row.get("command").map_or(row.clone(), Clone::clone);
    let at = row.get("cwd").and_then(|c| c.as_str()).map(swap);
    (swap(cmd.as_str().unwrap()), at)
}

/// 451 T42: a Python program run from stdin is judged by T31's reader as a `-c` program is, so T31's stdin rule is retired -
/// the three corpus rows it kept refused (each a `-c` read beside a heredoc that only reads) run as typed, and the heredoc
/// writers it covered (parse#72, window#61) are refused by their own heredocs.
#[test]
fn a_python_program_run_from_stdin_is_judged_by_its_body() {
    let (m, _c) = tree("pystdin");
    let refused = |c: &str| matches!(&run(c, &m, &m, "nobody")[..], [Answer::Refuse(_)]);
    for (file, n) in [
        ("main-tree-refusals-2026-09.json", 147),
        ("command-window-2026-09-13.json", 339),
        ("command-window-2026-09-13.json", 361),
    ] {
        let (cmd, at) = corpus_row(file, n, &m);
        let here = at.map_or(m.clone(), std::path::PathBuf::from);
        std::fs::create_dir_all(&here).unwrap();
        let ran = run(&cmd, &here, &m, "nobody").is_empty();
        assert!(ran, "{file}#{n} refused");
    }
    let ms = m.to_string_lossy().into_owned();
    for (file, n) in [
        ("bash-parse-corpus-2026-09.json", 72),
        ("command-window-2026-09-13.json", 61),
    ] {
        let (cmd, _) = corpus_row(file, n, &m);
        let w = crate::shared::tree::walk_judged(&cmd, Some(ms.as_str()), &ms, "/h");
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
        assert!(heredocs, "{file}#{n}: {by:?}");
        assert!(refused(&cmd), "{file}#{n}");
    }
    // their shapes with no `-c` beside them: before T42 the heredoc alone was judged by no one and allowed
    for write in [
        "python3 - <<'PY'\nimport pathlib\np = pathlib.Path('hm.py'); p.write_text('x')\nPY",
        "python3 <<EOF\nopen('o.txt', 'w').write('x')\nEOF",
    ] {
        assert!(refused(write), "{write}");
    }
}

/// A tree of the develop branch layout at `tree`, of the repository whose common directory is `common`: its `.git` is a FILE naming
/// `common/worktrees/<id>`, whose `commondir` is `../..` (as git writes them) - so no `.git` directory stands at the tree's top.
fn worktree(common: &Path, tree: &Path, id: &str) {
    let gd = common.join("worktrees").join(id);
    std::fs::create_dir_all(&gd).unwrap();
    std::fs::create_dir_all(tree).unwrap();
    std::fs::write(gd.join("commondir"), "../..\n").unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
}

/// 463 T011 (FR-008): in the develop branch layout the mirror is the main checkout the layout resolver names, never the tree the
/// hook stands in - the old walk took a tree's own top (its `.git` a file) for the mirror, `/.clones/` standing in no such path.
#[test]
fn in_the_develop_branch_layout_the_mirror_is_the_main_checkout() {
    crate::shared::log::quiet();
    let dir = crate::shared::tempdir::TempDir::new("guard-mt-layout");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    let d = root.join("diagram");
    let common = d.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let coordinator = d.join(".worktrees/coordinator");
    let b1 = d.join(".worktrees/b1");
    worktree(&common, &coordinator, "coordinator");
    worktree(&common, &b1, "b1");
    std::fs::create_dir_all(b1.join("rust")).unwrap();
    // before the registry names the coordinator (step 8) and after it: the same main checkout
    for named in [false, true] {
        if named {
            let entry = crate::shared::builder_pool::Tree {
                tree: coordinator.clone(),
                feature: String::new(),
                tasks: vec![crate::shared::builder_pool::COORDINATOR.to_owned()],
                since: String::new(),
            };
            crate::shared::builder_pool::write(&common, &[entry]).unwrap();
        }
        for at in [&b1, &b1.join("rust"), &coordinator, &d] {
            let got = mirror(at);
            assert_eq!(got, Some(d.clone()), "{at:?} {named}");
        }
        // a write standing in a builder's tree is no write in the mirror: it runs as typed
        let got = run("git commit -q", &b1, &d, "sid");
        assert!(got.is_empty(), "{named} {got:?}");
        // naming the mirror from that tree is still refused
        let got = run(&format!("git -C {} commit", d.display()), &b1, &d, "sid");
        let refused =
            matches!(&got[..], [Answer::Refuse(w)] if w.contains("names a path inside the mirror"));
        assert!(refused, "{named} {got:?}");
    }
}
