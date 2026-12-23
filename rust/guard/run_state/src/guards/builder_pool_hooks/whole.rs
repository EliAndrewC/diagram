// PROCESS: CONTAINER_KILL_REFUSED.one_target
// PROCESS: CONTAINER_KILL_REFUSED.fallback_target
// PROCESS: CONTAINER_KILL_REFUSED.no_escape
//
// A `kill` or `pkill` that can reach process 1, its children or every process stops the container, and every session with it: process
// 1 runs a `sleep infinity` and ends when that does. `pkill -P $(pgrep -f '...' || echo 1)` does so when its pgrep finds nothing.
// Refused before it runs, naming the safe form: a `kill` whose target can be 1 or -1, and a `pkill` whose parent, group or session
// (`-P`, `-g`, `-s`) can be.
//
// A target is read as written, as what an `echo` or a `printf` inside its `$(...)` prints, as the word a `${p:-1}` falls back to, and
// through a name the same command gave any of these. `-1` as `kill`'s first word is the signal HUP where a target follows it. A probe
// (`-0`) or a list (`-l`) sends nothing and passes. A name holds every value the command gives it, so one used as a counter from 1
// and then for a pid is refused too. Not read, as `spelled.rs` says of every guard: a string another shell runs (`sh -c '...'`); nor
// what a pipe feeds `xargs` or `read`. There is no escape: no command of a session's has a use for signaling process 1.

use std::collections::HashMap;
use std::vec::IntoIter;

use l7r_base::log;
use l7r_base::session::Session;
use l7r_base::shape::shlex;
use l7r_base::spelled;
use l7r_hooks::protocol::{Answer, Event};
use l7r_tree_walk::tree::{steps, Step};

// The pattern is `<pattern>`, never `'...'`: as a regex that is any three characters, so the line run as printed would kill nearly
// every process, where `<pattern>` matches none.
pub(super) const WHOLE: &str = "BLOCKED (builder-pool): this kill's target can be 1 or -1. That signals process 1, its children or every process, and stops the whole container with every session in it.

