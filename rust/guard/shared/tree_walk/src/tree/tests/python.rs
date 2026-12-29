// A Python program judged a read or a write, given by `-c`, in a file or on stdin.

use super::*;

// Asserts SESSION_WRITES_IN_OWN_TREE.program_judged.
#[test]
fn the_walk_judges_a_python_program_a_read_or_a_write() {
    let (_dir, m, _c) = mirror("python");
    let h = "/home/u";
    // a program that only reads stays a target marked "read" (its own `;` and `|` do not split the walk), while one that can
    // write and an unquoted one are "shell"; the flags before `-c` and a minor version are read through
    // The shell stands in the test's own empty directory: the walk reads the file a `cat p.py` names, and `/tmp` is every session's.
    let hows = |cmd: &str| -> Vec<&'static str> {
        walk_judged(cmd, Some(&m), &m, h)
            .targets
            .iter()
            .map(|t| t.how)
            .collect()
    };
    assert_eq!(
        hows("python3 -c \"import sys; print(sys.argv | 1)\" a && python3 -c 'x'"),
        ["read", "read"]
    );
    assert_eq!(hows("python3 -c 'open(\"x\", \"w\")'"), ["shell"]);
    assert_eq!(hows("python3 -c x"), ["shell"]);
    assert_eq!(
        hows("python3 -I -c 'print(1)'; python3.12 -W ignore -Xdev -Ic 'open(\"x\", \"w\")'"),
        ["read", "shell"]
    );
    assert_eq!(
        hows("/usr/bin/python3 -B -c \"open('o', 'a')\"; python3 -W -c 'x'"),
        ["shell"]
    );
    assert!(hows("python3 -m json.tool x; python3 --version; python3 - <<<x").is_empty());
    assert!(walk("python3 x.py", Some(&m), &m, h).targets.is_empty());
    // a stdin program is judged by its own body. A `-c` read beside one the walk can read is a read; beside one it cannot read (a
    // missing file, any other upstream) it counts as a write where the shell stands
    let heredoc =
        "python3 - <<'PY'\nimport pathlib\np = pathlib.Path('x'); p.write_text('y')\nPY\n";
    assert_eq!(hows(heredoc), ["shell"]);
    assert_eq!(
        hows(&format!("{heredoc}python3 -c 'print(1)'")),
        ["shell", "read"]
    );
    assert_eq!(
        hows("python3 -c 'print(1)'; python3 <<EOF\nprint(2)\nEOF"),
        ["read"]
    );
    for cmd in [
        "python3 -c 'print(1)' && cat p.py | python3 -u",
        "python3 -c 'print(1)'; python3 -I - a < p.py",
    ] {
        assert_eq!(hows(cmd), ["shell"], "{cmd}");
    }
    assert_eq!(
        hows("python3 -c 'import sys; print(sys.stdin.read())' <<EOF\ndata\nEOF"),
        ["read"]
    );
    assert_eq!(
        hows("python3 -m json.tool <<EOF\n{}\nEOF\npython3 -c 'print(1)'; python3 --version"),
        ["read"]
    );
}

