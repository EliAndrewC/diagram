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
    ] {
        let body = format!("import json\nd = ['tests', 'g/writes.rs']\n{write}\nprint(d)");
        assert_eq!(named(&body), None, "{body}");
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
        "p = 'd/i.json'\nfor k, p in d: open(p, 'w')",
        "p = 'd/i.json'\ndef put(p): open(p, 'w')\nput(d[1])",
        "p = 'd/i.json'\nput = lambda p: open(p, 'w')\nput(d[1])",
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