Drop the fallback and kill only a pid you found:
    p=$(pgrep -f '<pattern>') && [ -n \"$p\" ] && kill $p
To kill its children instead: p=$(pgrep -d, -f '<pattern>') && [ -n \"$p\" ] && pkill -P \"$p\"";

// What a word can be, each value cut to what matters here: "", "-", "1" and "-1" as they are, anything else [`OTHER`].
type Values = Vec<String>;
const OTHER: &str = "?";

fn cut(s: &str) -> String {
    let kept = matches!(s, "" | "-" | "1" | "-1");
    if kept { s } else { OTHER }.to_owned()
}

fn add(to: &mut Values, more: Values) {
    for v in more {
        if !to.contains(&v) {
            to.push(v);
        }
    }
}

// Every value of `heads` with every one of `tails` after it.
fn joined(heads: &[String], tails: &[String]) -> Values {
    let mut out = Values::new();
    for h in heads {
        add(
            &mut out,
            tails.iter().map(|t| cut(&format!("{h}{t}"))).collect(),
        );
    }
    out
}

// A subshell or `$(...)` being read, or the command itself: what its commands print, and the ones closed in it that no word has taken.
#[derive(Default)]
struct Level {
    printed: Values,
    closed: Vec<Values>,
}

// The walk of a command: the levels open now and what each name can hold.
#[derive(Default)]
struct Reader {
    levels: Vec<Level>,
    names: HashMap<String, Values>,
}

// The length of the name `text` opens with.
fn name_len(text: &str) -> usize {
    text.find(|c: char| c != '_' && !c.is_ascii_alphanumeric())
        .unwrap_or(text.len())
}

impl Reader {
    fn named(&self, name: &str) -> Values {
        let known = self.names.get(name).cloned();
        known.unwrap_or_else(|| vec![OTHER.to_owned()])
    }

    // What a `${...}` holding `inner` can be: its name's values, and its fallback's for `:-`, `-`, `:=` and `=`.
    fn braced(&self, inner: &str, subs: &mut IntoIter<Values>) -> Values {
        let (name, rest) = inner.split_at(name_len(inner));
        let mut out = self.named(name);
        let rest = rest.strip_prefix(':').unwrap_or(rest);
        if let Some(word) = rest.strip_prefix(['-', '=']) {
            add(&mut out, self.values(word, subs));
        }
        out
    }

    // What `word` can be, `subs` what each `$(...)` of its command prints, in their order.
    fn values(&self, word: &str, subs: &mut IntoIter<Values>) -> Values {
        let mut out = vec![String::new()];
        let mut rest = word;
        while let Some(at) = rest.find('$') {
            out = joined(&out, &[rest[..at].to_owned()]);
            rest = &rest[at + 1..];
            // to the word's last brace, so `${a:-${b:-1}}` is whole; of `${a}${b}` only `a` is read, a form nobody writes a pid in
            let inner = rest
                .strip_prefix('{')
                .and_then(|r| r.rfind('}').map(|e| &r[..e]));
            let next = if let Some(inner) = inner {
                rest = &rest[inner.len() + 2..];
                self.braced(inner, subs)
            } else {
                let name;
                (name, rest) = rest.split_at(name_len(rest));
                if name.starts_with("__sub_") {
                    subs.next().unwrap_or_default()
                } else {
                    self.named(name)
                }
            };
            out = joined(&out, &next);
        }
        joined(&out, &[rest.to_owned()])
    }

    // Each `name=<word>` of `words` taken into the names.
    fn assign(&mut self, words: &[String], subs: &mut IntoIter<Values>) {
        for (name, value) in words.iter().filter_map(|w| w.split_once('=')) {
            let values = self.values(value, subs);
            add(self.names.entry(name.to_owned()).or_default(), values);
        }
    }

    fn top(&mut self) -> &mut Level {
        if self.levels.is_empty() {
            self.levels.push(Level::default());
        }
        let last = self.levels.len() - 1;
        &mut self.levels[last]
    }

    fn open(&mut self) {
        self.top();
        self.levels.push(Level::default());
    }

    // The level just read is closed: what it can print is its `echo`s' words, its inner levels' and what no reader knows.
    fn close(&mut self) {
        let done = self.levels.pop().unwrap_or_default();
        let mut printed = vec![OTHER.to_owned()];
        add(&mut printed, done.printed);
        for inner in done.closed {
            add(&mut printed, inner);
        }
        self.top().closed.push(printed);
    }

    // What the `$(...)`s of the simple command `text` print: the last levels closed before it, one for each the walk marked in it.
    fn subs(&mut self, text: &str) -> IntoIter<Values> {
        let closed = &mut self.top().closed;
        let own = text.matches("$__sub_").count().min(closed.len());
        closed.split_off(closed.len() - own).into_iter()
    }

    // One simple command read: whether it is a kill that can reach process 1.
    fn run(&mut self, text: &str) -> bool {
        let subs = &mut self.subs(text);
        let words =
            shlex(text).unwrap_or_else(|| text.split_whitespace().map(str::to_owned).collect());
        let grammar = |w: &&String| KEYWORDS.contains(&w.as_str());
        let words = &words[words.iter().take_while(grammar).count()..];
        if let [first, name, _in, list @ ..] = words {
            if first == "for" {
                let each: Values = list.iter().map(|w| format!("{name}={w}")).collect();
                self.assign(&each, subs);
                return false;
            }
        }
        let (given, command) = words.split_at(spelled::command_at(words));
        self.assign(given, subs);
        let Some((program, rest)) = command.split_first() else {
            return false;
        };
        let targets = match spelled::name_of(program) {
            "export" | "local" | "declare" | "readonly" | "typeset" => {
                self.assign(rest, subs);
                return false;
            }
            "echo" | "printf" => {
                for w in rest {
                    let said = self.values(w.trim_end_matches("\\n"), subs);
                    add(&mut self.top().printed, said);
                }
                return false;
            }
            "kill" => targets(rest),
            "pkill" => parents(rest),
            _ => return false,
        };
        targets
            .iter()
            .flat_map(|t| t.split(','))
            .any(|t| self.values(t, subs).iter().any(|v| v == "1" || v == "-1"))
    }
}

// The words a command can stand behind in a script's own grammar.
const KEYWORDS: [&str; 9] = [
    "if", "then", "elif", "else", "do", "while", "until", "!", "{",
];

// The targets of a `kill` with words `rest`, none where it sends no signal: the words past its one signal and its `--`. A first word
// that opens with `-` is the signal, but alone is a target.
fn targets(rest: &[String]) -> Vec<&str> {
    let words: Vec<&str> = rest.iter().map(String::as_str).collect();
    let past = match words[..] {
        ["-0" | "-l" | "-L" | "--list" | "--table", ..] | ["-s" | "-n" | "--signal", "0", ..] => {
            return Vec::new()
        }
        ["-s" | "-n" | "--signal", _, ..] => 2,
        ["--", ..] => 0,
        [first, _, ..] if first.starts_with('-') => 1,
        _ => 0,
    };
    let left = &words[past..];
    left.strip_prefix(&["--"]).unwrap_or(left).to_vec()
}

// The values a `pkill` with words `rest` gives its parent, group or session options, none where it sends no signal: `-P 1`, `-P1`,
// `-fP 1`, `--parent 1`, `--parent=1`.
fn parents(rest: &[String]) -> Vec<&str> {
    if rest.iter().any(|w| w == "-0") {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (i, w) in rest.iter().enumerate() {
        let value = if let Some(long) = w.strip_prefix("--") {
            let (name, value) = long.split_once('=').unwrap_or((long, ""));
            let held = ["parent", "pgroup", "session"].contains(&name);
            held.then_some(value)
        } else {
            w.strip_prefix('-')
                .map(|short| short.trim_start_matches(|c| "aceHfilLnoqvwx".contains(c)))
                .and_then(|short| short.strip_prefix(['P', 'g', 's']))
        };
        match value {
            Some("") => out.extend(rest.get(i + 1).map(String::as_str)),
            Some(v) => out.push(v),
            None => {}
        }
    }
    out
}

// `cmd` with each pair of backquotes outside single quotes written `$(...)`, the form the walk reads.
fn dollared(cmd: &str) -> String {
    let (mut out, mut single, mut double, mut open) = (String::new(), false, false, false);
    let mut chars = cmd.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' if !single => {
                out.push(c);
                out.extend(chars.next());
                continue;
            }
            '`' if !single => {
                out.push_str(if open { ")" } else { "$(" });
                open = !open;
                continue;
            }
            '\'' if !double => single = !single,
            '"' if !single => double = !double,
            _ => {}
        }
        out.push(c);
    }
    out
}

// Whether a kill in `cmd` can reach process 1, its children or every process.
pub(super) fn reaches_all(cmd: &str) -> bool {
    let mut reader = Reader::default();
    cmd.contains("kill")
        && steps(&dollared(cmd)).into_iter().any(|step| {
            match step {
                Step::Open => reader.open(),
                Step::Close => reader.close(),
                Step::Run { text, .. } => return reader.run(&text),
            }
            false
        })
}

// The guard's refusal of `cmd` where a kill in it can reach the whole container.
pub(super) fn decide(cmd: &str, event: &Event, session: &Session) -> Option<Answer> {
    if !reaches_all(cmd) {
        return None;
    }
    let shown: String = cmd.chars().take(200).collect();
    let rule = "container-killed";
    log::fire(
        "builder-pool",
        "blocked",
        &shown,
        rule,
        &event.input,
        session,
    );
    Some(Answer::Refuse(WHOLE.to_owned()))
}

#[cfg(test)]
mod tests;
