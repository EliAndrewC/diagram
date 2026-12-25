// Which make or cargo runs a command leaves going after it: a job put in the background by a lone `&` that no `wait` covers, a run
// started under `nohup` or `setsid`, or one disowned. One reading for every guard that asks: the refusal of such a run
// (`no_poll_hooks`) and the note that its end is reported by (`finished_run_hooks`).
//
// The command is read by a small walk of its shell structure ([`Shell`]), never by one pattern, since what covers a job is where its
// `wait` stands: in the same shell, unconditional, not backgrounded.

use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{invoked, re, POS};
use l7r_text::regex::Lazy;
use l7r_text::shape::{strip_heredocs, strip_quotes};

// A make or cargo run at a command position. `invoked` names only a make run's targets, so it finds nothing in a goal it cannot read
// (`make $t`) or in a cargo run; cargo counts by its path or behind a `\` too.
static RUNNER: Lazy = Lazy::new(
    |t| t.contains("make") || t.contains("MAKE") || t.contains("cargo"),
    || {
        re(&format!(
            r"{POS}(?:\$\(MAKE\)|make|\\?(?:[^\s;&|()]*/)?cargo)(?:[\s;&|)]|$)"
        ))
    },
);
// A simple command started under nohup or setsid, its options passed over: what follows is what it runs.
static STARTER: Lazy = Lazy::new(
    |t| t.contains("nohup") || t.contains("setsid"),
    // the wrapper by its path or behind a `\` too, as `POS` reads one that stands before another
    || {
        re(&format!(
            r#"\A{POS}\\?(?:[^\s;&|()'"]*/)?(?:nohup|setsid)\s+(?:-\S+\s+)*"#
        ))
    },
);
// `"$!"` and `'%1'` unquoted before the quotes are blanked, so `wait "$!"` is read as the `wait $!` it is.
static QUOTED_JOB: LazyLock<Regex> = LazyLock::new(|| re(r#"(["'])(\$!|%[0-9]+)\1"#));
// A SHELL's `-c` just before a quote: the string `strip_quotes` keeps is an interpreter's, and only a shell's is walked as commands
// (a `python3 -c` string is passed over).
static SHELL_C: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?:^|[\s/;&|(])(?:ba|da|z|k)?sh\s+(?:-[A-Za-z-]*\s+)*-[A-Za-z]*c\s+$"));

// The rule a command breaks by running make or cargo where the harness cannot track it: `detached-nohup` (started under
// `nohup` or `setsid` at a command position), `detached-disown` (a `disown` after a make or cargo job's `&`, whatever `wait`
// follows, since a disowned job leaves the job table), `detached-amp` (a lone `&` no `wait` covers). Heredocs and quoted strings are
// payload, never commands (`rust/guard/guide/04-writing-a-guard.md`); the string after `-c`, which a shell runs, is read as a shell of
// its own.
// PROCESS: `NO_POLLING.untracked_runs`
#[must_use]
pub fn detached(cmd: &str) -> Option<&'static str> {
    if !could(cmd) {
        return None;
    }
    let scan = sanitized(cmd);
    let sh = walk(&scan, holds);
    let held: Vec<usize> = (0..sh.jobs.len()).filter(|&j| sh.jobs[j].holds).collect();
    if !sh.started.is_empty() {
        Some("detached-nohup")
    } else if held.iter().any(|&j| sh.disowned(j)) {
        Some("detached-disown")
    } else {
        held.iter()
            .any(|&j| !sh.covered(j))
            .then_some("detached-amp")
    }
}

// The make targets `cmd` leaves running after it, each once, by the reading of [`detached`]: those of the runs it starts under `nohup`
// or `setsid`, of the jobs it disowns and of the jobs no `wait` covers.
#[must_use]
pub fn detached_targets(cmd: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if !could(cmd) {
        return out;
    }
    let scan = sanitized(cmd);
    let sh = walk(&scan, holds);
    let jobs = (0..sh.jobs.len())
        .filter(|&j| sh.disowned(j) || !sh.covered(j))
        .map(|j| (sh.jobs[j].start, sh.jobs[j].amp));
    for (from, to) in sh.started.iter().copied().chain(jobs) {
        for target in invoked(&scan[from..to]) {
            if !out.contains(&target) {
                out.push(target);
            }
        }
    }
    out
}

// Whether something `holds` finds in `cmd` runs in a background job, a pipeline or a process substitution.
#[must_use]
pub fn leaves_running(cmd: &str, holds: fn(&str) -> bool) -> bool {
    walk(&sanitized(cmd), holds).leaves_running()
}

// Whether `cmd` could detach a run. Most commands hold no runner or no detaching word and end here, before any pattern compiles.
fn could(cmd: &str) -> bool {
    let any = |words: &[&str]| words.iter().any(|w| cmd.contains(w));
    any(&["make", "MAKE", "cargo", "l7r-gate"]) && any(&["&", "nohup", "setsid"])
}

// `cmd` as the walk reads it: heredocs and quoted strings blanked, and each line continuation the blank it is to the shell, and to a
// nohup or setsid read at the start of its command.
fn sanitized(cmd: &str) -> String {
    let joined = QUOTED_JOB
        .replace_all(&strip_heredocs(cmd), "$2")
        .replace("\\\n", "  ");
    strip_quotes(&joined)
}

// The walk over a whole sanitized command, `holds` saying which jobs it is asked about.
fn walk(scan: &str, holds: fn(&str) -> bool) -> Shell<'_> {
    let mut sh = Shell {
        src: scan,
        s: scan.as_bytes(),
        i: 0,
        lists: Vec::new(),
        jobs: Vec::new(),
        waits: Vec::new(),
        disowns: Vec::new(),
        started: Vec::new(),
        apart: Vec::new(),
        holds,
    };
    sh.list(None, Stop::Eof);
    sh
}

