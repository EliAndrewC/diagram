// The git commands a walk lists: each one's place, the places it names, its subcommand and words.

use super::super::{walk, GitRun};

// (place, named, "sub args") of each git command of `cmd`, the shell standing in `/w`.
fn runs(cmd: &str) -> Vec<(Option<String>, Vec<String>, String)> {
    walk(cmd, Some("/w"), "/m", "/home/u")
        .gits
        .into_iter()
        .map(
            |GitRun {
                 at,
                 named,
                 sub,
                 args,
             }| (at, named, [&[sub], &args[..]].concat().join(" ")),
        )
        .collect()
}

#[test]
fn a_git_command_lands_where_the_shell_and_its_options_put_it() {
    for (cmd, at) in [
        ("git log", "/w"),
        ("git -C a -C ../b log", "/w/b"),
        ("git -C /x --git-dir=.git log", "/x/.git"),
        ("git --git-dir /x/.git -c a.b=c log", "/x/.git"),
        ("GIT_DIR=/x/.git git log", "/x/.git"),
        ("export GIT_DIR='/x/.git' && git log", "/x/.git"),
        ("GIT_DIR=/x; export GIT_DIR; git log", "/x"),
        ("export GIT_DIR=/x; unset GIT_DIR; git log", "/w"),
        ("export GIT_DIR=/x; git --git-dir=/y log", "/y"),
        ("cd /x & git log", "/x"),
        ("git -C /x/$unset_here/y log", "/x/y"),
        ("git -C /x/$(cat f) log", "/x/"),
    ] {
        let got = runs(cmd);
        let places: Vec<_> = got.iter().map(|g| g.0.as_deref()).collect();
        assert_eq!(places, [Some(at)], "{cmd}");
    }
    assert_eq!(runs("git -C $(cat f) log")[0].0, None);
    assert!(runs("git --version; git; ls; export A=1; unset B").is_empty());
}

#[test]
fn a_git_command_s_words_and_the_places_it_names_are_read() {
    let line = |cmd: &str| runs(cmd).into_iter().map(|g| g.2).collect::<Vec<_>>();
    assert_eq!(line("git tag -l > /tmp/f 2>&1"), ["tag -l"]);
    assert_eq!(line("git --attr-source HEAD tag -l"), ["tag -l"]);
    assert_eq!(line("V=x; git tag \"$V\""), ["tag x"]);
    assert_eq!(
        line("git commit -m 'a > b; git push'"),
        ["commit -m a > b; git push"]
    );
    // each value of a loop, once
    let looped = runs("for r in /a /b; do git -C $r pull; git status; done");
    let at: Vec<_> = looped.iter().filter_map(|g| g.0.as_deref()).collect();
    assert_eq!(at, ["/a", "/w", "/b"]);
    for (cmd, named) in [
        ("git clone /src d", "/w/d"),
        ("git -C /x init y", "/x/y"),
        ("git worktree add --detach /t/a", "/t/a"),
        ("git config --global a.b c", "/home/u/.gitconfig"),
    ] {
        assert_eq!(runs(cmd)[0].1, [named], "{cmd}");
    }
}

// A string or a heredoc a shell runs holds commands; a message, a script file and another program's heredoc do not.
#[test]
fn the_text_a_shell_runs_is_read_as_commands() {
    let places = |cmd: &str| -> Vec<String> { runs(cmd).into_iter().filter_map(|g| g.0).collect() };
    for cmd in [
        "bash -c 'cd \"/x\" && git log'",
        "sh -lc \"git -C /x log\"",
        "cd /x; bash --norc -c 'git log'",
        "eval 'git -C /x' log",
        "bash <<'EOF'\ngit -C /x log\nEOF",
        "bash <<'END-RUN'\nEND\ngit -C /x log\nEND-RUN",
        "bash <<'EOF'\n# a body longer than the line that feeds it to the shell\ngit -C /x log\nEOF",
        "cat <<'EOF' | sh\ngit -C /x log\nEOF",
        "bash -c \"bash -c 'git -C /x log'\"",
    ] {
        assert_eq!(places(cmd), ["/x"], "{cmd}");
    }
    for cmd in [
        "bash git.sh -c 'git log'",
        "bash",
        "cat <<'EOF'\ngit log\nEOF",
        "echo 'git log'",
        // a text that grows as it is read is left there
        "X='eval $X git log; eval $X'; eval $X",
    ] {
        assert!(
            places(cmd).len() < 2 && !places(cmd).contains(&"/x".to_owned()),
            "{cmd}"
        );
    }
    assert!(runs("bash git.sh -c 'git log'; echo 'git log'").is_empty());
}
