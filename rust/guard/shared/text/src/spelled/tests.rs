// A program read by its name through each spelling, and a name that only ends in it left alone.

use super::options;
use super::{before, command_at, name_of, names, program_of, script_at, wrapper_words};

// Asserts HISTORY_NEVER_REWRITTEN.git_however_spelled.
#[test]
fn a_word_names_its_program_by_its_last_path_part() {
    for w in [
        "git",
        "/usr/bin/git",
        "\\git",
        "\"git\"",
        "'/usr/bin/git'",
        "./git",
        "~/bin/git",
    ] {
        assert!(names(w, "git"), "{w}");
    }
    for w in [
        "/tmp/mygit",
        "legit",
        "git.sh",
        "/tmp/git/run",
        "gitk",
        "",
        ".git",
    ] {
        assert!(!names(w, "git"), "{w}");
    }
    assert_eq!(name_of("/bin/rm"), "rm");
}

// Asserts HISTORY_NEVER_REWRITTEN.git_however_spelled.
#[test]
fn the_command_word_stands_past_assignments_and_wrappers() {
    let at = |cmd: &str| {
        let words: Vec<&str> = cmd.split_whitespace().collect();
        command_at(&words)
    };
    assert_eq!(at("git status"), 0);
    assert_eq!(at("A=1 B=2 git status"), 2);
    assert_eq!(at("sudo /usr/bin/env A=1 command git status"), 4);
    assert_eq!(at("timeout 60 nice git status"), 3);
    assert_eq!(at("ionice -c 3 stdbuf -oL git status"), 5);
    assert_eq!(at("/usr/bin/timeout 60 git"), 2);
    // a command of wrappers alone has no command word; a word with `=` that is no assignment is one
    assert_eq!(at("env"), 1);
    assert_eq!(at("timeout"), 1);
    assert_eq!(at("1=2 git"), 0);
    assert_eq!(at("=x git"), 0);
    assert_eq!(at("a-b=c git"), 0);
    assert_eq!(program_of("A=1 exec /usr/bin/git -C /x status"), "git");
    assert_eq!(program_of("timeout 5 \\rm -rf x"), "rm");
    // a wrapper's options, each with its value where it takes one
    assert_eq!(program_of("env -i git status"), "git");
    assert_eq!(program_of("sudo -E -u x /usr/bin/git status"), "git");
    assert_eq!(program_of("env -u A -C /x B=1 nice -n 5 git status"), "git");
    assert_eq!(program_of("timeout -k 5 -s KILL 60 git status"), "git");
    assert_eq!(program_of("exec -a name git status"), "git");
    assert_eq!(program_of("sudo -- git status"), "git");
    assert_eq!(program_of("sudo --user=x git"), "git");
    assert_eq!(program_of("sudo -u"), "");
    assert_eq!(options("env", &["-", "git"]), 0);
    assert_eq!(options("nohup", &["-x", "-n", "git"]), 2);
    // a lookup runs nothing
    assert_eq!(program_of("command -v git"), "command");
    assert_eq!(program_of("A=1 command -V make"), "command");
    assert_eq!(program_of("command -p git status"), "git");
    assert_eq!(program_of("env"), "");
    assert_eq!(program_of(""), "");
}

// Asserts HISTORY_NEVER_REWRITTEN.git_however_spelled.
#[test]
fn the_pattern_texts_read_the_spellings_the_reader_reads() {
    let re =
        crate::regex::build(&format!(r"^(?:{})*{}git\b", wrapper_words(), before("git"))).unwrap();
    for cmd in [
        "git x",
        "/usr/bin/git x",
        "\\git x",
        "\"git\" x",
        "command git x",
        "/usr/bin/env '/usr/bin/git' x",
        "timeout 60 sudo git x",
        "sudo -E -u x git x",
        "env -i /usr/bin/git x",
        "timeout -k 5 60 nice -n 5 git x",
        "xargs -0 git x",
        "xargs -I {} git x",
        "/usr/bin/xargs -r -n 50 git x",
    ] {
        assert!(re.is_match(cmd).unwrap(), "{cmd}");
    }
    for cmd in [
        "X=/usr/bin/git x",
        "/tmp/mygit x",
        "legit x",
        "echo git x",
        "/tmp/git/run x",
        "git.sh x",
        "/usr/bin/git-lfs x",
    ] {
        assert!(!re.is_match(cmd).unwrap(), "{cmd}");
    }
}

// `xargs` runs the program after its own options, each with its value where it takes one (`-I {}`, `-n 50`, `-a list`; `-n50` and
// `--max-args=5` are one word), so `xargs -0 git add --` is a git command.
// Asserts HISTORY_NEVER_REWRITTEN.git_however_spelled.
#[test]
fn xargs_runs_the_program_after_its_own_options() {
    assert_eq!(program_of("xargs -0 git add --"), "git");
    assert_eq!(program_of("xargs -I {} git show {}"), "git");
    assert_eq!(program_of("xargs -r -n 50 /usr/bin/git log"), "git");
    assert_eq!(program_of("xargs -r -n50 git log"), "git");
    assert_eq!(program_of("xargs --max-args=5 -a list rm -f"), "rm");
    assert_eq!(
        program_of("/usr/bin/xargs -P 4 -L 1 -d , -E x -s 99 git add"),
        "git"
    );
    assert_eq!(program_of("xargs"), "");
}

