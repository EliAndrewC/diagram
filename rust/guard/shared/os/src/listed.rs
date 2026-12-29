// The programs a project hands over (`karo_project::listed`), started: each at the top of the tree it judges, with what it judges on its
// input - a tool call's event as the hook got it, or the changed files, a path a line - and its exit, output and errors its answer. What an
// answer means is its caller's to say. One that gave none is an error, never an answer, so no caller can take it as passed.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said

use std::path::{Path, PathBuf};
use std::process::Command;

use karo_project::listed::{self, Listed};
use karo_text::layout::common_git_dir;

use crate::kept_build::{launcher, link, tools, LAUNCHER};
use crate::tool::{ask_command, command, hook_query, Said};

// `listed` started for the tree at `root`, `input` on its input; its answer without its trailing newlines.
//
// # Errors
// It could not be started, by us or by the shell or launcher its line names, ended with no exit code of its own, or answered that it
// does not know what it was asked ([`unknown`]).
pub fn start(root: &Path, listed: &Listed, input: &str) -> Result<Said, String> {
    answered(listed, asked(root, listed, &[], input)?)
}

// Set by `scripts/hooks/karo-guard.sh` for a suite's call of one guard (`--only`), which no hook makes.
const SUITE: &str = "KARO_LISTED_SUITE";

// [`start`] inside a hook, where nothing is compiled or waited for: a program the gate's launcher keeps is started itself ([`kept`]), and
// any other as a hook's query, which its launcher answers at once with the code for a program not built.
//
// A suite's call is no hook's: it goes to the launcher as one typed, which runs the tree's own build where the tree's work is on the
// program and says where the kept one is of other code, so that no suite is stamped green on it.
// PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.hook_never_compiles
//
// # Errors
// As [`start`]'s.
pub fn start_in_hook(root: &Path, listed: &Listed, input: &str) -> Result<Said, String> {
    hooked(root, listed, input, &|asked| asked)
}

// [`start_in_hook`], the command it starts made over by `held`.
fn hooked(
    root: &Path,
    listed: &Listed,
    input: &str,
    held: &dyn Fn(Command) -> Command,
) -> Result<Said, String> {
    if set(SUITE).is_some() {
        return start(root, listed, input);
    }
    let (mut query, words) = asking(listed);
    let said = if let Some(bin) = kept(listed) {
        // the launcher takes `project` and the folder off
        ask_command(held(direct(&bin, listed)), root, &words[2..], input)
    } else {
        hook_query(&mut query);
        ask_command(held(query), root, &words, input)
    };
    answered(listed, judged(listed, said)?)
}

// The program of `listed` to start, and its words. Its line names the gate's launcher as the tools' own repository has it: a project that holds none
// is served by the running build's, told the tree it answers for.
// PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
fn asking(listed: &Listed) -> (Command, Vec<&str>) {
    let (program, words) = listed.program();
    if !elsewhere(listed) {
        return (command(&program), words);
    }
    let mut kept = command(&launcher(&listed.top).to_string_lossy());
    kept.env("KARO_PROJECT_TREE", &listed.top);
    (kept, words)
}

// Whether the line of `listed` names the gate's launcher in a project that has none.
fn elsewhere(listed: &Listed) -> bool {
    listed.command.split_whitespace().next() == Some(LAUNCHER)
        && !listed.top.join(LAUNCHER).is_file()
}

// `bin`, the kept program of `listed`, with the environment the launcher starts it with for a hook's query.
fn direct(bin: &Path, listed: &Listed) -> Command {
    let mut program = command(&bin.to_string_lossy());
    hook_query(&mut program);
    let build = std::fs::read_to_string(bin.with_extension("build.json")).unwrap_or_default();
    program
        .env_remove("KARO_GATE_HOOK")
        .env_remove("KARO_STEP_SPANS")
        .env("KARO_GATE_BUILD", build.trim_end())
        .env("KARO_GATE_TREE", &listed.top)
        .env("KARO_GATE_STARTED", bin);
    program
}

// The program's name where its line is `scripts/gates/karo-gate.sh project rust/<folder>/<package>`.
fn package(listed: &Listed) -> Option<String> {
    let words: Vec<&str> = listed.command.split_whitespace().collect();
    let [LAUNCHER, "project", folder, ..] = words[..] else {
        return None;
    };
    let folder = folder.strip_prefix("rust/")?;
    Some(format!("karo-{}", folder.replace(['/', '_'], "-")))
}

