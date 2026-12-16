// A running gate's verdict on a SHELL write: a redirect, a copy, a git write and a Python program's write into the tree (451 T33,
// T118; 467 T01), split out of `tests.rs` at the 1,000-line bar.

use std::path::Path;

use serde_json::json;

use super::super::{file_named, own_args};
use super::{refused, world};
use crate::shared::tool::ask;

// 451 T33: a SHELL write into the tree is refused while its gate runs, as an Edit and a commit are - on 2026-11-20 a builder's
// `git apply` and `cp` of guard files under T34's `make land` put unfinished code under its gate - asked of the same tree check;
// a write outside the tree, into `.git` or a path git ignores, and every read, pass.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_running_gate_refuses_a_shell_write_into_the_tree() {
    let w = world("shell");
    w.make(
        60,
        "/usr/bin/make",
        "--no-print-directory done NO_CUTOFF=1",
        &w.top,
    );
    std::fs::write(w.top.join(".gitignore"), "build/\n").unwrap();
    std::fs::write(w.top.join("l7r/x/a.py"), "a\n").unwrap();
    let run_git = |args: &[&str]| {
        let mut all = vec![
            "-C",
            w.top.to_str().unwrap(),
            "-c",
            "user.email=t@t",
            "-c",
            "user.name=t",
        ];
        all.extend_from_slice(args);
        assert!(ask(Path::new("/"), "git", &all, "").ok());
    };
    run_git(&["add", "-A"]);
    run_git(&["commit", "-qm", "a"]);
    let top = w.top.display().to_string();
    for (cmd, rel) in [
        ("git apply /tmp/p.patch".to_owned(), "."),
        (format!("git -C {top} apply /tmp/p.patch"), "."),
        ("cp /tmp/x l7r/x/a.py".to_owned(), "l7r/x/a.py"),
        ("cp /tmp/x l7r/x/new.py".to_owned(), "l7r/x/new.py"),
        ("mv l7r/x/a.py /tmp/a.py".to_owned(), "l7r/x/a.py"),
        ("echo x | tee l7r/x/a.py".to_owned(), "l7r/x/a.py"),
        (
            "echo x | tee -a /tmp/log l7r/x/a.py".to_owned(),
            "l7r/x/a.py",
        ),
        ("echo x > l7r/x/a.py".to_owned(), "l7r/x/a.py"),
        (
            "cd l7r && cat >> x/a.py <<'EOF'\nx\nEOF".to_owned(),
            "l7r/x/a.py",
        ),
        ("sed -i s/a/b/ l7r/x/a.py".to_owned(), "l7r/x/a.py"),
        // a real write behind more than 120 characters of prefixes is still refused (451 T90)
        (
            format!("A={} cp /tmp/x l7r/x/a.py", "a".repeat(130)),
            "l7r/x/a.py",
        ),
        (format!("A={} git apply /tmp/p.patch", "a".repeat(130)), "."),
        // a loop's body writes as its command does (451 T79)
        (
            "for f in l7r/x/a.py; do sed -i s/a/b/ $f; done".to_owned(),
            "l7r/x/a.py",
        ),
        (format!("cp /tmp/x {top}/l7r/x/a.py"), "l7r/x/a.py"),
        // a Python program that writes, judged by the files it names
        (
            "python3 - <<'EOF'\nopen('l7r/x/a.py', 'w').write('x')\nEOF".to_owned(),
            "l7r/x/a.py",
        ),
        (
            "cd l7r && python3 -c \"open('x/a.py','w').write('x')\"".to_owned(),
            "l7r/x/a.py",
        ),
    ] {
        let got = w.bash(&cmd);
        let named = refused(&got, &format!("a shell write of {rel}"));
        assert!(named && refused(&got, "make verify-wait"), "{cmd}: {got:?}");
    }
    for cmd in [
        "echo x | tee /tmp/t33-gate-a".to_owned(),
        "cp l7r/x/a.py /tmp/b".to_owned(),
        "python3 -c \"print(open('l7r/x/a.py').read())\"".to_owned(),
        "make verify-wait".to_owned(),
        // a make or a touch led by a keyword or `timeout N` is still the make or the touch (451 T79's third round: 38 of the ux
        // replay's commands, and `timeout 60 make task-add` at HEAD, were refused as a shell write of `.`, measured 2026-11-21)
        "for F in a.md; do make append FILE=$F LINE=b; done".to_owned(),
        "if true; then touch l7r/x/a.py; fi".to_owned(),
        "timeout 60 make append LINE=x".to_owned(),
        // 467 T39: behind `flock <lock>` and `time -f FMT`, still the make
        "flock /tmp/heavy.lock make append LINE=x".to_owned(),
        "flock -w 10 /tmp/x make append LINE=x".to_owned(),
        "time -f %e make append LINE=x".to_owned(),
        // a make behind more than the segment's 120 kept characters of prefixes is still the make (451 T90: T79's
        // `L7R_FEATURE_DIRECTORY=... make rust-test` was refused as a shell write of `.`, measured 2026-11-21)
        format!("A={} B={} make append LINE=x", "a".repeat(80), "b".repeat(80)),
        format!("env A={} timeout 60 make append LINE=x", "a".repeat(130)),
        "git status --porcelain".to_owned(),
        "git log --oneline | head -3".to_owned(),
        "git push".to_owned(),
        "git diff --output=/tmp/d.patch".to_owned(),
        "ls l7r > /dev/null 2>&1".to_owned(),
        "echo x > build/out.log".to_owned(),
        "echo x > .git/t33-scratch".to_owned(),
        format!("cd /tmp && cp {top}/l7r/x/a.py b.py"),
        "python3 - <<'EOF'\ns = open('l7r/x/a.py').read()\nopen('/tmp/t33-gate-b', 'w').write(s)\nEOF".to_owned(),
        "python3 - <<'EOF'\nopen('build/x.log', 'w').write('x')\nEOF".to_owned(),
    ] {
        assert!(w.bash(&cmd).is_empty(), "{cmd}");
    }
    let elsewhere = w.run_at("Bash", &json!({"command": "cp a.py b.py"}), "/tmp");
    assert!(elsewhere.is_empty());
    std::fs::write(w.top.join("unseen"), "").unwrap();
    assert!(w.bash("cp /tmp/x l7r/x/a.py").is_empty());
}

