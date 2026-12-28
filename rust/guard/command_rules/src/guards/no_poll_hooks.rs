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
// or disowned - is refused, naming the Bash tool's `run_in_background`; `DETACH_OK` escapes. The command is read by
// `l7r_base::make::detached`'s walk of its shell structure. The same walk finds a `tail -f /dev/null` that nothing ends (`leak.rs`), refused with the same
// escape; the pause its refusal names, a timed `read` on an empty pipe, is judged as the `sleep` it is.
//
// A main-session wait slower than its check is refused too, on the two permitted paths: a wait escaped by `POLL_OK` and the
// file-watching wait. `pace.rs` says how it is judged.

use std::path::PathBuf;

use fancy_regex::Regex;
use serde_json::Value;

use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::make::detached::detached;
use l7r_base::state::field;
use l7r_base::wait::{
    add_ceiling, bracket_pattern, cron_for, file_watching_loop, file_watching_wait, periodic,
    poll_reason, proof_of_life, scope_make_waits, self_matching, sleep_in_loop, WAIT_CEILING_S,
};
use l7r_hooks::protocol::{Answer, Event, Guard};
use l7r_os::log::fire;
use l7r_os::session::Session;
use l7r_os::tool::ask;
use l7r_text::regex::Lazy;
use l7r_text::shape::{strip_heredocs, strip_quotes};
use pace::{longest_wait_sleep, slow_poll};

pub const GUARD: Guard = Guard {
    name: "no-poll-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

fn re(pattern: &str) -> Regex {
    l7r_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("a guard's own pattern: {e}"))
}

// What a pattern of a sleep needs in its text.
fn sleeps(text: &str) -> bool {
    text.contains("sleep")
}

// The three patterns below read a word where a command can begin. Beside a separator or a blank, that is after a group's or a
// substitution's opening, and after a quote mark: in the sanitized form a word directly behind one opens a string a shell runs from
// its `-c`, since `strip_quotes` empties every other string.
// PROCESS: `NO_POLLING.every_session`
static LOOP_WORD: Lazy = Lazy::new(
    |t| ["while", "until", "for"].iter().any(|w| t.contains(w)),
    || re(r#"(^|[;&|(`"'[:space:]])(while|until|for)[[:space:]]"#),
);
static SLEEP_RE: Lazy = Lazy::new(sleeps, || {
    re(
        r#"(^|[;&|(`"']|[[:space:]]|\bdo\b|\bthen\b)[\\]?((command|env|busybox)[[:space:]]+)?(/(bin|usr/bin)/)?sleep[[:space:]]+[0-9.]"#,
    )
});
static DISGUISED: Lazy = Lazy::new(sleeps, || {
    re(
        r#"(^|[;&|(`"']|[[:space:]])([\\]|(command|env|busybox)[[:space:]]+|/(bin|usr/bin)/)sleep[[:space:]]+[0-9.]"#,
    )
});

static PGREP_F: Lazy = Lazy::new(
    |t| t.contains("pgrep") || t.contains("pkill"),
    || re(r"(?:\A|(?<=[|;&]))(?>[^|;&]*?\b(pgrep|pkill)\b)[^|;&]*[[:space:]]-[a-zA-Z]*f"),
);

// `grep -E`'s reading: a pattern matched against each line alone.
fn grep(p: &Lazy, text: &str) -> bool {
    text.split('\n').any(|l| p.is_match(l))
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
    match escape_or_refuse(&cx.cmd, "POLL_OK") {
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

// PROCESS: NO_POLLING.untracked_runs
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
        "BLOCKED (no-poll): {what}.\n\nDo this instead: run it \
as the Bash call itself with run_in_background: true; its completion notice wakes you.\nA job kept in the call passes when a `wait` \
after it covers it - in the same shell, unconditional, not itself backgrounded - and is a bare `wait`,\n`wait $!` with no other `&` \
between, or `wait %N` naming the job.\nEscape: DETACH_OK=\"<reason: 2+ words, 8+ characters>\" in the command.\n"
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
    cx.rewrite(ceil.as_deref().or(proof.as_deref()), true, &said.join(" "))
}

// A refusal naming what to do instead.
fn block(cx: &Ctx, reason: &str, rule: &str) -> Vec<Answer> {
    cx.log("blocked", rule);
    vec![Answer::Refuse(format!(
        "BLOCKED (no-poll): {reason}\n\nDo this instead: run the work as a Bash call with run_in_background: true and act \
on its completion notification.\nFor EXTERNAL state the harness cannot see (a port, a remote queue), put POLL_OK=\"<what you are \
waiting for: 2+ words, 8+ characters>\" in the command."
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
cannot run. A cron keeps the schedule by \
itself:\n\n  CronCreate(cron=\"{cron}\", recurring=true, prompt=\"{prompt}\")\n\nPut in the prompt what one report checks. (It fires \
while the session is idle and lasts 7 days.) A wait for an\nevent - a file, a finished queue - stays a backgrounded watcher. Escape: \
CRON_OK=\"<reason: 2+ words, 8+ characters>\".\n"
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
finds the searching shell itself, so the loop would never end.";
const ESCAPED_CEILING: &str = "POLL_OK permitted this wait, and a ceiling was added: past 90 minutes it prints WAIT TIMED OUT and \
exits 4.";
const SCOPED: &str = "A wait on a make run was scoped to this working tree (l7r-gate.sh own-make <target>): pgrep searches the whole \
host, so another session's run would hold it open. A run_in_background run needs no waiter.";
const BACKGROUNDED: &str = "This file-watching wait was BACKGROUNDED for you (run_in_background): its output, and whatever follows the \
loop, arrives as a completion notification - spend the turn on the next thing.";
const PROOF: &str = "A PROOF-OF-LIFE check was added to the loop: `writer-alive.sh <the file you are watching>` ends the wait when \
nothing holds the file open and no live run names it; if it printed a line, the run is gone and the log is truncated, not finished.";
const CEILING: &str =
    "A CEILING was added to the loop: past 90 minutes it prints WAIT TIMED OUT and exits 4.";

mod leak;
mod pace;
#[cfg(test)]
mod tests;
mod waiter;
