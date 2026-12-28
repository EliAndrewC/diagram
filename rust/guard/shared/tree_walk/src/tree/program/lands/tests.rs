// Which programs are read as writing only the paths they spell, so that their other literals are data.

use crate::tree::program::program_names;

// The first path under `/w/g` the program names as one it could write.
fn named(body: &str) -> Option<String> {
    program_names(body, Some("/w"), true, false, &|p| p.starts_with("/w/g/"))
}

// Would catch: a literal that is data counted as a file written, in a program whose every write lands on a path it spells.
#[test]
fn a_literal_is_data_where_every_write_is_spelled_elsewhere() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for write in [
        "open('d/i.json', 'w').write(json.dumps(d))",
        "p = 'd/i.json'\ns = open(p).read()\ns = s.replace('a', 'b')\nopen(p, 'w').write(s)",
        "from pathlib import Path\np = Path('d/i.json')\np.write_text(p.read_text().replace('a', 'b'))",
        "from pathlib import Path\n(Path('d') / 'i.json').write_bytes(b)",
        "R = 'd/'\nopen(R + 'i.json', 'w').writelines(d)",
        "p = 'd' + '/i.json'\nwith open((p), mode='w') as f: json.dump(d, f)",
        "for i, w in [('A', 1), ('B', 2)]:\n    p = f'd/{i}/i.json'\n    open(p, 'w').write(w)",
        "import subprocess\nsubprocess.run(['git', 'log'])\nopen('d/i.json', 'w').write(d)",
        // a name bound to one path after another
        "p = 'd/i.json'\nopen(p, 'w').write(w)\np = 'd/a.md'\nopen(p, 'w').write(w)",
        "def ed(p, s): open(p, 'w').write(s)\nP = 'd/a.md'\ned(P, d[1])\nP = 'd/b.md'\ned(P, d[1])",
        // a function's parameter: as given, joined, named, handed on, bound again, by position and by keyword
        "def ed(p, a, b):\n    s = open(p).read()\n    open(p, 'w').write(s.replace(a, b))\ned('d/a.md', d[1], 'x')\ned('d/b.md', 'x', d[1])",
        "R = 'd/'\ndef ed(p, *prs):\n    open(p, 'w').write(prs)\ned(R + 'a.md', d)\np = 'd/b.md'\ned(p, *d)",
        "R = 'd/'\ndef ed(a, p):\n    q = R + p\n    open(q, 'w').write(a)\ned(d[1], p='a.md')",
        "def put(p, s): open(p, 'w').write(s)\ndef ed(f, s): put('d/' + f, s)\ned('a.md', d[1])",
        "def ed(p, s):\n    p = 'd/' + p\n    open(p, 'w').write(s)\ned('a.md', d[1])",
        "def ed(i, s): open('d/' + i + '/i.json', 'w').write(s)\ned('A', d[1])",
        "def ed(i, s):\n    p = f'd/{i}/i.json'\n    open(p, 'w').write(s)\ned('A', d[1])",
        "def ed(p, s): open('d/' + p, 'w').write(s)\nfor i in ['A']: ed(f'e/{i}/i.json', d[1])",
    ] {
        let body = format!("import json\nd = ['tests', 'g/writes.rs']\n{write}\nprint(d)");
        assert_eq!(named(&body), None, "{body}");
    }
}

// Would catch: a path built around a parameter refused for the file a guard's path would make in its place, which no
// call hands it; or let through where a call does. The first is a shape refused on 2026-12-25.
#[test]
fn a_joined_path_is_read_with_what_the_calls_hand_it() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let named = |write: &str| {
        let body = format!("d = ['src/a.rs']\n{write}\nprint(d)");
        program_names(&body, Some("/w"), true, false, &|p| p.contains("/src/"))
    };
    for write in [
        "def ed(i, s): open('d/' + i + '/i.json', 'w').write(s)\ned('A', d[0])",
        "def ed(i, s):\n    p = 'd/' + i\n    open(p, 'w').write(s)\ned('A.json', d[0])",
    ] {
        assert_eq!(named(write), None, "{write}");
    }
    for write in [
        "def ed(i, s): open('d/' + i + '/i.json', 'w').write(s)\ned('src', d[0])",
        "def ed(i, s): open('d/' + i, 'w').write(s)\ned(d[0], d[0])",
    ] {
        assert!(named(write).is_some(), "{write}");
    }
}

