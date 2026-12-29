// A FILING RUN APART: a filing, a hand-in or a landing that the coordinating session sends is run as a quiet job, since the harness
// wakes the session at the end of every background command and a good one of these asks nothing of it. Of its 364 background commands in
// the 23 hours to 12:28 PM on 2026-12-25, 88 named one, and the turns so opened ended in messages that told the GM nothing.
//
// WHICH: a command that makes one of `FILINGS`, and nothing else but `RECORDS`. Any other make may have a result that the session needs, and
// a wake lost stalls the work, so whatever this cannot read is left as it was sent: a script file that is not there, a make by its path,
// which the job's stand-in does not see (`rust/gate/crates/lane/src/quiet_job.rs`), and a `sleep` with no filing after it, which waits for
// something the session wants to be told of. One before a filing waits to file.
//
// The token `WAKE_OK` keeps no filing's wake: from 2026-12-25T20:48Z to 12-28T21:58Z the ends of 19 filings so sent opened a turn, most to
// tell the GM a number, which stands in the job's output for the next message. A failure wakes the session all the same. A step that needs
// the result goes into the same command, whose other make leaves it as it was sent.
//
// The makes are read in the command's own lines, in a script that it writes and runs, and in the script files it runs, [`DEEP`] deep. A
// script that a program in the command makes out of others is read as those ([`Known::sources`]): three of the session's filings of
// 2026-12-28 were made so by Python, and each woke it for nothing. What the program changed is not seen here, but the job's stand-in sees
// what the script then runs, and wakes the session where that was more than filings.
// PROCESS: `COORDINATOR_KEPT_AWAKE.quiet_job`

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::guards::coordinator_hooks::common_of;
use karo_base::make::invoked;
use karo_base::state::field;
use karo_hooks::protocol::{notice_once, Answer, Event};
use karo_lane::quiet_job::{dir, FILING, FILINGS, RECORDS};
use karo_text::layout::Layout;
use karo_text::shape::strip_heredocs;

// How many texts deep a make is looked for, the command's own the first: the session's filings of 2026-12-25 went four deep, a script that runs
// another that takes in a third. It bounds a script that runs itself.
// PROCESS: GUESS
const DEEP: usize = 5;

// The longest account of a job, in characters, for the line that says its end.
// PROCESS: GUESS
const WHAT: usize = 100;

// What a command's text gives those it runs: the variables it sets, the script files it writes, by the word that names each, and the
// programs it hands to an interpreter, the heredocs that go to no file.
#[derive(Clone, Default)]
struct Known {
    vars: HashMap<String, String>,
    files: HashMap<String, String>,
    programs: Vec<String>,
}

// `word` with its quotes off and each `$NAME` and `${NAME}` of `vars` put in.
fn plain(word: &str, vars: &HashMap<String, String>) -> String {
    let bare = word.replace(['"', '\''], "");
    let mut names: Vec<_> = vars.iter().collect();
    // the longer name first, so that `$JOB` is not read as `$J`
    names.sort_by_key(|(n, _)| std::cmp::Reverse(n.len()));
    names.into_iter().fold(bare, |w, (n, v)| {
        w.replace(&format!("${{{n}}}"), v)
            .replace(&format!("${n}"), v)
    })
}

// The delimiter of the heredoc that `line` opens, whether tabs may stand before it (`<<-`), and the word of the file its body goes to, empty where it goes to none.
fn opened(line: &str) -> Option<(String, bool, String)> {
    let (before, after) = line.split_once("<<")?;
    let dashed = after.starts_with('-');
    let after = after.strip_prefix('-').unwrap_or(after).trim_start();
    let end = after.find(|c: char| c.is_whitespace() || ";&|<>()".contains(c));
    let (delimiter, rest) = after.split_at(end.unwrap_or(after.len()));
    let file = [before, rest].into_iter().find_map(|part| {
        let (_, to) = part.rsplit_once('>')?;
        to.split_whitespace().next()
    });
    let delimiter = delimiter.replace(['"', '\'', '\\'], "");
    let file = file.unwrap_or_default().trim_end_matches(';').to_owned();
    (!delimiter.is_empty()).then_some((delimiter, dashed, file))
}

