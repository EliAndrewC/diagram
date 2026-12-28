// How each piece of a Perl, Ruby or Node program is spelled for the reader of joins.

use super::python;

// Would catch: a piece misread, so that the path judged is not the one the program writes.
#[test]
fn each_language_is_spelled_as_python() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for (lang, body, want) in [
        (
            "perl",
            "my $G = 'a/'; $p = $G . 'b';",
            "G = 'a/'; p = G + 'b';",
        ),
        (
            "perl",
            "open(F, '>', \"$G/x.rs\")",
            "copyfile(F, '>', f'{G}/x.rs')",
        ),
        ("perl", "open(F, \">${G}x\")", "copyfile(F, f'{G}x')"),
        ("perl", "open(F, \"$G\"); $x > 1", "open(F, f'{G}'); x > 1"),
        (
            "perl",
            "f(\"$h{a}/b$c->[0]\", \"$h{a\")",
            "f(f'{_}/b{_}', f'{_}')",
        ),
        ("perl", "f('$G', '> a', \">\")", "f('$G', 'a', '>')"),
        ("perl", "s#a#b#; # don't\n$x", "s a b ; \nx"),
        (
            "perl",
            "File::Spec->catfile($G, 'a')",
            "File::Spec->join(G, 'a')",
        ),
        ("ruby", "File.write(\"#{G}/x\", t)", "copyfile(f'{G}/x', t)"),
        (
            "ruby",
            "File.open(G + 'x', 'w') { |f| f }",
            "copyfile(G + 'x', 'w') ; |f| f ;",
        ),
        ("ruby", "File.open(G + 'x')", "File.open(G + 'x')"),
        (
            "ruby",
            "f(\"#{G.strip}/x\", '#{G}', \"#{G\")",
            "f(f'{_}/x', '#{G}', f'{G}')",
        ),
        ("node", "const p = `${G}/x`; // it's", "p = f'{G}/x'; "),
        (
            "node",
            "fs.writeFileSync(path.join(G, 'x'), \"${G}\")",
            "fs.copyfile(join(G, 'x'), '${G}')",
        ),
        (
            "node",
            "f('a b', 'it\\'s', `é`, 'open",
            "f(_, _, 'é', 'open'",
        ),
        ("node", "x = #y + let", "x =  y + "),
    ] {
        assert_eq!(python(lang, body), want, "{lang}: {body}");
    }
}
