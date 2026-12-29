// A command as the steps a shell takes through it: each simple command as it was written, its quotes kept, with where a subshell
// opens and closes, so a reader that follows `cd` leaves a subshell's own behind, and with the text its stdin holds where the
// command itself writes it - a heredoc, a `<<<`, an `echo` or a `printf` piped in - so a reader can follow a script a shell is fed.

use karo_text::shape::shlex;
use karo_text::spelled;

use super::quoted::{held, nested_spans, shown};
use super::split::{segments, Piece};
use super::{carry_heredocs, joined, HEREDOC_WORD};

// One step of a command; they come in the order bash reads them.
#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    // A subshell, or a `$(...)` inside a word, opens.
    Open,
    Close,
    // A simple command, and the text on its stdin: its own heredoc or `<<<`, or what the command or group piped into it prints.
    Run { text: String, fed: Option<String> },
}

// The steps of `cmd`. A quoted string and a heredoc's body are no commands; a comment is dropped before its apostrophe can open a
// string that swallows the lines after it.
#[must_use]
pub fn steps(cmd: &str) -> Vec<Step> {
    let mut bodies = Vec::new();
    let carried = uncommented(&carry_heredocs(cmd, &mut bodies));
    let (mut text, mut from) = (String::with_capacity(carried.len()), 0);
    for (open, close) in nested_spans(&carried) {
        text.push_str(&unescaped(&carried[from..open]));
        let quote = if carried[open..].starts_with('"') {
            '"'
        } else {
            '\''
        };
        text.push_str(&held(quote, &carried[open + 1..close], &mut Vec::new()));
        from = close + 1;
    }
    text.push_str(&unescaped(&carried[from..]));
    let mut pipe = Pipe::default();
    let mut out = Vec::new();
    for piece in segments(&joined(&text), &mut Vec::new()) {
        match piece {
            Piece::Seg(seg, piped) => {
                let text = shown(&seg);
                let own = HEREDOC_WORD
                    .captures(&seg)
                    .and_then(|c| c[1].parse::<usize>().ok())
                    .and_then(|n| bodies.get(n))
                    .map(|(_, body)| body.clone())
                    .or_else(|| here_string(&text));
                let fed = own.or_else(|| pipe.carried(piped));
                pipe.last = printed(&text).or_else(|| fed.clone());
                pipe.reader = text.strip_suffix('<').map(|t| t.trim_end().to_owned());
                out.push(Step::Run { text, fed });
            }
            Piece::Sep(_) => pipe.settle(),
            opens @ (Piece::Push | Piece::SubPush | Piece::Group(true)) => {
                pipe.open(opens == Piece::SubPush);
                if opens != Piece::Group(true) {
                    out.push(Step::Open);
                }
            }
            closes => {
                let given = pipe.close();
                if closes != Piece::Group(false) {
                    out.push(Step::Close);
                }
                // `bash <(echo ...)` runs what the subshell prints
                out.extend(given.map(|(text, fed)| Step::Run {
                    text,
                    fed: Some(fed),
                }));
            }
        }
    }
    out
}

// Unquoted text with each shell character that a backslash makes a plain one (`\;`, `\(`, the words of a `find`) put down as a quoted
// one, which parts no command and opens no subshell.
fn unescaped(text: &str) -> String {
    let (mut out, mut chars) = (String::with_capacity(text.len()), text.chars());
    while let Some(c) = chars.next() {
        let next = if c == '\\' { chars.next() } else { None };
        match next {
            Some(n) if ";()|&".contains(n) => {
                out.push_str(&held('\'', &n.to_string(), &mut Vec::new()));
            }
            _ => {
                out.push(c);
                out.extend(next);
            }
        }
    }
    out
}

