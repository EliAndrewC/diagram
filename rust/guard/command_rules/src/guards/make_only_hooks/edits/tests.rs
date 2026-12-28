// Which Perl programs only edit the text they are handed.

use super::only_edits;

// Would catch: an edit read as a program that could write what its text names.
#[test]
fn an_edit_is_known_by_its_words() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for body in [
        "",
        "s/a/b/",
        r#"s|x\("a"\);\n|put(&root, "Makefile", "quick:\\n\\t\@true\\n");\n| or die"#,
        "\ns|(\"a\") \\{\\}, q\\{|$1}, q{| or die 1;\ns,a,b,",
        "s{a{2}}{\"Makefile\"}gs; s(a) [b]; s<a><b>; tr/a-z/A-Z/; y/a/b/",
        "BEGIN { undef $/ } if (/Makefile/i && !m{b}) { s/a/$1$ENV{S}${x}/ } else { print qq(a) . q(b) }",
        "print \"Makefile\" if $. == 3 || eof; $x =~ s/a/b/g",
    ] {
        // a delimiter that is a comma is not read
        let want = !body.ends_with(",b,");
        assert_eq!(only_edits(body), want, "{body}");
    }
}

// Would catch: a program that can open a file or run a command read as an edit, so its write of a guard file passed.
#[test]
fn a_program_that_can_write_is_no_edit() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for body in [
        "open(F, '>', 'Makefile')",
        "s/a/b/; rename 'x', 'Makefile'",
        "s/a/open(F, \">Makefile\")/e",
        "s/a/'open(F, q(>Makefile))'/gee",
        "s/a/@{[system \"tee Makefile\"]}/",
        "s/a/${\\ system(\"x\")}/",
        "s/a/$x{system(\"x\")}/",
        "s/a/$x->[system(\"x\")]/",
        "s/a/$x{a}[system(\"x\")]/",
        "print \"$+{system(1)}\"",
        "s/(?{ system('tee Makefile') })a/b/",
        "`tee Makefile`",
        "@ARGV = ('Makefile')",
        "$ARGV[0] = 'Makefile'",
        "$^I = ''",
        "*ARGV = ['Makefile']",
        "$x = 'system'; &$x('tee Makefile')",
        "$x = 'system'; $x->('tee Makefile')",
        "print F 'Makefile'",
        "print <<X",
        "$x / open(F, '>Makefile') / 2",
        "s/a/b",
        "s",
        "s /a/b/",
        "\"a",
    ] {
        assert!(!only_edits(body), "{body}");
    }
}
