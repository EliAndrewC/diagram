// The make targets a command runs, a mention never one, and the rewrite of a command that asks for `make quick` and `make done`
// together. [`invoked`] is the one reading of which targets a command runs: the event log's writer and every guard that asks
// "does this command run target T" read it, so that a timed, locked, backgrounded or subshelled run is seen alike by all of them.

use std::collections::BTreeSet;
use std::sync::{LazyLock, OnceLock};

use fancy_regex::{Captures, Regex};

use karo_text::regex::Lazy;
use karo_text::shape::{strip_heredocs, strip_quotes};

use crate::escape::used;

pub mod detached;
pub mod own_recipe;

// A command position: the start, or after `;`, `|`, `&`, `&&`, `||`, `(`, `{ `, a newline or the quote that opens a shell's `-c`
// string, and then past any words that run the command after them: a further `(` or `{`, a shell keyword, a wrapper with its
// options (`timeout`, `flock`, `nice`, `nohup`, `setsid`, `time`, `env`, `command`, `exec`, `sudo`, `builtin`) or `VAR=value`. A
// wrapper missing here hides the make behind it from every guard.
//
// NO LOOKAROUND AND NO `\b` STANDS HERE: with either, each pattern built on it is over a hundred engines (`regex.rs`'s header).
pub const POS: &str = concat!(
    r#"(?:^|[\n;|&(]|\{\s|(?:^|[\s/])(?:ba|da|z)?sh\s+(?:-[a-z]+\s+)*-[a-z]*c\s+["'])\s*(?:"#,
    r"[({]\s*",
    r"|(?:if|then|do|else|elif|while|until|!)\s+",
    // a wrapper by its name, by its path or behind a `\` (`/usr/bin/env make static`); no `=` in the path, as in [`DIRS`]
    r#"|\\?(?:[^\s;&|()'"=]*/)?(?:"#,
    r"timeout\s+(?:-[ks]\s*\S+\s+|--?[a-z][\w-]*(?:=\S+)?\s+)*\S+\s+",
    r"|flock\s+(?:-[wE]\s*\S+\s+|-\S+\s+)*\S+\s+",
    r"|nice\s+(?:-n\s*\S+\s+|-\S+\s+)*",
    r"|nohup\s+",
    r"|setsid\s+(?:-\S+\s+)*",
    // GNU time's options too, `-f`/`-o` and `--format`/`--output` with their value (`/usr/bin/time -f "WALL %e s" make done`);
    // the value is never read as the make
    r"|time\s+(?:-[fo]\s*\S+\s+|--(?:format|output)(?:=|\s+)\S+\s+|-",
    // the rest of any other option: a word that is not `f`, `o`, `-format` or `-output`, spelled letter by letter
    r"(?:[^\sfo-]\S*|[fo]\S+|-(?:[^\sfo]\S*",
    r"|f(?:[^\so]\S*|o(?:[^\sr]\S*|r(?:[^\sm]\S*|m(?:[^\sa]\S*|a(?:[^\st]\S*|t\S+)?)?)?)?)?",
    r"|o(?:[^\su]\S*|u(?:[^\st]\S*|t(?:[^\sp]\S*|p(?:[^\su]\S*|u(?:[^\st]\S*|t\S+)?)?)?)?)?",
    r")?)\s+)*",
    r"|env\s+(?:-u\s*\S+\s+|-\S+\s+)*",
    // `command -v make` looks make up and runs nothing: only its `-p` is read past
    r"|command\s+(?:-p\s+)*",
    r"|(?:exec|sudo)\s+(?:-\S+\s+)*",
    r")",
    r"|builtin\s+",
    r"|[A-Za-z_][A-Za-z0-9_]*=\S*\s+",
    r")*"
);
// The directories before a program's name, where it is run by its path. They hold no `=`: `CARGO=/x/cargo $exe` binds a path and runs
// `$exe`. A whole `$(...)` can be part of a path, so `$(pwd)/x` is a run, but a bare `)` cannot: `POS` takes the `(` in `ls $(pwd)/x`
// as a command's start, and the run would begin at `pwd` and cross the `)`.
pub const DIRS: &str = r"(?:(?:[^\s=;&|()]|\$\([^\s()]*\))*/)?";

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("a guard's own pattern: {e}"))
}

