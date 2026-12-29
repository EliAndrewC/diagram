// PROCESS: CONTAINER_KILL_REFUSED.one_target
// PROCESS: CONTAINER_KILL_REFUSED.fallback_target
// PROCESS: CONTAINER_KILL_REFUSED.no_escape
// PROCESS: CONTAINER_KILL_REFUSED.keep_alive
// PROCESS: CONTAINER_KILL_REFUSED.carried_kill
//
// A `kill` or `pkill` that can reach process 1, its children or every process stops the container, and every session with it: process
// 1 runs a `sleep infinity` and ends when that does. `pkill -P $(pgrep -f '...' || echo 1)` does so when its pgrep finds nothing.
// Refused before it runs, naming the safe form: a `kill` whose target can be 1 or -1, and a `pkill` whose parent, group or session
// (`-P`, `-g`, `-s`) can be; and any kill that reaches process 1 or that sleep by its name or its pid, as `/proc` holds them now
// (`search.rs`).
//
// A target is read as written, as what an `echo` or a `printf` inside its `$(...)` prints, as the word a `${p:-1}` falls back to, and
// through a name the same command gave any of these; a `pgrep` or `pidof` that finds the sleep prints its pid. `-1` as `kill`'s first word is the signal HUP where a target follows it. A probe
// (`-0`) or a list (`-l`) sends nothing and passes. A name holds every value the command gives it, so one used as a counter from 1
// and then for a pid is refused too. What a search or an `echo` prints is followed through a pipe to `xargs` or `read`, past the
// programs that only filter it, and a string or a heredoc the command gives another shell (`bash -c '...'`, `eval`) is read as a
// command. Not read: a script's file, and a pid from any other output (`ps | grep`). There is no escape: no command of a session's has a use for signaling process 1.

use std::collections::HashMap;
use std::path::Path;
use std::vec::IntoIter;

use karo_hooks::protocol::{Answer, Event};
use karo_os::log;
use karo_os::session::Session;
use karo_text::shape::shlex;
use karo_text::spelled;
use karo_tree_walk::tree::{steps, Step};

use super::runner::Seen;

pub(super) mod search;
use search::{keep_alive, unredirected, Asked, Word};

// The pattern is `<pattern>`, never `'...'`: as a regex that is any three characters, so the line run as printed would kill nearly
// every process, where `<pattern>` matches none.
pub(super) const WHOLE: &str = "BLOCKED (builder-pool): this kill's target can be 1 or -1. That signals process 1, its children or every process, and stops the whole container with every session in it.

