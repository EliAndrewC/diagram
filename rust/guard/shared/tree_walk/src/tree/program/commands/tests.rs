// The command lines read from a program.

use super::commands;

// Would catch: a command line a program runs not read, or read with a word lost, moved or made up (S2801).
// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn a_program_s_command_lines_are_read() {
    for (body, want) in [
        ("print('rm a')", &[][..]),
        ("os.system('rm a')", &["rm a"]),
        ("os.system('rm a')\nos.system('rm a')", &["rm a"]),
        ("os.system('rm a'", &[]),
        ("os.system()", &[]),
        ("ecosystem('rm a')\nrun('rm a')", &[]),
        ("run(args='rm a', shell=True)", &["rm a"]),
        ("run('rm a', shell=False)", &[]),
        ("run(['rm a', 'b'], shell=True)", &["rm a"]),
        ("run([], shell=True)", &[]),
        // an argv
        (
            "run(['rm', '-r', 'a b', \"it's\", ''])",
            &["rm -r 'a b' 'it'\\''s' ''"],
        ),
        ("run(('rm', 'a'))", &["rm a"]),
        ("run((['rm', 'a']))", &["rm a"]),
        ("run(['env', 'A=b', '/bin/bash', '-lc', 'rm a'])", &["rm a"]),
        ("run(['bash', 'a.sh'])", &["bash a.sh"]),
        ("run(['bash', '-c'])", &["bash -c"]),
        (
            "run(['rm', x, ['b'], f(1)])",
            &["rm $UNREAD/_ $UNREAD/_ $UNREAD/_"],
        ),
        (
            "run(['rm', x + ' \"b\\\\'])",
            &["rm \"$UNREAD/_ \\\"b\\\\\""],
        ),
        // unpacked, summed, split
        ("run([*pre, 'rm', *more, 'a'])", &["rm $UNREAD/_ a"]),
        ("pre = ['nice']\nrun([*pre, 'rm', 'a'])", &["nice rm a"]),
        ("run(['rm'] + ['a'] + more)", &["rm a $UNREAD/_"]),
        ("run('rm a'.split())", &["rm a"]),
        ("run(shlex.split('rm \"a\"'))", &["rm a"]),
        ("run(['rm'].split())", &["rm"]),
        // names
        ("S = 'rm'\nc = [S, 'a']\nrun(c)", &["rm a"]),
        ("c = ['cp', 'a']\nc.append(d)\nrun(c)", &["cp a $UNREAD/_"]),
        ("c = 'rm a'\nc = 'rm b'\nos.system(c)", &["$UNREAD/_"]),
        ("c = c\nos.system(c)", &["$UNREAD/_"]),
        ("run(['rm', str(Path('a')), str()])", &["rm a $UNREAD/_"]),
        ("run(['rm', shlex.split()])", &["rm $UNREAD/_"]),
        // strings
        ("os.system('rm ' 'a' + ' b')", &["rm a b"]),
        ("os.system('rm %s' % 'a')", &["rm %s"]),
        ("os.system('''rm a\nrm b''')", &["rm a\nrm b"]),
        ("os.system('a\\n\\t\\\\\\'\\\n\\d')", &["a\n\t\\'\\d"]),
        ("os.system(r'a\\n')", &["a\\n"]),
        ("os.system('rm a)", &[]),
        (
            "d = 'x'\nl = ['y']\nos.system(f'rm {d}/a {l} {d.b} {{}}')",
            &["rm x/a $UNREAD/_ $UNREAD/_ {}"],
        ),
        ("os.system(f'rm {d')", &["rm $UNREAD/_"]),
        // where it runs
        ("run(['rm', 'a'], cwd='/b c')", &["cd '/b c'\nrm a"]),
        ("run(['rm', 'a'], cwd=d)", &["cd $UNREAD/_\nrm a"]),
        ("run(['rm', 'a'], cwd=[d])", &["cd $UNREAD/_\nrm a"]),
        // through a function of its own
        (
            "def sh(c, *, d='.'):\n    run(c, shell=True, cwd=d)\nsh('rm a', d='/b')\nsh('rm c')",
            &[
                "cd $UNREAD/_\n$UNREAD/_",
                "cd /b\nrm a",
                "cd $UNREAD/_\nrm c",
            ],
        ),
        ("def f(c):\n    print(c)\nf('rm a')\nos.system('b')", &["b"]),
        (
            "def g(c): os.system(c)\ndef f(c):\n    g(c)\nf('rm a')",
            &["$UNREAD/_"],
        ),
        (
            "sh = lambda c, d='.': run(c, shell=True, cwd=d)\nsh('rm a', '/b')",
            &["cd $UNREAD/_\n$UNREAD/_", "cd /b\nrm a"],
        ),
        ("sh = lambda c\nlambdas = 1\nos.system('b')", &["b"]),
        // a directory the program makes is scratch, and one it goes to is where what follows runs
        (
            "d = tempfile.mkdtemp(prefix='a')\nos.system(f'cp a {d}/b')",
            &["cp a /tmp/made-by-the-program/b"],
        ),
        (
            "d = mkdtemp(dir='b')\nos.system(f'rm {d}')",
            &["rm $UNREAD/_"],
        ),
        (
            "t = TemporaryDirectory()\nrun(['rm', 'a'], cwd=t.name)",
            &["cd /tmp/made-by-the-program\nrm a"],
        ),
        (
            "with TemporaryDirectory() as d:\n    run(['rm', 'a'], cwd=d)",
            &["cd /tmp/made-by-the-program\nrm a"],
        ),
        (
            "with open('x') as d:\n    run(['rm', d])",
            &["rm $UNREAD/_"],
        ),
        (
            "os.system('rm a')\nos.chdir('b')\nos.chdir('c')\nos.system('rm d')",
            &["rm a", "cd b\ncd c\nrm d"],
        ),
        (
            "d = mkdtemp()\nr = os.path.join(d, 'a')\nrun(['rm', 'b'], cwd=r)",
            &["cd /tmp/made-by-the-program/a\nrm b"],
        ),
        (
            "d = Path(mkdtemp())\nr = d / 'a'\nos.system(f'rm {r}/b')",
            &["rm /tmp/made-by-the-program/a/b"],
        ),
        ("os.system('rm ' + str(Path(x, [y], '/a')))", &["rm /a"]),
        (
            "d = mkdtemp()\nd = mkdtemp()\nos.system(f'rm {d}/b')",
            &["rm /tmp/made-by-the-program/b"],
        ),
        (
            "d = mkdtemp()\nd = 'a'\nos.system(f'rm {d}')",
            &["rm $UNREAD/_"],
        ),
        (
            "os.system('rm ' + os.path.join('a', [b]))",
            &["rm a/$UNREAD/_"],
        ),
    ] {
        assert_eq!(commands(body), want, "{body}");
    }
}
