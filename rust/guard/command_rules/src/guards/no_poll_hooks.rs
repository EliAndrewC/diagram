// PROCESS: `NO_POLLING`
// PROCESS: `WAIT_BOUNDED_BY_PRODUCER.proof_of_life`
// PROCESS: `WAIT_BOUNDED_BY_PRODUCER.wait_ceiling`
// PROCESS: `WAIT_BOUNDED_BY_PRODUCER.no_self_match`
// `no-poll-hooks`: a wait the harness can track is not polled. A loop that sleeps is refused, except the one permitted wait, watching a
// file, which is backgrounded and given a proof of life and a 90-minute ceiling. A disguised `sleep` is refused; a process pattern that
// matches its own command is bracketed (a make wait scoped to this tree) or refused; a backgrounded periodic report is sent to a cron.
// `POLL_OK` with a reason permits a wait, which is still corrected; `CRON_OK` with one permits a periodic report alone.
//
// Where its rules are: `NO_POLLING.busy_waits` and `NO_POLLING.disguised_sleeps` (`block`), `NO_POLLING.file_waits` (`file_wait`),
// `NO_POLLING.patterns_bracketed`, `NO_POLLING.make_waits_scoped` and `NO_POLLING.escape_still_corrects` (`bracket_self_match`),
// `NO_POLLING.periodic_reports` (`periodic_refusal`), `NO_POLLING.untracked_runs` (`detach`), `NO_POLLING.slow_waits` (`pace.rs`),
// `NO_POLLING.waiter_backgrounded` (`waiter.rs`), `NO_POLLING.every_session` (`decide`), and `NO_POLLING.producer_elsewhere`, the
// proof of life and the ceiling.
//
// A run the harness cannot track - a make or cargo job detached by a lone `&` that no `wait` covers, started under `nohup` or `setsid`,
// or disowned - is refused, naming the Bash tool's `run_in_background`; `DETACH_OK` escapes. The command is read by a small walk of its
// shell structure (`Shell`), never by one pattern, since what covers a job is where its `wait` stands: in the same shell,
// unconditional, not backgrounded. The same walk finds a `tail -f /dev/null` that nothing ends (`leak.rs`), refused with the same
// escape; the pause its refusal names, a timed `read` on an empty pipe, is judged as the `sleep` it is.
//
// A main-session wait slower than its check is refused too, on the two permitted paths: a wait escaped by `POLL_OK` and the
// file-watching wait. `pace.rs` says how it is judged.

use std::path::PathBuf;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::log::fire;
use l7r_base::make::{invoked, POS};
use l7r_base::regex::Lazy;
use l7r_base::session::Session;
use l7r_base::shape::{strip_heredocs, strip_quotes};
use l7r_base::state::field;
use l7r_base::tool::ask;
use l7r_base::wait::{
    add_ceiling, bracket_pattern, cron_for, file_watching_loop, file_watching_wait, periodic,
    poll_reason, proof_of_life, scope_make_waits, self_matching, sleep_in_loop, WAIT_CEILING_S,
};
use l7r_hooks::protocol::{Answer, Event, Guard};
use pace::{longest_wait_sleep, slow_poll};

pub const GUARD: Guard = Guard {
    name: "no-poll-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

fn re(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("a guard's own pattern: {e}"))
}

static LOOP_WORD: LazyLock<Regex> =
    LazyLock::new(|| re(r"(^|[;&|[:space:]])(while|until|for)[[:space:]]"));
static SLEEP_RE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(^|[;&|(]|[[:space:]]|\bdo\b|\bthen\b)[\\]?((command|env|busybox)[[:space:]]+)?(/(bin|usr/bin)/)?sleep[[:space:]]+[0-9.]",
    )
});
static DISGUISED: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(^|[;&|(]|[[:space:]])([\\]|(command|env|busybox)[[:space:]]+|/(bin|usr/bin)/)sleep[[:space:]]+[0-9.]",
    )
});

static PGREP_F: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?:\A|(?<=[|;&]))(?>[^|;&]*?\b(pgrep|pkill)\b)[^|;&]*[[:space:]]-[a-zA-Z]*f")
});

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

// `grep -E`'s reading: a pattern matched against each line alone.
fn grep(p: &Regex, text: &str) -> bool {
    text.split('\n').any(|l| p.is_match(l).unwrap_or(false))
}

// What one decision reads: the event, its command, the sanitized form, the tree's helpers and the local minute's source.
pub(crate) struct Ctx<'a> {
    pub event: &'a Event,
    pub session: &'a Session,
    pub cmd: String,
    pub scan: String,
    pub lib: PathBuf,
    // The local minute of the hour, for the periodic report's cron.
    pub minute: fn() -> u64,
}

