// The commands a Perl, Ruby or Node program runs, as the shell would be handed them.

use super::{commands, python, run_by};

// Would catch: a call, a string or an argument misread, so that the command judged is not the one the program runs.
#[test]
fn each_call_that_runs_a_command_gives_its_line() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let mut wrong = Vec::new();
    for (lang, body, want) in [
        ("perl", "system('rm a')", &["rm a"][..]),
        ("perl", "system 'rm', 'a' or die", &["rm a"]),
        ("perl", "system 'rm',\n  'a'\n", &["rm a"]),
        ("perl", "exec qw(rm a b); # it's", &["rm a b"]),
        ("perl", "my @c = ('rm', 'a'); system(@c);", &["rm a"]),
        ("perl", "my $f = 'a'; system(\"rm $f\")", &["rm a"]),
        ("perl", "my $f = 'a'; system('rm ' . $f)", &["rm a"]),
        (
            "perl",
            "system(\"rm $h{a} ${b}\")",
            &["rm $UNREAD/_ $UNREAD/_"],
        ),
        ("perl", "system(\"sed 's/a$/b/' x\")", &["sed 's/a$/b/' x"]),
        (
            "perl",
            "$x = qx{sed ${\\'a'} {b} f}",
            &["sed $UNREAD/_ {b} f"],
        ),
        (
            "perl",
            "chdir 'd'; system(q(rm (a) b))",
            &["cd d\nrm (a) b"],
        ),
        ("perl", "$system = 'rm a'; print 'system(1)'", &[]),
        (
            "perl",
            "system(\"a\\\"b\\\\ \\$c \\{d\\} \\w\\t\nx\")",
            &["a\"b\\ $c {d} \\w\t\nx"],
        ),
        ("perl", "system('rm a\\", &["rm a"]),
        ("perl", "system; system => 1", &[]),
        (
            "ruby",
            "system \"rm #{f} #{g.h}\" if x",
            &["rm $UNREAD/_ $UNREAD/_"],
        ),
        ("ruby", "puts `rm a`", &["rm a"]),
        ("ruby", "x = %x(rm a)", &["rm a"]),
        (
            "ruby",
            "system(*%w[rm a], chdir: 'd', exception: true)",
            &["cd d\nrm a"],
        ),
        ("ruby", "system({'A' => 'b'}, 'rm', 'a')", &["rm a"]),
        ("ruby", "Dir.chdir('d') { system 'rm a' }", &["cd d\nrm a"]),
        ("ruby", "IO.popen(['rm', 'a'], 'w')", &["rm a"]),
        ("ruby", "exec = 1", &[]),
        (
            "node",
            "cp.exec('rm a', () => { cp.execSync(`rm b`) }) // it's",
            &["rm a", "rm b"],
        ),
        (
            "node",
            "/* it's */ cp.spawn('rm', [...x, 'a'], {cwd: 'd', env})",
            &["cd d\nrm a"],
        ),
        (
            "node",
            "const cwd = 'd'; cp.execSync(\"rm a\", {cwd})",
            &["cd $UNREAD/_\nrm a"],
        ),
        (
            "node",
            "const f = 'a'; cp.execSync(`rm ${f} ${g()}`)",
            &["rm a $UNREAD/_"],
        ),
        ("node", "const {exec} = cp; system", &[]),
        ("node", "/* open", &[]),
        ("node", "fs.cp('a', 'b', cb); fs.truncateSync('c')", &["cp a b", "tee c"]),
        ("perl", "open(F, 'rm a |'); open(F, '-|', 'rm', 'b'); truncate 'c', 0", &["rm b", "tee c", "rm a |"]),
        // a file changed by the program itself, as the shell's line that does the same
        ("node", "fs.writeFileSync('a', `x`)", &["tee a"]),
        (
            "node",
            "fs.unlink('a', cb); m.delete('b'); fs.renameSync('a', 'b')",
            &["rm a", "mv a b"],
        ),
        (
            "node",
            "fs.openSync('a', 'w'); fs.openSync('b', 'r'); x.open('c')",
            &["tee a"],
        ),
        (
            "perl",
            "open(F, '>:utf8', 'a'); open(F, '<', 'b')",
            &[": > a"],
        ),
        (
            "perl",
            "open(F, \">a\") or die; open F, '|-', 'tee b'",
            &[">a", "tee b"],
        ),
        (
            "perl",
            "unlink 'a', 'b' or die; unlink; delete $h{a}",
            &["rm a b"],
        ),
        ("ruby", "File.write('a', 'x'); f.write('b'); File.truncate('c', 0)", &["tee a", "tee c"]),
        (
            "ruby",
            "File.open('a', 'w') { |f| f }; open('b', 'w'); File.new('d', 'a'); x.open('e', 'w'); FileUtils.rm_f 'c'",
            &["tee a", "tee b", "tee d", "rm c"],
        ),
    ] {
        // one argument is asked as a line and as a list: the reading that does not fit gives its first word, or the line as one word
        let first = |l: &str| {
            want.iter().any(|w| {
                w.lines().last().unwrap().split(' ').next()
                    == l.lines().last().map(|l| l.trim_matches('\''))
            })
        };
        let one = |l: &str| l.ends_with(['\'', '"']) && want.iter().any(|w| !w.contains(l));
        let made = python(lang, body, true);
        let read = commands(&made);
        let fits = read
            .iter()
            .map(String::as_str)
            .filter(|l| want.contains(l) || !(first(l) || one(l)));
        let fits: Vec<_> = fits.collect();
        if fits != want {
            wrong.push((body, made, read.clone()));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

// Would catch: a program placed where the command started and not where it stands, a heredoc's program unread, or a text read as one.
#[test]
fn a_program_stands_where_its_command_does() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for (cmd, want) in [
        ("cd d && perl -e 'system(q(rm a))'", Some(Some("/w/d"))),
        ("cd \"$D\" && perl -e 'system(q(rm a))'", Some(None)),
        ("node -p 'cp.execSync(\"rm a\")'", Some(Some("/w"))),
        ("node --eval='cp.execSync(\"rm a\")'", Some(Some("/w"))),
        ("ruby -e \"system(\\\"rm a\\\")\"", Some(Some("/w"))),
        (
            "cd d; perl - x <<'E'\nsystem('rm a');\nE\nls",
            Some(Some("/w/d")),
        ),
        (
            "cat <<'E' | /usr/bin/ruby\nsystem 'rm a'\nE",
            Some(Some("/w")),
        ),
        ("perl -e 'print <STDIN>' <<'E'\nsystem('rm a');\nE", None),
        ("echo \"perl -e 'system(q(rm a))'\"", None),
        ("ls node_modules", None),
        // a backquote in a pattern, and a program that a Python one holds as text
        ("perl -pi -e 's/`rm a`/b/' f", None),
        (
            "python3 - <<'E'\nopen('t', 'w').write(\"\"\"perl -e 'system(q(rm a))'\"\"\")\nE",
            None,
        ),
    ] {
        let runs = run_by(cmd, "/w", "/h");
        let at = runs
            .iter()
            .find(|(_, run)| run == "rm a")
            .map(|(at, _)| at.as_deref());
        assert_eq!(at, want, "{cmd}: {runs:?}");
    }
}
