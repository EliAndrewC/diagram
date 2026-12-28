// Which paths a program joins from pieces are read as the path the pieces make.

use super::folded;
use crate::tree::program::program_names;

fn guard(p: &str) -> bool {
    p.starts_with("/w/g/a/") && p.ends_with(".rs")
}

fn fold(body: &str) -> Option<String> {
    folded(body, Some("/w"), &guard)
}

// The first guard file the program names as one it could write.
fn named(body: &str) -> Option<String> {
    program_names(body, Some("/w"), true, false, &guard)
}

// Would catch: a guard file written by a path joined from pieces, no one of which names it. The first is the shape S1363 ran on
// 2026-12-27.
#[test]
fn a_written_path_joined_from_pieces_is_named() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for body in [
        "def sub(p, prs):\n    t = open(p).read()\n    open(p, 'w').write(t)\nG = 'g/'\nsub(G + 'a/x.rs', [('b', 'c')])",
        "G = 'g/'\nopen(G + 'a/x.rs', 'w')",
        "G = 'g'\nopen(f'{G}/a/x.rs', 'w')",
        "G = Path('g')\n(G / 'a' / 'x.rs').write_text(t)",
        "G = 'g'\nPath(G, 'a/x.rs').write_text(t)",
        "G = 'g'\nput(os.path.join(G, 'a', 'x.rs')); open(p, 'w')",
        "G = 'g'\n(Path(str(G)) / ('a/' + 'x.rs')).write_text(t)",
        // a root made of an earlier root
        "R = '/w/'\nG = R + 'g/'\nH = G + 'a/'\nopen(H + 'x.rs', 'w')",
        // a computed piece: a loop's name, a name no literal gives, a root bound twice or in a function
        "G = 'g/'\nfor p in ['a/x.rs', 'a/y.rs']: open(G + p, 'w')",
        "G = 'g/'\nfor p, w in [('a/x.rs', 1)]:\n    q = G + p\n    s = open(q).read()\n    open(q, 'w').write(s)",
        "G = 'g/'\nfor n in names(): open(f'{G}a/{n}.rs', 'w')",
        "G = 'g/'\nG = G.strip()\nopen(G + 'a/x.rs', 'w')",
        "def put():\n    G = 'g/'\n    open(G + 'a/x.rs', 'w')",
        "open(D['g/'] + 'a/x.rs', 'w')",
        // a join that reaches a write through a function of the program's own, or a writer that is not followed
        "G = 'g/'\ndef ed(p): put(p)\ndef put(p): open(p, 'w')\nfor n in x: ed(G + f'a/{n}.rs')",
        "G = 'g/'\nput = lambda p: open(p, 'w')\nfor n in x: put(G + f'a/{n}.rs')",
        "G = 'g/'\nfor n in x: shutil.copy(n, G + f'a/{n}.rs')",
        "G = 'g/'\nfor n in x:\n    q = G + f'a/{n}.rs'\n    os.replace(n, q)",
    ] {
        assert!(named(body).is_some_and(|p| guard(&p)), "{body}");
    }
}

// Would catch: a program refused for a joined path it only reads, one it writes elsewhere, or one below a temporary directory.
#[test]
fn a_joined_path_read_or_landing_elsewhere_names_nothing() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for body in [
        "G = 'g/'\ns = open(G + 'a/x.rs').read()\nopen('/tmp/o', 'w').write(s)",
        "G = 'g/'\nfor p in ['a/x.rs']:\n    s = open(G + p).read()\n    open('/tmp/o', 'w').write(s)",
        "G = 'h/'\nopen(G + 'a/x.rs', 'w')",
        "G = 'g/'\nopen(G + 'a/x.txt', 'w')",
        "G = Path('g')\n(G / '/tmp/a/x.rs').write_text(t)",
        // a computed piece in a join that reaches no write: read, looked for, or kept as data
        "G = 'g/'\nget = lambda p: open(p).read()\nfor n in x: s = get(G + f'a/{n}.rs')\nopen('/tmp/o', 'w').write(s)",
        "G = 'g/'\nl = [G + 'a/' + n + '.rs' for n in x]\nopen(o, 'w').write(str(l))",
        "G = 'g/'\nq = glob.glob(G + f'a/{n}.rs')\nopen('/tmp/o', 'w').write(s)",
        "G = 'g/a/x'\nd = [G + '::t.rs']\nput(d)\nopen(o, 'w').write(d)",
        // a path in front of a word is no root of it
        "d = ['g/a/x']\nopen(x + '-y.rs', 'w')",
        "D = tempfile.mkdtemp()\nput(Path(D) / 'a/x.rs', 'g/')\nopen(p, 'w')",
    ] {
        assert_eq!(named(body), None, "{body}");
    }
}

