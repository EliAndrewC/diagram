// PROCESS: SHELL_COMMAND_CHECKED_FIRST
//
// `shell-check-hooks`: what a Bash command would do wrong, decided before it runs. Its rules:
//
// - it does not parse;
// - it holds a backtick span that would run;
// - it is a `git commit -m` that needs a heredoc. One whose message is unambiguous is rewritten into a quoted `-F -` heredoc;
// - it carries a co-author address that is not ours;
// - it pipes a `git merge`, `cherry-pick` or `revert` into `head`, `tail` or `grep`, which can hide the CONFLICT lines (`conflict.rs`);
// - it holds `$$(`, `$${` or a like text, for which Claude Code asks a permission no one answers (`prompt.rs`);
// - it is an `rm` whose target could be a whole folder, for which Claude Code asks the same (`rm_target.rs`);
// - it is a `sed -i` whose script opens on a variable that may be empty, which would edit every line (`sed_address.rs`);
// - it searches the whole container, as `find /` does, or stops such a search by a name it does not run under (`disk_walk.rs`);
// - it searches the whole history, as `git log -S<word>` over no path does (`history_search.rs`).
//
// `SHELL_CHECK_OK` with a reason is the escape.

mod conflict;
mod disk_walk;
mod history_search;
mod message;
mod prompt;
mod rm_target;
mod sed_address;

use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;

use fancy_regex::Regex;
use serde_json::Value;

use karo_base::escape::{escape_or_refuse, Escape};
use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event, Guard};
use karo_os::log;
use karo_os::session::Session;
use karo_os::tool::ask_within;
use karo_text::shape::{executing_backticks, strip_heredocs};
use karo_text::spelled::{command_at, names, GIT_VALUED};

