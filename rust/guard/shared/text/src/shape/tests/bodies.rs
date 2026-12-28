// Which here-document bodies are kept as code, and that a blanked one leaves every byte after it where it stood.

use super::super::blank_text_bodies;
use super::super::bodies::{runs, Runs};

// Catches a script's body read as text (its loop would go without a ceiling), and a file's text read as a script.
#[test]
fn a_body_is_run_by_the_command_that_reads_it() {
    for (before, after, by) in [
        ("cat > /tmp/n.md ", "", Runs::Nobody),
        ("cat ", " > /tmp/n.sh; bash /tmp/n.sh", Runs::Nobody),
        ("cat ", " || bash", Runs::Nobody),
        ("cat ", " | tee /tmp/bash.md", Runs::Nobody),
        // a name as the last plain argument cannot be told from a wrapper's shell: the body stays read
        ("cat ", " | tee /tmp/bash", Runs::Shell),
        ("bash -n x; cat 2>&1 > /tmp/bash ", "", Runs::Nobody),
        ("git commit -m \"run bash\" -F - ", "", Runs::Nobody),
        ("bash -c 'cat ", "", Runs::Nobody),
        ("git commit -F - -- . ", "", Runs::Nobody),
        ("bash run.sh ", "", Runs::Nobody),
        ("bash -c 'cat > f' ", "", Runs::Nobody),
        ("bash run.sh \"$(cat ", "", Runs::Nobody),
        ("ssh -p 22 host 'cat > f; bash f' ", "", Runs::Nobody),
        ("cat ", " | ssh host 'cat > f'", Runs::Nobody),
        ("ssh -p 22 host ", " > /tmp/log", Runs::Shell),
        ("ssh host 'cd x && bash -s' ", "", Runs::Shell),
        ("ssh host \"$(cat ", "", Runs::Shell),
        ("docker exec -i c sh -c 'bash -s' ", "", Runs::Shell),
        (". /dev/stdin ", "", Runs::Shell),
        ("bash -euo pipefail ", "", Runs::Shell),
        ("sudo -u x -s ", "", Runs::Shell),
        ("sudo -i ", "", Runs::Shell),
        ("su - x ", "", Runs::Shell),
        ("su x ", "", Runs::Shell),
        ("chroot /d ", "", Runs::Shell),
        ("$SHELL ", "", Runs::Shell),
        ("sudo -u x tee /tmp/n ", "", Runs::Nobody),
        ("su x -c 'cat > f' ", "", Runs::Nobody),
        ("bash ", "", Runs::Shell),
        ("A=1 timeout 5 /bin/bash -s 'a; b' 2>&1 ", "", Runs::Shell),
        ("bash \\\n -s ", "", Runs::Shell),
        ("cat ", " | tee /tmp/x | sh", Runs::Shell),
        ("cat ", " |& sh", Runs::Shell),
        ("bash -c \"$(cat ", "", Runs::Shell),
        ("source <(cat ", "", Runs::Shell),
        ("python3 - ", " | bash", Runs::Program),
        ("cat ", " | python3", Runs::Program),
    ] {
        assert_eq!(
            (before, after, runs(before, after, "")),
            (before, after, by)
        );
    }
}

// Catches a script put in a variable and then run read as text, and a message put in one read as a script.
#[test]
fn a_body_in_a_variable_is_run_where_a_shell_is_handed_it() {
    for (before, later, by) in [
        ("S=$(cat ", "\n)\nssh h \"$S\"", Runs::Shell),
        ("S=$(cat ", "\n)\necho \"$S\" | ssh h", Runs::Shell),
        ("S=$(cat ", "\n)\nbash -s <<< \"$S\"", Runs::Shell),
        ("S=$(cat ", "\n)\nbash notify.sh \"$S\"", Runs::Nobody),
        (
            "S=$(cat ",
            "\n)\necho \"$S\" | bash notify.sh",
            Runs::Nobody,
        ),
        ("S=$(cat ", "\n)\nbash -c \"$S\"", Runs::Shell),
        ("S=\"$(cat ", "\n)\"; echo \"${S}\" | sh", Runs::Shell),
        ("read -r -d '' S ", "\neval \"$S\"", Runs::Shell),
        (
            "S=$(cat ",
            "\n)\ngit commit -m \"$S\"; bash x",
            Runs::Nobody,
        ),
        ("S=$(cat ", "\n)\nbash -c \"$Sum ${S_2}\"", Runs::Nobody),
    ] {
        assert_eq!((before, runs(before, "", later)), (before, by));
    }
}

// Catches a byte moved by a wide character, a kept script's own here-document left in, and an apostrophe in one body opening a quote
// that hides the next opener's command.
#[test]
fn a_text_body_is_blanked_in_place() {
    let cmd = "cat > n <<'E'\nit's \u{e9}\nE\nbash <<S\nls\ncat > m <<I\nwords\nI\nS\necho end";
    let blanked = blank_text_bodies(cmd, false);
    assert_eq!(blanked.len(), cmd.len());
    assert_eq!(blanked.find("echo end"), cmd.find("echo end"));
    assert!(blanked.contains("bash <<S\nls\ncat > m <<I\n"), "{blanked}");
    assert!(!blanked.contains("words") && !blanked.contains("it's"));
    let program = "python3 - <<P\nx = 1\nP";
    assert_eq!(blank_text_bodies(program, true), program);
    assert!(!blank_text_bodies(program, false).contains("x = 1"));
    assert_eq!(blank_text_bodies("echo 1", false), "echo 1");
}

// Catches a body ended by its word behind blanks, which bash 5.3 reads on past (S2656): the rest of the body, read as commands or as
// text that runs, showed through each of these readers.
#[test]
fn an_indented_word_ends_no_body_but_a_dashed_one_behind_tabs() {
    use super::super::{blank_heredocs, executing_backticks, strip_heredocs};
    for (open, line, end) in [
        ("<<E", "  E", "E"),
        ("<<E", "\tE", "E"),
        ("<<E", "E ", "E"),
        ("<<-E", "  E", "\tE"),
        ("<<-E", "\t E", "E"),
    ] {
        let cmd = format!("cat {open} > f\na\n{line}\nmake x\n{end}\nls");
        assert_eq!(strip_heredocs(&cmd), "cat  <<BODY  > f\nls", "{cmd}");
        assert!(!blank_heredocs(&cmd).contains("make"), "{cmd}");
        let quoted = open.replace('E', "'E'");
        let cmd = format!("cat {quoted}\n{line}\n`a`\n{end}\necho `b`");
        assert_eq!(executing_backticks(&cmd, false), ["`b`"], "{cmd}");
        // an unquoted body's quotes are literal to its end
        let cmd = format!("cat {open}\n{line}\n'`a`'\n{end}\necho '`b`'");
        assert_eq!(executing_backticks(&cmd, false), ["`a`"], "{cmd}");
    }
}

// Catches `'it'\''s ...'` read unlike the shell, so that a pipe inside the word hands the here-document to a shell.
#[test]
fn a_pipe_inside_a_word_with_a_quote_in_it_hands_the_body_to_nobody() {
    assert_eq!(runs("cat ", r" > 'it'\''s | bash -s x'", ""), Runs::Nobody);
}