impl Known {
    // What `text` adds.
    fn and(&self, text: &str) -> Self {
        let mut all = self.clone();
        let shell = strip_heredocs(text);
        for word in shell.split(|c: char| c.is_whitespace() || c == ';') {
            let Some((name, value)) = word.split_once('=') else {
                continue;
            };
            let named = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            if named && !name.is_empty() && !value.contains(['$', '`', '(']) {
                all.vars
                    .insert(name.to_owned(), plain(value, &HashMap::new()));
            }
        }
        let mut lines = text.lines();
        while let Some(line) = lines.next() {
            if let Some((delimiter, dashed, file)) = opened(line) {
                let tabs = |c: char| dashed && c == '\t';
                let body = lines
                    .by_ref()
                    .take_while(|l| l.trim_start_matches(tabs) != delimiter);
                let body: Vec<&str> = body.collect();
                if file.is_empty() {
                    all.programs.push(body.join("\n"));
                } else {
                    all.files.insert(plain(&file, &all.vars), body.join("\n"));
                }
            }
        }
        all
    }

    // The text of the script `file`, run from `cwd`: as the command writes it, or as it stands.
    fn text(&self, file: &str, cwd: &Path) -> Option<String> {
        let written = self.files.get(file).cloned();
        written.or_else(|| std::fs::read_to_string(cwd.join(file)).ok())
    }

    // The scripts that a program of the command makes the script `file` from, where that is not there yet: every other script beside it that
    // a program naming it names. None where there is no such script, or one cannot be read.
    fn sources(&self, file: &str, cwd: &Path) -> Option<Vec<String>> {
        let (folder, name) = file.rsplit_once('/').unwrap_or((".", file));
        let named = |body: &str| -> Vec<String> {
            let words = body.split(|c: char| !(c.is_alphanumeric() || "._-".contains(c)));
            let scripts = words.filter(|w| w.ends_with(".sh"));
            scripts.map(str::to_owned).collect()
        };
        let programs = self.programs.iter().map(|p| named(p));
        let mut from: Vec<String> = programs
            .filter(|scripts| scripts.iter().any(|s| s == name))
            .flatten()
            .filter(|s| s != name)
            .collect();
        from.sort();
        from.dedup();
        let texts = from
            .iter()
            .map(|s| self.text(&format!("{folder}/{s}"), cwd));
        texts.collect::<Option<Vec<_>>>().filter(|t| !t.is_empty())
    }
}

// The words that may stand before a command's own first word.
const BEFORE: [&str; 6] = ["do", "then", "else", "if", "{", "!"];

// The files that the shell text `line` runs as scripts: what follows `bash` or `sh`, options aside, wherever they stand, since a wrapper may
// come before them; and what follows a `source` or a `.` that opens its command, since a `.` is a directory too (`git fetch -q .`).
fn ran(line: &str) -> Vec<&str> {
    let mut files = Vec::new();
    for command in line.split([';', '&', '|', '(', ')']) {
        let words: Vec<&str> = command
            .split_whitespace()
            .skip_while(|w| BEFORE.contains(w))
            .collect();
        for (at, word) in words.iter().enumerate() {
            let shell = matches!(word.rsplit('/').next(), Some("bash" | "sh"));
            if shell || (at == 0 && matches!(*word, "source" | ".")) {
                let mut rest = words[at + 1..].iter();
                files.extend(rest.find(|w| !w.starts_with(['-', '+'])));
            }
        }
    }
    files
}

// Whether the shell text `shell` waits for something with no filing to follow.
fn waits(shell: &str) -> bool {
    let word = |at: usize| {
        let edge = |c: Option<char>| !c.is_some_and(char::is_alphanumeric);
        edge(shell[..at].chars().next_back()) && edge(shell[at + "sleep".len()..].chars().next())
    };
    let last = shell.rmatch_indices("sleep").find(|(at, _)| word(*at));
    last.is_some_and(|(at, _)| {
        let after = shell[at..].lines().flat_map(invoked);
        !after.into_iter().any(|m| FILINGS.contains(&m.as_str()))
    })
}

