// The git commands a walk passes, each with the repository it lands in, its subcommand and its words: what a guard needs to rule on a
// git command by the repository it reaches, not by the words around it (`repo_safety_hooks`).

use super::git::git_tree;
use super::python::{heredoc_carried, Program};
use super::quoted::shown;
use super::written::unredirected;
use super::{known_place, resolve, strip_quote_chars, substituted, walk, Env, Known};

// One git command of the text, its words with their quotes off and the command's variables read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitRun {
    // The place it lands in: where the shell stands, moved by each `-C`, or the git directory `--git-dir` or `GIT_DIR` names. Of a
    // place known only at its start, that start; None where nothing of it is known.
    pub at: Option<String>,
    // The other places it names to write: the directory `clone` or `init` makes, the trees `worktree` adds, moves or removes, the
    // file a `config` outside `.git` writes.
    pub named: Vec<String>,
    pub sub: String,
    // Its words past the subcommand, its redirects left out.
    pub args: Vec<String>,
}

// The git commands passed so far, and the `GIT_DIR` the command has exported, as written.
#[derive(Debug, Default)]
pub(super) struct Runs {
    pub(super) found: Vec<GitRun>,
    git_dir: Option<String>,
    // The text's length, its heredocs' with it: a string a shell runs is read where it is shorter, so the reading ends whatever the text expands to.
    whole: usize,
}

// The shells whose `-c` string, or the heredoc on their stdin, is read as commands.
const SHELLS: [&str; 5] = ["bash", "sh", "dash", "zsh", "ksh"];
const GIT_DIR: &str = "GIT_DIR=";
// git's own options that take the next word as their value, past `-C` and `--git-dir`, which name a place.
const VALUED: [&str; 4] = ["-c", "--work-tree", "--namespace", "--config-env"];

fn text(word: &str, env: &Env, home: &str) -> String {
    substituted(strip_quote_chars(word), env, home)
}

// The place `word` names from `from`, or as much of its start as is known.
fn place(word: &str, env: &Env, home: &str, from: Option<&str>) -> Option<String> {
    resolve(word, env, home, from).or_else(|| match known_place(word, env, home, from) {
        Known::Under(start) => Some(start),
        Known::Shell | Known::Nothing => None,
    })
}

// A held word as the shell reads it, the quotes inside it kept.
fn held_text(word: &str, env: &Env, home: &str) -> String {
    let word = l7r_base::shape::shlex(&shown(word))
        .unwrap_or_default()
        .concat();
    substituted(&word, env, home)
}

// The text a segment has a shell run: an `eval`'s words, a shell's `-c` string, or the heredoc on its stdin or on its upstream's.
fn script(
    (seg, toks): (&str, &[&str]),
    (programs, upstream): (&[Program], Option<&str>),
    env: &Env,
    home: &str,
) -> Option<String> {
    let name = l7r_base::spelled::name_of(toks.first()?);
    if name == "eval" {
        let words: Vec<String> = toks[1..].iter().map(|t| held_text(t, env, home)).collect();
        return Some(words.join(" "));
    }
    if !SHELLS.contains(&name) {
        return None;
    }
    let options = toks[1..].iter().take_while(|t| t.starts_with('-')).count();
    let string = toks[1..=options]
        .iter()
        .any(|t| !t.starts_with("--") && t.contains('c'));
    match toks.get(options + 1).filter(|t| !t.starts_with('<')) {
        Some(word) if string => Some(held_text(word, env, home)),
        // a script file's text is not read
        Some(_) => None,
        None => heredoc_carried(seg, programs)
            .or_else(|| heredoc_carried(upstream?, programs))
            .map(|(_, body)| body.clone()),
    }
}

impl Runs {
    pub(super) fn of(text: &str, programs: &[Program]) -> Self {
        // the heredocs' bodies stand beside the text, each under its word in it
        let bodies = programs
            .iter()
            .enumerate()
            .filter(|(n, _)| text.contains(&format!("__py_h_{n}__")));
        Self {
            whole: text.len() + bodies.map(|(_, (_, body))| body.len()).sum::<usize>(),
            ..Self::default()
        }
    }

    // One segment read, `toks` its words past its wrappers and `NAME=value` prefixes, `upstream` the segment piped into it, the shell
    // standing in `eff`.
    pub(super) fn ran(
        &mut self,
        (seg, toks, upstream): (&str, &[&str], Option<&str>),
        programs: &[Program],
        env: &Env,
        (home, eff): (&str, Option<&str>),
    ) {
        if let Some(text) = script((seg, toks), (programs, upstream), env, home) {
            if text.len() < self.whole {
                self.found.extend(walk(&text, eff, "", home).gits);
            }
            return;
        }
        match toks.first().map(|t| l7r_base::spelled::name_of(t)) {
            Some("export") => {
                for t in &toks[1..] {
                    if let Some(dir) = t.strip_prefix(GIT_DIR) {
                        self.git_dir = Some(text(dir, env, home));
                    } else if *t == "GIT_DIR" {
                        self.git_dir = env.get("GIT_DIR").cloned();
                    }
                }
            }
            Some("unset") if toks.contains(&"GIT_DIR") => self.git_dir = None,
            Some("git") => {
                let before = seg.split_whitespace().count() - toks.len();
                let own = seg
                    .split_whitespace()
                    .take(before)
                    .filter_map(|t| t.strip_prefix(GIT_DIR))
                    .last();
                let dir = own.map_or_else(|| self.git_dir.clone(), |d| Some(text(d, env, home)));
                self.found.extend(run(&toks[1..], dir, env, home, eff));
            }
            _ => {}
        }
    }
}

// The run of a git command's words past `git`; None for one with no subcommand (`git --version`).
fn run(
    words: &[&str],
    mut dir: Option<String>,
    env: &Env,
    home: &str,
    eff: Option<&str>,
) -> Option<GitRun> {
    let mut stands = eff.map(str::to_owned);
    let mut it = words.iter();
    let sub = loop {
        let word = text(it.next()?, env, home);
        if word == "-C" {
            stands = place(it.next()?, env, home, stands.as_deref());
        } else if word == "--git-dir" {
            dir = Some(text(it.next()?, env, home));
        } else if let Some(d) = word.strip_prefix("--git-dir=") {
            dir = Some(d.to_owned());
        } else if VALUED.contains(&word.as_str()) {
            it.next();
        } else if !word.starts_with('-') {
            break word;
        }
    };
    let args: Vec<String> = unredirected(it.copied())
        .into_iter()
        .map(|a| text(a, env, home))
        .collect();
    let read: Vec<&str> = args.iter().map(String::as_str).collect();
    let names = git_tree(&sub, &read).into_iter().flatten().flatten();
    let at_place = |word: &str| place(word, env, home, stands.as_deref());
    Some(GitRun {
        at: dir.map_or_else(|| stands.clone(), |d| at_place(&d)),
        named: names.filter_map(|n| at_place(&n)).collect(),
        sub,
        args,
    })
}