impl Ctx<'_> {
    fn log(&self, kind: &str, rule: &str) {
        let shown: String = self.cmd.chars().take(200).collect();
        fire(
            "no-poll",
            kind,
            &shown,
            rule,
            &self.event.input,
            self.session,
        );
    }

    fn helper(&self, name: &str) -> String {
        self.lib.join(name).to_string_lossy().into_owned()
    }

    // The call with its command (and, where asked, its backgrounding) replaced, and what it is told.
    fn rewrite(&self, command: Option<&str>, background: bool, said: &str) -> Vec<Answer> {
        let mut ti = self
            .event
            .input
            .get("tool_input")
            .cloned()
            .unwrap_or(Value::Null);
        if let Some(c) = command {
            ti["command"] = Value::String(c.to_owned());
        }
        if background {
            ti["run_in_background"] = Value::Bool(true);
        }
        vec![Answer::Rewrite(ti), Answer::Notice(said.to_owned())]
    }
}

// The local minute of the hour, 0 where it cannot be read.
fn local_minute() -> u64 {
    ask(std::path::Path::new("/"), "date", &["+%M"], "")
        .out
        .trim()
        .parse()
        .unwrap_or(0)
}

// PROCESS: `NO_POLLING.every_session`
fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let tree = std::env::var("L7R_GUARD_TREE").map_or_else(
        |_| std::env::current_dir().unwrap_or_default(),
        l7r_base::kept_tree::files,
    );
    let cmd = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, "command"))
        .to_owned();
    if cmd.is_empty() {
        return Vec::new();
    }
    // the sanitized command is never empty for a command that is not: the stripping inserts as it removes
    let scan = strip_quotes(&strip_heredocs(&cmd));
    judge(&Ctx {
        event,
        session,
        cmd,
        scan,
        lib: tree.join("scripts/hooks/lib"),
        minute: local_minute,
    })
}

// PROCESS: `NO_POLLING.busy_waits`
// PROCESS: `NO_POLLING.disguised_sleeps`
// PROCESS: `NO_POLLING.periodic_reports`
// PROCESS: `NO_POLLING.escape_still_corrects`
// PROCESS: `WAIT_BOUNDED_BY_PRODUCER.wait_ceiling`
// PROCESS: `NO_POLLING.producer_elsewhere`
pub(crate) fn judge(cx: &Ctx) -> Vec<Answer> {
    // first, so neither POLL_OK nor CRON_OK is a second way past it, and run_in_background no exemption: a `&` inside a
    // backgrounded call still returns before its job ends
    if let Some(refused) = detach(cx) {
        return refused;
    }
    let ti = cx
        .event
        .input
        .get("tool_input")
        .cloned()
        .unwrap_or(Value::Null);
    // a foreground conditional wait is backgrounded, as a file wait is
    if let Some(done) = waiter::backgrounded(cx, &ti) {
        return done;
    }
    if l7r_base::wait::background(&ti) {
        match escape_or_refuse(&cx.cmd, "CRON_OK") {
            Escape::Refused(text) => {
                cx.log("blocked", "CRON_OK-no-reason");
                return vec![Answer::Refuse(text)];
            }
            Escape::Escaped(why) => fire(
                "no-poll",
                "escaped",
                &why,
                "cron-ok",
                &cx.event.input,
                cx.session,
            ),
            Escape::None => {
                if let Some(period) =
                    periodic(&leak::input_as_sleeps(&ti), field(&cx.event.input, "cwd"))
                {
                    cx.log("blocked", "periodic-report");
                    let why = Some(poll_reason(&cx.cmd))
                        .filter(|w| !w.is_empty())
                        .unwrap_or_else(|| "the periodic report".to_owned());
                    return vec![Answer::Refuse(periodic_refusal(
                        &cron_for(period, (cx.minute)()),
                        &format!("{why}: check the state once and report it"),
                    ))];
                }
            }
        }
    }
    // `SLOW_POLL_OK` holds `POLL_OK`, and the escape reader matches a token anywhere: the longer one is never read as the shorter
    match escape_or_refuse(&cx.cmd.replace("SLOW_POLL_OK", "SLOW_POLL"), "POLL_OK") {
        Escape::Refused(text) => {
            cx.log("blocked", "POLL_OK-no-reason");
            return vec![Answer::Refuse(text)];
        }
        Escape::Escaped(why) => {
            if let Some(refused) = slow_poll(cx) {
                return refused;
            }
            fire(
                "no-poll",
                "escaped",
                &why,
                "poll-ok",
                &cx.event.input,
                cx.session,
            );
            if let Some(done) = bracket_self_match(cx, "escaped-self-match", ESCAPED_BRACKET) {
                return done;
            }
            return add_ceiling(&cx.cmd, WAIT_CEILING_S).map_or_else(Vec::new, |ceiled| {
                cx.log("rewrote", "escaped-ceiling");
                cx.rewrite(Some(&ceiled), false, ESCAPED_CEILING)
            });
        }
        Escape::None => {}
    }
    // a loop's `sleep` given a variable (`sleep $N`) is a sleep in a loop too, which the patterns miss: they ask for a digit
    let scan = leak::as_sleeps(&cx.scan);
    if grep(&LOOP_WORD, &scan)
        && (grep(&SLEEP_RE, &scan) && sleep_in_loop(&scan) || longest_wait_sleep(cx).is_some())
    {
        if file_watching_loop(&cx.cmd) {
            return slow_poll(cx).unwrap_or_else(|| file_wait(cx, &ti));
        }
        return block(
            cx,
            "this is a busy-wait loop (a loop containing `sleep`).",
            "busy-wait-loop",
        );
    }
    if grep(&DISGUISED, &cx.scan) {
        return block(
            cx,
            "`sleep` was invoked in a form that evades the harness's foreground-sleep block.",
            "disguised-sleep",
        );
    }
    if scan != cx.scan {
        return block(
            cx,
            "a timed `read` on an empty pipe is a `sleep`, in a form that evades the harness's foreground-sleep block.",
            "disguised-sleep",
        );
    }
    bracket_self_match(cx, "self-match", BRACKETED).unwrap_or_default()
}

