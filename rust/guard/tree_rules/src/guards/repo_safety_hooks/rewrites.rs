// The force pushes and the history rewrites of a command, read from its words: which git subcommand runs, and what its options ask.
// A pattern over the command's text knows no option bundle, no option's value and no separator it does not list, so each spelling it
// leaves out walks past a refusal that has no escape.

use karo_hooks::guards::conflict_marker_hooks::{each_command, git_call};
use karo_text::shape::shlex;

use crate::guards::discard_hooks::{git_at, read, Words};

// The subcommands judged.
const JUDGED: [&str; 5] = ["push", "pull", "rebase", "merge", "commit"];

// Each subcommand's options that take the next word as their value (git 2.53), so that `commit -m --amend` amends nothing.
const PUSH_VALUED: [&str; 5] = ["-o", "--push-option", "--repo", "--receive-pack", "--exec"];
// A merge's and a pull's.
const JOIN_VALUED: [&str; 19] = [
    "-s",
    "-X",
    "-m",
    "-F",
    "-o",
    "--strategy",
    "--strategy-option",
    "--message",
    "--file",
    "--into-name",
    "--cleanup",
    "--server-option",
    "--upload-pack",
    "--depth",
    "--deepen",
    "--shallow-since",
    "--shallow-exclude",
    "--refmap",
    "--negotiation-tip",
];
const COMMIT_VALUED: [&str; 18] = [
    "-m",
    "-F",
    "-C",
    "-c",
    "-t",
    "-U",
    "--message",
    "--file",
    "--author",
    "--date",
    "--reuse-message",
    "--reedit-message",
    "--fixup",
    "--squash",
    "--template",
    "--cleanup",
    "--trailer",
    "--pathspec-from-file",
];

// Git's words for false, a value left empty with them.
const FALSE: [&str; 5] = ["false", "no", "off", "0", ""];

// What a command was found to do.
#[derive(Default)]
struct Found {
    force: bool,
    rewrite: bool,
}

// PROCESS: HISTORY_NEVER_REWRITTEN.git_however_spelled
// PROCESS: HISTORY_NEVER_REWRITTEN.mention_passes
// The rule a git call of the command breaks, a force push named before a rewrite. The words are the shared reader's: git by any
// spelling, wherever a command may start, in a string a shell runs too; a message, a quoted string or a heredoc is no command.
pub(super) fn broken(cmd: &str) -> Option<&'static str> {
    if !JUDGED.iter().any(|sub| cmd.contains(sub)) {
        return None;
    }
    let mut found = Found::default();
    each_command(cmd, "/", |words, _| {
        if let Some(at) = git_at(words) {
            judge(&words[at + 1..], &mut found);
        }
    });
    if found.force {
        return Some("force-push");
    }
    found.rewrite.then_some("history-rewrite")
}

// What the git call of these words, those past `git`, does. An alias the call itself defines is read as what it stands for, once.
fn judge(words: &[String], found: &mut Found) {
    let Some(call) = git_call(words, "/") else {
        return;
    };
    let own = &words[..words.len() - call.args.len() - 1];
    let named = format!("alias.{}", call.sub.to_lowercase());
    let alias = settings(own)
        .into_iter()
        .rev()
        .find(|(key, _)| *key == named)
        .and_then(|(_, value)| shlex(value.trim_start_matches('!')))
        .filter(|stands| !stands.is_empty());
    let Some(mut stands) = alias else {
        found.force |= call.sub == "push" && forces(own, call.args);
        found.rewrite |= rewrites(call.sub, own, call.args);
        return;
    };
    // a `!` alias is a shell command, which names git itself
    if let Some(at) = git_at(&stands) {
        stands.drain(..=at);
    }
    if let Some((sub, args)) = stands.split_first() {
        let args = [args, call.args].concat();
        found.force |= sub == "push" && forces(own, &args);
        found.rewrite |= rewrites(sub, own, &args);
    }
}

