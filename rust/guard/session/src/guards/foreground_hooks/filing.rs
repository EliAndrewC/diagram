// A FILING RUN APART: a filing, a hand-in or a landing that the coordinating session sends is run as a quiet job, since the harness
// wakes the session at the end of every background command and a good one of these asks nothing of it. Of its 364 background commands in
// the 23 hours to 12:28 PM on 2026-12-25, 88 named one, and the turns so opened ended in messages that told the GM nothing.
//
// WHICH: a command that makes one of `FILINGS`, and nothing else but `RECORDS`. Any other make may have a result that the session needs, and
// a wake lost stalls the work, so whatever this cannot read is left as it was sent: a script file that is not there, a make by its path,
// which the job's stand-in does not see (`rust/gate/crates/lane/src/quiet_job.rs`), and a `sleep`, which waits for something the session
// wants to be told of.
//
// The makes are read in the command's own lines, in a script that it writes and runs, and in the script files it runs, [`DEEP`] deep.
// PROCESS: `COORDINATOR_KEPT_AWAKE.quiet_job`

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::guards::coordinator_hooks::common_of;
use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::make::invoked;
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event};
use l7r_lane::quiet_job::{dir, FILING, FILINGS, RECORDS};
use l7r_text::layout::Layout;
use l7r_text::shape::strip_heredocs;

// The escape's token, in the command.
// PROCESS: `COORDINATOR_KEPT_AWAKE.quiet_job`
const TOKEN: &str = "WAKE_OK";

// How many texts deep a make is looked for, the command's own the first: the session's filings of 2026-12-25 went four deep, a script that runs
// another that takes in a third. It bounds a script that runs itself.
// PROCESS: GUESS
const DEEP: usize = 5;

// The longest account of a job, in characters, for the line that says its end.
// PROCESS: GUESS
const WHAT: usize = 100;

// What a command's text gives those it runs: the variables it sets and the script files it writes, by the word that names each.
#[derive(Clone, Default)]
struct Known {
    vars: HashMap<String, String>,
    files: HashMap<String, String>,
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

// The delimiter of the heredoc that `line` opens, and the word of the file its body goes to, empty where it goes to none.
fn opened(line: &str) -> Option<(String, String)> {
    let (before, after) = line.split_once("<<")?;
    let after = after.trim_start_matches('-').trim_start();
    let end = after.find(|c: char| c.is_whitespace() || ";&|<>()".contains(c));
    let (delimiter, rest) = after.split_at(end.unwrap_or(after.len()));
    let file = [before, rest].into_iter().find_map(|part| {
        let (_, to) = part.rsplit_once('>')?;
        to.split_whitespace().next()
    });
    let delimiter = delimiter.replace(['"', '\'', '\\'], "");
    let file = file.unwrap_or_default().trim_end_matches(';').to_owned();
    (!delimiter.is_empty()).then_some((delimiter, file))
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
            if let Some((delimiter, file)) = opened(line) {
                let body = lines.by_ref().take_while(|l| l.trim() != delimiter);
                let body: Vec<&str> = body.collect();
                all.files.insert(plain(&file, &all.vars), body.join("\n"));
            }
        }
        all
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

// The make targets that `text` runs, its scripts' among them, read from `cwd`; none where a part of it cannot be read.
fn makes(text: &str, cwd: &Path, known: &Known, deep: usize) -> Option<Vec<String>> {
    let shell = strip_heredocs(text);
    let waits = shell
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| w == "sleep");
    if deep == 0 || waits || shell.contains("/make ") {
        return None;
    }
    let known = known.and(text);
    // read whole and line by line: a quote left open, as an apostrophe in a comment is, hides what follows it from the one, and a string
    // of several lines misleads the other. A make seen by either alone counts, since one hidden could be one whose result is needed
    let mut all = invoked(text);
    all.extend(shell.lines().flat_map(invoked));
    for word in shell.lines().flat_map(ran) {
        let file = plain(word, &known.vars);
        let body = match known.files.get(&file) {
            Some(body) => body.clone(),
            None => std::fs::read_to_string(cwd.join(&file)).ok()?,
        };
        all.extend(makes(&body, cwd, &known, deep - 1)?);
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

// What the call `input` is answered where it is a filing: run as a quiet job, or refused for an escape with no reason. None for any other
// call, for one that `WAKE_OK` keeps, and where the job's script could not be written.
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
    match escape_or_refuse(cmd, TOKEN) {
        Escape::Refused(why) => return Some(vec![Answer::Refuse(why)]),
        Escape::Escaped(why) => {
            fire("escaped", &why, "wake-ok");
            return None;
        }
        Escape::None => {}
    }
    let id = field(&event.input, "tool_use_id");
    let ti = apart(input, id, Path::new(cwd), clone)?;
    fire("rewrote", &super::shown(cmd), "quiet-job");
    let mut answers = vec![Answer::Rewrite(ti)];
    let said = l7r_base::once::file(&common_of(clone), &event.input);
    if l7r_base::once::repeat(said.as_deref(), "quiet-job", QUIET, 0).is_none() {
        answers.push(Answer::Notice(QUIET.to_owned()));
    }
    Some(answers)
}

// What the session is told of its filing run apart, once until a compaction forgets it.
const QUIET: &str = "foreground: this filing runs as a quiet job: its failure wakes you, its good end does not, so do not wait for it. \
For a later filing whose result you need next, put WAKE_OK=\"<why: 2+ words, 8+ characters>\" in its command.";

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
