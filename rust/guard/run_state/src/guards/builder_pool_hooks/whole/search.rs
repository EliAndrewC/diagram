// The processes that keep the container running, and whether a `pkill`, `pgrep`, `killall` or `pidof` reaches one by its options and
// its pattern, matched as each program would.
//
// Process 1 is the container's init and its command line ends with the command it runs (`tini -- sleep infinity`), so the keep-alive
// is its child with that command line, the lowest pid of them: a later `sleep infinity` that lost its parent is a session's own. An
// option that narrows by user, age or state is not judged, so a kill it would have kept off the sleep is refused too.

use std::path::Path;

use super::super::runner::{processes, seen, Seen};
use super::{ids, Values, OTHER};

// The keep-alive under `proc`, then process 1; process 1 alone where no child of its own runs its command.
pub(super) fn keep_alive(proc: &Path) -> Vec<Seen> {
    let Some(init) = seen(proc, "1".to_owned()) else {
        return Vec::new();
    };
    let runs = |s: &Seen| s.parent == "1" && init.live.1.ends_with(&format!(" {}", s.live.1));
    let child = processes(proc)
        .filter(runs)
        .min_by_key(|s| s.live.0.parse::<u64>().unwrap_or(u64::MAX));
    child.into_iter().chain([init]).collect()
}

// A word of a command as written, and what it can be.
pub(in super::super) struct Word {
    pub(in super::super) raw: String,
    pub(in super::super) can: Values,
}

// `words` without its redirects, nor the file after a bare operator.
pub(in super::super) fn unredirected(words: impl Iterator<Item = Word>) -> Vec<Word> {
    let (mut out, mut file) = (Vec::new(), false);
    for w in words {
        if std::mem::take(&mut file) {
            continue;
        }
        let op = w
            .raw
            .trim_start_matches(|c: char| c.is_ascii_digit() || c == '&');
        if op.starts_with(['<', '>']) {
            file = op.trim_start_matches(['<', '>', '&', '|']).is_empty();
        } else {
            out.push(w);
        }
    }
    out
}

// What one of these programs is asked: its options by letter with what each value can be, and its patterns or names.
pub(in super::super) struct Asked {
    program: String,
    options: Vec<(char, Values)>,
    operands: Vec<Values>,
}

// The letter that stands for a signal's option here, `-s` meaning a session to `pkill`.
const SIGNAL: char = '!';
// The letter that stands for `--cgroup`, `--ns` and `--nslist`, which have none.
const SPACE: char = '@';
// The long options read, each with its letter: `pkill`'s and `pgrep`'s, then `killall`'s.
const LONG: [(&str, char); 19] = [
    ("parent", 'P'),
    ("pgroup", 'g'),
    ("session", 's'),
    ("group", 'G'),
    ("euid", 'u'),
    ("uid", 'U'),
    ("terminal", 't'),
    ("pidfile", 'F'),
    ("full", 'f'),
    ("exact", 'x'),
    ("inverse", 'v'),
    ("ignore-case", 'i'),
    ("older", 'O'),
    ("runstates", 'r'),
    ("queue", 'q'),
    ("cgroup", SPACE),
    ("ns", SPACE),
    ("nslist", SPACE),
    ("signal", SIGNAL),
];
const LONG_KILLALL: [(&str, char); 9] = [
    ("regexp", 'r'),
    ("ignore-case", 'I'),
    ("user", 'u'),
    ("process-group", 'g'),
    ("younger-than", 'y'),
    ("older-than", 'o'),
    ("ns", 'n'),
    ("context", 'Z'),
    ("signal", SIGNAL),
];
// Every signal's name but `IO`, which as `-io` is also two of `pkill`'s letters.
const SIGNALS: [&str; 31] = [
    "HUP", "INT", "QUIT", "ILL", "TRAP", "ABRT", "IOT", "BUS", "FPE", "KILL", "USR1", "SEGV",
    "USR2", "PIPE", "ALRM", "TERM", "STKFLT", "CHLD", "CLD", "CONT", "STOP", "TSTP", "TTIN",
    "TTOU", "URG", "XCPU", "XFSZ", "VTALRM", "PROF", "WINCH", "SYS",
];

// The signal `raw` names as an option: `-9`, `-TERM`, `-sigterm`.
fn signal(raw: &str) -> Option<String> {
    let name = raw.strip_prefix('-')?.to_ascii_uppercase();
    let name = name.strip_prefix("SIG").unwrap_or(&name);
    let number = !name.is_empty() && name.chars().all(|c| c.is_ascii_digit());
    (number || SIGNALS.contains(&name)).then(|| name.to_owned())
}

// Each value of `word` past its first `at` bytes, the option it is written against.
fn after(word: &Word, at: usize) -> Values {
    let past = |v: &String| v.strip_prefix(&word.raw[..at]).unwrap_or(OTHER).to_owned();
    word.can.iter().map(past).collect()
}

impl Asked {
    pub(in super::super) fn of(program: &str, words: &[Word]) -> Asked {
        let mut out = Asked {
            program: program.to_owned(),
            options: Vec::new(),
            operands: Vec::new(),
        };
        let mut words = words.iter();
        while let Some(w) = words.next() {
            if w.raw == "--" {
                out.operands.extend(words.by_ref().map(|w| w.can.clone()));
            } else if let Some(name) = signal(&w.raw) {
                out.options.push((SIGNAL, vec![name]));
            } else if let Some(long) = w.raw.strip_prefix("--") {
                out.long(long, w, &mut words);
            } else if w.raw.len() > 1 && w.raw.starts_with('-') {
                out.short(w, &mut words);
            } else {
                out.operands.push(w.can.clone());
            }
        }
        out
    }