// A run the harness cannot track, or a wait that leaves a process behind, refused, or let through by `DETACH_OK` and its reason; None
// where there is neither.
// PROCESS: `NO_POLLING.untracked_runs`
fn detach(cx: &Ctx) -> Option<Vec<Answer>> {
    let rule = detached(&cx.cmd).or_else(|| leak::leaks(&cx.cmd).then_some("leaking-tail"))?;
    match escape_or_refuse(&cx.cmd, "DETACH_OK") {
        Escape::Refused(text) => {
            cx.log("blocked", "DETACH_OK-no-reason");
            Some(vec![Answer::Refuse(text)])
        }
        Escape::Escaped(why) => {
            fire(
                "no-poll",
                "escaped",
                &why,
                "detach-ok",
                &cx.event.input,
                cx.session,
            );
            None
        }
        Escape::None => {
            cx.log("blocked", rule);
            Some(vec![Answer::Refuse(detach_refusal(rule))])
        }
    }
}

// The rule a command breaks by running make or cargo where the harness cannot track it: `detached-nohup` (started under
// `nohup` or `setsid` at a command position), `detached-disown` (a `disown` after a make or cargo job's `&`, whatever `wait`
// follows, since a disowned job leaves the job table), `detached-amp` (a lone `&` no `wait` covers). Heredocs and quoted strings are
// payload, never commands (`rust/guard/guide/04-writing-a-guard.md`); the string after `-c`, which a shell runs, is read as a shell of
// its own.
// PROCESS: `NO_POLLING.untracked_runs`
pub(crate) fn detached(cmd: &str) -> Option<&'static str> {
    // most commands hold no runner or no detaching word and end here, before any pattern compiles
    if !["make", "MAKE", "cargo", "l7r-gate"]
        .iter()
        .any(|w| cmd.contains(w))
        || !["&", "nohup", "setsid"].iter().any(|w| cmd.contains(w))
    {
        return None;
    }
    let scan = sanitized(cmd);
    let sh = walk(&scan, holds);
    let held: Vec<usize> = (0..sh.jobs.len()).filter(|&j| sh.jobs[j].holds).collect();
    if sh.started {
        Some("detached-nohup")
    } else if held
        .iter()
        .any(|&j| sh.disowns.iter().any(|&d| d > sh.jobs[j].amp))
    {
        Some("detached-disown")
    } else {
        held.iter()
            .any(|&j| !sh.covered(j))
            .then_some("detached-amp")
    }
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
        started: false,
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