// A call: make (or `$(MAKE)`) at a command position, its words read after it; or the gate's crate-scoped form `karo-gate.sh rust
// <cmd>`, which `make rust-<cmd>` runs. make by its path or behind a `\` is make (`/usr/bin/make static`, `\make static`), where
// `/tmp/mymake` is another program. The character that ends make is matched too, so a scan goes on from the end of the first group:
// that character can open the next command.
static CALL: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"{POS}(?:(\$\(MAKE\)|\\?(?:[^\s;&|()=]*/)?make)(?:[\s;&|)`]|$)|{DIRS}karo-gate\.sh\s+rust\s+([a-z][\w-]*))"
    ))
});
// The gate's path quoted whole (`"$root/scripts/gates/karo-gate.sh" rust test`), unquoted before the quotes are blanked.
static GATE_QUOTED: Lazy = Lazy::new(
    |t| t.contains("/karo-gate.sh\""),
    || re(r#""[^"\n]*/karo-gate\.sh""#),
);
static GOAL: LazyLock<Regex> = LazyLock::new(|| re(r"^[a-z][\w-]*$"));
static SEP: LazyLock<Regex> = LazyLock::new(|| re(r"\s*(?:&&|\|\||;|\n)\s*"));
static MAKE_HEAD: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:[A-Za-z_][A-Za-z0-9_]*=\S*\s+)*(?:\$\(MAKE\)|make)\b"));
static QUICK: LazyLock<Regex> = LazyLock::new(|| re(r"\s+quick\b"));
// A lone `&` (a job backgrounded, not `&&`, `>&` or `&>`): `POS` reads a call after it but `SEP` does not split there, so `make
// quick & make done` would be rebuilt as a bare `make & make done`.
static LONE_AMP: Lazy = Lazy::new(|t| t.contains('&'), || re(r"(?:^|[^&>])&(?:[^&>]|$)"));

// The arguments `-C dir`, `-f file`, `-I dir`, `-o file` and `-W file` take, never goals.
const TAKES_ARG: &[&str] = &[
    "-C",
    "-f",
    "--directory",
    "--file",
    "--makefile",
    "-I",
    "--include-dir",
    "-o",
    "--old-file",
    "-W",
];
// The flags whose argument is optional, taken only when it is a number (`-j 4 done`).
const TAKES_NUMBER: [&str; 4] = ["-j", "--jobs", "-l", "--load-average"];

// `rest` up to the end of its simple command.
fn simple(rest: &str) -> &str {
    let end = rest
        .find([';', '|', '&', '\n', ')', '`'])
        .unwrap_or(rest.len());
    &rest[..end]
}

// The goals of one make call, read from the words after `make` up to the end of its simple command. A flag, its argument, a
// `VAR=value` and a path are passed over; any other word (a redirect, a stray number) ends the call. True where the word that
// ended it may name a goal this reading cannot see (`make $T`), so that the call is not taken for one with no goal.
fn goals_of(rest: &str, out: &mut Vec<String>) -> bool {
    let mut words = simple(rest).split_whitespace().peekable();
    while let Some(word) = words.next() {
        if TAKES_ARG.contains(&word) {
            words.next();
        } else if TAKES_NUMBER.contains(&word) {
            words.next_if(|w| w.bytes().all(|b| b.is_ascii_digit()));
        } else if let Some(goal) =
            Some(word.trim_end_matches(['"', '\''])).filter(|w| GOAL.is_match(w).unwrap_or(false))
        {
            // the last goal of a `-c` string carries its closing quote
            out.push(goal.to_owned());
        } else if !(word.starts_with(['-', '.', '/', '~']) || is_assignment(word)) {
            // a redirection, or the quote closing a `-c` string, ends the words; anything else may be a goal unread
            return !(word.contains(['<', '>']) || word.trim_matches(['"', '\'']).is_empty());
        }
    }
    false
}