// The build that the gate's launcher would run for a hook's query of `listed`, where its line is `scripts/gates/karo-gate.sh project
// rust/<folder>/<package>` and one is kept for this repository: `tools_which` and `tools_use` of `scripts/hooks/lib/tool-source.sh` answer
// the same. None sends the call to the launcher. WHY NOT THE LAUNCHER ALWAYS: it is paid at every tool call a guard is listed for, and took
// 0.5 to 1.25 s where the program itself took 0.04 (5 runs each, load 42, 2026-12-28).
fn kept(listed: &Listed) -> Option<PathBuf> {
    let name = package(listed)?;
    // a target or cargo of its own and no tools named: a suite's fixture, which the launcher answers from that target
    if set("KARO_TOOLS_DIR").is_none()
        && set("KARO_GATE_TARGET").or(set("KARO_GATE_CARGO")).is_some()
    {
        return None;
    }
    let tools = tools()?;
    if elsewhere(listed) {
        return Some(project_place(&tools, &listed.top)?.join(&name).join(&name))
            .filter(|b| b.is_file());
    }
    let first = |file: PathBuf| {
        let text = std::fs::read_to_string(file).ok()?;
        text.lines().next().map(str::to_owned)
    };
    let on = first(tools.join("on"))?;
    let ours = common_git_dir(Path::new(&on)) == common_git_dir(&listed.top);
    let running = tools.join("side").join(format!("running.{name}"));
    let named = link(&tools).ends_with("running") && running.exists();
    let at = if named {
        running
    } else {
        tools.join("side").join(&name)
    };
    let bin = at.join(&name);
    (ours && first(at.join("clone"))? == on && bin.is_file()).then_some(bin)
}

// Where the programs of another project than the tools' own are kept, that of the tree at `top`: `tools_side_of` of
// `scripts/hooks/lib/tool-refresh.sh` names it.
fn project_place(tools: &Path, top: &Path) -> Option<PathBuf> {
    let main = common_git_dir(top).parent()?.canonicalize().ok()?;
    let name = main.to_string_lossy();
    Some(
        tools
            .join("projects")
            .join(name.trim_start_matches('/').replace('/', "+")),
    )
}

fn set(name: &str) -> Option<String> {
    karo_text::env::opt(name).filter(|v| !v.is_empty())
}

// `said`, the answer of `listed`, without its trailing newlines; an error where the launcher had no program to run.
fn answered(listed: &Listed, said: Said) -> Result<Said, String> {
    match said {
        said if said.unbuilt() => Err(unstarted(listed, &said)),
        said => Ok(Said {
            code: said.code,
            out: said.out.trim_end_matches('\n').to_owned(),
            err: said.err.trim_end_matches('\n').to_owned(),
        }),
    }
}

// `listed` started in the folder `at` with the words `more` after its own, for a caller that hands its answer on: it is byte for byte what the program printed. The launcher's code
// for a program not built is such an answer, which a hook that asks knows ([`Said::unbuilt`]).
//
// # Errors
// As [`start`]'s.
pub fn asked(at: &Path, listed: &Listed, more: &[&str], input: &str) -> Result<Said, String> {
    let (program, mut words) = asking(listed);
    words.extend(more);
    judged(listed, ask_command(program, at, &words, input))
}

// What a start of `listed` came to: its answer, or why there is none.
fn judged(listed: &Listed, said: std::io::Result<Said>) -> Result<Said, String> {
    let said = said.map_err(|e| listed.failed(&format!("it could not be started: {e}")))?;
    match said.code {
        // a shell's codes for a program that cannot be run and for one not found
        126 | 127 => Err(unstarted(listed, &said)),
        -1 => Err(listed.failed("a signal ended it before it answered")),
        2 if unknown(listed, &said) => Err(listed.failed(&format!(
            "its build does not know what it was asked, so it gave no answer: {}",
            said.err.trim_end()
        ))),
        _ => Ok(said),
    }
}

// Whether `said` is the usage that a project's own program answers to words it has no arm for, as a build older than its list does: it
// exits 2, which would else be read as the project's refusal.
fn unknown(listed: &Listed, said: &Said) -> bool {
    package(listed).is_some_and(|name| said.err.starts_with(&format!("usage: {name} ")))
}

// What is said of a program that its shell or the gate's launcher could not start.
fn unstarted(listed: &Listed, said: &Said) -> String {
    listed.failed(&format!(
        "it could not be started: exit {}: {}",
        said.code,
        said.err.trim_end()
    ))
}

// The program `name` of the list of `kind` that the project of the tree at `root` has, started in the folder `at` with the words `more`
// and `input`; None where the project lists none of that name. Its answer is byte for byte what it printed.
//
// # Errors
// The list cannot be read ([`listed::read`]), or the program gave no answer, one that is not built among them.
pub fn by_name(
    (root, at): (&Path, &Path),
    (kind, name): (&str, &str),
    more: &[&str],
    input: &str,
) -> Result<Option<Said>, String> {
    let all = listed::read(root, kind)?;
    let Some(one) = all.iter().find(|l| l.name == name) else {
        return Ok(None);
    };
    match asked(at, one, more, input)? {
        said if said.unbuilt() => Err(unstarted(one, &said)),
        said => Ok(Some(said)),
    }
}