Drop the fallback and kill only a pid you found:
    p=$(pgrep -f '<pattern>') && [ -n \"$p\" ] && kill $p
To kill its children instead: p=$(pgrep -d, -f '<pattern>') && [ -n \"$p\" ] && pkill -P \"$p\"";

// The refusal of a kill reaching `p`, process 1 or the sleep it runs.
fn kept_refusal(p: &Seen) -> String {
    let (pid, line, _) = &p.live;
    format!(
        "BLOCKED (builder-pool): this kill reaches pid {pid} ({line}), which keeps the container running. Ending it stops every session.

Kill only your own process, by its pid: `<command> & echo $!`, later `kill <pid>`.
For one already running, `pgrep -af '<pattern>'` lists the pids."
    )
}

// What a word can be. A part the command does not say is [`OTHER`], a character no pid, name or pattern holds.
pub(super) type Values = Vec<String>;
const OTHER: &str = "\u{1}";
// PROCESS: GUESS - knobs that bound the work on a name built from itself (`p=$p$p`): the longest value kept, and the most values two
// parts of a word are joined into before each part is cut to what `one_target` needs.
const LONGEST: usize = 200;
// PROCESS: GUESS - as above.
const MOST: usize = 1000;

fn cut(s: String) -> String {
    if s.len() > LONGEST {
        return OTHER.to_owned();
    }
    s
}

// `values` with all but "", "-", "1" and "-1" made one [`OTHER`].
fn coarse(values: &[String]) -> Values {
    let mut out = Values::new();
    for v in values {
        let kept = matches!(v.as_str(), "" | "-" | "1" | "-1");
        add(&mut out, vec![if kept { v } else { OTHER }.to_owned()]);
    }
    out
}

// The pids or ids a value holds: `kill $p` with `p='5 1'` has two targets, `-P 5,1` two parents.
fn ids(value: &str) -> impl Iterator<Item = &str> {
    value.split(|c: char| c == ',' || c.is_whitespace())
}

fn is_one(value: &str) -> bool {
    ids(value).any(|v| v == "1" || v == "-1")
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
    if heads.len() > 1 && tails.len() > 1 && heads.len() * tails.len() > MOST {
        return joined(&coarse(heads), &coarse(tails));
    }
    let mut out = Values::new();
    for h in heads {
        add(
            &mut out,
            tails.iter().map(|t| cut(format!("{h}{t}"))).collect(),
        );
    }
    out
}

// A subshell or `$(...)` being read, or the command itself: what its commands print, what the last of them printed for a pipe to
// carry on, and the levels closed in it that no word has taken.
#[derive(Default)]
struct Level {
    printed: Values,
    said: Values,
    closed: Vec<Values>,
}

// The walk of a command: the levels open now, what each name can hold, and the processes that keep the container running,
// the sleep first.
#[derive(Default)]
struct Reader<'a> {
    levels: Vec<Level>,
    names: HashMap<String, Values>,
    kept: &'a [Seen],
    // how many shells' strings this command stands in
    deep: usize,
}

// PROCESS: GUESS - a knob: how many strings within strings are read, so that a name holding a shell's call of itself ends.
const DEEPEST: usize = 4;

// The length of the name `text` opens with.
fn name_len(text: &str) -> usize {
    text.find(|c: char| c != '_' && !c.is_ascii_alphanumeric())
        .unwrap_or(text.len())
}

impl Reader<'_> {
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
                if name.is_empty() {
                    // a pattern's end (`sleep$`), or `$!`
                    vec!["$".to_owned()]
                } else if name.starts_with("__sub_") {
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

    // One simple command read: the refusal it earns as a kill that can stop the container.
    fn run(&mut self, text: &str, fed: Option<&str>) -> Option<String> {
        let subs = &mut self.subs(text);
        let words =
            shlex(text).unwrap_or_else(|| text.split_whitespace().map(str::to_owned).collect());
        let grammar = |w: &&String| KEYWORDS.contains(&w.as_str());
        let words = &words[words.iter().take_while(grammar).count()..];
        if let [first, name, _in, list @ ..] = words {
            if first == "for" {
                let each: Values = list.iter().map(|w| format!("{name}={w}")).collect();
                self.assign(&each, subs);
                return None;
            }
        }
        let (given, command) = words.split_at(spelled::command_at(words));
        self.assign(given, subs);
        let (program, rest) = command.split_first()?;
        let name = spelled::name_of(program);
        if matches!(
            name,
            "export" | "local" | "declare" | "readonly" | "typeset"
        ) {
            self.assign(rest, subs);
            return None;
        }
        if matches!(name, "echo" | "printf") {
            self.echoed(rest, subs);
            return None;
        }
        let mut rest = self.read(rest, subs);
        if given.iter().any(|w| spelled::name_of(w) == "xargs") {
            self.fed_words(&mut rest);
        }
        self.judge(name, &rest, fed)
    }

    // An `echo` or `printf` of `words`: each can be what it prints, and so can the line they make.
    fn echoed(&mut self, words: &[String], subs: &mut IntoIter<Values>) {
        let mut said = vec![cut(words.join(" "))];
        for w in words {
            let can = self.values(w.trim_end_matches("\\n"), subs);
            add(&mut self.top().printed, can.clone());
            add(&mut said, can);
        }
        self.top().said = said;
    }

    // What a pipe can carry to the command being read: what the last command that prints said, or a subshell before it.
    fn piped(&mut self) -> Values {
        let top = self.top();
        let mut out = top.said.clone();
        for level in &top.closed {
            add(&mut out, level.clone());
        }
        out
    }

    // The words `xargs` gives its command: its input in the place of each `{}`, or after them.
    fn fed_words(&mut self, words: &mut Vec<Word>) {
        let piped = self.piped();
        if !words.iter().any(|w| w.raw.contains("{}")) {
            let raw = OTHER.to_owned();
            words.push(Word { raw, can: piped });
            return;
        }
        for w in words.iter_mut().filter(|w| w.raw.contains("{}")) {
            w.can = piped.iter().map(|v| w.raw.replace("{}", v)).collect();
        }
    }

    // The refusal of the program `name` with words `rest`, and what it says to a pipe after it.
    fn judge(&mut self, name: &str, rest: &[Word], fed: Option<&str>) -> Option<String> {
        match name {
            "kill" => self.killed(rest),
            "pkill" | "killall" => {
                let asked = Asked::of(name, rest);
                if asked.probe() {
                    return None;
                }
                if name == "pkill" && asked.held().any(|v| is_one(v)) {
                    return Some(WHOLE.to_owned());
                }
                let reached = self.kept.iter().find(|p| asked.reaches(p));
                reached.map(kept_refusal)
            }
            "pgrep" | "pidof" => {
                let asked = Asked::of(name, rest);
                let found = self.kept.iter().filter(|p| asked.reaches(p));
                let pids: Values = found.map(|p| p.live.0.clone()).collect();
                let top = self.top();
                add(&mut top.printed, pids.clone());
                top.said = pids;
                None
            }
            "read" => {
                let piped = self.piped();
                for w in rest.iter().filter(|w| !w.raw.starts_with('-')) {
                    add(self.names.entry(w.raw.clone()).or_default(), piped.clone());
                }
                None
            }
            "sh" | "bash" | "dash" | "zsh" | "ksh" | "eval" => {
                let scripts = self.scripts(name, rest, fed);
                scripts.iter().find_map(|s| self.script(s))
            }
            _ => {
                if !FILTERS.contains(&name) {
                    self.top().said.clear();
                }
                None
            }
        }
    }

    // The commands a shell called `name` is given: its `-c` string, or its input where it names no script; `eval`'s words.
    fn scripts(&mut self, name: &str, rest: &[Word], fed: Option<&str>) -> Values {
        if name == "eval" {
            let line: Vec<&str> = rest.iter().map(|w| w.raw.as_str()).collect();
            let mut out = vec![line.join(" ")];
            add(&mut out, rest.iter().flat_map(|w| w.can.clone()).collect());
            return out;
        }
        let option = |w: &Word| w.raw.starts_with('-') || w.raw.starts_with('+');
        let string = |w: &Word| option(w) && !w.raw.starts_with("--") && w.raw.contains('c');
        let given = rest.iter().find(|w| !option(w));
        match given {
            Some(w) if rest.iter().any(string) => {
                let mut out = vec![w.raw.clone()];
                add(&mut out, w.can.clone());
                out
            }
            Some(_) => Values::new(),
            None => {
                let mut out = self.piped();
                add(&mut out, fed.map(str::to_owned).into_iter().collect());
                out
            }
        }
    }

    // The refusal the command `text`, given to another shell, earns with this one's names.
    fn script(&self, text: &str) -> Option<String> {
        if self.deep == DEEPEST {
            return None;
        }
        let inner = Reader {
            names: self.names.clone(),
            kept: self.kept,
            deep: self.deep + 1,
            ..Reader::default()
        };
        inner.whole(text)
    }

    // The refusal the whole command `cmd` earns.
    fn whole(mut self, cmd: &str) -> Option<String> {
        steps(&dollared(cmd)).into_iter().find_map(|step| {
            match step {
                Step::Open => self.open(),
                Step::Close => self.close(),
                Step::Run { text, fed } => return self.run(&text, fed.as_deref()),
            }
            None
        })
    }

    // The words of a command with what each can be, its redirects left out.
    fn read(&self, words: &[String], subs: &mut IntoIter<Values>) -> Vec<Word> {
        let words = words.iter().map(|w| Word {
            raw: w.clone(),
            can: self.values(w, subs),
        });
        unredirected(words)
    }

    // The refusal of a `kill` with words `rest`: a target that can be the keep-alive's pid or its group, or 1 or -1.
    fn killed(&self, rest: &[Word]) -> Option<String> {
        let can: Vec<&str> = targets(rest)
            .iter()
            .flat_map(|w| w.can.iter().flat_map(|v| ids(v)))
            .collect();
        let sleep = self.kept.iter().find(|p| {
            let pid = p.live.0.as_str();
            pid != "1" && can.iter().any(|v| v.strip_prefix('-').unwrap_or(v) == pid)
        });
        let whole = || can.iter().any(|v| is_one(v)).then(|| WHOLE.to_owned());
        sleep.map(kept_refusal).or_else(whole)
    }
}

// The programs that pass on lines of what a pipe gives them.
const FILTERS: [&str; 10] = [
    "head", "tail", "sort", "uniq", "tr", "grep", "sed", "awk", "cut", "tee",
];

// The words a command can stand behind in a script's own grammar.
const KEYWORDS: [&str; 9] = [
    "if", "then", "elif", "else", "do", "while", "until", "!", "{",
];

// The targets of a `kill` with words `rest`, none where it sends no signal: the words past its one signal and its `--`. A first word
// that opens with `-` is the signal, but alone is a target.
pub(super) fn targets(rest: &[Word]) -> &[Word] {
    let words: Vec<&str> = rest.iter().map(|w| w.raw.as_str()).collect();
    let past = match words[..] {
        ["-0" | "-l" | "-L" | "--list" | "--table", ..] | ["-s" | "-n" | "--signal", "0", ..] => {
            return &[]
        }
        ["-s" | "-n" | "--signal", _, ..] => 2,
        ["--", ..] => 0,
        [first, _, ..] if first.starts_with('-') => 1,
        _ => 0,
    };
    let dashes = usize::from(words.get(past) == Some(&"--"));
    &rest[past + dashes..]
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

// The refusal `cmd` earns where a kill in it can reach process 1 or its sleep, as `proc` holds them, or every process.
fn refusal(cmd: &str, proc: &Path) -> Option<String> {
    if !cmd.contains("kill") {
        return None;
    }
    let kept = keep_alive(proc);
    let reader = Reader {
        kept: &kept,
        ..Reader::default()
    };
    reader.whole(cmd)
}

// The guard's refusal of `cmd` where a kill in it can stop the whole container (`BUILDER_POOL_PROC`, a test's `/proc`).
pub(super) fn decide(cmd: &str, event: &Event, session: &Session) -> Option<Answer> {
    let proc = karo_text::env::opt("BUILDER_POOL_PROC");
    let text = refusal(cmd, Path::new(proc.as_deref().unwrap_or("/proc")))?;
    let shown: String = cmd.chars().take(200).collect();
    // PROCESS: CONTAINER_KILL_REFUSED.keep_alive, GUARD_FIRINGS_LOGGED.rule_named
    let rule = if text == WHOLE {
        "container-killed"
    } else {
        "keep-alive-killed"
    };
    log::fire(
        "builder-pool",
        "blocked",
        &shown,
        rule,
        &event.input,
        session,
    );
    Some(Answer::Refuse(text))
}

#[cfg(test)]
mod tests;