// `flock` runs the program after its own options and its lock file (`flock [-n|-s|-x|-w N|-E N] <file> <command>`, util-linux
// 2.39's manual), and `time`'s `-f FMT` and `-o FILE` take their value (GNU time 1.9).
// Asserts HISTORY_NEVER_REWRITTEN.git_however_spelled.
#[test]
fn flock_runs_the_program_after_its_lock_file_and_time_reads_its_format() {
    assert_eq!(program_of("flock /tmp/heavy.lock make rust-test"), "make");
    assert_eq!(program_of("flock -w 10 /tmp/x make rust-test"), "make");
    assert_eq!(
        program_of("flock -n -E 3 /tmp/x /usr/bin/git status"),
        "git"
    );
    assert_eq!(program_of("flock --timeout=5 -s /tmp/x make x"), "make");
    assert_eq!(program_of("/usr/bin/flock --wait 5 /tmp/x make x"), "make");
    assert_eq!(program_of("timeout 60 flock /tmp/x env A=1 make x"), "make");
    // a descriptor's lock runs nothing; a command string is the shell's
    assert_eq!(program_of("flock 9"), "");
    assert_eq!(program_of("flock -u"), "");
    assert_eq!(program_of("time -f %e make x"), "make");
    assert_eq!(program_of("time -o /tmp/t -f %M git status"), "git");
    assert_eq!(
        program_of("/usr/bin/time --format=%e --output /tmp/t make x"),
        "make"
    );
    assert_eq!(program_of("time -p make x"), "make");
    let re =
        crate::regex::build(&format!(r"^(?:{})*{}git\b", wrapper_words(), before("git"))).unwrap();
    for cmd in [
        "flock /tmp/x git x",
        "flock -w 10 /tmp/x git x",
        "time -f %e git x",
        "/usr/bin/time -o /tmp/t git x",
        "setsid -f git x",
        "xargs -o git x",
    ] {
        assert!(re.is_match(cmd).unwrap(), "{cmd}");
    }
}

#[test]
fn a_script_is_found_as_the_command_and_as_a_shell_s_file() {
    let run = |cmd: &str| -> String {
        let words: Vec<&str> = cmd.split_whitespace().collect();
        words[script_at(&words)..].join(" ")
    };
    for (cmd, want) in [
        ("scripts/a.sh push", "scripts/a.sh push"),
        ("A=1 timeout 600 scripts/a.sh push", "scripts/a.sh push"),
        ("/bin/bash scripts/a.sh push", "scripts/a.sh push"),
        ("env B=2 bash -eo pipefail +x a.sh push", "a.sh push"),
        ("bash --norc --rcfile f a.sh", "a.sh"),
        (". a.sh", "a.sh"),
        // no script file: a string, a shell's stdin, an option with no value
        ("bash -xc a.sh", ""),
        ("bash", ""),
        ("bash -o", ""),
    ] {
        assert_eq!(run(cmd), want, "{cmd}");
    }
}

// Would catch an option read by one of the two readers and not the other, or a value taken for the program (S1231). `xargs --eof`
// and `--max-lines` take a value only after `=`: on findutils 4.10, `printf 'a\nb\n' | xargs --max-lines echo X` prints `X a`
// and `X b`.
// Asserts HISTORY_NEVER_REWRITTEN.git_however_spelled.
#[test]
fn a_wrapper_s_option_and_its_value_are_read_past_by_both_readers() {
    let re =
        crate::regex::build(&format!(r"^(?:{})*{}git\b", wrapper_words(), before("git"))).unwrap();
    let mut missed = Vec::new();
    for cmd in [
        "sudo -U bob git add",
        "sudo --user bob git add",
        "sudo --other-user bob git add",
        "sudo --chroot /x --close-from 3 git add",
        "sudo --command-timeout 5 -r role --type t git add",
        "sudo -nu bob git add",
        "sudo -ubob git add",
        "env --unset A --split-string B=1 -a n git add",
        "nice --adjustment 5 git add",
        "stdbuf -oL git add",
        "stdbuf -o L -e 0 git add",
        "ionice -c 3 git add",
        "ionice --class idle -n7 git add",
        "timeout --signal KILL --kill-after 5 60 git add",
        "xargs --max-lines git add",
        "xargs --eof git add",
        "xargs --max-lines=2 --eof=x git add",
        "xargs --max-args 5 --process-slot-var V git add",
        "xargs -0I {} git add",
        "xargs -iI git add",
        "flock --timeout 5 -nE 3 /tmp/x git add",
        "time --output /tmp/t -vf %e git add",
        "exec -cla name git add",
    ] {
        if program_of(cmd) != "git" {
            missed.push(format!("reader: {cmd}"));
        }
        if !re.is_match(cmd).unwrap() {
            missed.push(format!("pattern: {cmd}"));
        }
    }
    assert_eq!(missed, Vec::<String>::new());
    assert_eq!(program_of("xargs --max-lines add git"), "add");
}
