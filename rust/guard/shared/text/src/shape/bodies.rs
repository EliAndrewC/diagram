// Which here-document bodies are code: a body is what its command reads on standard input, so it is commands only where a shell reads
// it, a program where an interpreter does, and otherwise the text of a file or a message.

use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{blank, run_by_interpreter, shell_quoted_spans, HEREDOC};

fn re(pattern: &str) -> Regex {
    crate::regex::build(pattern).unwrap_or_else(|e| unreachable!("a guard's own pattern: {e}"))
}

// Where one simple command ends: a separator, a pipe, a group's or a substitution's opening. The `&` of `2>&1` and `&>` ends none.
static ENDS: LazyLock<Regex> = LazyLock::new(|| re(r"[;|()`\n]|(?<![<>])&(?!>)"));
static REDIRECT: LazyLock<Regex> = LazyLock::new(|| re(r"\d*(?:&>|[<>])[<>&|]*\s*[^\s<>]*"));
// A shell that runs its standard input: its name wherever it stands, so no wrapper (`timeout 5`, `docker exec c`) need be known, with
// options alone after it, `-s`, or the input's own name. One given a script or a `-c` string hands that the input as text. `source`
// and `.` run it by its name alone.
static SHELL: LazyLock<Regex> = LazyLock::new(|| {
    re(concat!(
        r"(?:^|\s)\\?(?:(?:\S*/)?(?:ba|da|z|k)?sh|\$\{?SHELL\}?)(?:\s+(?:[-+][A-Za-z]*o\s+\w+|--[a-z-]+|[-+](?![A-Za-z]*[cs])[A-Za-z]+))*",
        r"(?:\s*$|\s+-[A-Za-z]*s[A-Za-z]*(?:\s|$)|\s+(?:-|/dev/stdin|/dev/fd/0)(?:\s|$))",
        r"|(?:^|\s)(?:source|\.)\s+/dev/(?:stdin|fd/0)(?:\s|$)",
    ))
});
// A program that starts a shell it is not given the name of, where no command follows: `sudo -s`, `su - u`, `chroot d`.
static UNNAMED: LazyLock<Regex> = LazyLock::new(|| {
    re(concat!(
        r"(?:^|\s)(?:\S*/)?(?:",
        r"sudo\s+(?:-\S+\s+(?:[^-\s]\S*\s+)?)*?(?:-[A-Za-z]*[si]|--shell|--login)(?:\s+-u\s+\S+|\s+-[A-Za-z]+)*",
        r"|su(?:\s+-(?!\S*c)\S*)*(?:\s+[^\s-]\S*)?",
        r"|chroot\s+\S+|newgrp(?:\s+\S+)?|(?:unshare|nsenter)(?:\s+-\S+)*)\s*$",
    ))
});
// An `ssh`, group 1 the command it runs there: empty where the far shell reads its commands from the input.
static SSH: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?:^|\s)(?:\S*/)?ssh(?:\s+-[A-Za-z]*[bcDEeFIiJLlmOopQRSWw]\s+\S+|\s+-\S+)*\s+[^\s-]\S*(.*)$",
    )
});
static PROGRAM: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?:^|\s)\\?(?:\S*/)?(?:python[0-9.]*|pypy[0-9.]*|perl|ruby|node)(?:\s|$)")
});
// A `cat` in a substitution whose text a shell is handed: `bash -c "$(cat`, `ssh h "$(cat`, `eval "$(cat`, `source <(cat`.
static HANDED: LazyLock<Regex> = LazyLock::new(|| {
    re(concat!(
        r#"(?:^|[\s/;&|(])(?:(?:(?:ba|da|z|k)?sh\s+[^;|&\n]*?-[A-Za-z]*c|ssh\s[^;|&\n]*?|eval)\s*"?\$|"#,
        r"(?:(?:ba|da|z|k)?sh|source|\.)\s+(?:-\S+\s+)*(?:<\s*)?<)\(\s*cat\s*\z",
    ))
});
// A variable the body is put in: `S=$(cat`, or `read -r -d '' S`.
static KEPT_IN: LazyLock<Regex> = LazyLock::new(|| {
    re(r#"\b([A-Za-z_]\w*)="?\$\(\s*cat\s*\z|\bread\s[^;|&\n]*?\b([A-Za-z_]\w*)\s*\z"#)
});
// Who runs a here-document's body.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Runs {
    Shell,
    Program,
    Nobody,
}