// Whether `text` runs make or cargo: a make goal that `invoked` reads, or a goal-less make or a cargo at a command position.
fn holds(text: &str) -> bool {
    !invoked(text).is_empty() || RUNNER.is_match(text)
}

// Where a list ends: the end of the command, a closing character (`)`, a quote, a backtick), or one of the reserved words.
#[derive(Clone, Copy, PartialEq)]
enum Stop {
    Eof,
    Close(u8),
    Words(&'static [&'static str]),
}

const IF: Stop = Stop::Words(&["then", "elif", "else", "fi"]);
const LOOP: Stop = Stop::Words(&["do", "done"]);
const ARM: Stop = Stop::Words(&[";;", ";&", "esac"]);

// A job put in the background: where it starts and its `&` stands, the list and item it is, and whether it runs what the walk looks for (`holds`).
struct Job {
    start: usize,
    amp: usize,
    list: usize,
    item: usize,
    holds: bool,
}

// A `wait` that may cover a job: the first command of its and-or list, alone in its pipeline, not backgrounded; its words.
struct Wait {
    at: usize,
    list: usize,
    item: usize,
    args: Vec<String>,
}

// The walk over a sanitized command: each list's place in the one above it while that keeps the shell (None: the top, or a shell
// of its own - a `( )`, a `$( )`, a backtick, a `-c` string, a pipeline's part or a backgrounded group), and what was found.
struct Shell<'a> {
    src: &'a str,
    s: &'a [u8],
    i: usize,
    lists: Vec<Option<(usize, usize)>>,
    jobs: Vec<Job>,
    waits: Vec<Wait>,
    disowns: Vec<usize>,
    // each run started under `nohup` or `setsid`, from the words after the starter to its end
    started: Vec<(usize, usize)>,
    // each pipeline of two commands or more and each process substitution, from its start to its end
    apart: Vec<(usize, usize)>,
    holds: fn(&str) -> bool,
}