// Would catch: a program let through where one of its writes could land on the file its literal names.
#[test]
fn a_literal_counts_where_a_write_could_land_on_it() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for write in [
        // the write itself, alone or beside one elsewhere
        "open('g/a.rs', 'w')",
        "open('d/i.json', 'w')\nopen('g/a.rs', 'w')",
        // a name bound to it, bound twice, among others, by a loop, by a function or by a lambda
        "p = d[1]\nopen(p, 'w')",
        "p = 'd/i.json'\np = d[1]\nopen(p, 'w')",
        "p = 'd/i.json'\np, q = d[1], 1\nopen(p, 'w')",
        "p = 'd/i.json'\nopen(p, 'w')\np = 'g/a.rs'\nopen(p, 'w')",
        "p = 'g/'\np += 'a.rs'\nopen(p, 'w')",
        "p = 'd/i.json'\nwith x as p: open(p, 'w')",
        "p = 'd/i.json'\nfor k, p in d: open(p, 'w')",
        "p = 'd/i.json'\ndef put(p): open(p, 'w')\nput(d[1])",
        "p = 'd/i.json'\nput = lambda p: open(p, 'w')\nput(d[1])",
        // a function's parameter that one call hands it, or hands what is not spelled, by a loop, a star or a default
        "def ed(p): open(p, 'w')\ned('d/a.md')\ned('g/a.rs')",
        "def ed(p): open('g/' + p, 'w')\ned('a.rs')",
        "def ed(p): open(p, 'w')\ned('d/a.md')\ned(d[1])",
        "def ed(p): open(p, 'w')\nfor p in d: ed(p)",
        "def ed(p): open(p, 'w')\ned(*d)",
        "def ed(p=d[1]): open(p, 'w')\ned('d/a.md')\ned()",
        // the parameter bound again, before the write or after it
        "def ed(p):\n    for p in d: open(p, 'w')\ned('d/a.md')",
        "def ed(p):\n    for i, p in d: open(p, 'w')\ned('d/a.md')",
        "def ed(p):\n    open(p, 'w')\n    p = 'd/' + p\ned('g/a.rs')",
        // a function called in a way that is not followed, by nobody, or by itself
        "def ed(p): open(p, 'w')\ned('d/a.md')\nlist(map(ed, d))",
        "def ed(p): open(p, 'w')",
        "def ed(p):\n    open(p, 'w')\n    ed(p)\ned('d/a.md')",
        "class C:\n    def ed(self, p): open(p, 'w')\nC().ed(d[1])",
        "def out(p):\n    def ed(): open(p, 'w')\n    ed()\nout('d/a.md')",
        "@each(d)\ndef ed(p): open(p, 'w')\ned('d/a.md')",
        // a function defined twice hides the name its parameter has
        "p = 'd/i.json'\ndef ed(p): pass\ndef ed(p): open(p, 'w')\ned(d[1])",
        // an f-string whose computed part can be it, or whose directory or file name is computed
        "for i in ['../g']: open(f'd/{i}/i.json', 'w')",
        "open(f'{x}/i.json', 'w')",
        "open(f'd/{x}', 'w')",
        "open(f'd/{x:{y}}/i.json', 'w')",
        "open(f'd/i.json' + x, 'w')",
        // a writer that is not followed, beside a write that is
        "open('d/i.json', 'w')\nshutil.copy(a, d[1])",
        "open('d/i.json', 'w')\nopen(d[1], m)",
        "open('d/i.json', 'w')\nPath(d[1]).open('w')",
        "open('d/i.json', 'w')\nPath(d[1]).replace(x)",
        "open('d/i.json', 'w')\nos.replace(x, d[1])",
        "open('d/i.json', 'w')\na.b.write_text(x)",
        "open('d/i.json', 'w')\nsubprocess.run(['sed', '-i', d[1]])",
        // the place it runs in is not known, or a shell's variable stands in the path
        "os.chdir('g')\nopen('d/i.json', 'w')",
        "open('$D/i.json', 'w')",
        // no write that can be read
        "x.dump(d)",
    ] {
        let body = format!("d = ['tests', 'g/writes.rs']\n{write}\nprint(d)");
        assert!(named(&body).is_some(), "{body}");
    }
}

// Catches a log that a program chooses between two of (2026-12-26), or puts into a text it writes elsewhere (2026-12-27), taken for a file
// it writes; and a file written through the same shapes missed.
// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn a_file_no_write_lands_at_is_not_written() {
    let named = |body: &str| {
        let all = crate::tree::program::written_names(body, "/w", &|p| p.ends_with(".log"));
        all.join(" ")
    };
    for body in [
        "x = open('a.log' if os.path.exists('a.log') else 'b.log').read()\nopen('k','w').write(x)",
        "R='a.log'\nx = \"\"\"see %s\nthere\"\"\" % R\nopen('k','w').write(x)",
        "def ed(p, t):\n    open(p, 'w').write(t)\nR='a.log'\ned('k', \"\"\"%s\"\"\" % R)",
    ] {
        assert_eq!(named(body), "", "{body}");
    }
    for (body, want) in [
        (
            "open('a.log' if new else 'b.log', 'w').write(x)",
            "/w/a.log /w/b.log",
        ),
        (
            "R='a.log'\np = \"\"\"%s\"\"\" % R\nopen(p, 'w').write(x)",
            "/w/a.log",
        ),
        (
            "p = 'a.log' if new else 'b.log'\nopen(p, 'w').write(x)",
            "/w/a.log /w/b.log",
        ),
        ("x = 'b.log'\nopen('a.log', 'w').write(x)", "/w/a.log"),
        (
            "x = 'a.log'\nopen('k', 'w').write(x)\nshutil.copy('k', x)",
            "/w/a.log",
        ),
    ] {
        assert_eq!(named(body), want, "{body}");
    }
}