fn found(pattern: &Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

// `text` with each quoted string's text blanked in place, an interpreter's `-c` string included.
fn unquoted(text: &str) -> String {
    let spans: Vec<_> = shell_quoted_spans(text)
        .into_iter()
        .map(|(at, end)| (at + 1, end))
        .collect();
    blank(text, &spans, 'x')
}

// Whether some simple command of `script`, a string a shell runs, is a shell that runs its input.
fn script_runs(script: &str) -> bool {
    let bare = script.replace(['\'', '"'], " ");
    ENDS.split(&bare)
        .map_while(Result::ok)
        .any(|c| found(&SHELL, &REDIRECT.replace_all(c, " ")))
}

// Who a simple command, as written, hands its input to.
fn reader(command: &str) -> Runs {
    let clean = unquoted(command);
    let far = SSH
        .captures(&clean)
        .ok()
        .flatten()
        .and_then(|c| c.get(1))
        .map(|m| &command[m.start()..]);
    let words = REDIRECT.replace_all(&clean, " ");
    let shell = far
        .is_some_and(|f| REDIRECT.replace_all(f, " ").trim().is_empty() || script_runs(f))
        || (far.is_none() && (found(&SHELL, &words) || found(&UNNAMED, &words)))
        || shell_quoted_spans(command).iter().any(|&(at, end)| {
            run_by_interpreter(&command[..at]) && script_runs(&command[at + 1..end])
        });
    if shell {
        Runs::Shell
    } else if found(&PROGRAM, &words) {
        Runs::Program
    } else {
        Runs::Nobody
    }
}

// The simple command an opener stands in, up to the opener; read from the last `-c` quote still open there, so `bash -c 'cat ` is a
// `cat`.
fn opener_command(before: &str) -> &str {
    let clean = unquoted(before);
    let closed = shell_quoted_spans(before);
    let open = clean
        .match_indices(['\'', '"'])
        .map(|(at, _)| at)
        .filter(|at| !closed.iter().any(|(from, to)| from == at || to == at))
        .filter(|&at| run_by_interpreter(&clean[..at]))
        .last()
        .map_or(0, |at| at + 1);
    let from = ENDS
        .find_iter(&clean[open..])
        .map_while(Result::ok)
        .last()
        .map_or(open, |m| open + m.end());
    &before[from..]
}

// Whether the body goes into a variable that `later`, the text after the body, has a shell run: as its `-c` string, an `eval`'s or an
// `ssh`'s words, or its input, by a pipe or a here-string. A script's plain argument (`bash x.sh "$S"`) is not run.
fn handed_later(before: &str, later: &str) -> bool {
    let kept = KEPT_IN.captures(before).ok().flatten();
    let Some(name) = kept.as_ref().and_then(|c| c.get(1).or_else(|| c.get(2))) else {
        return false;
    };
    let var = format!(r#""?\$\{{?{}\b"#, name.as_str());
    let (named, fed) = (re(&var), re(&format!(r"<<<\s*{var}")));
    let run = re(&format!(
        r"(?:^|[\s/(])(?:(?:ba|da|z|k)?sh\s[^|]*?-[A-Za-z]*c\s*|(?:ssh|eval)\s[^|]*?){var}"
    ));
    later.split(['\n', ';', '&']).any(|line| {
        let mut piped = false;
        found(&run, line)
            || line.split('|').any(|stage| {
                let reads = piped || found(&fed, stage);
                piped = piped || found(&named, stage);
                reads && reader(stage) == Runs::Shell
            })
    })
}

// Who runs the body of the here-document opened after `before`, `after` the rest of its opener's line and `later` what follows the
// body: its own command, else the first part of its pipeline that runs what it reads.
pub(super) fn runs(before: &str, after: &str, later: &str) -> Runs {
    let before = before.replace("\\\n", "  ");
    if found(&HANDED, &before) || handed_later(&before, later) {
        return Runs::Shell;
    }
    let clean = unquoted(after);
    let end = |from: usize| {
        ENDS.find_from_pos(&clean, from)
            .ok()
            .flatten()
            .map_or(clean.len(), |m| m.start())
    };
    let mut at = end(0);
    let mut by = reader(&format!("{} {}", opener_command(&before), &after[..at]));
    while by == Runs::Nobody && clean[at..].starts_with('|') && !clean[at..].starts_with("||") {
        let from = at + if clean[at..].starts_with("|&") { 2 } else { 1 };
        at = end(from);
        by = reader(&after[from..at]);
    }
    by
}

// `cmd` with the body of each here-document no shell runs blanked in place, every byte kept standing where it stood; where `programs`,
// a body an interpreter runs is kept too. A kept body is read in turn: a script's own here-documents are text as well.
pub fn blank_text_bodies(cmd: &str, programs: bool) -> String {
    let mut out = String::with_capacity(cmd.len());
    for found in HEREDOC.captures_iter(cmd).map_while(Result::ok) {
        if let (Some(all), Some(words)) = (found.get(0), found.get(3)) {
            let from = words.end() + 1;
            // `out` is what stands before, its text bodies blanked, so an apostrophe in one opens no quote here
            out.push_str(&cmd[out.len()..all.start()]);
            let by = runs(&out, words.as_str(), &cmd[all.end()..]);
            out.push_str(&cmd[all.start()..from]);
            let body = &cmd[from..all.end()];
            if by == Runs::Shell || (programs && by == Runs::Program) {
                out.push_str(&blank_text_bodies(body, programs));
            } else {
                out.push_str(&blank(body, &[(0, body.len())], ' '));
            }
        }
    }
    let from = out.len();
    out + &cmd[from..]
}