// A job put in the background: where its `&` stands, the list and item it is, and whether it runs what the walk looks for (`holds`).
struct Job {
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
    started: bool,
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
        if STARTER
            .find_iter(span)
            .next()
            .and_then(Result::ok)
            .is_some_and(|m| holds(&span[m.end()..]))
        {
            self.started = true;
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

fn detach_refusal(rule: &str) -> String {
    if rule == "leaking-tail" {
        return leak::REFUSAL.to_owned();
    }
    let what = match rule {
        "detached-nohup" => "a make or cargo run is started under nohup or setsid, so it outlives the call and nothing tracks its end",
        "detached-disown" => "a make or cargo job is disowned: it leaves the shell's job table, so no `wait` covers it and nothing tracks its end",
        _ => "a make or cargo job is put in the background with a lone `&` and no `wait` covers it, so the call returns while it runs and nothing tracks its end",
    };
    format!(
        "BLOCKED (no-poll): {what} (feature 451 FR-008: T225's `make static &` sat untracked, research R4).\n\nDo this instead: run it \
as the Bash call itself with run_in_background: true; its completion notice wakes you.\nA job kept in the call passes when a `wait` \
after it covers it - in the same shell, unconditional, not itself backgrounded, and bare,\n`wait $!` with no other `&` between, or \
`wait %N` naming the job - since the call then returns only when the run ends.\nEscape: DETACH_OK=\"<reason>\" in the command.\n"
    )
}

// The permitted wait - a file watched - made safe: backgrounded, given a proof of life and a ceiling.
// PROCESS: `NO_POLLING.file_waits`
// PROCESS: `WAIT_BOUNDED_BY_PRODUCER.proof_of_life`
// PROCESS: `WAIT_BOUNDED_BY_PRODUCER.wait_ceiling`
// PROCESS: `WAIT_BOUNDED_BY_PRODUCER.no_self_match`
// PROCESS: `NO_POLLING.producer_elsewhere`
fn file_wait(cx: &Ctx, ti: &Value) -> Vec<Answer> {
    let proof = proof_of_life(&cx.cmd, &cx.helper("writer-alive.sh"));
    if let Some(refused) = refuse_self_match(cx, proof.as_deref().unwrap_or(&cx.cmd)) {
        return refused;
    }
    let ceil = add_ceiling(proof.as_deref().unwrap_or(&cx.cmd), WAIT_CEILING_S);
    let bg = file_watching_wait(ti);
    if proof.is_none() && ceil.is_none() && bg {
        cx.log("permitted", "detached-file-wait");
        return Vec::new();
    }
    let rule = if !bg {
        "backgrounded-file-wait"
    } else if proof.is_some() {
        "proof-of-life"
    } else {
        "wait-ceiling"
    };
    cx.log("rewrote", rule);
    let mut said = Vec::new();
    if !bg {
        said.push(BACKGROUNDED);
    }
    if proof.is_some() {
        said.push(PROOF);
    }
    if ceil.is_some() {
        said.push(CEILING);
    }
    said.push("A wait on a process or a network call is still refused.");
    cx.rewrite(ceil.as_deref().or(proof.as_deref()), true, &said.join(" "))
}

// A refusal naming what to do instead.
fn block(cx: &Ctx, reason: &str, rule: &str) -> Vec<Answer> {
    cx.log("blocked", rule);
    vec![Answer::Refuse(format!(
        "BLOCKED (no-poll): {reason}\n\nDo this instead: run the work as a Bash call with run_in_background: true and act \
on its completion notification.\nFor EXTERNAL state the harness cannot see (a port, a remote queue), put POLL_OK=\"<what you are \
waiting for, two words or more>\" in the command."
    ))]
}

// A process pattern that matches `cmd`'s own text refused: the waiting shell finds itself and the wait never ends.
// PROCESS: `WAIT_BOUNDED_BY_PRODUCER.no_self_match`
// PROCESS: `NO_POLLING.producer_elsewhere`
fn refuse_self_match(cx: &Ctx, cmd: &str) -> Option<Vec<Answer>> {
    let hit = self_matching(cmd).into_iter().next()?;
    cx.log("blocked", "self-match-launch");
    Some(vec![Answer::Refuse(format!(
        "BLOCKED (no-poll): the process pattern {hit} matches this command's own text - it launches, or names, what it\nwaits for - \
so the waiting shell finds itself and the wait never ends (2026-09-30: four hours past a finished roll).\nWait on the launched \
process by its PID (`cmd > log 2>&1 & pid=$!; until ! kill -0 $pid; do sleep 10; done`), or on\nits log with run_in_background, \
or on a make run with `scripts/gates/l7r-gate.sh own-make <target>`. A make or cargo run itself\nis launched as the Bash call with \
run_in_background, never detached (feature 451 D12)."
    ))])
}

// A `pgrep -f`/`pkill -f` pattern bracketed so it cannot find its own shell, a make wait scoped to this tree, a ceiling added -
// the rewrite, or a refusal, or None where the command has no such pattern to fix.
// PROCESS: `NO_POLLING.patterns_bracketed`
// PROCESS: `NO_POLLING.make_waits_scoped`
// PROCESS: `WAIT_BOUNDED_BY_PRODUCER.no_self_match`
// PROCESS: `WAIT_BOUNDED_BY_PRODUCER.wait_ceiling`
// PROCESS: `NO_POLLING.producer_elsewhere`
fn bracket_self_match(cx: &Ctx, rule: &str, context: &str) -> Option<Vec<Answer>> {
    if !grep(&PGREP_F, &cx.scan) {
        return None;
    }
    let scoped = scope_make_waits(
        &cx.cmd,
        &format!("{} own-make", cx.helper("../../gates/l7r-gate.sh")),
    );
    let fixed = bracket_pattern(scoped.as_deref().unwrap_or(&cx.cmd)).or(scoped);
    if let Some(refused) = refuse_self_match(cx, fixed.as_deref().unwrap_or(&cx.cmd)) {
        return Some(refused);
    }
    let mut fixed = fixed?;
    let mut context = context.to_owned();
    if let Some(ceiled) = add_ceiling(&fixed, WAIT_CEILING_S) {
        fixed = ceiled;
        context += " A 90-minute ceiling was added to the loop: past it, it prints WAIT TIMED OUT and exits 4.";
    }
    let rule = if fixed.contains(" own-make ") {
        SCOPED.clone_into(&mut context);
        format!("{rule}-scoped")
    } else {
        rule.to_owned()
    };
    cx.log("rewrote", &rule);
    Some(cx.rewrite(Some(&fixed), false, &context))
}

fn periodic_refusal(cron: &str, prompt: &str) -> String {
    format!(
        "BLOCKED (no-poll): a periodic report kept as a backgrounded watcher loses its schedule when its exit lands while\nthe session \
cannot run (2026-09-30: twice across a usage-limit window, about two hours of reports each). A cron\nkeeps the schedule by \
itself:\n\n  CronCreate(cron=\"{cron}\", recurring=true, prompt=\"{prompt}\")\n\nPut in the prompt what one report checks. (It fires \
while the session is idle and lasts 7 days.) A wait for an\nevent - a file, a finished queue - stays a backgrounded watcher. Escape: \
CRON_OK=\"<reason>\".\n"
    )
}

// The refusals and notices are kept short: a notice rides on every rewritten call, and one file wait can carry three. The reasons
// behind them, some given there only in part:
//
// - A wait in a loop spends wall-clock at the full cost of a model's turn, for nothing where the harness tracks the work: a
//   backgrounded Bash command notifies the session when it exits.
// - `command sleep`, `/bin/sleep` and `env sleep` are the foreground `sleep` that the harness blocks on purpose.
// - A literal pattern in an escaped wait finds its own shell, and the wait goes on for hours after the work has finished.
// - A search for a make target finds other sessions' runs of it, which hold the waiter open after its own run has ended.
// - A run that is killed (the container's out-of-memory killer does it) stops writing, so the line its watcher waits for never comes:
//   hence the proof of life and the ceiling.
const BRACKETED: &str = "The process-match pattern was bracketed for you: a literal pattern finds the searching shell itself, so the \
wait would never end.";
const ESCAPED_BRACKET: &str = "POLL_OK permitted this wait, and its process-match pattern was bracketed for you: a literal pattern \
finds the searching shell itself, so the loop would never end. The escape permits the wait; it does not fix the pattern.";
const ESCAPED_CEILING: &str = "POLL_OK permitted this wait, and a ceiling was added: past 90 minutes it prints WAIT TIMED OUT and \
exits 4.";
const SCOPED: &str = "A wait on a make run was scoped to this working tree (l7r-gate.sh own-make <target>): pgrep searches the whole \
host, so another session's run would hold it open. A run_in_background run needs no waiter.";
const BACKGROUNDED: &str = "This file-watching wait was BACKGROUNDED for you (run_in_background): its output, and whatever follows the \
loop, arrives as a completion notification - spend the turn on the next thing.";
const PROOF: &str = "A PROOF-OF-LIFE check was added to the loop: `writer-alive.sh <the file you are watching>` ends the wait when \
nothing holds the file open and no live run names it; if it printed a line, the run is gone and the log is truncated, not finished.";
const CEILING: &str = "A CEILING was added to the loop: past 90 minutes it prints WAIT TIMED OUT and exits 4, so a wait whose line \
never comes still wakes you.";

mod leak;
mod pace;
#[cfg(test)]
mod tests;
mod waiter;
