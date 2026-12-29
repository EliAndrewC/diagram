// The rules' problems, the commit rewrite and the decider's branches.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::{
    backtick_problem, coauthor_problem, commit_dash_m_problem, commit_dash_m_rewrite, decide,
    judge, parse_error, parse_refusal, segments, verdict,
};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

const OK: &str = "git commit -F - <<'EOF'\n236: x\n\nCo-Authored-By: Claude Opus 5 (1M context) <noreply@anthropic.com>\nEOF";

fn here() -> PathBuf {
    PathBuf::from("/")
}

fn co(cmd: &str) -> Option<String> {
    coauthor_problem(cmd, Path::new("/"))
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.parse.
#[test]
fn the_parse_uses_the_tools_own_options() {
    assert_eq!(parse_error("echo hi"), None);
    assert!(parse_error("if true; then").is_some());
    assert_eq!(parse_error("shopt -s extglob\nls !(x)"), None);
    assert_eq!(parse_refusal(-1, ""), None);
    assert_eq!(
        parse_refusal(2, "").as_deref(),
        Some("bash refused to parse the command (exit 2)")
    );
    assert_eq!(parse_refusal(2, "bad").as_deref(), Some("bad"));
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.executing_backtick.
#[test]
fn a_backtick_that_would_run_is_named() {
    assert!(backtick_problem("echo \"use `make quick` first\"").is_some());
    assert!(backtick_problem("cat <<EOF\nsee `make done`\nEOF").is_some());
    assert_eq!(backtick_problem("echo 'use `make quick`'"), None);
    assert_eq!(backtick_problem("cat <<'EOF'\nsee `make done`\nEOF"), None);
    assert_eq!(backtick_problem("x=$(date)"), None);
    let many = backtick_problem("echo \"`a` `b` `c` `d`\"").unwrap();
    assert!(many.ends_with("(and 1 more)"));
}

// A `$'...'` ANSI-C string is quoted as a single-quoted one is - bash runs no backtick inside it - and its `\'` does not close it;
// outside it, and inside double quotes where `$'` is two plain characters, a span still runs.
// Asserts SHELL_COMMAND_CHECKED_FIRST.executing_backtick.
#[test]
fn an_ansi_c_string_runs_no_backtick() {
    assert_eq!(backtick_problem("printf $'see `make quick`\\n'"), None);
    assert_eq!(backtick_problem("echo $'it\\'s `make done`'"), None);
    assert!(backtick_problem("echo $'a' \"`make quick`\"").is_some());
    assert!(backtick_problem("echo \"$'`make quick`'\"").is_some());
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.commit_dash_m.
#[test]
fn a_dash_m_that_needs_a_heredoc_is_named() {
    assert_eq!(
        commit_dash_m_problem("git commit -m \"a plain message\""),
        None
    );
    assert_eq!(
        commit_dash_m_problem("git commit -am 'a plain message'"),
        None
    );
    assert!(
        commit_dash_m_problem("git commit -m \"the pond's own \"center\" thing\"")
            .unwrap()
            .contains("several quoted pieces")
    );
    assert!(commit_dash_m_problem("git commit -m \"one\" -m \"two\"")
        .unwrap()
        .contains("2 separate"));
    assert!(
        commit_dash_m_problem("git commit -m \"line one\nline two\"")
            .unwrap()
            .contains("newline")
    );
    assert!(commit_dash_m_problem("git commit -am \"line one\nline two\"").is_some());
    assert!(commit_dash_m_problem(r#"git commit -m "say \"hi\"""#)
        .unwrap()
        .contains("double quote"));
    assert_eq!(commit_dash_m_problem("echo \"one\" \"two\""), None);
    assert_eq!(commit_dash_m_problem("git log --grep \"a \"b\" c\""), None);
    assert!(
        commit_dash_m_problem("A=b sudo /usr/bin/git --no-pager commit --message=\"a\nb\"")
            .is_some()
    );
    assert!(commit_dash_m_problem("git commit -m\"a\nb\"").is_some());
    // an inner quote around a phrase leaves one quoted piece in the message's word, the rest going to git as paths
    for cut in [
        r#"git commit -m "the "big one" fix""#,
        r#"git commit -am "the "big one" fix""#,
        r#"git commit -m"the "big one" fix""#,
        r#"git commit --message="the "big one" fix""#,
        "git commit -m 'the 'big one' fix'",
        r#"git commit -m ""big one" fix""#,
    ] {
        let said = commit_dash_m_problem(cut).unwrap_or_default();
        assert!(said.contains("several quoted pieces"), "{cut}");
        assert_eq!(commit_dash_m_rewrite(cut), None, "{cut}");
    }
    for whole in [
        r#"(cd a && git commit -m "a message")"#,
        r#"git commit -m "a message">log"#,
        r#"git commit -m"a message""#,
        "git commit -m $'a message'",
        "git commit -m fix:' a message'",
        "git commit -m one",
    ] {
        assert_eq!(commit_dash_m_problem(whole), None, "{whole}");
    }
    assert_eq!(commit_dash_m_problem("A=b"), None);
    assert_eq!(commit_dash_m_problem("git -q"), None);
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.coauthor_address.
#[test]
fn a_co_author_arrives_by_every_route() {
    assert_eq!(co(OK), None);
    assert!(co(&OK.replace("noreply@", "duplicate@")).is_some());
    assert!(
        co("git commit -m 'x' --trailer 'Co-authored-by: Someone <other@example.com>'").is_some()
    );
    assert!(co("git commit -m 'x' --trailer='Co-authored-by: nobody'")
        .unwrap()
        .contains("'nobody'"));
    assert_eq!(
        co("git commit -F - <<'EOF'\nx\n\nClaude-Session: https://example\nEOF"),
        None
    );
    // git's `--trailer` takes `=` for its `:`, which a message's own line does not
    for equals in [
        "git commit -m x --trailer 'Co-authored-by=X <x@example.com>'",
        "git commit -m x --trailer='Co-authored-by = X <x@example.com>'",
    ] {
        let said = co(equals).unwrap_or_default();
        assert!(said.contains("'x@example.com'"), "{equals}");
    }
    assert_eq!(
        co("git commit -m x --trailer 'Co-authored-by=C <noreply@anthropic.com>'"),
        None
    );
    assert_eq!(co("git commit -m 'co-authored-by=x'"), None);
    let dir = karo_os::tempdir::TempDir::new("guard-shell-msg");
    let f = dir.join("msg");
    std::fs::write(&f, "x\n\nCo-Authored-By: A <a@b.c>\n").unwrap();
    let path = f.to_string_lossy();
    assert!(co(&format!("git commit -F {path}")).is_some());
    assert!(co(&format!("git commit --file={path}")).is_some());
    assert_eq!(co("git commit -F /no/such"), None);
    std::fs::write(&f, "x".repeat(200_000)).unwrap();
    assert_eq!(co(&format!("git commit -F {path}")), None);
}

// a heredoc's delimiter is any word, and a body's line that is another word ends nothing
// Asserts SHELL_COMMAND_CHECKED_FIRST.coauthor_address.
#[test]
fn a_message_is_read_under_any_heredoc_delimiter() {
    for (open, close) in [
        ("<<'END-MSG'", "END-MSG"),
        ("<<\"END MSG\"", "END MSG"),
        ("<<\\EOF", "EOF"),
        ("<<EOF.1", "EOF.1"),
        ("<<-'E-F'", "\tE-F"),
    ] {
        let of = |who: &str| {
            format!("git commit -F - {open}\nx\n\nEND\n\nCo-Authored-By: A <{who}>\n{close}")
        };
        assert!(co(&of("a@b.c")).is_some(), "{open}");
        assert_eq!(co(&of("noreply@anthropic.com")), None, "{open}");
    }
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.message_moved.
#[test]
fn an_unambiguous_message_is_rewritten() {
    let rw = commit_dash_m_rewrite("git add x && git commit -q -m \"one\ntwo\" -m 'Co-Authored-By: C <noreply@anthropic.com>' && git log -1");
    assert_eq!(rw.as_deref(), Some("git add x && git commit -q -F - <<'EOF' && git log -1\none\ntwo\n\nCo-Authored-By: C <noreply@anthropic.com>\nEOF"));
    assert_eq!(
        commit_dash_m_rewrite("git commit -am \"a\nb\"").as_deref(),
        Some("git commit -a -F - <<'EOF'\na\nb\nEOF")
    );
    assert_eq!(
        commit_dash_m_rewrite("git commit -m 'say \"hi\"\nEOF'").as_deref(),
        Some("git commit -F - <<'EOF_'\nsay \"hi\"\nEOF\nEOF_")
    );
    assert_eq!(
        commit_dash_m_rewrite("git commit -m \"a\nb\"\necho next").as_deref(),
        Some("git commit -F - <<'EOF'\na\nb\nEOF\necho next")
    );
    assert_eq!(
        commit_dash_m_rewrite("git commit -am 'one\ntwo' -am 'three'").as_deref(),
        Some("git commit -a -F - <<'EOF' -a\none\ntwo\n\nthree\nEOF")
    );
    for refused in [
        "git commit -m \"the pond's own \"center\" thing\"",
        "git commit -m \"costs $5\nnow\"",
        "git commit -m \"a\nb\" && cat <<'X'\nx\nX",
        "git commit -m \"a\nb\"; git commit -m \"c\nd\"",
        "git commit -m \"a\nb\" -F f",
        "git commit -m\"a\nb\"",
        "git commit -m",
        "git commit -q",
        "ls",
        "git commit -m x",
        "git commit -m 'a' -m 'a'",
        "git commit -m '`a`\nb'  'x",
    ] {
        assert_eq!(commit_dash_m_rewrite(refused), None, "{refused}");
    }
}

// The body of the moved message begins where bash reads it: past a newline a backslash continues or a later quoted string holds, and
// at the end of a comment whatever it ends in.
// Asserts SHELL_COMMAND_CHECKED_FIRST.message_moved.
#[test]
fn a_moved_message_goes_in_at_the_lines_own_end() {
    for (cmd, moved) in [
        (
            "git commit -m 'a' -m 'b' && gh pr create --body \"x\ny\"\nls",
            "git commit -F - <<'EOF' && gh pr create --body \"x\ny\"\na\n\nb\nEOF\nls",
        ),
        (
            "git commit -m 'a' -m 'b'; gh pr create --body 'x\ny'",
            "git commit -F - <<'EOF'; gh pr create --body 'x\ny'\na\n\nb\nEOF",
        ),
        (
            "git commit -m 'a' \\\n  -m 'b' \\\n  && ls\npwd",
            "git commit -F - <<'EOF' \\\n \\\n  && ls\na\n\nb\nEOF\npwd",
        ),
        (
            "git commit -m \\\n 'a\nb'",
            "git commit -F - <<'EOF'\na\nb\nEOF",
        ),
        (
            "git commit -m 'a\nb' # it's \\\nls 'x'",
            "git commit -F - <<'EOF' # it's \\\na\nb\nEOF\nls 'x'",
        ),
        (
            "git commit -m 'a\nb' && x=\"é ${y:-\"c\nd\"}\"\nls",
            "git commit -F - <<'EOF' && x=\"é ${y:-\"c\nd\"}\"\na\nb\nEOF\nls",
        ),
        (
            "git commit -m 'a\nb' && \\\n# it's\nls 'x'",
            "git commit -F - <<'EOF' && \\\n# it's\na\nb\nEOF\nls 'x'",
        ),
    ] {
        assert_eq!(commit_dash_m_rewrite(cmd).as_deref(), Some(moved), "{cmd}");
    }
    for unsure in [
        "git commit -m 'a\nb' && x=$(echo a\necho b)",
        "git commit -m 'a\nb' && echo $'it\\'s'\nls 'x'",
        "git commit -m 'a\nb' \\",
    ] {
        assert_eq!(commit_dash_m_rewrite(unsure), None, "{unsure}");
    }
}

// A commit written over continued lines, or after a comment, is the commit bash runs, and its message is judged.
// Asserts SHELL_COMMAND_CHECKED_FIRST.commit_dash_m.
#[test]
fn a_dash_m_on_a_continued_line_is_named() {
    for cmd in [
        "git add a && \\\n git commit -m \"say \"hi\" now\"",
        "git add a && \\\ngit commit -m \"a \"b\" c\"",
        "git \\\n  commit \\\n  -m 'one' \\\n  -m 'two'",
        "git com\\\nmit -m 'one\ntwo'",
        "# it's staged \\\ngit commit -m 'one' -m 'two'",
        "cat > f <<'E' \\\n && git commit -m 'one' -m 'two'\nx\nE",
    ] {
        assert!(commit_dash_m_problem(cmd).is_some(), "{cmd}");
    }
    for cmd in [
        "git add a && \\\n git commit -m 'one'",
        // bash drops a backslash-newline inside double quotes, so the message is one line
        "git commit -m \"one \\\ntwo\"",
        "ls # git commit -m 'one' -m 'two'",
        "echo a#b && git commit -m 'one'",
    ] {
        assert_eq!(commit_dash_m_problem(cmd), None, "{cmd}");
    }
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.coauthor_address.
#[test]
fn a_co_author_on_a_continued_line_is_read() {
    let dir = karo_os::tempdir::TempDir::new("guard-shell-msg-continued");
    let f = dir.join("msg");
    std::fs::write(&f, "x\n\nCo-Authored-By: A <a@b.c>\n").unwrap();
    let path = f.to_string_lossy();
    assert!(co(&format!("git add a && \\\n git commit -F {path}")).is_some());
    assert!(co(&format!("git add a && \\\n git commit \\\n -F \\\n {path}")).is_some());
    let foreign = OK.replace("noreply@", "duplicate@");
    assert!(co(&format!("git add a && \\\n {foreign}")).is_some());
    assert_eq!(co(&format!("git add a && \\\n {OK}")), None);
}

#[test]
fn words_are_kept_as_written() {
    let segs = segments("a\\ b 'c' \"d\\\"e\" 'open; next");
    assert_eq!(segs[0][0].value, "a b");
    assert_eq!(segs[0][1].raw, "'c'");
    assert_eq!(segs[0][2].value, "d\"e");
    assert_eq!(segs[0][3].value, "open; next");
    assert_eq!(segments(" ; | ").len(), 0);
    assert_eq!(segments("\"unterminated")[0][0].raw, "\"unterminated");
    assert_eq!(segments("x\\")[0][0].value, "x\\");
}

fn run(cmd: &str) -> Vec<Answer> {
    karo_os::log::quiet();
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "tool_input": {"command": cmd, "description": "d"}}),
    };
    judge(&e, &Session::from_input(&e.input), here())
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.escape.
// Asserts SHELL_COMMAND_CHECKED_FIRST.message_moved.
#[test]
fn the_answers() {
    assert!(refused(&run("if true; then"), "the command does not parse"));
    assert!(refused(&run("echo \"a `b`\""), "COMMAND SUBSTITUTION"));
    assert!(refused(
        &run("git commit -m \"a \"b\" c\""),
        "Use the heredoc form"
    ));
    assert!(refused(
        &run("git commit -m 'x' --trailer 'Co-authored-by: A <a@b.c>'"),
        "The co-author address is"
    ));
    // the cut-conflict rule's message is whole, without the wrapper of the other rules
    let cut = run("git merge x | tail -3");
    assert!(refused(&cut, "BLOCKED: a `git merge` piped into `tail`"));
    assert!(!refused(&cut, "Refused correct work:"));
    assert!(run("echo fine").is_empty());
    assert!(run("").is_empty());
    assert!(run("echo \"a `b`\"  # SHELL_CHECK_OK: quoting a transcript verbatim").is_empty());
    assert!(refused(
        &run("echo \"a `b`\"  # SHELL_CHECK_OK"),
        "with no reason"
    ));
    let got = run("git commit -m 'a\nb'");
    assert!(
        matches!(&got[..], [Answer::Rewrite(v), Answer::Notice(n)] if v["command"] == "git commit -F - <<'EOF'\na\nb\nEOF" && v["description"] == "d" && n.contains("moved from -m"))
    );
    assert!(verdict("echo ok", Path::new("/")).is_none());
    // a heredoc body holding a recipe's substitution, refused under its own rule
    let body = concat!(
        "cat > /dev/null <<'E'\na=$",
        "$(git rev-parse --show-toplevel)\nE"
    );
    let prompted = verdict(body, Path::new("/"));
    assert_eq!(prompted.map(|(rule, _)| rule), Some("heredoc-prompt"));
    // a sed -i script opening on a variable, refused whole under its own rule
    let edited = run("sed -i \"${n}s/a/b/\" f");
    assert!(refused(&edited, "BLOCKED: `sed -i` with the script"));
    assert!(!refused(&edited, "Refused correct work:"));
    // a search of the whole container, refused whole under its own rule: of plain words alone, and with a quote
    for walk in ["find / -name x", "find / -name 'x*'"] {
        let walked = run(walk);
        assert!(refused(&walked, "BLOCKED: this `find` walks the whole"));
        assert!(!refused(&walked, "Refused correct work:"));
    }
    assert!(run("find / -name x  # SHELL_CHECK_OK: the file may be anywhere").is_empty());
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"cwd": "/", "tool_input": {"command": "echo ok"}}),
    };
    assert!(decide(&e, &Session::from_input(&e.input)).is_empty());
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.parse.
#[test]
fn plain_words_need_no_parse_and_a_reserved_word_or_a_quote_still_gets_one() {
    assert!(super::plain_words("ls -la /tmp/a.txt"));
    assert!(super::plain_words("make test-file FILE=tests/x.py"));
    assert!(!super::plain_words("if true"));
    assert!(!super::plain_words("echo 'a'"));
    assert!(!super::plain_words("ls; ls"));
    assert!(!super::plain_words("cat <a"));
    assert!(!super::plain_words("a\nb"));
    let event = karo_hooks::protocol::Event {
        name: "PreToolUse".to_owned(),
        input: serde_json::json!({"cwd": "/tmp", "tool_name": "Bash", "tool_input": {"command": "echo 'a'"}}),
    };
    let session = karo_os::session::Session::from_input(&event.input);
    assert!(super::judge(&event, &session, "/".into()).is_empty());
    let unfinished = karo_hooks::protocol::Event {
        name: "PreToolUse".to_owned(),
        input: serde_json::json!({"tool_name": "Bash", "tool_input": {"command": "if true"}}),
    };
    assert!(!super::judge(&unfinished, &session, "/".into()).is_empty());
}

// A commit is read however git is spelled and behind any wrapper, and past git's own options with their values (`-C <dir>`, the
// project's form for every git call); a program whose name only ends in git is not git.
// Asserts SHELL_COMMAND_CHECKED_FIRST.commit_dash_m.
#[test]
fn a_commit_is_read_however_git_is_spelled() {
    for s in [
        "git",
        "\\git",
        "\"git\"",
        "nice -n 5 git",
        "command git",
        "env -i git",
        "nohup git",
        "git -C /x",
        "git -c a.b=c --git-dir /x/.git",
        "git --attr-source HEAD",
    ] {
        let cmd = format!("{s} commit -m \"one\" -m \"two\"");
        assert!(commit_dash_m_problem(&cmd).is_some(), "{cmd}");
    }
    assert_eq!(
        commit_dash_m_problem("/tmp/mygit commit -m \"one\" -m \"two\""),
        None
    );
    assert_eq!(
        commit_dash_m_problem("git -C /x log -m \"one\" -m \"two\""),
        None
    );
}

// Would catch a commit passed because the script's own words (`then`, `do`, `{`), a `(` or a `case` pattern stand before its git, and
// a word of those that is only text read as one.
// Asserts SHELL_COMMAND_CHECKED_FIRST.commit_dash_m.
#[test]
fn a_commit_behind_the_scripts_own_words_is_read() {
    for (before, after) in [
        ("if a; then ", "; fi"),
        ("if a; then b; else ", "; fi"),
        ("if ", "; then b; fi"),
        ("for x in a b; do ", "; done"),
        ("{ ", "; }"),
        ("(", ")"),
        ("( ", " )"),
        ("((", ") )"),
        ("if a; then (X=1 nice ", "); fi"),
        ("! ", ""),
        ("f() { ", "; }"),
        ("case $x in a) ", ";; esac"),
        ("case $x in a) b;; c) ", ";; esac"),
    ] {
        let cmd = format!("{before}git commit -m \"one\" -m \"two\"{after}");
        assert!(commit_dash_m_problem(&cmd).is_some(), "{cmd}");
    }
    for cmd in [
        "echo then git commit -m \"one\" -m \"two\"",
        "\"then\" git commit -m \"one\" -m \"two\"",
        "\"(git\" commit -m \"one\" -m \"two\"",
        "if a; then git commit -m \"one\"; fi",
        "case",
        "(",
    ] {
        assert_eq!(commit_dash_m_problem(cmd), None, "{cmd}");
    }
}

// Would catch a message behind `then` or in a group moved to where bash does not read it, or moved past a `)` that closes on it.
// Asserts SHELL_COMMAND_CHECKED_FIRST.message_moved.
#[test]
fn a_message_behind_the_scripts_own_words_is_moved() {
    assert_eq!(
        commit_dash_m_rewrite("if a; then git commit -m \"a\nb\"; fi").as_deref(),
        Some("if a; then git commit -F - <<'EOF'; fi\na\nb\nEOF")
    );
    assert_eq!(
        commit_dash_m_rewrite("{ git commit -m \"a\nb\"; }").as_deref(),
        Some("{ git commit -F - <<'EOF'; }\na\nb\nEOF")
    );
    assert_eq!(commit_dash_m_rewrite("(git commit -m \"a\nb\")"), None);
}

// Would catch a foreign address passed by a route the reader of messages misses: words after a heredoc's opener, a one-word line in its
// body, a bundled or glued `-F`, git's `-C`, an earlier `cd`, and `--file=` beside the call's directory.
// Asserts SHELL_COMMAND_CHECKED_FIRST.coauthor_address.
#[test]
fn a_foreign_co_author_is_refused_by_every_route() {
    let dir = karo_os::tempdir::TempDir::new("guard-shell-every-route");
    let base: &Path = &dir;
    let trailer = "Co-Authored-By: A <a@b.c>";
    std::fs::create_dir(base.join("sub")).unwrap();
    std::fs::write(base.join("sub/msg"), format!("x\n\n{trailer}\n")).unwrap();
    let passed: Vec<String> = [
        format!("git commit -F - <<'EOF' && git push\nx\n\n{trailer}\nEOF"),
        format!("git commit -F - <<'EOF'\nx\n\nword\n\n{trailer}\nEOF"),
        "git commit -aF 'sub/msg'".to_owned(),
        "git commit -F'sub/msg'".to_owned(),
        "git -C sub commit -F 'msg'".to_owned(),
        "cd sub && git commit -F msg".to_owned(),
        "git commit --file='sub/msg'".to_owned(),
    ]
    .into_iter()
    .filter(|cmd| coauthor_problem(cmd, base).is_none())
    .collect();
    assert!(passed.is_empty(), "{passed:#?}");
}

// Would catch the body put inside a continued line or a later string, where the message loses its subject to the command.
// Asserts SHELL_COMMAND_CHECKED_FIRST.message_moved.
#[test]
fn a_moved_message_starts_after_the_whole_line() {
    assert_eq!(
        commit_dash_m_rewrite("git commit -m 'a' \\\n  -m 'b'").as_deref(),
        Some("git commit -F - <<'EOF' \\\n\na\n\nb\nEOF")
    );
    assert_eq!(
        commit_dash_m_rewrite("git commit -m 'a' -m 'b' && echo 'x\ny'\nls").as_deref(),
        Some("git commit -F - <<'EOF' && echo 'x\ny'\na\n\nb\nEOF\nls")
    );
    for refused in [
        "git commit -m 'a' -m 'b' && echo $(ls\n)",
        "git commit -aF 'f' -m 'a\nb'",
    ] {
        assert_eq!(commit_dash_m_rewrite(refused), None, "{refused}");
    }
}

// Would catch a commit of plain words passed before the commit's two rules are asked.
// Asserts SHELL_COMMAND_CHECKED_FIRST.commit_dash_m.
// Asserts SHELL_COMMAND_CHECKED_FIRST.coauthor_address.
#[test]
fn a_commit_of_plain_words_is_judged() {
    let dir = karo_os::tempdir::TempDir::new("guard-shell-plain");
    let msg = dir.join("msg");
    std::fs::write(&msg, "x\n\nCo-Authored-By: A <a@b.c>\n").unwrap();
    for (cmd, says) in [
        (
            "git commit -m one -m two".to_owned(),
            "Use the heredoc form",
        ),
        (
            format!("git commit -F {}", msg.display()),
            "The co-author address is",
        ),
        (
            "git commit --trailer Co-authored-by:x@y.z".to_owned(),
            "The co-author address is",
        ),
    ] {
        assert!(super::plain_words(&cmd), "{cmd}");
        assert!(refused(&run(&cmd), says), "{cmd}");
    }
    assert!(run("git commit -m one").is_empty());
}