// 451 T33's round-3 gate replay (1,134 rows under a stand-in `make done` in the replay mirror, measured 2026-11-20): of the 104
// rows the shell-write check newly refused, these shapes write OUTSIDE the tree and were refused for a word that is not where
// they write - a mode read as a file, the text between two string literals, an f-string's placeholder, a URL, an anchor, and a
// literal joined onto a base the guard cannot resolve (`sys.argv[1]`, a temporary directory, a constant imported).
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_running_gate_lets_through_what_writes_outside_the_tree() {
    let w = world("outside");
    w.make(
        60,
        "/usr/bin/make",
        "--no-print-directory done NO_CUTOFF=1",
        &w.top,
    );
    let py = |body: &str| format!("python3 - <<'EOF'\n{body}\nEOF");
    for cmd in [
        // refusals#124, #132, window#256
        "chmod +x /tmp/t33-gate-x.sh".to_owned(),
        "chmod 755 /tmp/t33-gate-x.sh".to_owned(),
        // main-tree#169, window#71, #275: the placeholder's base is a shell variable naming another tree
        py("C = '/tmp/c'\nopen(f\"{C}/l7r/x/a.py\", 'w').write('x')"),
        py("import glob\nfor f in glob.glob(f\"{SK}/pool/*/*.json\"):\n    open(f, 'w').write('x')"),
        // refusals#144, window#29, #280, #299: the text between two literals
        py("a = s.split(\",\")[0].split(\".\")\nopen('/tmp/t33-o', 'w').write(a)"),
        py("t = re.sub(r'<b>', \"\", s).replace(\".join(u[\", \"\")\nopen('/tmp/t33-o', 'w').write(t)"),
        // window#170, main-tree#43: a URL and an anchor
        py("u = 'https://doi.org/10.1002/x.html'\nopen('/tmp/t33-o', 'w').write(u)"),
        py("a = 'vegetation.md#fn-3'\nopen('/tmp/t33-o', 'w').write(a)"),
        // window#175, #176, #298: joined onto argv
        "python3 - /tmp/d <<'EOF'\nimport pathlib, sys\np = pathlib.Path(sys.argv[1]) / \"spec.md\"\np.write_text('x')\nEOF"
            .to_owned(),
        "python3 - /tmp/d <<'EOF'\nimport pathlib, sys\npathlib.Path(sys.argv[1], 'scripts', 'a.sh').write_text('x')\nEOF"
            .to_owned(),
        // window#68, #69: joined onto a temporary directory
        py("import pathlib, tempfile\nd = pathlib.Path(tempfile.mkdtemp())\n(d / \"a.py\").write_text('x')"),
        // ... past 200 characters of program before it (the context `joined_on` reads)
        py(&format!(
            "import pathlib, tempfile\n# {}\nd = pathlib.Path(tempfile.mkdtemp())\n(d / \"a.py\").write_text('x')",
            "x".repeat(250)
        )),
        // window#358: joined onto a constant imported
        py("import pathlib\nfrom m import RESEARCH_DIR\nsrc = pathlib.Path(RESEARCH_DIR, \"SOURCES.html\").read_text()\nopen('/tmp/t33-o', 'w').write(src)"),
        // window#280, #358 (round 4): a regex's or a string method's text
        py("import re\nn = len(re.findall(r\"summary.only\", s))\nopen('/tmp/t33-o', 'w').write(str(n))"),
        py("for f in fs:\n    if f.endswith(\".html\"):\n        open('/tmp/t33-o', 'a').write(f)"),
        py("t = s.replace('l7r/x/a.py', 'l7r/x/b.py')\nopen('/tmp/t33-o', 'w').write(t)"),
        // window#358 (after5): a literal compared
        py("for f in fs:\n    if f == \"SOURCES.html\" or f != 'a.py':\n        open('/tmp/t33-o', 'a').write(f)"),
        // window#53: a module loaded from a file is read; the program writes its stdout elsewhere
        "python3 - > /tmp/t33-ctx.txt <<'EOF'\nimport importlib.util\ns = importlib.util.spec_from_file_location('m', 'l7r/x/a.py')\nprint(s)\nEOF"
            .to_owned(),
        // parse#171, #173, refusals#88: the commit-or-add rule reads git's subcommand, not the word `add` anywhere in the segment
        "git notes add -m x".to_owned(),
        "git worktree add --detach /tmp/t33-gate-wt".to_owned(),
        "git remote add t33 /tmp/t33-src".to_owned(),
        "python3 -c 'moved = set(); moved.add(1)'; git status".to_owned(),
        // a stash's read forms write nothing (`stash` is in the walk's GIT_WRITES)
        "git stash list".to_owned(),
        "git stash show -p".to_owned(),
        // a ref's write past git's own options, as push, tag and branch are let through
        "git --no-pager push origin main".to_owned(),
        // window#72: a literal handed to a function of the program's own is placed where the function puts it, which the gate
        // does not read - here onto a base of its own, outside the tree - so it fails open (round 2's NOT LEGITIMATE ruling)
        py("R = \"/tmp/t33-r\"\ndef edit(rel, old, new, regex=False):\n    p = f\"{R}/{rel}\"; s = open(p, encoding=\"utf-8\").read()\n    open(p, \"w\", encoding=\"utf-8\").write(s.replace(old, new, 1))\nedit(\"vegetation.html\", 'a (b) \\'c\\'', \"d\")\nedit(\"citations/buildings.html\",\n     '<a href=\"x\">', f'<a href=\"{R}\">')"),
    ] {
        let got = w.bash(&cmd);
        assert!(got.is_empty(), "{cmd}: {got:?}");
    }
    // the rule still refuses git's own commit and add, past its options
    for cmd in ["git -C . commit -m x", "git --no-pager add -A"] {
        let got = w.bash(cmd);
        assert!(!got.is_empty(), "{cmd}: {got:?}");
    }
    // still refused: a literal the program writes where it stands, joined or bare, one handed to a library's function, one
    // outside the call of a function the program defines, and one after a `def` or a call named only in a string or a comment
    // (window#220's `s.index("def brook_skirt(")`, a heredoc patching Python source)
    for cmd in [
        py("s = open('/tmp/a').read()\ni = s.index(\"def f(\")\nopen('l7r/x/b.py', 'w').write(s)"),
        py("def f(p):\n    pass\n# f(\nopen('l7r/x/b.py', 'w').write('x')"),
        py("import pathlib\n(pathlib.Path('l7r') / 'x.py').write_text('x')"),
        py("open('l7r/x/b.py', 'w').write('x')"),
        py("import shutil\nshutil.copy('/tmp/a', 'l7r/x/b.py')"),
        py("def edit(p):\n    pass\nedit('/tmp/a')\nopen('l7r/x/b.py', 'w').write('x')"),
        py("def edit(p):\n    pass\nx.edit('l7r/x/b.py')\nopen(x, 'w')"),
        "chmod +x l7r/x/a.py".to_owned(),
    ] {
        let got = w.bash(&cmd);
        assert!(refused(&got, "a shell write of l7r"), "{cmd}: {got:?}");
    }
}