// Does the call whose words after `make` open `rest` only print its recipes, or only ask whether its goal is up to date? `-n` and `-q`
// count alone or in a cluster (`-sn`), before the goal or after it. A short flag that takes the rest of its word as its value ends the
// cluster (`-Cnotes`), as the second hyphen of a long one does.
fn is_dry(rest: &str) -> bool {
    let long = ["--dry-run", "--just-print", "--recon", "--question"];
    simple(rest).split_whitespace().any(|word| {
        let word = word.trim_end_matches(['"', '\'']);
        let short = word.strip_prefix('-').unwrap_or("");
        let cluster = short.split(['-', 'C', 'f', 'I', 'o', 'W', 'j', 'l']).next();
        long.contains(&word) || cluster.is_some_and(|c| c.contains(['n', 'q']))
    })
}

// What a make call with no goal runs: the Makefile's default goal, under make's own name for it. It is reported as a target,
// because a call that showed none would look like no make at all.
pub const DEFAULT_GOAL: &str = ".DEFAULT_GOAL";

fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

// Every make target `cmd` runs, in command order: heredocs and quoted strings blanked (but the string after `-c`, which an
// interpreter runs), a call counted only at a command position ([`POS`]), every goal of each call, and `karo-gate.sh rust <cmd>`
// read as `rust-<cmd>`. A mention is never one (`rust/guard/guide/04-writing-a-guard.md`).
#[must_use]
pub fn invoked(cmd: &str) -> Vec<String> {
    read(cmd, false)
}

// [`invoked`]'s targets but those of a dry run ([`is_dry`]): what a guard asks that judges what a run costs or leaves behind.
#[must_use]
pub fn invoked_for_real(cmd: &str) -> Vec<String> {
    read(cmd, true)
}

// The targets of [`invoked`], or with `real` of [`invoked_for_real`].
fn read(cmd: &str, real: bool) -> Vec<String> {
    // no `make`, no pattern: a hook call is a process of its own, so each pattern compiles anew on every call, which took over a
    // third of a plain `ls`'s hook time; a target needs `make`, `$(MAKE)` or the gate spelled in the command
    if !cmd.contains("make") && !cmd.contains("MAKE") && !cmd.contains("karo-gate") {
        return Vec::new();
    }
    let unquoted = GATE_QUOTED.replace_all(cmd, "karo-gate.sh");
    let clean = strip_quotes(&strip_heredocs(&unquoted));
    let mut out = Vec::new();
    let mut at = 0;
    while let Ok(Some(c)) = CALL.captures_from_pos(&clean, at) {
        let end = |n: usize| c.get(n).map_or(clean.len(), |m| m.end());
        if let Some(gate) = c.get(2) {
            out.push(format!("rust-{}", gate.as_str()));
            at = end(0);
        } else {
            at = end(1);
            if real && is_dry(&clean[at..]) {
                continue;
            }
            let before = out.len();
            if !goals_of(&clean[at..], &mut out) && out.len() == before {
                out.push(DEFAULT_GOAL.to_owned());
            }
        }
    }
    out
}

// What stands for a quoted value while the quotes around it are blanked: this, its place in the list, this again.
const KEPT: char = '\u{1}';

// The value of `name=` in every call of `cmd` that runs `goal`, in command order: `make apply-edits FROM=a && make apply-edits FROM=b`
// gives a and b. The calls are [`invoked`]'s, a mention never one. `name=` is read wherever make takes it - before or after the goal,
// or in front of `make` - the last one winning, but one after `make` over one in front of it. A call that gives none is left out; a
// value the shell would expand is given as it is written.
#[must_use]
pub fn values(cmd: &str, goal: &str, name: &str) -> Vec<String> {
    let calls = calls_of(cmd, goal, name).into_iter();
    calls.filter_map(|(_, value)| value).collect()
}

// The value of `name=` in every call of `cmd` that runs `goal` and is no dry run, None for a call that gives none, so that a guard can
// tell a call narrowed to one thing from the whole run beside it.
#[must_use]
pub fn values_for_real(cmd: &str, goal: &str, name: &str) -> Vec<Option<String>> {
    let calls = calls_of(cmd, goal, name).into_iter();
    calls.filter(|(dry, _)| !dry).map(|(_, v)| v).collect()
}

