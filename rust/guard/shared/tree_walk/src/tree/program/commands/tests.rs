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
        ("c = 'rm a'\nc = 'rm b'\nos.system(c)", &["rm b"]),
        ("c = c\nos.system(c)", &["$UNREAD/_"]),
        ("run(['rm', str(Path('a')), str()])", &["rm a $UNREAD/_"]),
        ("run(['rm', shlex.split()])", &["rm $UNREAD/_"]),
        // strings
        ("os.system('rm ' 'a' + ' b')", &["rm a b"]),
        ("os.system('rm %s' % 'a')", &["rm a"]),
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
        ("d = mkdtemp()\nd = 'a'\nos.system(f'rm {d}')", &["rm a"]),
        (
            "os.system('rm ' + os.path.join('a', [b]))",
            &["rm a/$UNREAD/_"],
        ),
    ] {
        assert_eq!(commands(body), want, "{body}");
    }
}

// Would catch: a loop's words, an `exec`, a line the program builds or a name bound twice not read, the forms S2801 left (S2810).
// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn the_forms_a_program_spells_a_command_in_are_read() {
    for (body, want) in [
        // loops
        (
            "for f in ['a', 'b']:\n    run(['rm', f])",
            &["rm a", "rm b"][..],
        ),
        (
            "for f in ['a']: run(['rm', f])\nrun(['ls', f])",
            &["rm a", "ls $UNREAD/_"],
        ),
        (
            "l = ['a']\nfor f in l:\n    os.system('rm ' + f)",
            &["rm a"],
        ),
        (
            "for f in 'a b'.split():\n    os.system(f'rm {f}')",
            &["rm a", "rm b"],
        ),
        (
            "[run(['rm', f]) for f in ['a', 'b'] if f]",
            &["rm a", "rm b"],
        ),
        (
            "list(run(['rm', f, g]) for f in ['a'] for g in ['b'])",
            &["rm a b"],
        ),
        (
            "for a, b in [('x', 'y'), ('z', 'w')]:\n    run(['mv', a, b])",
            &["mv x y", "mv z w"],
        ),
        (
            "p = [('x',)]\nfor (a, b) in p:\n    run(['mv', a, b])",
            &["mv x $UNREAD/_"],
        ),
        (
            "for a, b in glob(x):\n    run(['rm', a])",
            &["rm $UNREAD/_"],
        ),
        ("for f in glob(x):\n    run(['rm', f])", &["rm $UNREAD/_"]),
        (
            "for i, f in enumerate(['a', 'b']):\n    run(['rm', i, f])",
            &["rm $UNREAD/_ a", "rm $UNREAD/_ b"],
        ),
        (
            "for a, b in zip(['x', 'z'], ['y', 'w']):\n    run(['mv', a, b])",
            &["mv x y", "mv z w"],
        ),
        (
            "for a, b, c in zip(['x'], g()):\n    run(['mv', a, b, c])",
            &["mv x $UNREAD/_ $UNREAD/_"],
        ),
        ("for f in []:\n    run(['rm', f])", &["rm $UNREAD/_"]),
        (
            "def d(fs):\n    for f in fs:\n        run(['rm', f])\nd(['a', 'b'])",
            &["rm $UNREAD/_", "rm a", "rm b"],
        ),
        (
            "for f in ['a']:\n    pass\nf = 'b'\nrun(['rm', f])",
            &["rm b"],
        ),
        ("for f in ['a']\nrun(['rm', 'x'])", &["rm x"]),
        ("[x for x]\nrun(['rm', 'x'])", &["rm x"]),
        // exec and spawn
        ("os.execv('/bin/rm', ['x', '-r', 'a'])", &["/bin/rm -r a"]),
        ("os.execvp('rm', ['rm', '-r', 'a'])", &["rm -r a"]),
        ("os.execvpe('rm', [], env)", &["rm"]),
        ("os.execve('rm', argv, env)", &["rm $UNREAD/_"]),
        ("os.execlp('rm', 'rm', '-r', 'a')", &["rm -r a"]),
        ("os.execle('/bin/rm', 'rm', 'a', env)", &["/bin/rm a"]),
        ("os.execl(['x'], 'rm', *a)", &["$UNREAD/_ $UNREAD/_"]),
        ("os.spawnvp(os.P_WAIT, 'rm', ['rm', 'a'])", &["rm a"]),
        ("os.spawnl(os.P_WAIT, '/bin/rm', 'rm', 'a')", &["/bin/rm a"]),
        (
            "os.posix_spawn('/bin/rm', ['rm', 'a'], env)",
            &["/bin/rm a"],
        ),
        ("os.execv()", &[]),
        (
            "asyncio.create_subprocess_exec('rm', 'a', cwd='/b')",
            &["cd /b\nrm a"],
        ),
        ("asyncio.create_subprocess_exec()", &[]),
        ("asyncio.create_subprocess_shell('rm a')", &["rm a"]),
        ("pty.spawn(['rm', 'a'])", &["rm a"]),
        // built lines
        ("os.system('rm {}'.format('a'))", &["rm a"]),
        (
            "os.system('rm {1} {0:s} {n} {{}} {m} {}'.format('a', 'b', n='c'))",
            &["rm b a c {} $UNREAD/_ a"],
        ),
        (
            "os.system('rm %s %-3s %% %(n)s %s' % ('a', 'b'))",
            &["rm a b % $UNREAD/_ $UNREAD/_"],
        ),
        ("os.system('rm %s' % p)", &["rm $UNREAD/_"]),
        ("os.system(' '.join(['rm', '-r', 'a']))", &["rm -r a"]),
        ("os.system('; '.join(['rm a'] + ['ls']))", &["rm a; ls"]),
        ("os.system(' '.join(x))", &["$UNREAD/_"]),
        ("os.system(shlex.join(['rm', 'a b']))", &["rm 'a b'"]),
        ("os.system('rm ' + shlex.quote('a b'))", &["rm 'a b'"]),
        ("os.system('rm {}'.format('a b').strip())", &["rm {}"]),
        ("run('rm {}'.format('a').split())", &["rm a"]),
        // an f-string's expression
        (
            "d = mkdtemp()\nos.system(f'rm {d / \"x\"}')",
            &["rm /tmp/made-by-the-program/x"],
        ),
        (
            "d = 'e'\nos.system(f'rm {os.path.join(d, \"x\")!r:>3}')",
            &["rm e/x"],
        ),
        ("os.system(f'rm {[1]}')", &["rm $UNREAD/_"]),
        // a name bound more than once
        ("c = 'rm a'\nos.system(c)\nc = 'rm b'", &["rm a"]),
        (
            "if x:\n    c = 'rm a'\nelse:\n    c = 'rm b'\nos.system(c)",
            &["rm b", "rm a"],
        ),
        (
            "c = 'ls'\nif x:\n    c = 'rm b'\nos.system(c)",
            &["rm b", "ls"],
        ),
        ("c = 'ls'\nc = c + ' a'\nos.system(c)", &["ls a"]),
        (
            "def f():\n    os.system(c)\nc = 'ls'\nc = 'rm a'",
            &["ls", "rm a"],
        ),
    ] {
        assert_eq!(commands(body), want, "{body}");
    }
}
