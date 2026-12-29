// What a program does that can change a file's text, and what only looks so.

use super::changes_files;

// The parts of a real counting script (S862's `count.py`) that made it a writer to `only_reads`.
const COUNTS: &str = r#"import json, os, re, subprocess, sys
# it writes no file; os.remove is only named here
def g(*a):
    return subprocess.run(["git", "-C", T, *a], capture_output=True, text=True).stdout
for m in g("ls-files", "Makefile").split():
    t = json.load(open(f"{T}/{m}", "rb"))
    log = open(re.sub(r" .*", "", m), errors="replace").read()
print("the read files it moved", f"{{moved}} {len(t)} moved", m.replace("a", "b"))
"#;

fn at_tmp(body: &str) -> bool {
    changes_files(body, Some("/no/such/dir"))
}

// Would catch: a script that only counts called a writer again, for a word it prints, its own git or a string's `replace`.
#[test]
fn a_program_that_only_reads_changes_no_file() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    assert!(!at_tmp(COUNTS));
    for body in [
        "print('''a moved\nfile's copy''')",
        "print('it\\'s moved')",
        "print(F'{{copy}} {n:>{w}} copy')",
        "import subprocess\nsubprocess.run(['grep', 'x', 'a'], check=True)",
        "re.compile('a write')",
        "x = 1 + \\\n  2",
        "print('open(p, \"w\") is quoted')",
        "open(open('a').read())",
        "s.replace('a')",
        "# a write",
        "import subprocess\nsubprocess.run(['git', '-C', t, 'worktree', 'list'])",
    ] {
        assert!(!at_tmp(&format!("import re\n{body}")), "{body}");
    }
    assert!(!changes_files("print('moved')", None));
}

// Would catch: a write let through because the reading of what is text, a string's replace or a git took it for one of them.
#[test]
fn every_write_beside_a_read_is_still_seen() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for line in [
        "open('Makefile', 'w')",
        "open(p, mode)",
        "open('Makefile', mode='a')",
        "p.open('w')",
        "print(x, file=open(p, 'w'))",
        "open(open('a').read(), 'w')",
        "open(open('a', 'w').name)",
        "p.write_text(s)",
        "print(f\"{p.write_text(s)}\")",
        "print(f'''{n} {p.write_text('x')}''')",
        "os.replace(a, b)",
        "replace(a, b)",
        "p.replace(b)",
        "import os as o; o.replace(a, b)",
        "os.remove(p)",
        "eval(x)",
        "methodcaller('write_text', s)(p)",
        "locals()['o'](p)",
        "subprocess.run(['sed', '-i', 's/a/b/', 'Makefile'])",
        "subprocess.run('git log', shell=True)",
        "subprocess.run(['git', 'log'], shell=True)",
        "subprocess.run(['git', 'log'], stdout=open(p, 'w'))",
        "subprocess.run([])",
        "subprocess.run()",
        "subprocess.run(['git'] + a)",
        "from . import x",
    ] {
        assert!(at_tmp(&format!("{COUNTS}{line}\n")), "{line}");
    }
    // a git that writes the tree or a file it names, wherever the program spells it
    for call in [
        "g('checkout', '--', 'Makefile')",
        "g(*'restore Makefile'.split())",
        "g('switch', 'main')",
        "g('bisect', 'reset')",
        "g('read-tree', '-u', 'HEAD')",
        "g('checkout-index', '-f', 'Makefile')",
        "g('sparse-checkout', 'disable')",
        "g('diff', '--output=Makefile')",
        "g('-c', 'alias.x=!rm Makefile', 'x')",
    ] {
        assert!(at_tmp(&format!("{COUNTS}{call}\n")), "{call}");
    }
}

// Would catch: a program the shell rewrites before Python reads it judged by a text Python never sees, or a module of the tree's own,
// which can write anything, taken for a library.
#[test]
fn a_program_not_wholly_seen_may_change_a_file() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for body in [
        "x = $X",
        "x = `a`",
        r#"open(\"Makefile\", \"w\")"#,
        "print('moved",
        "x = '''a\nopen(p, 'w')\n",
    ] {
        assert!(at_tmp(body), "{body}");
    }
    assert!(changes_files("import json", None));
    let d = karo_os::tempdir::TempDir::new("py-files");
    std::fs::write(d.join("own.py"), "").unwrap();
    assert!(changes_files("import own", d.to_str()));
    assert!(!changes_files("import json", d.to_str()));
}