// Every call of `cmd` that runs `goal`: whether it is a dry run, and its value of `name=` as [`values`] reads it.
fn calls_of(cmd: &str, goal: &str, name: &str) -> Vec<(bool, Option<String>)> {
    if !cmd.contains(goal) {
        return Vec::new();
    }
    let mut kept = Vec::new();
    let quoted = re(&format!(r#"(^|[\s"'])({name}=)("[^"]*"|'[^']*')"#));
    let joined = strip_heredocs(cmd).replace("\\\n", " ");
    let marked = quoted.replace_all(&joined, |c: &Captures<'_>| {
        kept.push(c[3].trim_matches(['"', '\'']).to_owned());
        format!("{}{}{KEPT}{}{KEPT}", &c[1], &c[2], kept.len() - 1)
    });
    let clean = strip_quotes(&marked);
    let mut out = Vec::new();
    let mut at = 0;
    while let Ok(Some(c)) = CALL.captures_from_pos(&clean, at) {
        // the gate's own form (group 2) runs no target that takes a value
        let end = |n: usize| c.get(n).map(|m| m.end());
        at = end(1).or(end(2)).unwrap_or(clean.len());
        let rest = simple(&clean[at..]);
        let mut goals = Vec::new();
        goals_of(rest, &mut goals);
        if c.get(1).is_some() && goals.iter().any(|g| g == goal) {
            let given = last_value(rest, name).or_else(|| last_value(&c[0], name));
            out.push((is_dry(rest), given.map(|value| unmarked(value, &kept))));
        }
    }
    out
}

// The value of the last `name=` among `words`.
fn last_value<'a>(words: &'a str, name: &str) -> Option<&'a str> {
    let opens = [';', '|', '&', '(', '{', '"', '\''];
    words
        .split_whitespace()
        .filter_map(|w| {
            w.trim_start_matches(opens)
                .strip_prefix(name)?
                .strip_prefix('=')
        })
        .next_back()
}

// `value` with each marked place given back its text of `kept`.
fn unmarked(value: &str, kept: &[String]) -> String {
    let bare = value.trim_matches(['"', '\'']).to_owned();
    kept.iter().enumerate().fold(bare, |v, (i, text)| {
        v.replace(&format!("{KEPT}{i}{KEPT}"), text)
    })
}

// The set of make targets `cmd` runs: [`invoked`]'s, with order and repeats dropped.
#[must_use]
pub fn targets(cmd: &str) -> BTreeSet<String> {
    invoked(cmd).into_iter().collect()
}

fn balanced(text: &str) -> bool {
    let n = |c: char| text.matches(c).count();
    n('(') == n(')') && n('"') % 2 == 0 && n('\'') % 2 == 0
}

// `cmd` with `make doc-checks` in place of its `make quick`, where it runs both quick and done: quick is doc-checks and one engine
// check that done's preflight makes good, and done runs only some of what doc-checks runs (S1333), so the two of them do all that
// was asked. None leaves the command alone: a shape that cannot be rebuilt exactly goes through unchanged rather than guessed at.
// PROCESS: GATE_RUNS_WHOLE_SUITE.quick_folded
// PROCESS: GATE_RUNS_WHOLE_SUITE.unsure_left_alone
// PROCESS: GATE_RUNS_WHOLE_SUITE.reasoned_escape
#[must_use]
pub fn combine(cmd: &str) -> Option<String> {
    // ESCAPE OWES NO RECORD: GATE_OK - asks only whether a command needs its words read
    if used(cmd, "GATE_OK")
        || cmd.contains("<<")
        || LONE_AMP.is_match(cmd)
        || !cmd.contains("quick")
        || !cmd.contains("done")
    {
        return None;
    }
    let mut want = targets(cmd);
    if !want.contains("done") || !want.remove("quick") {
        return None;
    }
    want.insert("doc-checks".to_owned());
    let (mut out, mut at) = (String::new(), 0);
    for m in SEP.find_iter(cmd).map_while(Result::ok) {
        out += &quick_swapped(&cmd[at..m.start()]);
        out += m.as_str();
        at = m.end();
    }
    out += &quick_swapped(&cmd[at..]);
    (targets(&out) == want).then_some(out)
}

