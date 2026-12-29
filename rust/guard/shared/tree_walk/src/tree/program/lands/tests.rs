// Which programs are read as writing only the paths they spell, so that their other literals are data.

use crate::tree::program::{all_program_names, program_names};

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
        "import subprocess\nshow = lambda r: subprocess.run(['git', 'show', r])\nopen('d/i.json', 'w').write(show(d))",
        "import os\nos.makedirs('d', exist_ok=True); Path('d').mkdir()\nopen('d/i.json', 'w').write(d)",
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

// Would catch: a concatenation under `/tmp/` left unplaced, so a list's literals are counted beside it (S2674), or one that can
// reach elsewhere freed: a root outside `/tmp`, a `..`, a root bound twice or a conditional.
#[test]
fn a_concatenation_under_tmp_lands_there() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let program = |d: &str, path: &str| {
        format!("F=['g/a.log']\nfor f in F:\n    d={d}\n    for n,r in X:\n        open({path},'w').write(f)")
    };
    for (d, path) in [
        ("f\"/tmp/r-{task}\"", "d+\"/\"+n"),
        ("'/tmp/r'", "d + '/' + n"),
        ("'k'", "'/tmp/r/' + n"),
    ] {
        assert_eq!(named(&program(d, path)), None, "{d} {path}");
    }
    for (d, path) in [
        ("f\"{home}/r\"", "d+\"/\"+n"),
        ("'/tmp/r'", "d+\"/../\"+n"),
        ("'/tmp/r' if x else '.'", "d+\"/\"+n"),
        ("'/tmp/r'", "d+\"/\"+n if x else n"),
        ("'/tmp/r'\n    d=here", "d+\"/\"+n"),
    ] {
        let got = named(&program(d, path));
        assert_eq!(got.as_deref(), Some("/w/g/a.log"), "{d} {path}");
    }
}

// Would catch: a lambda that writes what it is handed, or hands it to a function that does, read as writing only spelled paths.
#[test]
fn a_lambda_that_writes_keeps_every_literal_counted() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for lambda in [
        "put = lambda p: open(p, 'w')",
        "def ed(p): open(p, 'w')\nput = lambda q: ed(q)",
    ] {
        let body = format!("{lambda}\nF = 'g/a.log'\nput(F)\nopen('k', 'w').write(x)");
        assert_eq!(named(&body).as_deref(), Some("/w/g/a.log"), "{body}");
    }
}

// Would catch: `git show`'s computed revision read as a writer (S2674), or one that can be an output option read as none.
#[test]
fn a_name_git_show_takes_is_a_revision() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let program = |argv: &str| {
        format!(
            "import subprocess\nF = 'g/a.log'\nsubprocess.run([{argv}])\nopen('k', 'w').write(F)"
        )
    };
    assert_eq!(named(&program("'git', 'show', rev")), None);
    for argv in [
        "'git', 'log', rev",
        "'git', 'show', '--output', rev",
        "'git', 'show', f(rev)",
    ] {
        let got = named(&program(argv));
        assert_eq!(got.as_deref(), Some("/w/g/a.log"), "{argv}");
    }
}

// Would catch: a name only handed to the project's own script counted as written (S1976), or one handed to a program that writes
// what it is handed (`sed -i`, `cp`, `tee`), or also written or joined, freed.
#[test]
fn a_name_handed_only_to_a_run_program_is_a_read() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let names =
        |body: &str| all_program_names(body, Some("/w"), true, false, &|p| p.ends_with("x.toml"));
    for body in [
        "G='scripts/g.sh'; P='x.toml'\nr=subprocess.run([G,'land','--k',*f,P],capture_output=True)\nopen(q,'w').write(s)",
        "G, P = sys.argv[1], 'x.toml'\nsubprocess.run([G, 'land', P])\nopen(q,'w').write(s)",
        "P='x.toml'\nsubprocess.run(['scripts/g.sh','land',P])\nopen(q,'w').write(s)",
    ] {
        assert!(names(body).is_empty(), "{body}");
    }
    for argv in [
        "'sed','-i','s/a/b/',P",
        "'cp','/tmp/a',P",
        "'tee',P",
        "'bash','x',P",
        "G,'land',P",
        "'/tmp/g.sh','land',P",
        "sys.argv[1],P",
        "'scripts/g.sh','-i',P",
        "'scripts/g.sh','land',P+q",
    ] {
        let body = format!("P='x.toml'\nsubprocess.run([{argv}])\nopen(q,'w').write(s)");
        assert_eq!(names(&body), ["/w/x.toml"], "{body}");
    }
    for body in [
        "P='x.toml'\nsubprocess.run(['scripts/g.sh','land',P])\nopen(P,'w').write(s)",
        "P='x.toml'\nedit([P])\nopen(q,'w').write(s)",
        "s=';P=';P='x.toml'\nedit(P)\nopen(q,'w').write(s)",
        "P, G = 'x.toml', 1\nopen(P,'w').write(s)",
    ] {
        assert_eq!(names(body), ["/w/x.toml"], "{body}");
    }
}
