// 451 T417: `commands`, every simple command a command runs as the walk splits it - the context cap's wrap-up band asks each one.

use crate::tree::{command_head, commands, fed, fed_by, steps, Step};
use l7r_base::spelled::program_of;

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
    // 451 T427: `make`'s write where it stands is no redirect; its `> f` is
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
    // 451 T433: `>& FILE` and `>&FILE` send both streams to FILE, as `&>` does; `>&2.log` is a file, its word no fd (measured
    // 2026-11-27 under bash: `echo w >&2.log` made `2.log`, `echo z >& 2` made nothing)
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
    // an fd, a closed or moved fd (`>&-x` closes it, `x` an argument: measured the same way), and /dev/null are no file written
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
    // 451 T436: bash opens a builtin's redirects before it runs, `$PWD` expanded there too (measured 2026-11-27: `cd b > out1`
    // and `cd b > $PWD/out2` standing in `a` each made `a/...`, nothing in `b`)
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

// 464 T132: `fed` pairs each command with the one a pipe feeds it straight from, and no other.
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

// 477 T549: `fed_by` gives each command every command whose output its pipe carries - a group's whole output, a subshell's or a
// brace group's, and the group's own redirects carried on; `fed` itself still pairs no command with a group's output.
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
}

// 490 T94: the steps a shell takes - quotes kept, a subshell's opening and closing told, the heredoc a command's stdin holds with it.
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
    // a heredoc is the stdin of its own command and of the one its output is piped into, and of no other
    let fed: Vec<Option<String>> = steps("cat <<'E' | bash; sh\ngit add -A\nE\necho x | sh")
        .into_iter()
        .map(|s| match s {
            Step::Run { fed, .. } => fed,
            Step::Open | Step::Close => Some("a subshell".to_owned()),
        })
        .collect();
    let body = Some("git add -A\n".to_owned());
    assert_eq!(fed, [body.clone(), body, None, None, None]);
}