// One segment of a command, `doc-checks` in place of the goal `quick` where it is a whole make call that runs quick.
fn quick_swapped(seg: &str) -> String {
    let makeish = MAKE_HEAD.is_match(seg.trim()).unwrap_or(false) && balanced(seg);
    if makeish && targets(seg).contains("quick") {
        return QUICK.replace(seg, " doc-checks").into_owned();
    }
    seg.to_owned()
}

// The run a process is part of, as every writer of a Phase line names it: the outermost `make` above `pid` under `proc_root`
// ([`outermost`]), by its first goal. None where no `make` is above it or its command line names no goal. A word that holds a space
// (`NOTE=two words`) is taken for an assignment, since a goal holds none. This process's own is read once: every step it times asks
// for it, and each reading opened two files for every process above (S2345).
#[must_use]
pub fn outermost_goal(proc_root: &std::path::Path, pid: u32) -> Option<String> {
    static OWN: OnceLock<Option<String>> = OnceLock::new();
    if is_own(proc_root, pid) {
        return OWN.get_or_init(|| goal_above(proc_root, pid)).clone();
    }
    goal_above(proc_root, pid)
}

// Whether `pid` under `proc_root` is this process itself, whose place under its make never changes.
fn is_own(proc_root: &std::path::Path, pid: u32) -> bool {
    pid == std::process::id() && proc_root.as_os_str() == "/proc"
}

// [`outermost_goal`], read now.
fn goal_above(proc_root: &std::path::Path, pid: u32) -> Option<String> {
    let cmdline = |p: u32| std::fs::read(proc_root.join(p.to_string()).join("cmdline"));
    outermost(proc_root, pid).and_then(|p| goal_of(&cmdline(p).unwrap_or_default()))
}

// The pid of the outermost `make` from `pid` up, under `proc_root` (`/proc`); None where there is none.
#[must_use]
pub fn outermost(proc_root: &std::path::Path, pid: u32) -> Option<u32> {
    let mut outer = None;
    let mut at = pid;
    while let Ok(stat) = std::fs::read_to_string(proc_root.join(at.to_string()).join("stat")) {
        let comm = std::fs::read_to_string(proc_root.join(at.to_string()).join("comm"))
            .unwrap_or_default();
        if ["make", "gmake"].contains(&comm.trim()) {
            outer = Some(at);
        }
        // the fields after the command's `)`: the state, then the parent
        at = stat
            .rfind(')')
            .and_then(|i| stat[i + 1..].split_whitespace().nth(1)?.parse().ok())
            .unwrap_or(0);
        if at <= 1 {
            break;
        }
    }
    outer
}

// A make's first goal from its NUL-separated command line ([`outermost_goal`]).
fn goal_of(cmdline: &[u8]) -> Option<String> {
    running_goals(cmdline)?.into_iter().next()
}

// The goals a running make was given, in order, from its NUL-separated command line (`/proc/<pid>/cmdline`): empty where it names
// none, None where the program is no make. A word that holds a space or a `=` is a variable or a flag's value and never a goal, so
// a gate named in a variable's text (`TITLE=... make done ...`) is not read as one running (S1218). A program that took its whole
// command as its own name (`exec -a "make done"`) is read by that name's words.
#[must_use]
pub fn running_goals(cmdline: &[u8]) -> Option<Vec<String>> {
    let line = String::from_utf8_lossy(cmdline);
    let mut words = line.split('\0').filter(|w| !w.is_empty());
    let mut named = words.next()?.split_whitespace();
    let program = named.next()?.rsplit('/').next()?;
    if !["make", "gmake"].contains(&program) {
        return None;
    }
    let mut call = "make".to_owned();
    for word in named.chain(words) {
        let value = word.contains('=') || word.contains(char::is_whitespace);
        call.push(' ');
        call.push_str(if value { "VALUE=1" } else { word });
    }
    let mut goals = invoked(&call);
    goals.retain(|g| g != DEFAULT_GOAL);
    Some(goals)
}

#[cfg(test)]
mod tests;