// Would catch: a join misread, so that the program judged is not the one that runs.
#[test]
fn each_join_is_written_as_the_path_it_makes() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for (body, want) in [
        ("p = 'a' + 'b'", "p = 'ab'"),
        ("p = ('a' + 'b').strip()", "p = 'ab'.strip()"),
        ("p = Path('a') / 'b' / '/c'", "p = Path('/c')"),
        ("p = join('a/', 'b')\nq = 1", "p = Path('a/b')\nq = 1"),
        ("f('é', 'a' + 'b')", "f('é', 'ab')"),
        ("G = 'a'\nn = f'{G}b' + f'c'", "G = 'a'\nn = 'abc'"),
    ] {
        assert_eq!(fold(body).as_deref(), Some(want), "{body}");
    }
    // each pass takes the innermost parentheses that hold a join, and no pass goes past its depth
    let deep = format!("p = {}'a' + 'b'{}", "(".repeat(9), ")".repeat(9));
    assert_eq!(fold(&deep).as_deref(), Some("p = ((('ab')))"));
    for body in [
        "n = a / b",
        "n = 4 // 2",
        "s += 'a'",
        "s = 'a'",
        "s = 'a' +",
        "s = 'a' + 'b c'",
        "s = '' + ''",
        "s = x('a', 'b') + (1, 2) + [3]",
        "s = 'a' + b(",
        "s = 'a' + 'b",
        "s = 'a' + (",
        "s = join('a'",
        "s = f'a{b",
        "open(x, 'w')",
    ] {
        assert_eq!(fold(body), None, "{body}");
    }
}

// What `named` gives where a template is no path by itself, so that only the path it makes is judged.
fn made(body: &str) -> Option<String> {
    let whole = |p: &str| guard(p) && !p.contains(['%', '{']);
    program_names(body, Some("/w"), true, false, &whole)
}

// Would catch: a guard file written by a path that `%` or `format` makes, no literal of which names it (S2113).
#[test]
fn a_written_path_made_from_a_template_is_named() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for body in [
        "open('g/%s' % 'a/x.rs', 'w')",
        "for p in ['a/x.rs']: open('g/%s' % p, 'w')",
        "for p in ['a/x.rs']: open('g/{}'.format(p), 'w')",
        "for c, n in x: open('g/a/%s/%s.rs' % (c, n), 'w')",
        "for c, n in x: open('g/a/{}/{}.rs'.format(c, n), 'w')",
        "for n in x: open('g/a/%(n)s.rs' % {'n': n}, 'w')",
        "for n in x: open('g/a/%(n)s.rs' % d, 'w')",
        "for n in x: open('g/a/{:03d}.rs'.format(n), 'w')",
        "for n in x: open('g/a/%03d.rs' % n, 'w')",
        "open('g/a/{}.rs'.format(*x), 'w')",
        // a value that is a whole path of its own
        "G = '/w/g/a'\nfor d in [G]: Path('/x', '{}/x.rs'.format(d)).write_text(t)",
        // the template in a name, joined from pieces, or itself a piece
        "T = 'g/%s'\nfor p in ['a/x.rs']: open(T % p, 'w')",
        "T = 'g/{}'\nfor p in ['a/x.rs']: open(T.format(p), 'w')",
        "G = 'g/'\nfor n in x: open(G + 'a/%s.rs' % n, 'w')",
        "G = 'g/'\nfor n in x: open((G + 'a/%s.rs') % n, 'w')",
        "G = 'g'\nfor n in x: Path(G, 'a/{}.rs'.format(n)).write_text(t)",
        "G = 'g'\nfor n in x: (Path(G) / ('a/%s.rs' % n)).write_text(t)",
        "G = 'g'\nopen('{r}/{p}'.format(p='a/x.rs', r=G), 'w')",
        // a template bound in a function, twice, by a loop, in a dict, or handed to a parameter
        "def f(p): T = 'g/%s'; open(T % p, 'w')\nf('a/x.rs')",
        "def f(p):\n    T = 'g/a/{}.rs'\n    open(T.format(p), 'w')",
        "def f():\n    T = 'g/%s'\n    open(T % 'a/x.rs', 'w')",
        "T = 'g/a/%s.rs'\nif q: T = 'h/%s'\nopen(T % n, 'w')",
        "T = 'h/{}'\nif q: T = 'g/a/{}.rs'\nopen(T.format(n), 'w')",
        "for T in ['h/%s', 'g/a/%s.rs']: open(T % n, 'w')",
        "D = {'h': 'h/{}', 'g': 'g/a/{}.rs'}\nopen(D['g'].format(n), 'w')",
        "def put(t, n): open(t % n, 'w')\nput('g/a/%s.rs', 1)",
        "def put(n, t='/tmp/%s'): open(t % n, 'w')\nput(1, 'g/a/%s.rs')",
        "open(D[k].t.format(n), 'w'); T = 'g/a/{}.rs'",
        // through a function of the program's own, or a writer that is not followed
        "def put(p): open(p, 'w')\nfor n in x: put('g/a/%s.rs' % n)",
        "for n in x: shutil.copy(n, 'g/a/{}.rs'.format(n))",
        "for n in x:\n    q = 'g/a/%s.rs' % n\n    open(q, 'w')",
    ] {
        assert!(made(body).is_some_and(|p| guard(&p)), "{body}");
    }
}