// 467 T01 (462 T49, found by 451 T33's after8 gate replay, 2026-11-20): a literal handed to a function of the program's own is
// refused where the function writes it - the parameter written as given (window#172's `def edit(p): open(p, 'w')`, T93's 45
// literals) or joined onto a module-level root (window#170's `R = pathlib.Path(..)`, `p = R / path`) - and every other literal of
// such a call stays blanked: one only read, one that is text the function writes, one the function rebinds its parameter onto
// a base outside the tree (window#72's class).
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_running_gate_refuses_a_write_through_the_programs_own_function() {
    let w = world("t49");
    w.make(62, "make", "done", &w.top);
    let mut wrong = Vec::new();
    let py = |body: &str| format!("python3 - <<'EOF'\n{body}\nEOF");
    for (cmd, file) in [
        (py("def edit(p):\n    open(p, 'w').write('x')\nedit('l7r/x/b.py')"), "l7r/x/b.py"),
        (py("import pathlib\ndef edit(f, s):\n    pathlib.Path(f).write_text(s)\nedit('l7r/x/c.py', '/tmp/a')"), "l7r/x/c.py"),
        (py("import pathlib\ndef edit(path, old):\n    n = pathlib.Path(path)\n    n.write_text(old)\nedit(old='x', path='l7r/x/d.py')"), "l7r/x/d.py"),
        (py("import pathlib\nR = pathlib.Path('l7r')\ndef put(path, s):\n    p = R / path\n    p.write_text(s)\nput('x/a.py', 'x')"), "l7r/x/a.py"),
    ] {
        let got = w.bash(&cmd);
        if !refused(&got, &format!("a shell write of {file}")) {
            wrong.push(format!("not refused: {cmd}: {got:?}"));
        }
    }
    for cmd in [
        py("def show(p):\n    print(open(p).read())\nshow('l7r/x/a.py')"),
        py("def edit(p, new):\n    open(p, 'w').write(new)\nedit('/tmp/t49-o', 'l7r/x/a.py')"),
        py("def edit(p):\n    p = '/tmp/t49/' + p\n    open(p, 'w').write('x')\nedit('l7r/x/b.py')"),
        py("def edit(p):\n    p = p.strip()\n    open(p, 'w').write('x')\nedit('l7r/x/b.py')"),
    ] {
        let got = w.bash(&cmd);
        if !got.is_empty() {
            wrong.push(format!("refused: {cmd}: {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

// 451 T118 (T51's probes, `/tmp/t51/probe-stdin.jsonl`, refused here on 2026-11-21): a running gate lets through a program that
// reads through a join (window#306), runs a hook's argv list bound to a name (t67's `corpus.py`), tests a dotted word (window#305,
// t46's `resid.py`) or names a directory (t79's `stream.py`) - and still refuses one that writes through a join, writes a new
// file it names by its extension, or writes each literal a `for` iterates.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_running_gate_lets_through_a_read_a_run_a_test_and_a_directory() {
    let w = world("t118");
    std::fs::create_dir_all(w.top.join("tests/hooks/fixtures")).unwrap();
    std::fs::create_dir_all(w.top.join("scripts/hooks")).unwrap();
    w.make(61, "make", "done", &w.top);
    let py = |body: &str| format!("python3 - <<'EOF'\n{body}\nEOF");
    let fx = w.file("tests/hooks/fixtures");
    for cmd in [
        py("import pathlib\nroot = pathlib.Path('.')\nhook = (root / \"scripts\" / \"house-style-hooks.sh\").read_text()\nopen('/tmp/t118-o', 'w').write(hook)"),
        py("import subprocess\nold = ['scripts/gates/l7r-gate.sh', '--only', 'x']\nnew = ['scripts/hooks/l7r-guard.sh']\na = subprocess.run(old, input=d)\nv = [subprocess.run(g) for g in (old, new)]\nopen('/tmp/t118-o', 'w').write(a)"),
        py("if 'plan.md' in cmd and 'static.log' not in t and s.endswith(('.log', '.out')): pass\nAB = {\"e.g\", \"i.e\"}\nif w in {\"e.g\", \"i.e\"}: pass\nopen('/tmp/t118-o', 'w')"),
        py(&format!("import json\nFX = '{fx}'\nd = json.load(open(f\"{{FX}}/a.json\"))\nopen('/tmp/t118-o', 'w').write(d)")),
        py("import os\nd = 'tests/hooks/fixtures'\nn = len(os.listdir(d))\nopen('/tmp/t118-o', 'w').write(str(n))"),
        // window#63: a directory beside no write the program computes
        py("import sys\nsys.path.insert(0, 'scripts')\nopen('/tmp/t118-o', 'w').write('x')"),
    ] {
        let got = w.bash(&cmd);
        assert!(got.is_empty(), "{cmd}: {got:?}");
    }
    for (cmd, file) in [
        (
            py("import pathlib\nroot = pathlib.Path('.')\n(root / 'l7r' / 'x.py').write_text('x')"),
            "l7r/x.py",
        ),
        (py("open('l7r/x/new.py', 'w').write('x')"), "l7r/x/new.py"),
        (
            py("for f in ['l7r/x/a.md', 'l7r/x/b.md']:\n    open(f, 'w')"),
            "l7r/x/a.md",
        ),
        // window#170 and refusals#144: a directory beside a write the program computes, which can land under it
        (
            py("import pathlib\nR = pathlib.Path('l7r')\ndef put(path):\n    p = R / path\n    p.write_text('x')\nput('x/a.py')"),
            "l7r/x/a.py",
        ),
        (
            py("import pathlib\nfor p in pathlib.Path('l7r').rglob('*.py'):\n    p.write_text('x')"),
            "l7r ",
        ),
    ] {
        let got = w.bash(&cmd);
        let words = format!("a shell write of {file}");
        assert!(refused(&got, &words), "{cmd}: {got:?}");
    }
}

// 451 T118: gate-write's file test takes a file - one there, or a name with an extension it would make - and a directory only
// beside a write the program computes; never a word with no extension that is not there.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn the_file_test_takes_a_file_not_a_directory() {
    let w = world("t118-file");
    std::fs::write(w.top.join("Makefile"), "x").unwrap();
    std::fs::create_dir_all(w.top.join("tests/hooks.d")).unwrap();
    let cases = [
        ("Makefile", true),
        ("l7r/x/new.py", true),
        ("l7r/x", false),
        ("tests/hooks.d", false),
        ("tests", false),
        ("utf8", false),
    ];
    for (rel, want) in cases {
        let got = file_named(&w.file(rel), &|| false);
        assert_eq!(got, want, "{rel}");
    }
    let computed = [("l7r/x", true), ("tests/hooks.d", true), ("utf8", false)];
    for (rel, want) in computed {
        let got = file_named(&w.file(rel), &|| true);
        assert_eq!(got, want, "{rel}");
    }
}

// 451 T33 (window#72): `own_args` blanks the strings of a call to a function the program defines, to its closing parenthesis
// past nested calls, comments, escapes and triple quotes, and leaves every other literal - a method of the same name, a string
// outside the call - as it was; with no `def` the program is untouched.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_literal_handed_to_the_programs_own_function_is_blanked() {
    let body = "def f(a, b='w'):\n    pass\nf(g('ab'), # it's\n  '''x\"y''', \"c\\\"d\", '\u{3010}')\nx.f('k')\nopen('z')";
    let want = "def f(a, b='$'):\n    pass\nf(g('$$'), # it's\n  '''$$$''', \"$$$$\", '$$$')\nx.f('k')\nopen('z')";
    assert_eq!(own_args(body), want);
    // a string the line ends before it closes, and a call that never closes, fail open to the end
    assert_eq!(
        own_args("def f(a): pass\nf('ab\n'c"),
        "def f(a): pass\nf('$$\n'$"
    );
    assert_eq!(own_args("open('a.py', 'w')"), "open('a.py', 'w')");
    // a `def` or a call inside a string or a comment is neither
    let named = "s.index(\"def f(\")\nt = 'f(' # f(\nopen('a.py')";
    assert_eq!(own_args(named), named);
}

// 451 T295: a head's command is read past its wrappers and their options, by its name however spelled.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_head_is_read_past_its_wrappers_and_their_options() {
    use super::super::head_of;
    assert_eq!(head_of("timeout -k 5 60 make quick"), ("make", ""));
    assert_eq!(head_of("env -i /usr/bin/make x"), ("make", ""));
    assert_eq!(
        head_of("sudo -u x \\git -C /x -c a=b commit -m y"),
        ("git", "commit")
    );
    assert_eq!(head_of("/usr/bin/git status"), ("git", "status"));
    assert_eq!(head_of("/tmp/mygit commit"), ("mygit", ""));
    assert_eq!(head_of("env"), ("", ""));
}

// 467 T02 (found by 451 T33, 2026-11-20; measured by T51 2026-11-21): a Python program run from a SCRIPT FILE (`python3 <path>.py`)
// is judged as one run from stdin is - its text the command's own heredoc that writes that path before the run (`cat > P
// <<'EOF'`, 38 of T33's 48 script-and-writer pairs), else the file there at the call - so a running gate refuses a script that
// rewrites a tracked file, and lets through one that reads, writes elsewhere, reads through a join (window#306), or whose path is
// computed or absent (window#302's `$S/walk.py`), which fails open.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_running_gate_reads_a_script_file_as_it_reads_stdin() {
    let w = world("t02-script");
    std::fs::write(w.top.join("l7r/x/a.py"), "a\n").unwrap();
    w.make(61, "make", "done", &w.top);
    let scratch = w.top.parent().unwrap().join("t02-scratch");
    std::fs::create_dir_all(&scratch).unwrap();
    let s = scratch.display().to_string();
    let on_disk = |name: &str, body: &str| {
        std::fs::write(scratch.join(name), body).unwrap();
        format!("python3 {s}/{name}")
    };
    let written = |name: &str, body: &str| {
        format!("cat > {s}/{name} <<'EOF'\n{body}\nEOF\npython3 -u {s}/{name} --flag")
    };
    let edit = "p = 'l7r/x/a.py'\nt = open(p).read()\nopen(p, 'w').write(t)";
    for cmd in [
        on_disk("edit.py", edit),
        written("fresh.py", edit),
        // the heredoc the command writes is the text run, not a stale file of that name
        format!(
            "{}; cat > {s}/stale.py <<'EOF'\n{edit}\nEOF\npython3 {s}/stale.py",
            on_disk("stale.py", "print(1)")
        ),
        // the script's path resolved where the shell stands, its literals where the program runs
        format!(
            "cd {s} && cd {} && python3 ../t02-scratch/edit.py",
            w.top.display()
        ),
    ] {
        let got = w.bash(&cmd);
        assert!(
            refused(&got, "a shell write of l7r/x/a.py"),
            "{cmd}: {got:?}"
        );
    }
    for cmd in [
        on_disk("read.py", "print(open('l7r/x/a.py').read())"),
        on_disk(
            "out.py",
            "t = open('l7r/x/a.py').read()\nopen('/tmp/t02-o', 'w').write(t)",
        ),
        written(
            "join.py",
            "import pathlib\nroot = pathlib.Path('.')\nhook = (root / 'scripts' / 'house-style-hooks.sh').read_text()\nopen('/tmp/t02-o', 'w').write(hook)",
        ),
        format!("python3 $S/walk.py; python3 {s}/absent.py"),
        format!("python3 -m json.tool {s}/edit.py"),
        format!("python3 -c 'print(1)' {s}/edit.py"),
        // run where its relative literal lands outside the tree
        format!("cd {s} && python3 edit.py"),
    ] {
        let got = w.bash(&cmd);
        assert!(got.is_empty(), "{cmd}: {got:?}");
    }
}