// The make targets that `text` runs, its scripts' among them, read from `cwd`; none where a part of it cannot be read.
fn makes(text: &str, cwd: &Path, known: &Known, deep: usize) -> Option<Vec<String>> {
    let shell = strip_heredocs(text);
    if deep == 0 || waits(&shell) || shell.contains("/make ") {
        return None;
    }
    let known = known.and(text);
    // read whole and line by line: a quote left open, as an apostrophe in a comment is, hides what follows it from the one, and a string
    // of several lines misleads the other. A make seen by either alone counts, since one hidden could be one whose result is needed
    let mut all = invoked(text);
    all.extend(shell.lines().flat_map(invoked));
    for word in shell.lines().flat_map(ran) {
        let file = plain(word, &known.vars);
        let bodies = match known.text(&file, cwd) {
            Some(body) => vec![body],
            None => known.sources(&file, cwd)?,
        };
        for body in bodies {
            all.extend(makes(&body, cwd, &known, deep - 1)?);
        }
    }
    Some(all)
}

// Whether the command `cmd`, run in `cwd`, is a filing.
fn is(cmd: &str, cwd: &Path) -> bool {
    let makes = makes(cmd, cwd, &Known::default(), DEEP).unwrap_or_default();
    let of = |list: &[&str], m: &String| list.contains(&m.as_str());
    makes.iter().any(|m| of(&FILINGS, m))
        && makes.iter().all(|m| of(&FILINGS, m) || of(&RECORDS, m))
}

// What the call `input` is answered where it is a filing: run as a quiet job. None for any other call, and where the job's script could not
// be written.
// PROCESS: `COORDINATOR_KEPT_AWAKE.quiet_job`
pub(super) fn answer(
    event: &Event,
    input: &Value,
    clone: &Path,
    fire: &dyn Fn(&str, &str, &str),
) -> Option<Vec<Answer>> {
    let (cmd, cwd) = (field(input, "command"), field(&event.input, "cwd"));
    if !is(cmd, Path::new(cwd)) {
        return None;
    }
    let id = field(&event.input, "tool_use_id");
    let ti = apart(input, id, Path::new(cwd), clone)?;
    fire("rewrote", &super::shown(cmd), "quiet-job");
    let mut answers = vec![Answer::Rewrite(ti)];
    let said = karo_base::once::file(&common_of(clone), &event.input);
    answers.extend(notice_once(
        said.as_deref(),
        "quiet-job",
        QUIET,
        QUIET.to_owned(),
    ));
    Some(answers)
}

// What the session is told of its filing run apart, once until a compaction forgets it.
const QUIET: &str = "foreground: this filing runs as a quiet job: its failure wakes you, its good end does not, WAKE_OK= or no, so do not \
wait for it. Its number will stand in the output named below: tell the GM it in your next message. Put a step that needs its result in \
the same command.";

// `text` in single quotes, for the shell.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

// What the job of the call `input` does, for the line that says its end: its description, with nothing in it that make or the shell reads.
fn what(input: &Value) -> String {
    let said = field(input, "description");
    let plain = |c: &char| c.is_alphanumeric() || " .,:;-_/()+".contains(*c);
    let said: String = said.chars().filter(plain).take(WHAT).collect();
    if said.trim().is_empty() {
        "a filing".to_owned()
    } else {
        said
    }
}

// The call `input` of the id `id`, run in `cwd`, as `make quiet-job` over its command, which is kept whole in a script beside the job's
// output; none where that cannot be written, and the call then stands as it was sent. The script takes itself away as it starts.
fn apart(input: &Value, id: &str, cwd: &Path, clone: &Path) -> Option<Value> {
    let layout = Layout::of(clone)?;
    let jobs = dir(layout.common());
    let tail = id.chars().rev().take(8).collect::<Vec<_>>();
    let name: String = tail.into_iter().rev().collect();
    let script: PathBuf = jobs.join(format!("{FILING}{name}.sh"));
    let text = format!(
        "rm -f -- \"$0\"\ncd {} || exit 1\n{}\n",
        quoted(&cwd.display().to_string()),
        field(input, "command")
    );
    std::fs::create_dir_all(&jobs)
        .and_then(|()| std::fs::write(&script, text))
        .ok()?;
    let mut ti = input.clone();
    ti["command"] = Value::from(format!(
        "make -s -C {} quiet-job SCRIPT={} WHAT={}",
        quoted(&layout.coordinator().display().to_string()),
        quoted(&script.display().to_string()),
        quoted(&what(input))
    ));
    if let Some(fields) = ti.as_object_mut() {
        fields.remove("run_in_background");
        fields.remove("timeout");
    }
    Some(ti)
}

#[cfg(test)]
mod tests;