// PROCESS: HISTORY_NEVER_REWRITTEN.force_push_refused
// PROCESS: UNLANDED_WORK_BACKED_UP.guards_pass_it
// Whether a push overwrites what the remote holds: by its options, by a `+` before a refspec, or by a setting given before it.
fn forces(own: &[String], args: &[String]) -> bool {
    let words = read(args, &PUSH_VALUED, &[]);
    let mut refspecs = words.free.iter().chain(words.dashed.iter().flatten());
    words.has(&["-f", "--force"])
        || asks(&words, "--force-with-lease", "--force-w")
        || asks(&words, "--mirror", "--m")
        || refspecs.any(|r| r.starts_with('+'))
        || own.iter().any(|o| o.starts_with("--force"))
        || settings(own).iter().any(|(key, value)| {
            key.starts_with("remote.")
                && (key.ends_with(".mirror") && !is_false(value)
                    || key.ends_with(".push") && value.starts_with('+'))
        })
}

// PROCESS: HISTORY_NEVER_REWRITTEN.rewrite_refused
fn rewrites(sub: &str, own: &[String], args: &[String]) -> bool {
    match sub {
        // PROCESS: HISTORY_NEVER_REWRITTEN.rebase_abort_passes
        // the abort rewrites nothing: it is the one way out of a rebase started outside this guard, and the command the landing's
        // refusal of an unfinished rebase prints
        "rebase" => args != ["--abort"],
        "pull" => {
            let words = read(args, &JOIN_VALUED, &["-r", "-S"]);
            rebases(own, &words) || asks(&words, "--squash", "--sq")
        }
        "merge" => asks(&read(args, &JOIN_VALUED, &["-S"]), "--squash", "--sq"),
        "commit" => asks(
            &read(args, &COMMIT_VALUED, &["-S", "-u"]),
            "--amend",
            "--am",
        ),
        _ => false,
    }
}

// Whether a pull rebases: as the last of its own options says, else as a setting given before it does.
fn rebases(own: &[String], words: &Words) -> bool {
    let said = words.options.iter().rev().find_map(|(name, value)| {
        if name == "-r" || abbreviates(name, "--rebase", "--reb") {
            Some(!value.as_deref().is_some_and(is_false))
        } else {
            abbreviates(name, "--no-rebase", "--no-reb").then_some(false)
        }
    });
    said.unwrap_or_else(|| {
        settings(own).iter().any(|(key, value)| {
            let branch = key.starts_with("branch.") && key.ends_with(".rebase");
            (key == "pull.rebase" || branch) && !is_false(value)
        })
    })
}

// Whether the options ask for `option`, the last of it and its `--no-` form standing; `least` is its shortest abbreviation.
fn asks(words: &Words, option: &str, least: &str) -> bool {
    let no = |name: &str| name.replacen("--", "--no-", 1);
    let said = words.options.iter().rev().find_map(|(name, _)| {
        if abbreviates(name, option, least) {
            Some(true)
        } else {
            abbreviates(name, &no(option), &no(least)).then_some(false)
        }
    });
    said.unwrap_or(false)
}

// Whether git takes `name` for `option`: it reads any beginning of a long option that no other option shares.
fn abbreviates(name: &str, option: &str, least: &str) -> bool {
    option.starts_with(name) && name.starts_with(least)
}

fn is_false(value: &str) -> bool {
    FALSE.contains(&value.to_lowercase().as_str())
}

// The settings that git's own options give this call, `-c <key>=<value>`, a key alone being true; a key is read in lower case.
fn settings(own: &[String]) -> Vec<(String, &str)> {
    own.windows(2)
        .filter(|pair| pair[0] == "-c")
        .map(|pair| {
            let (key, value) = pair[1].split_once('=').unwrap_or((&pair[1], "true"));
            (key.to_lowercase(), value)
        })
        .collect()
}

#[cfg(test)]
mod tests;