    // The letters of the program's options that take a value.
    fn valued(&self) -> &'static str {
        match self.program.as_str() {
            "killall" => "!suyonZ",
            "pidof" => "oS",
            "pkill" => "!@PgsGUutFOrq",
            _ => "!@PgsGUutFOrd",
        }
    }

    // `--<long>`, with its value after `=` or in the next word. One not read here is passed by.
    fn long<'a>(&mut self, long: &str, w: &Word, words: &mut impl Iterator<Item = &'a Word>) {
        let name = long.split('=').next().unwrap_or(long);
        let known: &[(&str, char)] = if self.program == "killall" {
            &LONG_KILLALL
        } else {
            &LONG
        };
        let Some((_, letter)) = known.iter().find(|(n, _)| *n == name) else {
            return;
        };
        let value = if !self.valued().contains(*letter) {
            Values::new()
        } else if name.len() < long.len() {
            after(w, name.len() + 3)
        } else {
            words.next().map(|w| w.can.clone()).unwrap_or_default()
        };
        self.options.push((*letter, value));
    }

    // `-<letters>`: the first that takes a value takes the rest of the word, or the next word.
    fn short<'a>(&mut self, w: &Word, words: &mut impl Iterator<Item = &'a Word>) {
        for (at, letter) in w.raw.char_indices().skip(1) {
            if !self.valued().contains(letter) {
                self.options.push((letter, Values::new()));
                continue;
            }
            let end = at + letter.len_utf8();
            let value = if end < w.raw.len() {
                after(w, end)
            } else {
                words.next().map(|w| w.can.clone()).unwrap_or_default()
            };
            let killall_signal = self.program == "killall" && letter == 's';
            let letter = if killall_signal { SIGNAL } else { letter };
            self.options.push((letter, value));
            return;
        }
    }

    // Whether it is a `killall -g`, which ends the whole group of each process it names.
    pub(in super::super) fn by_group(&self) -> bool {
        self.program == "killall" && self.has("g")
    }

    fn has(&self, letters: &str) -> bool {
        self.options.iter().any(|(l, _)| letters.contains(*l))
    }

    // What the options `letters` can be given.
    fn given<'a>(&'a self, letters: &'a str) -> impl Iterator<Item = &'a String> {
        let of = self.options.iter().filter(|(l, _)| letters.contains(*l));
        of.flat_map(|(_, values)| values)
    }

    // The values of a `pkill`'s parent, group and session options.
    pub(super) fn held(&self) -> impl Iterator<Item = &String> {
        self.given("Pgs")
    }

    // Whether it sends signal 0, which only asks.
    pub(in super::super) fn probe(&self) -> bool {
        self.given("!").any(|v| v == "0")
    }

    // Whether it reaches the process `p`.
    pub(in super::super) fn reaches(&self, p: &Seen) -> bool {
        match self.program.as_str() {
            "killall" => self.named(p, "uyoZn"),
            "pidof" => self.named(p, ""),
            _ => self.searched(p),
        }
    }

    // Whether a file of `-F` holds `pid`. One the command does not spell out, or that is not there yet, is not guessed at.
    fn filed(&self, pid: &str) -> bool {
        self.given("F").any(|file| {
            // no pipe or device is opened, which could hold the guard up
            let text = Path::new(file)
                .is_file()
                .then(|| std::fs::read_to_string(file));
            text.and_then(Result::ok)
                .is_some_and(|t| ids(&t).any(|v| v == pid))
        })
    }

    // `pkill` and `pgrep`: every option that holds the search to some processes holds `p`, and the pattern matches; `-v` turns the
    // whole of that round. With neither an option that selects nor a pattern the program only prints its usage.
    fn searched(&self, p: &Seen) -> bool {
        let (pid, line, comm) = &p.live;
        if self.operands.is_empty() && !self.has("@PgsGUutFOr") {
            return false;
        }
        let within = |letter: &str, id: &String| {
            !self.has(letter) || self.given(letter).any(|v| ids(v).any(|v| v == id))
        };
        let held = within("P", &p.parent) && within("g", &p.group) && within("s", &p.session);
        // a terminal of a kind `seen` does not name can be any
        let terminal = p.terminal == "?" || within("t", &p.terminal);
        let held = held && terminal && (!self.has("F") || self.filed(pid));
        let hay = if self.has("f") { line } else { comm };
        let all = vec![String::new()];
        let patterns = self.operands.first().unwrap_or(&all);
        let exact = self.has("x") && !self.operands.is_empty();
        patterns
            .iter()
            .any(|pat| (held && matches(pat, hay, exact, self.has("i"))) != self.has("v"))
    }

    // `killall` and `pidof`: a name of theirs is the process's, or an option of `alone` selects with no name given.
    fn named(&self, p: &Seen, alone: &str) -> bool {
        let comm = &p.live.2;
        let hit = |name: &String| {
            if self.has("r") {
                return matches(name, comm, false, self.has("I"));
            }
            let base = name.rsplit('/').next().unwrap_or(name);
            base == comm || (self.has("I") && base.eq_ignore_ascii_case(comm))
        };
        self.operands.iter().flatten().any(hit) || (self.operands.is_empty() && self.has(alone))
    }
}

// Whether the regex `pat` is found in `hay`, or is the whole of it; one no reader builds is looked for as text.
fn matches(pat: &str, hay: &str, exact: bool, any_case: bool) -> bool {
    let case = if any_case { "(?i)" } else { "" };
    let whole = if exact {
        format!("{case}^(?:{pat})$")
    } else {
        format!("{case}{pat}")
    };
    l7r_base::regex::build(&whole).map_or_else(
        |_| hay.contains(pat),
        |re| re.is_match(hay).unwrap_or(false),
    )
}

#[cfg(test)]
mod tests;
