// `commands` gives every simple command a command runs, as the walk splits it. The context cap's wrap-up band asks about each
// one.

use crate::tree::{command_head, commands, fed, fed_by, settled_words, steps, Step};
use l7r_text::spelled::program_of;

fn programs(cmd: &str) -> Vec<String> {
    commands(cmd)
        .iter()
        .map(|c| program_of(&command_head(c)).to_owned())
        .collect()
}

#[test]
fn every_command_is_listed_and_no_quoted_or_heredoc_text_is_one() {
    assert_eq!(
        programs("cd /t && export A=1 B=2 && L7R_X=1 make decide F=451 T=T1 2>&1 | tail -5; git -C /t status"),
        ["cd", "export", "make", "tail", "git"]
    );
    // a quoted command, a heredoc's body: no command of their own
    assert_eq!(programs("echo \"make decide; rm -rf x\""), ["echo"]);
    assert_eq!(
        programs("cat > /tmp/x <<'EOF'\nmake decide\nrm -rf y\nEOF\nmake quick"),
        ["cat", "make"]
    );
    // a subshell's and a substitution's commands are listed, a substitution in double quotes too (bash runs it), before its word's
    assert_eq!(
        programs("(cd /t && make decide) && make task-add TITLE=\"$(rm -rf z)\""),
        ["cd", "make", "rm", "make"]
    );
    assert_eq!(programs("make task-add TITLE=$(rm -rf z)"), ["rm", "make"]);
    assert!(commands("").is_empty());
}

#[test]
fn a_command_is_shown_as_it_was_written() {
    let c = commands("echo \"make decide\" 'a;b'");
    assert_eq!(c.len(), 1);
    assert_eq!(crate::tree::shown(&c[0]), "echo \"make decide\" 'a;b'");
    assert_eq!(crate::tree::shown("ls"), "ls");
}

#[test]
fn a_redirect_is_marked_apart_from_its_programs_own_write() {
    let marks = |cmd: &str| -> Vec<(Option<String>, bool)> {
        crate::tree::walk(cmd, Some("/t"), "", "/h")
            .targets
            .into_iter()
            .map(|t| (t.path, t.redirect))
            .collect()
    };
    // `make`'s write where it stands is no redirect; its `> f` is
    assert_eq!(
        marks("make decide > a.rs 2>&1; git -C /t/y commit -m x >> /tmp/l"),
        [
            (Some("/t".to_owned()), false),
            (Some("/t/a.rs".to_owned()), true),
            (Some("/t/y".to_owned()), false),
            (Some("/tmp/l".to_owned()), true),
        ]
    );
}

// Where each redirect of `cmd` lands, standing in `/t`.
fn redirected(cmd: &str) -> Vec<Option<String>> {
    crate::tree::walk(cmd, Some("/t"), "", "/h")
        .targets
        .into_iter()
        .filter(|t| t.redirect)
        .map(|t| t.path)
        .collect()
}

fn at(paths: &[&str]) -> Vec<Option<String>> {
    paths.iter().map(|p| Some((*p).to_owned())).collect()
}

#[test]
fn a_redirect_spelled_with_an_ampersand_writes_its_file_unless_an_fd_follows() {
    // `>& FILE` and `>&FILE` send both streams to FILE, as `&>` does; in bash `>&2.log` writes a file `2.log`, its word being no
    // fd, where `>& 2` makes none
    assert_eq!(
        redirected("tail -n 0 x >& rust/a.rs"),
        at(&["/t/rust/a.rs"])
    );
    assert_eq!(redirected("tail -n 0 x >&rust/a.rs"), at(&["/t/rust/a.rs"]));
    assert_eq!(redirected("echo w >&2.log"), at(&["/t/2.log"]));
    assert_eq!(redirected("echo w 1>&/d/x.rs"), at(&["/d/x.rs"]));
    // `&>` and `&>>` in their command's segment, not cut off by the `&` as a job's end
    let walked = crate::tree::walk("echo v &> f6; echo u &>> f7", Some("/t"), "", "/h");
    let heads: Vec<(Option<String>, String)> = walked
        .targets
        .into_iter()
        .map(|t| (t.path, t.head))
        .collect();
    assert_eq!(
        heads,
        [
            (Some("/t/f6".to_owned()), "echo v &> f6".to_owned()),
            (Some("/t/f7".to_owned()), "echo u &>> f7".to_owned())
        ]
    );
    // an fd, a closed or moved fd (`>&-x` closes it, `x` an argument) and /dev/null are no file written
    for cmd in [
        "echo z >&2",
        "echo z >& 2",
        "echo z 1>&2",
        "echo z >&-",
        "echo z >&-x",
        "echo z 3>&1-",
        "echo z >&2;",
        "echo z >&2|cat",
        "echo z >&/dev/null",
        "echo z >& /dev/null",
        "echo z &>/dev/null",
        "echo z &>> /dev/null",
        "make x 2>&1 | tail",
    ] {
        assert!(redirected(cmd).is_empty(), "{cmd}");
    }
}