// 467 T36 (467 T11's flaw in the shared reader): a running gate reads a Python program's code, not its strings or comments - a
// tracked file's path quoted inside another string, or in a comment, is no write of it; the same path written stays refused.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_running_gate_reads_a_programs_code_not_a_path_it_quotes() {
    let w = world("t36-quoted");
    std::fs::write(w.top.join("l7r/x/a.py"), "a\n").unwrap();
    w.make(62, "make", "done", &w.top);
    let py = |body: &str| format!("python3 - <<'EOF'\n{body}\nEOF");
    let mut wrong: Vec<String> = [
        py("open('/tmp/t36-gw', 'w').write(\"see open('l7r/x/a.py','w')\")"),
        py("m = \"p='l7r/x/a.py'\"\nopen('/tmp/t36-gw', 'w').write(m)"),
        py("open('/tmp/t36-gw', 'w').write('x')  # not open('l7r/x/a.py','w')"),
        "python3 -c \"open('/tmp/t36-gw','w').write('x = open(\\\"l7r/x/a.py\\\", \\\"w\\\")')\""
            .to_owned(),
    ]
    .into_iter()
    .filter_map(|cmd| {
        let got = w.bash(&cmd);
        (!got.is_empty()).then(|| format!("{cmd}: {got:?}"))
    })
    .collect();
    let written = py("open('l7r/x/a.py', 'w').write(\"see 'README.md'\")  # a note");
    let got = w.bash(&written);
    if !refused(&got, "a shell write of l7r/x/a.py") {
        wrong.push(format!("{written}: {got:?}"));
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}