// What the program `name` of the list of `kind` prints, given `input` in the tree's top, without its trailing newlines; None where the
// project lists none of that name. For a caller to whom any exit but 0 is a failure.
//
// # Errors
// As [`start`]'s and [`listed::read`]'s, or the program failed: what it said of why.
pub fn told(root: &Path, listed: (&str, &str), input: &str) -> Result<Option<String>, String> {
    let (kind, name) = listed;
    let one = listed::read(root, kind)?
        .into_iter()
        .find(|l| l.name == name);
    one.map(|l| printed(&l, start(root, &l, input))).transpose()
}

// [`told`] inside a hook ([`start_in_hook`]), for a guard that cannot judge without the answer: a tree whose list is from before the line is
// asked by the line of its checkout ([`listed::line`]).
//
// # Errors
// As [`told`]'s and [`listed::line`]'s.
pub fn told_in_hook(
    root: &Path,
    listed: (&str, &str),
    input: &str,
) -> Result<Option<String>, String> {
    let one = listed::line(root, listed.0, listed.1)?;
    one.map(|l| printed(&l, start_in_hook(root, &l, input)))
        .transpose()
}

// [`told_in_hook`] for a caller that must go on: the program is ended after `limit` seconds, and that is a failure.
//
// # Errors
// As [`told_in_hook`]'s, or the program gave no answer in that time.
pub fn told_within(
    root: &Path,
    listed: (&str, &str),
    input: &str,
    limit: u32,
) -> Result<Option<String>, String> {
    let Some(one) = listed::line(root, listed.0, listed.1)? else {
        return Ok(None);
    };
    let said = hooked(root, &one, input, &|asked| ended_after(&asked, limit));
    // `timeout`'s codes for a program it ended, and for one it had to kill
    if matches!(&said, Ok(s) if s.code == 124 || s.code == 137) {
        return Err(one.failed(&format!("it gave no answer in {limit} s and was ended")));
    }
    printed(&one, said).map(Some)
}

// `asked` as `timeout` starts it, ended with its process group after `limit` seconds and killed where it stays 10 s more.
fn ended_after(asked: &Command, limit: u32) -> Command {
    let mut bounded = Command::new("timeout");
    let limit = limit.to_string();
    bounded.args(["--kill-after=10", &limit]);
    bounded.arg(asked.get_program()).args(asked.get_args());
    for (name, value) in asked.get_envs() {
        match value {
            Some(value) => bounded.env(name, value),
            None => bounded.env_remove(name),
        };
    }
    bounded
}

// What `listed` printed, given its answer; any exit but 0 is a failure.
fn printed(listed: &Listed, said: Result<Said, String>) -> Result<String, String> {
    let said = said?;
    match said.ok() {
        true => Ok(said.out),
        false => Err(listed.failed(said.err.trim())),
    }
}

// One program of a list, and what it answered or why it gave no answer.
pub type Answered = (Listed, Result<Said, String>);

// Every program of `kind` that the project of the tree at `root` lists, started in the list's order with the same `input`; one that gives
// no answer stops none after it.
//
// # Errors
// The list cannot be read ([`listed::read`]).
pub fn each(root: &Path, kind: &str, input: &str) -> Result<Vec<Answered>, String> {
    let all = listed::read(root, kind)?.into_iter();
    let all = all.map(|l| {
        let answer = start(root, &l, input);
        (l, answer)
    });
    Ok(all.collect())
}

// [`by_name`] in the tree's top, with no input, for a caller that has its words as it was given them.
//
// # Errors
// As [`by_name`]'s.
pub fn named(root: &Path, listed: (&str, &str), more: &[String]) -> Result<Option<Said>, String> {
    let more: Vec<&str> = more.iter().map(String::as_str).collect();
    by_name((root, root), listed, &more, "")
}

// The program `name` of the list of `kind` that the project of the tree at `root` has, started in the folder `at` with the words `more` and
// this process's own input, output and errors, and its exit; None where the project has no such list. For a command handed over whole, whose
// text may be long, or is to be seen before it ends. A tree whose list is from before the line is answered by its checkout's
// ([`listed::line`]). It ends with this process, as it did when it was one with it.
//
// # Errors
// As [`listed::line`]'s, or the program could not be started or was ended by a signal. What a shell or launcher in between says of a
// program it could not run has been printed, and its code, never 0, is the exit.
pub fn handed(
    (root, at): (&Path, &Path),
    (kind, name): (&str, &str),
    more: &[String],
) -> Result<Option<i32>, String> {
    let Some(one) = listed::line(root, kind, name)? else {
        return Ok(None);
    };
    let (mut asked, words) = asking(&one);
    asked.args(words).args(more).current_dir(at);
    crate::signal::ends_with_asker(&mut asked);
    let ended = crate::spawn::spawn(&mut asked).and_then(|mut child| child.wait());
    let ended = ended.map_err(|e| one.failed(&format!("it could not be started: {e}")))?;
    let cut = || one.failed("a signal ended it before it answered");
    ended.code().ok_or_else(cut).map(Some)
}

#[cfg(test)]
mod tests;