#[test]
fn a_cds_redirect_lands_where_the_shell_stood_before_it_moved() {
    // bash opens a builtin's redirects before it runs, and expands `$PWD` there too: standing in `a`, `cd b > out1` and `cd b >
    // $PWD/out2` each write in `a`, nothing in `b`
    assert_eq!(redirected("cd /u > out1"), at(&["/t/out1"]));
    assert_eq!(
        redirected("cd /u > $PWD/out2 && echo x > y"),
        at(&["/t/out2", "/u/y"])
    );
    assert_eq!(redirected("cd /u > /diagram/x.rs"), at(&["/diagram/x.rs"]));
    assert_eq!(
        redirected("cd /v &> n; pushd /u >> l; popd > m"),
        at(&["/t/n", "/v/l", "/u/m"])
    );
    assert_eq!(redirected("cd /u >& /diagram/x.rs"), at(&["/diagram/x.rs"]));
    let walked = crate::tree::walk("cd /diagram/x > /tmp/l", Some("/t"), "/diagram", "/h");
    let placed: Vec<(&str, bool)> = walked
        .targets
        .iter()
        .map(|t| (t.class, t.redirect))
        .collect();
    assert_eq!(
        (placed, walked.final_dir.as_deref()),
        (vec![("elsewhere", true)], Some("/diagram/x"))
    );
}

// `fed` pairs each command with the one a pipe feeds it straight from, and with no other.
#[test]
fn a_command_is_paired_with_the_command_piped_straight_into_it() {
    let feeders = |cmd: &str| -> Vec<Option<String>> {
        fed(cmd)
            .into_iter()
            .map(|(_, f)| f.map(|f| program_of(&command_head(&f)).to_owned()))
            .collect()
    };
    assert_eq!(
        feeders("echo a; cat f | git x && echo b"),
        [None, None, Some("cat".to_owned()), None]
    );
    assert_eq!(
        feeders("printf x | cat - | sh"),
        [None, Some("printf".to_owned()), Some("cat".to_owned())]
    );
    // a subshell's output feeds no command of its own
    assert_eq!(feeders("(printf x) | sh"), [None, None]);
    assert_eq!(fed("ls").len(), commands("ls").len());
}