// Would catch: a program refused for a path of a template it only reads, or one that makes a path elsewhere.
#[test]
fn a_templates_path_read_or_landing_elsewhere_names_nothing() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for body in [
        "for n in x: s = open('g/a/%s.rs' % n).read()\nopen('/tmp/o', 'w').write(s)",
        "for n in x: s = open('g/a/{}.rs'.format(n)).read()\nopen('/tmp/o', 'w').write(s)",
        "for n in x: print('g/a/%s.rs' % n)\nopen('/tmp/o', 'w').write(s)",
        "for n in x: open('g/a/%s.txt' % n, 'w')",
        "for n in x: open('h/a/{}.rs'.format(n), 'w')",
        "for n in x: open('/tmp/%s.rs' % n, 'w')",
        // a name's own template is the one it holds, and arithmetic holds none
        "def f(n):\n    S = 'g/a/%s.rs'\n    T = '/tmp/%s'\n    s = open(S % n).read()\n    open(T % n, 'w').write(s)",
        "for n in x:\n    s = open('g/a/%s.rs' % n).read()\n    if n % 2: open('/tmp/o', 'w').write(s)",
    ] {
        assert_eq!(made(body), None, "{body}");
    }
}

// Would catch: a value put in another's place, an escape read as a place, or arithmetic read as a template.
#[test]
fn each_place_of_a_template_takes_its_own_value() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for (body, want) in [
        ("p = 'a/%s/%s' % ('b', 'c')", "p = 'a/b/c'"),
        ("p = 'a/%s' % ('b')", "p = 'a/b'"),
        ("p = 'a/%s' % ('b',)", "p = 'a/b'"),
        ("p = 'a/%(y)s%(x)s' % {'x': 'b', 'y': 'c'}", "p = 'a/cb'"),
        ("p = 'a%%%s' % 'b'", "p = 'a%b'"),
        ("p = 'a/{}/{}'.format('b', 'c')", "p = 'a/b/c'"),
        ("p = 'a/{1}/{0}'.format('b', 'c')", "p = 'a/c/b'"),
        ("p = 'a/{y}{x}'.format(x='b', y='c')", "p = 'a/cb'"),
        ("p = 'a{{{}'.format('b')", "p = 'a{b'"),
        ("p = 'a/%s' % 'b' + '/c'", "p = 'a/b/c'"),
    ] {
        assert_eq!(fold(body).as_deref(), Some(want), "{body}");
    }
    for body in [
        "n = a % 2",
        "s %= 'a'",
        "s = 'a%s' % [1]",
        "s = 'a%s' % (",
        "s = 'a%s' % {",
        "s = 'a%' % 'b'",
        "s = 'a{'.format('b')",
        "s = 'a{}'.format(",
        "s = 'a{}'.format_map(d)",
        "s = 'a%s%s' % 'b'",
    ] {
        assert_eq!(fold(body), None, "{body}");
    }
}