pub const GUARD: Guard = Guard {
    name: "shell-check-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

// PROCESS: SHELL_COMMAND_CHECKED_FIRST.coauthor_address
const CO_AUTHOR_ADDRESS: &str = "noreply@anthropic.com";
// PROCESS: SHELL_COMMAND_CHECKED_FIRST.parse
// How long a parse may take, a guess; one that hangs refuses nothing.
const PARSE_LIMIT: Duration = Duration::from_secs(10);

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

fn hit(pattern: &Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

static BUNDLED_M: LazyLock<Regex> = LazyLock::new(|| re(r"^-[a-zA-Z]*m$"));
static GLUED_M: LazyLock<Regex> = LazyLock::new(|| re(r"^-[a-zA-Z]*m."));
static CO_AUTHOR: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?im)^\s*co-authored-by\s*:\s*(.+?)\s*$"));
static ADDRESS: LazyLock<Regex> = LazyLock::new(|| re(r"<([^>]+)>"));

// One shell word, kept with the raw text it was written as: `-m "a "b" c"` parses into one good word, and only its raw text and its
// count of quoted pieces show that the shell closed the quote early.
#[derive(Clone, Debug, Default)]
struct Word {
    value: String,
    raw: String,
    chunks: usize,
    quoted: bool,
}

// Where bash reads on past what it drops at `i`, or None where it drops nothing: a backslash-newline, which joins two lines, and,
// where no word has `started`, a comment up to its line's end, a backslash there joining nothing.
fn dropped(chars: &[char], i: usize, started: bool) -> Option<usize> {
    match chars[i] {
        '\\' if chars.get(i + 1) == Some(&'\n') => Some(i + 2),
        '#' if !started => Some(
            chars[i..]
                .iter()
                .position(|c| *c == '\n')
                .map_or(chars.len(), |p| i + p),
        ),
        _ => None,
    }
}

// `cmd` split at unquoted separators into segments of words, as bash reads it: continued lines joined, comments left out.
fn segments(cmd: &str) -> Vec<Vec<Word>> {
    let chars: Vec<char> = cmd.chars().collect();
    let n = chars.len();
    let mut out: Vec<Vec<Word>> = vec![Vec::new()];
    let (mut word, mut started) = (Word::default(), false);
    let mut i = 0;
    while i < n {
        if let Some(next) = dropped(&chars, i, started) {
            i = next;
            continue;
        }
        let ch = chars[i];
        if matches!(ch, ' ' | '\t' | ';' | '&' | '|' | '\n') {
            if started {
                if let Some(last) = out.last_mut() {
                    last.push(std::mem::take(&mut word));
                }
                started = false;
            }
            if !matches!(ch, ' ' | '\t') && out.last().is_some_and(|s| !s.is_empty()) {
                out.push(Vec::new());
            }
            i += 1;
            continue;
        }
        started = true;
        i = take_piece(&chars, i, &mut word);
    }
    if started {
        if let Some(last) = out.last_mut() {
            last.push(word);
        }
    }
    out.retain(|s| !s.is_empty());
    out
}

fn text_of(chars: &[char]) -> String {
    chars.iter().collect()
}

// One piece of a word at `i`: an escape, a quoted chunk or a plain character. The index after it.
fn take_piece(chars: &[char], i: usize, word: &mut Word) -> usize {
    let n = chars.len();
    let ch = chars[i];
    if ch == '\\' && i + 1 < n {
        word.value.push(chars[i + 1]);
        word.raw.push_str(&text_of(&chars[i..i + 2]));
        return i + 2;
    }
    if ch == '\'' {
        let j = chars[i + 1..]
            .iter()
            .position(|c| *c == '\'')
            .map_or(n, |p| i + 1 + p);
        word.value.push_str(&text_of(&chars[i + 1..j]));
        word.raw.push_str(&text_of(&chars[i..(j + 1).min(n)]));
        word.chunks += 1;
        word.quoted = true;
        return j + 1;
    }
    if ch == '"' {
        let mut j = i + 1;
        while j < n && chars[j] != '"' {
            if chars[j] == '\\' && j + 1 < n {
                // `\"` inside a double-quoted string IS a quote character, and a backslash-newline there is nothing
                word.value.extend(Some(chars[j + 1]).filter(|c| *c != '\n'));
                j += 2;
                continue;
            }
            word.value.push(chars[j]);
            j += 1;
        }
        word.raw.push_str(&text_of(&chars[i..(j + 1).min(n)]));
        word.chunks += 1;
        word.quoted = true;
        return j + 1;
    }
    word.value.push(ch);
    word.raw.push(ch);
    i + 1
}

// PROCESS: SHELL_COMMAND_CHECKED_FIRST.parse
// The parser's own message when bash cannot parse `cmd`. `-O extglob` because a command may turn it on itself and use it on a later
// line, which the Bash tool runs and a plain `bash -n` refuses.
fn parse_error(cmd: &str) -> Option<String> {
    let said = ask_within(
        Path::new("/"),
        "bash",
        &["-O", "extglob", "-n", "-c", cmd],
        PARSE_LIMIT,
    );
    parse_refusal(said.code, said.err.trim())
}

// PROCESS: SHELL_COMMAND_CHECKED_FIRST.parse
// A parse that failed is refused with bash's own words; a parse that could not run refuses nothing.
fn parse_refusal(code: i32, err: &str) -> Option<String> {
    (code > 0).then(|| {
        if err.is_empty() {
            format!("bash refused to parse the command (exit {code})")
        } else {
            err.to_owned()
        }
    })
}

// PROCESS: SHELL_COMMAND_CHECKED_FIRST.executing_backtick
fn backtick_problem(cmd: &str) -> Option<String> {
    let spans = executing_backticks(cmd, false);
    if spans.is_empty() {
        return None;
    }
    let shown: Vec<&str> = spans.iter().take(3).map(String::as_str).collect();
    let more = if spans.len() > 3 {
        format!(" (and {} more)", spans.len() - 3)
    } else {
        String::new()
    };
    Some(format!(
        "a backtick span that bash will EXECUTE: {}{more}",
        shown.join(", ")
    ))
}

fn is_git_commit(seg: &[Word]) -> bool {
    commit_at(seg).is_some()
}

// PROCESS: SHELL_COMMAND_CHECKED_FIRST.commit_dash_m
// PROCESS: SHELL_COMMAND_CHECKED_FIRST.sed_address
// Where the command of `seg` stands, and its words from there: past the script's own words (`then`, `do`, `{`), a function's `f()`, a
// `case` with its pattern (`case $x in a)`, `b)`) and each `(` that opens a subshell, glued to the command (`(git`) or not. Read as
// written, so that a quoted `"then"` is a command's name.
fn script_words_past(seg: &[Word]) -> (usize, Vec<&str>) {
    let mut at = 0;
    if seg.first().is_some_and(|w| w.raw == "case") {
        at = seg.iter().position(|w| w.raw == "in").map_or(1, |i| i + 1);
    }
    while let Some(w) = seg.get(at) {
        let raw = w.raw.trim_start_matches('(');
        if !(raw.is_empty() || raw.ends_with(')') || disk_walk::KEYWORDS.contains(&raw)) {
            break;
        }
        at += 1;
    }
    let mut words: Vec<&str> = seg[at..].iter().map(|w| w.value.as_str()).collect();
    if let Some(first) = words.first_mut().filter(|_| seg[at].raw.starts_with('(')) {
        *first = first.trim_start_matches('(');
    }
    (at, words)
}

// Where `seg` runs the program `name`: its command word, past the script's own words, the variables it sets and its wrappers, each with
// its own options (`xargs -0`, `sudo -u x`).
fn runs(seg: &[Word], name: &str) -> Option<usize> {
    let (past, words) = script_words_past(seg);
    let at = command_at(&words);
    names(words.get(at)?, name).then_some(past + at)
}

// Where the word `commit` of a `git commit` stands in `seg`, and the directories git's own `-C`s move it to first; None for another
// command. git is known by its name behind the script's own words and any wrapper, and its subcommand past git's own options with
// their values, so that `then git commit`, `nice git commit` and `git -C <dir> commit` are commits too.
fn commit_at(seg: &[Word]) -> Option<(usize, Vec<&str>)> {
    let (past, words) = script_words_past(seg);
    let mut at = karo_text::spelled::command_at(&words);
    if !karo_text::spelled::names(words.get(at)?, "git") {
        return None;
    }
    at += 1;
    let mut moves = Vec::new();
    while let Some(w) = words.get(at).filter(|w| w.starts_with('-')) {
        if *w == "-C" {
            moves.extend(words.get(at + 1).copied());
        }
        at += if GIT_VALUED.contains(w) { 2 } else { 1 };
    }
    (words.get(at) == Some(&"commit")).then_some((past + at, moves))
}

fn dash_m_words(seg: &[Word]) -> Vec<Word> {
    let (mut out, mut take_next) = (Vec::new(), false);
    for w in seg {
        if take_next {
            out.push(w.clone());
            take_next = false;
        } else if w.value == "-m" || w.value == "--message" || hit(&BUNDLED_M, &w.value) {
            take_next = true;
        } else if let Some(rest) = w.value.strip_prefix("--message=") {
            out.push(Word {
                value: rest.to_owned(),
                raw: w
                    .raw
                    .split_once('=')
                    .map_or(w.raw.clone(), |(_, r)| r.to_owned()),
                ..w.clone()
            });
        } else if hit(&GLUED_M, &w.value) && !w.value.starts_with("--") {
            let rest = |t: &str| t.split_once('m').map_or("", |(_, r)| r).to_owned();
            out.push(Word {
                value: rest(&w.value),
                raw: rest(&w.raw),
                ..w.clone()
            });
        }
    }
    out
}

// Whether the word opens on a quoted piece and bare text runs on from its close, as `"the "big` does: the first word the shell makes of
// `"the "big one" fix"`, whose other words git takes for paths. A `(`, `)`, `<` or `>` ends the word for the shell, so `"x")` does not.
fn runs_on(w: &Word) -> bool {
    let chars: Vec<char> = w.raw.strip_prefix('$').unwrap_or(&w.raw).chars().collect();
    if !matches!(chars.first(), Some('"' | '\'')) {
        return false;
    }
    let close = take_piece(&chars, 0, &mut Word::default());
    chars
        .get(close)
        .is_some_and(|c| !matches!(c, '(' | ')' | '<' | '>'))
}

// PROCESS: SHELL_COMMAND_CHECKED_FIRST.commit_dash_m
fn commit_dash_m_problem(cmd: &str) -> Option<String> {
    for seg in segments(&strip_heredocs(cmd))
        .iter()
        .filter(|s| is_git_commit(s))
    {
        let ms = dash_m_words(seg);
        if ms.len() > 1 {
            return Some(format!("{} separate -m messages", ms.len()));
        }
        for w in &ms {
            if w.value.contains('\n') {
                return Some("a newline inside a -m message".to_owned());
            }
            if w.value.contains('"') {
                return Some("a double quote inside a -m message".to_owned());
            }
            if w.chunks > 1 || runs_on(w) {
                let shown: String = w.raw.chars().take(60).collect();
                return Some(format!("a -m message assembled from several quoted pieces ({shown}) - the shell closes the first quote early, so git receives a message nobody wrote"));
            }
        }
    }
    None
}

// The word's value is exactly what its one quoted piece says.
fn literal(w: &Word) -> bool {
    if w.chunks != 1 || w.raw.chars().count() < 2 {
        return false;
    }
    let single = w.raw.starts_with('\'') && w.raw.ends_with('\'');
    let double =
        w.raw.starts_with('"') && w.raw.ends_with('"') && !w.raw.contains(['$', '`', '\\']);
    single || double
}

// (the flag as written, its message) of each `-m`, or None for a shape not rewritten.
fn message_pairs(seg: &[Word]) -> Option<Vec<(String, Word)>> {
    let reads_file = |(gives, _): &(message::Gives, String)| *gives == message::Gives::File;
    let (commit, _) = commit_at(seg)?;
    if message::given(&seg[commit + 1..]).iter().any(reads_file)
        || seg.iter().any(|w| w.value.starts_with("--message="))
    {
        return None;
    }
    let (mut pairs, mut take) = (Vec::new(), None::<String>);
    for w in seg {
        if let Some(flag) = take.take() {
            pairs.push((flag, w.clone()));
        } else if w.value == "-m" || w.value == "--message" || hit(&BUNDLED_M, &w.value) {
            take = Some(w.raw.clone());
        } else if hit(&GLUED_M, &w.value) && !w.value.starts_with("--") {
            return None;
        }
    }
    (!pairs.is_empty() && take.is_none() && pairs.iter().all(|(_, w)| literal(w))).then_some(pairs)
}

// PROCESS: SHELL_COMMAND_CHECKED_FIRST.message_moved
// The command with its `-m` messages moved into a quoted `-F -` heredoc, or None when that cannot be done exactly.
fn commit_dash_m_rewrite(cmd: &str) -> Option<String> {
    if cmd.contains("<<") {
        return None;
    }
    let all = segments(cmd);
    let commits: Vec<&Vec<Word>> = all.iter().filter(|s| is_git_commit(s)).collect();
    let [seg] = commits[..] else {
        return None;
    };
    let pairs = message_pairs(seg)?;
    let mut out = cmd.to_owned();
    let mut first = None;
    for (flag, w) in &pairs {
        let pattern = re(&format!(
            r"{}(?:[ \t]|\\\n)+{}",
            fancy_regex::escape(flag),
            fancy_regex::escape(&w.raw)
        ));
        let found: Vec<(usize, usize)> = pattern
            .find_iter(&out)
            .map_while(Result::ok)
            .map(|m| (m.start(), m.end()))
            .collect();
        let [(start, end)] = found[..] else {
            return None;
        };
        let keep = if flag.starts_with('-') && !flag.starts_with("--") && flag.len() > 2 {
            format!("{} ", &flag[..flag.len() - 1])
        } else {
            String::new()
        };
        if first.is_none() {
            out = format!("{}{keep}-F - <<'@@HEREDOC@@'{}", &out[..start], &out[end..]);
            first = Some(start);
        } else {
            let extra = if keep.is_empty() {
                String::new()
            } else {
                format!(" {}", keep.trim())
            };
            out = format!(
                "{}{extra}{}",
                out[..start].trim_end_matches([' ', '\t']),
                &out[end..]
            );
        }
    }
    let body = pairs
        .iter()
        .map(|(_, w)| w.value.as_str())
        .collect::<Vec<_>>()
        .join("\n\n");
    let mut delim = "EOF".to_owned();
    while body.split('\n').any(|l| l == delim) {
        delim.push('_');
    }
    let out = out.replacen("@@HEREDOC@@", &delim, 1);
    let tail = format!("\n{body}\n{delim}");
    let nl = first? + message::line_end(&out[first?..])?;
    let out = format!("{}{tail}{}", &out[..nl], &out[nl..]);
    (parse_error(&out).is_none()
        && commit_dash_m_problem(&out).is_none()
        && backtick_problem(&out).is_none())
    .then_some(out)
}

// PROCESS: SHELL_COMMAND_CHECKED_FIRST.coauthor_address
fn coauthor_problem(cmd: &str, base: &Path) -> Option<String> {
    for text in message::messages(cmd, base) {
        for m in CO_AUTHOR.captures_iter(&text).map_while(Result::ok) {
            let line = m.get(1).map_or("", |g| g.as_str());
            let inner = ADDRESS.captures(line).ok().flatten();
            let named = inner
                .as_ref()
                .and_then(|c| c.get(1))
                .map_or(line, |g| g.as_str());
            let address = named.trim().to_lowercase();
            if address != CO_AUTHOR_ADDRESS {
                return Some(format!("a co-author trailer addressed to '{address}'"));
            }
        }
    }
    None
}

// (rule, message) for the first rule `cmd` breaks, or None.
pub(crate) fn verdict(cmd: &str, base: &Path) -> Option<(&'static str, String)> {
    if let Some(err) = parse_error(cmd) {
        return Some(("parse", format!("the command does not parse:\n\n{err}\n\nFix what bash names; a message or a document goes in a quoted heredoc (`<<'EOF'`), where nothing in it is shell grammar.")));
    }
    if let Some(bad) = backtick_problem(cmd) {
        return Some(("executing-backtick", format!("{bad}.\n\nIn double quotes and in an unquoted `<<EOF` body backticks are COMMAND SUBSTITUTION. Write a code span in single quotes or in a quoted heredoc (`<<'EOF'`), a deliberate substitution as `$(...)`.")));
    }
    commit_rules(cmd, base)
        .or_else(|| conflict::cut_conflict(cmd).map(|bad| ("cut-conflict", bad)))
        .or_else(|| prompt::harness_prompt(cmd).map(|bad| ("heredoc-prompt", bad)))
        .or_else(|| rm_target::asked_target(cmd).map(|bad| ("rm-prompt", bad)))
        .or_else(|| sed_address::empty_address(cmd).map(|bad| ("sed-address", bad)))
        .or_else(|| whole(cmd, base))
}

// PROCESS: SHELL_COMMAND_CHECKED_FIRST.commit_dash_m
// PROCESS: SHELL_COMMAND_CHECKED_FIRST.coauthor_address
// (rule, message) for a commit's message the shell would mangle or a co-author's address that is not ours, asked of a command of plain
// words too: `git commit -m one -m two` and `git commit -F <file>` hold no other character.
fn commit_rules(cmd: &str, base: &Path) -> Option<(&'static str, String)> {
    if let Some(bad) = commit_dash_m_problem(cmd) {
        return Some(("commit-dash-m", format!("{bad} (SHELL_COMMAND_CHECKED_FIRST.commit_dash_m). Use the heredoc form:\n\n    git commit -F - <<'EOF'\n    <your message>\n    EOF")));
    }
    if let Some(bad) = coauthor_problem(cmd, base) {
        return Some(("coauthor-address", format!("{bad}.\n\nThe co-author address is <{CO_AUTHOR_ADDRESS}>. Other trailers (`Claude-Session:`) are fine.")));
    }
    None
}

// PROCESS: SHELL_COMMAND_CHECKED_FIRST.whole_disk
// PROCESS: SHELL_COMMAND_CHECKED_FIRST.whole_history
// (rule, message) for a search of the whole container or of the whole history, which a command of plain words can break.
fn whole(cmd: &str, base: &Path) -> Option<(&'static str, String)> {
    disk_walk::whole_disk(cmd, base)
        .map(|bad| ("whole-disk", bad))
        .or_else(|| history_search::whole_history(cmd, base).map(|bad| ("whole-history", bad)))
}

// PROCESS: SHELL_COMMAND_CHECKED_FIRST.parse
// PROCESS: SHELL_COMMAND_CHECKED_FIRST.executing_backtick
// PROCESS: SHELL_COMMAND_CHECKED_FIRST.commit_dash_m
// PROCESS: SHELL_COMMAND_CHECKED_FIRST.coauthor_address
fn refusal(message: &str) -> String {
    format!(
        "BLOCKED: {message}\n\nRefused correct work: <your command>  # SHELL_CHECK_OK: <reason: 2+ words, 8+ characters>"
    )
}

// PROCESS: SHELL_COMMAND_CHECKED_FIRST.parse
// A command of plain words alone: no quote, separator, bracket, redirect or newline, and no reserved word first. Only the commit's two
// rules (`commit_rules`), `whole-disk` and `whole-history` can fire on it and `bash -n` has nothing to find, so bash is not started,
// which would cost 3 ms on every plain Bash call.
fn plain_words(cmd: &str) -> bool {
    const RESERVED: [&str; 16] = [
        "if", "then", "elif", "else", "fi", "for", "while", "until", "do", "done", "case", "esac",
        "select", "function", "in", "time",
    ];
    cmd.chars()
        .all(|c| c.is_ascii_alphanumeric() || " /._-=:+,@%".contains(c))
        && !cmd
            .split_whitespace()
            .next()
            .is_some_and(|w| RESERVED.contains(&w))
}

// PROCESS: SHELL_COMMAND_CHECKED_FIRST.escape
pub(crate) fn judge(event: &Event, session: &Session, here: PathBuf) -> Vec<Answer> {
    let null = Value::Null;
    let input = event.input.get("tool_input").unwrap_or(&null);
    let cmd = field(input, "command");
    if cmd.is_empty() {
        return Vec::new();
    }
    let shown: String = cmd.chars().take(200).collect();
    let fire = |kind: &str, detail: &str, rule: &str| {
        log::fire("shell-check", kind, detail, rule, &event.input, session);
    };
    match escape_or_refuse(cmd, "SHELL_CHECK_OK") {
        Escape::Escaped(why) => {
            fire("escaped", &why, "shell-check-ok");
            return Vec::new();
        }
        Escape::Refused(text) => {
            fire("blocked", &shown, "SHELL_CHECK_OK-no-reason");
            return vec![Answer::Refuse(text)];
        }
        Escape::None => {}
    }
    let given = field(&event.input, "cwd");
    let base = if given.is_empty() {
        here
    } else {
        PathBuf::from(given)
    };
    let found = if plain_words(cmd) {
        commit_rules(cmd, &base).or_else(|| whole(cmd, &base))
    } else {
        verdict(cmd, &base)
    };
    let Some((rule, message)) = found else {
        return Vec::new();
    };
    // Rewritten only when that can be done exactly and the result passes every rule.
    if rule == "commit-dash-m" {
        if let Some(rewritten) = commit_dash_m_rewrite(cmd).filter(|r| verdict(r, &base).is_none())
        {
            fire("rewrote", &shown, "commit-dash-m-heredoc");
            let mut updated = input.clone();
            updated["command"] = Value::String(rewritten);
            return vec![
                Answer::Rewrite(updated),
                Answer::Notice("shell-check: the commit message was moved from -m into a quoted -F - heredoc (same message, same commit).".to_owned()),
            ];
        }
    }
    fire("blocked", &shown, rule);
    // These messages are whole as they stand: each names its own fix or escape, so the wrapper of the other rules would only add words. For
    // a heredoc-prompt or an rm-prompt the escape would be wrong too: past it the command stops on the prompt.
    if matches!(
        rule,
        "cut-conflict"
            | "heredoc-prompt"
            | "rm-prompt"
            | "sed-address"
            | "whole-disk"
            | "whole-history"
    ) {
        return vec![Answer::Refuse(message)];
    }
    vec![Answer::Refuse(refusal(&message))]
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    judge(event, session, std::env::current_dir().unwrap_or_default())
}

#[cfg(test)]
mod tests;