// `fed_by` gives each command every command whose output its pipe carries: a group's whole output, a subshell's or a brace
// group's, with the group's own redirects carried on. `fed` itself pairs no command with a group's output.
#[test]
fn a_pipe_carries_a_groups_whole_output() {
    let from = |cmd: &str| -> Vec<Vec<usize>> { fed_by(cmd).into_iter().map(|(_, f)| f).collect() };
    assert_eq!(from("printf x | cat - | sh"), [vec![], vec![0], vec![1]]);
    assert_eq!(from("(a; (b)) | c"), [vec![], vec![], vec![0, 1]]);
    assert_eq!(
        from("{ a; b; } | c; d"),
        [vec![], vec![], vec![0, 1], vec![]]
    );
    // the walk drops a `2>&1`; a redirect to a file stands as its own segment, fed by the group
    assert_eq!(from("(a) 2>&1 | c"), [vec![], vec![0]]);
    assert_eq!(from("(a) > f | c"), [vec![], vec![0], vec![1]]);
    assert_eq!(from("(a) x | c"), [vec![], vec![], vec![1]]);
    assert_eq!(from("a | c $(b)"), [vec![], vec![], vec![0]]);
    assert_eq!(from(") | c"), [Vec::<usize>::new()]);
    assert_eq!(fed("{ a; } | c")[1].1, None);
    // a `case` pattern's `)` closes no group, with its own `(` or without
    let last = |cmd: &str| from(cmd).pop().unwrap_or_default();
    assert_eq!(last("(case x in a) b;; esac) | c"), [0, 1, 2]);
    assert_eq!(last("(case x in (a) b;; esac) | c"), [0, 1, 2, 3]);
    assert_eq!(
        last("(if y; then case x in a) (b);; esac; fi) | c"),
        [0, 1, 2, 3, 4]
    );
}

// The steps a shell takes: quotes kept, a subshell's opening and closing told, and the heredoc on a command's stdin held with it.
#[test]
fn a_command_is_read_as_the_steps_a_shell_takes() {
    let run = |text: &str, fed: Option<&str>| Step::Run {
        text: text.to_owned(),
        fed: fed.map(str::to_owned),
    };
    assert_eq!(
        steps("git status\n(cd sub; git add -A) && git commit -m \"#1; it's\" 'a'"),
        [
            run("git status", None),
            Step::Open,
            run("cd sub", None),
            run("git add -A", None),
            Step::Close,
            run("git commit -m \"#1; it's\" 'a'", None),
        ]
    );
    assert_eq!(
        steps("{ a; }; c $(d)"),
        [
            run("a", None),
            Step::Open,
            run("d", None),
            Step::Close,
            run("c $__sub_0__", None),
        ]
    );
    // a comment's apostrophe opens no string; a `#` inside a word or a string opens no comment
    assert_eq!(
        steps("# don't\na x#y '# z' # it's\nb # end"),
        [run("a x#y '# z'", None), run("b", None)]
    );
    // a character a backslash makes plain parts no command (S2075)
    assert_eq!(
        steps("find . \\( -name 'a b' \\) -exec rm {} \\; -print; ls \\n"),
        [
            run("find . '(' -name 'a b' ')' -exec rm {} ';' -print", None),
            run("ls \\n", None),
        ]
    );
    // a heredoc is the stdin of its own command and of the one its output is piped into, and of no other
    let fed: Vec<Option<String>> = steps("cat <<'E' | bash; sh\ngit add -A\nE\necho x | sh")
        .into_iter()
        .map(|s| match s {
            Step::Run { fed, .. } => fed,
            Step::Open | Step::Close => Some("a subshell".to_owned()),
        })
        .collect();
    let body = Some("git add -A\n".to_owned());
    assert_eq!(fed, [body.clone(), body, None, None, Some("x".to_owned())]);
}

// What the command's own text puts on a shell's stdin is held with that shell and with no other command.
#[test]
fn a_shell_is_given_what_the_command_prints_to_it() {
    let given = |cmd: &str| {
        let runs = steps(cmd).into_iter().filter_map(|s| match s {
            Step::Run { text, fed } if text.starts_with("sh") => Some(fed),
            _ => None,
        });
        runs.last().flatten().unwrap_or_default().trim().to_owned()
    };
    for (cmd, fed) in [
        ("echo a b | sh", "a b"),
        ("echo -e 'a\\nb' | sh", "a\nb"),
        ("printf 'a %s\\n' b c | sh", "a b\na c"),
        ("printf 'a\\n' b | sh", "a"),
        ("echo a | cat | sh", "a"),
        ("sh <<< 'a b'", "a b"),
        ("sh <<<a", "a"),
        (
            "{ echo a; echo b; } | sh",
            "a\n\nb".replace("\n\n", "\n").as_str(),
        ),
        ("(echo a && echo b) | sh", "a\nb"),
        ("sh <(echo a)", "a"),
        ("echo a | sh $(echo b)", "a"),
        ("echo a; sh", ""),
        ("echo a; (echo b) | sh", "b"),
        ("ls | sh", ""),
        ("printf | sh", ""),
    ] {
        assert_eq!(given(cmd), fed, "{cmd}");
    }
}