// 467 T17 (found by 451 T118, measured 2026-11-21: t79's stdin probe, the three names T118's readings left): a running gate lets
// through a directory only read through an f-string join beside the program's computed writes (`FX`'s `open(f"{FX}/x.json")`), a
// copy's source (`shutil.copytree("scripts", d)`, T33's window#68 and #69), a tempfile's dotted affix (`prefix="run."`) and an
// argument of a local wrapper of subprocess (`git = lambda *a: subprocess.run(["git", *a])`, `git(.., "add", ".gitignore")`) - and
// still refuses the directory's f-string written, a copy's literal destination, a literal opened by that name, and a lambda that
// writes its argument.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_running_gate_lets_through_t79s_three_names() {
    let w = world("t17");
    std::fs::create_dir_all(w.top.join("tests/hooks/fixtures")).unwrap();
    std::fs::create_dir_all(w.top.join("scripts/hooks")).unwrap();
    std::fs::write(w.top.join(".gitignore"), "build/\n").unwrap();
    w.make(62, "make", "done", &w.top);
    let py = |body: &str| format!("python3 - <<'EOF'\n{body}\nEOF");
    let mut wrong = Vec::new();
    let head = "import json, os, shutil, subprocess, tempfile, pathlib\nMAIN = '/tmp/t79/main'\nout = os.path.join(MAIN, 'o')\n";
    for cmd in [
        py(&format!("{head}FX = 'tests/hooks/fixtures'\nd = json.load(open(f\"{{FX}}/x.json\"))\ne = open(f'{{FX}}/y.json', 'r').read()\nopen(f\"{{MAIN}}/.gitignore\", \"w\").write('x')\nopen(out, \"w\").write(str(d))")),
        py(&format!("{head}d = pathlib.Path(tempfile.mkdtemp())\nshutil.copytree(\"scripts\", d / 's')\n(d / \"hm_house.py\").write_text('x')")),
        py(&format!("{head}t = tempfile.mkdtemp(prefix=\"run.\", dir=\"/tmp/t79\")\nopen(out, 'w').write(t)")),
        py(&format!("{head}git = lambda *a: subprocess.run([\"git\", *a], check=True)\ngit(\"-C\", MAIN, \"add\", \".gitignore\")\nopen(out, 'w').write('x')")),
    ] {
        let got = w.bash(&cmd);
        if !got.is_empty() {
            wrong.push(format!("refused: {cmd}: {got:?}"));
        }
    }
    for (cmd, file) in [
        (
            py(&format!("{head}FX = 'tests/hooks/fixtures'\nopen(f\"{{FX}}/x.json\", 'w').write('x')\nopen(out, 'w')")),
            "tests/hooks/fixtures",
        ),
        (
            py(&format!("{head}FX = 'tests/hooks/fixtures'\nshutil.rmtree(FX)\nopen(out, 'w')")),
            "tests/hooks/fixtures",
        ),
        (
            py(&format!("{head}shutil.copytree('/tmp/t79/s', 'scripts')\nshutil.copy(out, 'l7r/x/a.py')")),
            "scripts",
        ),
        (
            py(&format!("{head}t = tempfile.mkdtemp(prefix=\"run.\")\nopen('run.py', 'w').write(t)")),
            "run.py",
        ),
        (
            py(&format!("{head}put = lambda p: open(p, 'w').write('x')\nput('l7r/x/a.py')")),
            "l7r/x/a.py",
        ),
    ] {
        let got = w.bash(&cmd);
        let words = format!("a shell write of {file}");
        if !refused(&got, &words) {
            wrong.push(format!("passed: {cmd}: {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

// 467 T45 (lane-73's review of 467 T02): T02's script route landed before 467 T17, so a script file carried the stdin route's known
// false refusals; replayed 2026-12-02 over the shapes T17, 451 T118 and T02 pinned from stdin (the corpora of T33's window, T93 and
// T51's `/tmp` stand-ins are gone), each run as a script on disk and as one the command writes - window#68 and #69's copy into a
// temporary directory, window#305 and #309's read through a join and `"gm-request.md" in path`, t67's argv list run, a dotted word
// tested, a directory listed or read through an f-string, a tempfile's affix and a lambda wrapping git - each let through, and their
// writing twins refused.
// Asserts GATE_PREFLIGHT_FIRST.tree_still.
#[test]
fn a_running_gate_reads_t17s_and_t118s_shapes_from_a_script_file() {
    let w = world("t45-script");
    std::fs::create_dir_all(w.top.join("tests/hooks/fixtures")).unwrap();
    std::fs::create_dir_all(w.top.join("scripts/hooks")).unwrap();
    std::fs::write(w.top.join(".gitignore"), "build/\n").unwrap();
    w.make(63, "make", "done", &w.top);
    let scratch = w.top.parent().unwrap().join("t45-scratch");
    std::fs::create_dir_all(&scratch).unwrap();
    let s = scratch.display().to_string();
    let fx = w.file("tests/hooks/fixtures");
    let head = "import json, os, shutil, subprocess, tempfile, pathlib\nMAIN = '/tmp/t79/main'\nout = os.path.join(MAIN, 'o')\n";
    // each body run from a script on disk, and from one the command writes before it runs it
    let runs = |n: usize, body: &str| {
        std::fs::write(scratch.join(format!("d{n}.py")), body).unwrap();
        [
            format!("cd {} && python3 {s}/d{n}.py", w.top.display()),
            format!("cat > {s}/c{n}.py <<'EOF'\n{body}\nEOF\npython3 -u {s}/c{n}.py"),
        ]
    };
    let mut wrong = Vec::new();
    let through = [
        // window#68, #69 (467 T17)
        format!("{head}d = pathlib.Path(tempfile.mkdtemp())\nshutil.copytree(\"scripts\", d / 's')\n(d / \"hm_house.py\").write_text('x')"),
        // window#305, #309 (451 T118, 467 T02's baseline)
        "import pathlib\nroot = pathlib.Path('.')\nhook = (root / 'scripts' / 'house-style-hooks.sh').read_text()\nfor path in ['a']:\n    if \"gm-request.md\" in path:\n        pass\nopen('/tmp/t45-o', 'w').write(hook)".to_owned(),
        // T93's t67 `corpus.py`, `resid.py`, the fixtures (451 T118)
        "import subprocess\nold = ['scripts/gates/l7r-gate.sh', '--only', 'x']\nnew = ['scripts/hooks/l7r-guard.sh']\na = subprocess.run(old, input=d)\nv = [subprocess.run(g) for g in (old, new)]\nopen('/tmp/t45-o', 'w').write(a)".to_owned(),
        "if 'plan.md' in cmd and 'static.log' not in t and s.endswith(('.log', '.out')): pass\nAB = {\"e.g\", \"i.e\"}\nopen('/tmp/t45-o', 'w')".to_owned(),
        "import os\nd = 'tests/hooks/fixtures'\nn = len(os.listdir(d))\nopen('/tmp/t45-o', 'w').write(str(n))".to_owned(),
        format!("import json\nFX = '{fx}'\nd = json.load(open(f\"{{FX}}/a.json\"))\nopen('/tmp/t45-o', 'w').write(d)"),
        // t79's three names (467 T17)
        format!("{head}FX = 'tests/hooks/fixtures'\nd = json.load(open(f\"{{FX}}/x.json\"))\nopen(f\"{{MAIN}}/.gitignore\", \"w\").write('x')\nopen(out, \"w\").write(str(d))"),
        format!("{head}t = tempfile.mkdtemp(prefix=\"run.\", dir=\"/tmp/t79\")\nopen(out, 'w').write(t)"),
        format!("{head}git = lambda *a: subprocess.run([\"git\", *a], check=True)\ngit(\"-C\", MAIN, \"add\", \".gitignore\")\nopen(out, 'w').write('x')"),
    ];
    for (n, body) in through.iter().enumerate() {
        for cmd in runs(n, body) {
            let got = w.bash(&cmd);
            if !got.is_empty() {
                wrong.push(format!("refused: {cmd}: {got:?}"));
            }
        }
    }
    let writes = [
        ("import pathlib\nroot = pathlib.Path('.')\n(root / 'scripts' / 'house-style-hooks.sh').write_text('x')".to_owned(), "scripts/house-style-hooks.sh"),
        (format!("{head}shutil.copytree('/tmp/t79/s', 'scripts')"), "scripts"),
        (format!("{head}FX = 'tests/hooks/fixtures'\nopen(f\"{{FX}}/x.json\", 'w').write('x')\nopen(out, 'w')"), "tests/hooks/fixtures"),
        (format!("{head}put = lambda p: open(p, 'w').write('x')\nput('l7r/x/a.py')"), "l7r/x/a.py"),
    ];
    for (n, (body, file)) in writes.iter().enumerate() {
        for cmd in runs(n + through.len(), body) {
            let got = w.bash(&cmd);
            if !refused(&got, &format!("a shell write of {file}")) {
                wrong.push(format!("passed: {cmd}: {got:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}