// Asserts SESSION_WRITES_IN_OWN_TREE.program_judged.
#[test]
fn the_walk_judges_a_python_program_run_from_stdin() {
    let (dir, m, _c) = mirror("stdin");
    let h = "/home/u";
    let hows = |cmd: &str| -> Vec<&'static str> {
        walk_judged(cmd, Some(&m), &m, h)
            .targets
            .iter()
            .map(|t| t.how)
            .collect()
    };
    // a heredoc's body is judged as a `-c` program is: a writer is a write where the shell stands, a reader is no target, and a
    // `-c` read beside a reader is a read
    let writer = "python3 - <<'PY'\nimport pathlib\np = pathlib.Path('x'); p.write_text('y')\nPY\n";
    let reader =
        "python3 - a.html <<'PY'\nimport sys, re\nprint(len(open(sys.argv[1]).read()))\nPY\n";
    assert_eq!(hows(writer), ["shell"]);
    let w = walk_judged(writer, Some(&m), &m, h);
    assert_eq!(w.targets[0].segment, "python3 -  <<BODY");
    assert_eq!(w.targets[0].head, "python3 -  <<BODY");
    // the head drops the `VAR=value` prefixes, however long, and keeps the wrappers and `timeout`'s duration, so the command
    // shows where the segment's 120 characters end inside a prefix
    let long = format!("A={} env B=1 timeout 60 make x > out.log", "a".repeat(130));
    let w = walk_judged(&long, Some(&m), &m, h);
    assert!(!w.targets[0].segment.contains("make"));
    assert_eq!(w.targets[0].head, "env timeout 60 make x > out.log");
    assert_eq!(super::super::command_head("A=1 B=2"), "");
    // the head is not cut: a `git -C <long path> worktree remove` keeps its verb past 120 characters
    let deep = format!("git -C /{} worktree remove --force /x", "d/".repeat(70));
    assert!(super::super::command_head(&deep).ends_with("worktree remove --force /x"));
    // the guards that read `walk`'s paths, house style among them, see no stdin program
    assert!(walk(writer, Some(&m), &m, h).targets.is_empty());
    assert!(hows(reader).is_empty());
    assert_eq!(hows(&format!("{reader}python3 -c 'print(1)'")), ["read"]);
    assert_eq!(
        hows(&format!("{writer}python3 -c 'print(1)'")),
        ["shell", "read"]
    );
    assert_eq!(
        hows(&format!("cat <<'PY' > n.py\nopen('o', 'w')\nPY\n{reader}")),
        ["shell"]
    );
    for (cmd, want) in [
        ("python3 <<EOF\nprint(1)\nEOF", &[][..]),
        ("python3 -I <<-EOF\n\tprint(1)\n\tEOF", &[]),
        // an unquoted delimiter: the shell expands the body first, a quoted one (`'EOF'`, `"EOF"`, `\EOF`) leaves it literal
        ("python3 <<EOF\nprint('$(rm f)')\nEOF", &["shell"]),
        ("python3 <<EOF\nprint(`rm f`)\nEOF", &["shell"]),
        ("python3 <<EOF\n$CODE\nEOF", &["shell"]),
        ("python3 <<EOF\nprint('$HOME')\nEOF", &[]),
        // in a heredoc `\"` is two characters, so this `$X` stands inside the literal
        ("python3 <<EOF\nprint(\"a\\\"$X\")\nEOF", &[]),
        ("python3 <<'EOF'\nprint('$(rm f)')\nEOF", &[]),
        ("python3 <<\"EOF\"\nprint(`x`)\nEOF", &[]),
        ("python3 <<\\EOF\n$CODE\nEOF", &[]),
        ("python3 - <<'PY' | tee out.txt\nprint(1)\nPY", &["shell"]),
        // a pipe from `cat` of a heredoc or a readable file is the program; any other source is not judged
        ("cat <<'PY' | python3\nopen('o', 'w')\nPY", &["shell"]),
        ("cat <<'PY' | python3 -u\nprint(1)\nPY", &[]),
        ("python3 < $D/w.py", &[]),
    ] {
        assert_eq!(hows(cmd), want, "{cmd}");
    }
    std::fs::create_dir_all(format!("{m}/karo")).unwrap();
    std::fs::create_dir_all(format!("{m}/sub")).unwrap();
    for (f, body) in [
        ("w.py", "open('o', 'w')\n"),
        ("r.py", "print(1)\n"),
        ("sub/w.py", "import os; os.remove('f')\n"),
    ] {
        std::fs::write(format!("{m}/{f}"), body).unwrap();
    }
    for (cmd, want) in [
        ("python3 - <<'PY'\nimport karo\nPY", &["shell"][..]),
        ("cat w.py | python3", &["shell"]),
        ("cat r.py | python3 -", &[]),
        ("cat -- r.py | python3", &[]),
        ("python3 < w.py", &["shell"]),
        ("python3 - x <r.py", &[]),
        ("D=sub; python3 < $D/w.py", &["shell"]),
        ("python3 < sub", &[]),
    ] {
        assert_eq!(hows(cmd), want, "{cmd}");
    }
    // a program the walk cannot read - a variable, a missing file, a directory, any other upstream - is no target of its own, but
    // a `-c` read beside it counts as a write where the shell stands
    for cmd in [
        "echo \"$CODE\" | python3",
        "python3 <<<\"$CODE\"",
        "python3 < missing.py",
        "python3 < sub",
        "cat a.py b.py | python3",
        "curl -s u | python3 -",
    ] {
        assert!(hows(cmd).is_empty(), "{cmd}");
        let beside = format!("{cmd}; python3 -c 'print(1)'");
        assert_eq!(hows(&beside), ["shell"], "{cmd}");
    }
    drop(dir);
}

// A Python write carries the program it comes from, so a guard can read which files its body names. Any other write carries none.
#[test]
fn a_python_write_carries_its_program() {
    let (_d, m, _c) = mirror("program");
    let h = "/home/u";
    let programs = |cmd: &str| -> Vec<Option<String>> {
        walk_judged(cmd, Some(&m), &m, h)
            .targets
            .into_iter()
            .map(|t| t.program.map(|p| p.trim_end().to_owned()))
            .collect()
    };
    let body = "open('a.rs','w').write('x')";
    assert_eq!(
        programs(&format!("python3 - <<'EOF'\n{body}\nEOF")),
        [Some(body.to_owned())]
    );
    assert_eq!(
        programs(&format!("python3 -c \"{body}\" > /tmp/log")),
        [Some(body.to_owned()), None]
    );
    assert_eq!(
        programs(&format!("cat <<'EOF' | python3\n{body}\nEOF")),
        [Some(body.to_owned())]
    );
    assert_eq!(programs("echo x > /tmp/a; sed -i s/a/b/ f"), [None, None]);
    assert!(
        walk(&format!("python3 - <<'EOF'\n{body}\nEOF"), Some(&m), &m, h)
            .targets
            .is_empty()
    );
}