// Would catch a word left as written though the command sets its name, a loop read at one value alone, and a word the text does not
// settle given as if it did.
#[test]
fn a_picked_word_is_settled_by_the_commands_own_text() {
    let last = |text: &str| -> Vec<String> {
        text.lines()
            .filter_map(|l| l.split("use ").nth(1)?.split([' ', ';']).next())
            .map(str::to_owned)
            .collect()
    };
    let ok = |w: &str| Ok(w.to_owned());
    for (cmd, read) in [
        ("use /a", vec![ok("/a")]),
        ("D=/a; R=$D/r\nuse $R # use $D", vec![ok("/a/r")]),
        (
            "for f in x y; do use /a/$f; done",
            vec![ok("/a/x"), ok("/a/y")],
        ),
        ("for f in x y; do echo $f; use /a; done", vec![ok("/a")]),
        ("use ~/r", vec![ok("/h/r")]),
        ("cat <<E\nuse /b\nE\nuse /a", vec![ok("/a")]),
    ] {
        assert_eq!(settled_words(cmd, "/h", &last), read, "{cmd}");
    }
    for cmd in ["read f; use /a/$f", "for f in /a/*; do use $f; done"] {
        let read = settled_words(cmd, "/h", &last);
        assert!(
            matches!(&read[..], [Err(w)] if w.starts_with("/a/")),
            "{cmd}: {read:?}"
        );
    }
}

// Catches the `[ a \> 2026-12-23 ]` of 2026-12-25 read as a write of that name, a `find`'s `\;` or `\(` as the end of its command, and a
// real redirect after an escaped backslash missed.
#[test]
fn an_escaped_character_is_its_word_s() {
    let paths = |cmd: &str| -> Vec<String> {
        let found = super::super::walk(cmd, Some("/s"), "", "/h").targets;
        found.into_iter().filter_map(|t| t.path).collect()
    };
    for cmd in [
        "[ \"$(date +%F)\" \\> 2026-12-23 ] && grep x f",
        "[ a \\< b ]",
        "echo a \\; touch b",
        "echo \\& touch b \\| tee c",
    ] {
        assert_eq!(paths(cmd), Vec::<String>::new(), "{cmd}");
    }
    assert_eq!(paths("echo \\\\> f"), ["/s/f"]);
    assert_eq!(paths("touch a \\\n b; touch c"), ["/s/a", "/s/b", "/s/c"]);
    let found = super::super::commands("find . \\( -name a -o -name b \\) -exec cat {} \\; ; ls");
    assert_eq!(found.len(), 2, "{found:?}");
}

// Catches the script of 2026-12-28 whose own heredoc, closed inside a quote (`E"`), ended the outer one, the rest of it read as commands.
#[test]
fn a_heredoc_ends_at_its_word_alone() {
    let paths = |cmd: &str| -> Vec<String> {
        let found = super::super::walk(cmd, Some("/s"), "", "/h").targets;
        found.into_iter().filter_map(|t| t.path).collect()
    };
    for line in ["E\"", "E;", "E x", "E>", "  E", "\tE"] {
        let cmd = format!("cat > /s/a.py <<'E'\nrun \"bash -s <<'E'\necho x\n{line}\necho x >/build.sh\nE\ntouch b");
        assert_eq!(paths(&cmd), ["/s/a.py", "/s/b"], "{line}");
    }
    // only `<<-` lets the word stand behind tabs, and never behind a blank
    let dashed = "cat > /s/a <<-E\nx\n  E\necho x >/build.sh\n\t\tE\ntouch b";
    assert_eq!(paths(dashed), ["/s/a", "/s/b"]);
    // the substitution's own close ends it too, as in bash 5.3
    assert_eq!(paths("x=$(cat <<E\necho > c\nE)\ntouch b"), ["/s/b"]);
}