impl Shell<'_> {
    fn at(&self, b: u8) -> bool {
        self.s.get(self.i) == Some(&b)
    }

    fn at2(&self, two: &[u8]) -> bool {
        self.s[self.i..].starts_with(two)
    }

    // Whether the reserved word `w` stands here, a word of its own.
    fn word_at(&self, w: &str) -> bool {
        self.s[self.i..].starts_with(w.as_bytes())
            && self
                .s
                .get(self.i + w.len())
                .is_none_or(|b| b" \t\n;&|)".contains(b))
    }

    // Spaces, tabs, a comment, and newlines where asked, passed over; `detached` has already made each line continuation a blank.
    fn blanks(&mut self, newlines: bool) {
        while let Some(&b) = self.s.get(self.i) {
            match b {
                b' ' | b'\t' | b'\r' => self.i += 1,
                b'\n' if newlines => self.i += 1,
                b'#' => {
                    while self.s.get(self.i).is_some_and(|c| *c != b'\n') {
                        self.i += 1;
                    }
                }
                _ => break,
            }
        }
    }

    // A list, to its stop: the reserved word that ended it, or None at the end of the command.
    fn list(&mut self, up: Option<(usize, usize)>, stop: Stop) -> Option<&'static str> {
        let id = self.lists.len();
        self.lists.push(up);
        let mut item = 0;
        loop {
            self.blanks(true);
            let &b = self.s.get(self.i)?;
            let ended = match stop {
                Stop::Close(c) => (b == c).then_some(""),
                Stop::Words(ws) => ws.iter().copied().find(|w| self.word_at(w)),
                Stop::Eof => None,
            };
            if let Some(k) = ended {
                self.i += k.len().max(1);
                return Some(k);
            }
            if b == b';' {
                self.i += 1;
                continue;
            }
            let before = self.i;
            self.and_or(id, item, stop);
            item += 1;
            // a stray `)` ends no command and starts none
            if self.i == before {
                self.i += 1;
            }
        }
    }

    // Lists made since `mark` that hung from (`list`, `item`) cut from it: they run in a shell of their own.
    fn unshell(&mut self, mark: usize, list: usize, item: usize) {
        for l in &mut self.lists[mark..] {
            if *l == Some((list, item)) {
                *l = None;
            }
        }
    }

    // One and-or list, item `item` of list `list`: a job where a lone `&` ends it, a covering `wait`'s candidate where its first
    // pipeline is one.
    fn and_or(&mut self, list: usize, item: usize, stop: Stop) {
        let (start, mark) = (self.i, self.lists.len());
        let wait = self.pipeline(list, item, stop);
        while self.at2(b"&&") || self.at2(b"||") {
            self.i += 2;
            self.blanks(true);
            self.pipeline(list, item, stop);
        }
        if self.at(b'&') {
            let amp = self.i;
            self.i += 1;
            self.unshell(mark, list, item);
            let holds = (self.holds)(self.src.get(start..amp).unwrap_or_default());
            self.jobs.push(Job {
                start,
                amp,
                list,
                item,
                holds,
            });
        } else if let Some(args) = wait {
            self.waits.push(Wait {
                at: start,
                list,
                item,
                args,
            });
        }
    }

    // A pipeline: its first command's `wait` words where it is the only command; each part of a longer one its own shell.
    fn pipeline(&mut self, list: usize, item: usize, stop: Stop) -> Option<Vec<String>> {
        let (start, mark) = (self.i, self.lists.len());
        let wait = self.command(list, item, stop);
        if !self.at(b'|') || self.at2(b"||") {
            return wait;
        }
        while self.at(b'|') && !self.at2(b"||") {
            self.i += 1 + usize::from(self.s.get(self.i + 1) == Some(&b'&'));
            self.blanks(true);
            self.command(list, item, stop);
        }
        self.unshell(mark, list, item);
        self.apart.push((start, self.i));
        None
    }

    // Whether something `holds` finds runs in a background job, a pipeline or a process substitution.
    fn leaves_running(&self) -> bool {
        self.jobs.iter().any(|j| j.holds)
            || self
                .apart
                .iter()
                .any(|&(from, to)| (self.holds)(self.src.get(from..to).unwrap_or_default()))
    }

    // One command: a compound's body walked as lists of this shell (a `( )` as one of its own), then its words; a simple command's
    // `wait` words returned, its `disown` and its start under `nohup` or `setsid` noted.
    fn command(&mut self, list: usize, item: usize, stop: Stop) -> Option<Vec<String>> {
        self.blanks(false);
        let (start, up) = (self.i, Some((list, item)));
        let head = if self.at(b'(') {
            self.i += 1;
            self.list(None, Stop::Close(b')'));
            true
        } else if self.word_at("{") {
            self.i += 1;
            self.list(up, Stop::Words(&["}"]));
            true
        } else if self.word_at("if") {
            self.i += 2;
            while matches!(self.list(up, IF), Some("then" | "elif" | "else")) {}
            true
        } else if self.word_at("while") || self.word_at("until") {
            self.i += 5;
            while self.list(up, LOOP) == Some("do") {}
            true
        } else if self.word_at("for") {
            self.i += 3;
            self.skip_to("do", stop);
            self.list(up, Stop::Words(&["done"]));
            true
        } else if self.word_at("case") {
            self.i += 4;
            self.skip_to("in", stop);
            self.arms(up);
            true
        } else {
            false
        };
        let mut words = Vec::new();
        loop {
            self.blanks(false);
            match self.s.get(self.i) {
                None | Some(b';' | b'\n' | b'|' | b')') => break,
                Some(b'&') if self.s.get(self.i + 1) != Some(&b'>') => break,
                Some(&b) if stop == Stop::Close(b) => break,
                _ => words.push(self.word(stop)),
            }
        }
        if head {
            return None;
        }
        let first = words.first().map(String::as_str);
        if first == Some("disown") {
            self.disowns.push(start);
        }
        let span = self.src.get(start..self.i).unwrap_or_default();
        let starter = STARTER.find_iter(span).next().and_then(Result::ok);
        if let Some(m) = starter.filter(|m| holds(&span[m.end()..])) {
            self.started.push((start + m.end(), self.i));
        }
        (first == Some("wait")).then(|| {
            // a redirection is no job named, nor the file a lone operator (`2> /dev/null`) takes
            let (mut args, mut operand) = (Vec::new(), false);
            for w in &words[1..] {
                if operand {
                    operand = false;
                } else if w.contains(['<', '>']) {
                    operand = w.ends_with(['<', '>']);
                } else {
                    args.push(w.clone());
                }
            }
            args
        })
    }

    // Whether the quote here opens a string a shell runs: one just after `sh`, `bash`, `dash`, `zsh` or `ksh` and its `-c`.
    fn shell_runs(&self) -> bool {
        let before = &self.src[..self.i];
        let from = (before.len().saturating_sub(64)..=before.len())
            .find(|&k| before.is_char_boundary(k))
            .unwrap_or(0);
        SHELL_C.is_match(&before[from..]).unwrap_or(false)
    }

    // A quoted string no shell runs passed over to its close, a `\` escaping inside double quotes.
    fn skip_quote(&mut self, q: u8) {
        self.i += 1;
        while let Some(&c) = self.s.get(self.i) {
            self.i += 1;
            if c == q {
                return;
            }
            if c == b'\\' && q == b'"' {
                self.i = (self.i + 1).min(self.s.len());
            }
        }
    }

    // A `for` or `case` head's words passed over, to its `do` or `in`.
    fn skip_to(&mut self, word: &str, stop: Stop) {
        loop {
            self.blanks(true);
            if self.i >= self.s.len() || self.word_at(word) {
                self.i = (self.i + word.len()).min(self.s.len());
                return;
            }
            let before = self.i;
            self.word(stop);
            self.i += usize::from(self.i == before);
        }
    }

    // A `case`'s arms: each pattern passed over to its `)`, each arm walked to its `;;`, `;&` or the `esac`.
    fn arms(&mut self, up: Option<(usize, usize)>) {
        loop {
            self.blanks(true);
            if self.i >= self.s.len() || self.word_at("esac") {
                self.i = (self.i + 4).min(self.s.len());
                return;
            }
            while self.s.get(self.i).is_some_and(|b| *b != b')') {
                self.i += 1;
            }
            self.i = (self.i + 1).min(self.s.len());
            if !matches!(self.list(up, ARM), Some(";;" | ";&")) {
                return;
            }
        }
    }

    // One word, a `$( )`, `( )`, backtick or quoted span inside it walked as a shell of its own (a quoted span left after the
    // blanking is the string after `-c`, or empty).
    fn word(&mut self, stop: Stop) -> String {
        let start = self.i;
        while let Some(&b) = self.s.get(self.i) {
            match b {
                b' ' | b'\t' | b'\n' | b';' | b'|' | b')' => break,
                b'&' if self.i > start || self.s.get(self.i + 1) != Some(&b'>') => break,
                _ if stop == Stop::Close(b) => break,
                b'\\' => self.i = (self.i + 2).min(self.s.len()),
                b'>' | b'<' if matches!(self.s.get(self.i + 1), Some(b'&' | b'|')) => self.i += 2,
                b'"' | b'\'' if !self.shell_runs() => self.skip_quote(b),
                b'(' | b'`' | b'"' | b'\'' => {
                    let open = self.i;
                    self.i += 1;
                    self.list(None, Stop::Close(if b == b'(' { b')' } else { b }));
                    // `<( )` or `>( )`
                    if b == b'(' && open > start && b"<>".contains(&self.s[open - 1]) {
                        self.apart.push((open + 1, self.i));
                    }
                }
                _ => self.i += 1,
            }
        }
        self.src.get(start..self.i).unwrap_or_default().to_owned()
    }

    // Whether a `disown` stands after job `j`'s `&`.
    fn disowned(&self, j: usize) -> bool {
        self.disowns.iter().any(|&d| d > self.jobs[j].amp)
    }

    // Whether job `j` is covered: a `wait` later in its own list that waits for it - bare, `wait $!` with no other job's `&`
    // between, or `wait %N` naming its number among the command's jobs - or a bare `wait` in a list above it of the same shell
    // (after a loop or an `if`, `$!` and `%N` name one run of the job alone).
    fn covered(&self, j: usize) -> bool {
        let (mut list, mut item, mut own) = (self.jobs[j].list, self.jobs[j].item, true);
        loop {
            if self
                .waits
                .iter()
                .any(|w| w.list == list && w.item > item && self.covers(w, j, own))
            {
                return true;
            }
            let Some((l, i)) = self.lists[list] else {
                return false;
            };
            (list, item, own) = (l, i, false);
        }
    }

    fn covers(&self, w: &Wait, j: usize, own: bool) -> bool {
        let last = self.jobs.iter().rposition(|k| k.amp < w.at);
        w.args.is_empty()
            || own
                && w.args
                    .iter()
                    .any(|a| *a == format!("%{}", j + 1) || (a == "$!" && last == Some(j)))
    }
}

#[cfg(test)]
mod tests;
