// The routes a commit's message takes, and where a line ends for a heredoc's body.

use std::path::Path;

use super::{given, line_end, messages, Gives};
use crate::guards::shell_check_hooks::segments;

const FOREIGN: &str = "x\n\nCo-Authored-By: A <a@b.c>\n";

fn args(cmd: &str) -> Vec<(Gives, String)> {
    given(&segments(cmd).concat())
}

// Would catch an option's value read as an option, or a bundled or glued one missed.
// Asserts SHELL_COMMAND_CHECKED_FIRST.coauthor_address.
#[test]
fn an_option_is_read_as_git_reads_it() {
    let one = |g, v: &str| vec![(g, v.to_owned())];
    for file in ["-F f", "-Ff", "-aF f", "-aFf", "--file f", "--file=f"] {
        assert_eq!(args(file), one(Gives::File, "f"), "{file}");
    }
    for message in ["-m f", "-mf", "-qam f", "--message=f"] {
        assert_eq!(args(message), one(Gives::Message, "f"), "{message}");
    }
    assert_eq!(args("--trailer=f"), one(Gives::Trailer, "f"));
    // a value is no option: `-C`'s, `-S`'s own word, and a path after `--`
    assert_eq!(args("-C -F"), one(Gives::Other, "-F"));
    assert_eq!(args("-SmyFkey"), one(Gives::Other, "myFkey"));
    assert_eq!(args("-S x"), one(Gives::Other, ""));
    assert_eq!(args("-F"), one(Gives::File, ""));
    assert!(args("-q --amend path - -- -F f").is_empty());
}

// Would catch a message file looked for where the shell or git does not stand.
// Asserts SHELL_COMMAND_CHECKED_FIRST.coauthor_address.
#[test]
fn a_message_file_is_read_where_git_stands() {
    let dir = l7r_base::tempdir::TempDir::new("guard-shell-routes");
    let base: &Path = &dir;
    std::fs::create_dir(base.join("sub")).unwrap();
    std::fs::write(base.join("sub/msg"), FOREIGN).unwrap();
    let read = |cmd: &str| messages(cmd, base);
    for cmd in [
        "git commit -F sub/msg",
        "git commit --file=sub/msg",
        "git commit -aF sub/msg",
        "git commit -Fsub/msg",
        "git -C sub commit -F msg",
        "git -C sub commit --file=msg",
        "cd sub && git commit -F msg",
        "(cd sub; git commit -aFmsg)",
        "if true; then git commit -F sub/msg; fi",
    ] {
        assert_eq!(read(cmd), [FOREIGN], "{cmd}");
    }
    for cmd in [
        "git commit -F msg",
        "(cd sub); git commit -F msg",
        "cd none && git commit -F msg",
        "git log -F sub/msg # commit",
        "cat sub/msg",
    ] {
        assert!(read(cmd).is_empty(), "{cmd}");
    }
}

// Would catch a body cut at a one-word line, lost to the words after its opener, or taken from another command's heredoc.
// Asserts SHELL_COMMAND_CHECKED_FIRST.coauthor_address.
#[test]
fn a_commits_stdin_is_read_whole() {
    let body = "subject\n\nword\n\nCo-Authored-By: A <a@b.c>\n";
    for cmd in [
        format!("git commit -F - <<'EOF' && git push\n{body}EOF"),
        format!("git commit -aF- <<'EOF'\n{body}EOF\necho done"),
        format!("cat <<'EOF' | git commit -F -\n{body}EOF"),
    ] {
        assert_eq!(messages(&cmd, Path::new("/")), [body], "{cmd}");
    }
    let other = format!("cat > f <<'X'\n{body}X\ngit commit -F - <<'EOF'\nmine\nEOF");
    assert_eq!(messages(&other, Path::new("/")), ["mine\n"]);
    let built = format!("git commit -m \"$(cat <<'EOF'\n{body}EOF\n)\"");
    let mine = body.to_owned();
    assert!(messages(&built, Path::new("/")).contains(&mine));
    // a file an `echo` or a `printf` writes first, and a message built of one
    for cmd in [
        "printf 'x\n\nCo-Authored-By: A <a@b.c>\n' > m && git commit -F m",
        "git commit -m \"$(printf 'x\n\nCo-Authored-By: A <a@b.c>\n')\"",
    ] {
        let bad = super::super::coauthor_problem(cmd, Path::new("/"));
        assert!(bad.is_some(), "{cmd}");
    }
    // a file this command writes first, by name and through a `<`
    for commit in ["-F m", "--file=m", "-F - < m"] {
        for write in ["cat > m", "cat >m", "tee m"] {
            let cmd = format!("{write} <<'EOF'\n{body}EOF\ngit commit {commit}");
            assert_eq!(messages(&cmd, Path::new("/")), [body], "{cmd}");
        }
    }
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.message_moved.
#[test]
fn a_line_ends_where_bash_ends_it() {
    for (text, end) in [
        ("a", Some(1)),
        ("a\nb", Some(1)),
        ("a \\\n b\nc", Some(6)),
        ("a 'x\ny' \"z\\\"\n\"\nc", Some(14)),
        ("a # it's\nc", Some(8)),
        ("a#'\n'\nc", Some(5)),
        ("a $(b\n)\nc", None),
        ("a \"$(b)\"\nc", None),
        ("a $'\\'\n'\nc", None),
        ("a (b)", Some(5)),
        ("a 'b", None),
        ("a \\", None),
    ] {
        assert_eq!(line_end(text), end, "{text:?}");
    }
}