// What a pipe can carry to the next command, as the command's own text holds it.
#[derive(Default)]
struct Pipe {
    // What the last command prints, or passes on from its own input.
    last: Option<String>,
    // What the commands before it in the same group printed.
    all: String,
    // The last command where it ends at a `<`, its `(` next.
    reader: Option<String>,
    // The groups open around it, and whether each is a `$(...)`, whose output is a word and goes down no pipe.
    around: Vec<(Pipe, bool)>,
}

impl Pipe {
    // The last command's output goes to its group's and to no command after it.
    fn settle(&mut self) {
        if let Some(text) = self.last.take() {
            self.all.push_str(&text);
            self.all.push('\n');
        }
    }

    fn carried(&mut self, piped: bool) -> Option<String> {
        if !piped {
            self.settle();
        }
        self.last.take()
    }

    fn open(&mut self, word: bool) {
        let around = std::mem::take(&mut self.around);
        let outer = std::mem::take(self);
        self.around = around;
        self.around.push((outer, word));
    }

    // The group's output taken as its last command's; the command that reads it through `<( ... )`, with it, where one does.
    fn close(&mut self) -> Option<(String, String)> {
        self.settle();
        let text = std::mem::take(&mut self.all);
        let (outer, word) = self.around.pop()?;
        let around = std::mem::take(&mut self.around);
        *self = outer;
        self.around = around;
        if word {
            return None;
        }
        self.last = Some(text.clone()).filter(|t| !t.is_empty());
        self.reader.take().zip(Some(text))
    }
}

// The text a `<<<` gives a command.
fn here_string(text: &str) -> Option<String> {
    let words = shlex(text).filter(|_| text.contains("<<<"))?;
    let at = words.iter().position(|w| w.starts_with("<<<"))?;
    let glued = words[at].trim_start_matches('<');
    if glued.is_empty() {
        words.get(at + 1).cloned()
    } else {
        Some(glued.to_owned())
    }
}

// What an `echo` or a `printf` prints, a `printf`'s arguments put into its format; None for any other command.
#[must_use]
pub fn printed(text: &str) -> Option<String> {
    let words = shlex(text)?;
    let at = spelled::command_at(&words);
    let args = words.get(at + 1..)?;
    match spelled::name_of(&words[at]) {
        "echo" => {
            let flag = |w: &&String| ["-e", "-n", "-E", "-ne", "-en"].contains(&w.as_str());
            let flags = args.iter().take_while(flag).count();
            let line = args[flags..].join(" ");
            let escapes = args[..flags].iter().any(|f| f.contains('e'));
            Some(if escapes {
                line.replace("\\n", "\n")
            } else {
                line
            })
        }
        "printf" => {
            let (format, mut args) = (args.first()?.replace("\\n", "\n"), args[1..].iter());
            let mut out = String::new();
            loop {
                let mut parts = format.split("%s");
                out.push_str(parts.next().unwrap_or_default());
                for part in parts {
                    out.push_str(args.next().map_or("", String::as_str));
                    out.push_str(part);
                }
                if args.len() == 0 || !format.contains("%s") {
                    return Some(out);
                }
            }
        }
        _ => None,
    }
}

// The text with its comments left out, each to its line's end: a `#` that opens a word outside every quoted string.
#[must_use]
pub fn uncommented(text: &str) -> String {
    let (mut out, mut rest) = (String::with_capacity(text.len()), text);
    while let Some(at) = comment(rest) {
        out.push_str(&rest[..at]);
        rest = rest[at..].find('\n').map_or("", |end| &rest[at + end..]);
    }
    out + rest
}

fn comment(text: &str) -> Option<usize> {
    let opens = |at: usize| {
        text[..at]
            .chars()
            .next_back()
            .is_none_or(|c| c.is_whitespace() || ";|&(".contains(c))
    };
    let mut hashes = text
        .match_indices('#')
        .map(|(at, _)| at)
        .filter(|at| opens(*at))
        .peekable();
    hashes.peek()?;
    let spans = nested_spans(text);
    hashes.find(|at| !spans.iter().any(|(open, close)| open < at && at < close))
}
