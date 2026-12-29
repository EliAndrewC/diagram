// The stand's shell: it reads the scripts the dispatch tests write (a stub agent, a brief, a stand-in for `sh`) and does what `sh` would,
// in the test's own process. It knows only what those scripts hold: quotes, `$NAME`, `${NAME-word}`, `$(...)`, `$@` and `$*`, the `;`, `&&`,
// `||` and `&` between commands, `>`, `>>` and `2>`, `case`, and the commands of [`Sh::command`]. An unquoted value is never split into
// words. Anything else stops the test with its words, so a script is never read as something it is not.

use std::collections::BTreeMap;
use std::io;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::Command;

// One script's reader: what it was given, and what it has printed and become.
#[derive(Default)]
pub struct Sh {
    pub env: BTreeMap<String, String>,
    pub cwd: PathBuf,
    // what stands on its standard input
    pub input: String,
    pub out: String,
    pub err: String,
    pub status: i32,
    // whether it runs as an agent, which may sleep; a shell that is asked and answers may not
    pub agent: bool,
    // the words of the process it stands as, once it sleeps or waits
    pub blocked: Option<Vec<String>>,
    // the words of each process it left running under it
    pub children: Vec<Vec<String>>,
    // whether it ignores a TERM (`trap '' TERM`)
    pub deaf: bool,
    // `$0`, `$1` ...
    pub args: Vec<String>,
    pub own: Vec<String>,
}

// A piece of a script: a word with its quotes, or an operator.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Word(String),
    Op(&'static str),
}

const OPS: [&str; 13] = [
    ">&2", ";;", "&&", "||", ">>", "2>", ";", "&", "|", ">", "(", ")", "\n",
];

fn unknown(what: &str) -> ! {
    panic!("the stand's shell does not know {what}")
}

// The end of the `$(...)` or `${...}` that opens before `at` in `text`, past its closing `close`.
fn closed(text: &str, at: usize, (open, close): (char, char)) -> usize {
    let mut depth = 1;
    for (i, c) in text[at..].char_indices() {
        depth += i32::from(c == open) - i32::from(c == close);
        if depth == 0 {
            return at + i + 1;
        }
    }
    unknown(&format!("an open {open} in {text}"))
}

// The end of the quoted, escaped or plain piece of a word that starts at `at` in `text`.
fn piece(text: &str, at: usize) -> usize {
    let rest = &text[at..];
    let first = rest.chars().next().unwrap_or_default();
    match first {
        '\'' => at + 2 + rest[1..].find('\'').unwrap_or_else(|| unknown(text)),
        '"' => {
            let mut i = at + 1;
            while !text[i..].starts_with('"') {
                i = quoted(text, i);
            }
            i + 1
        }
        '\\' => at + 1 + rest[1..].chars().next().map_or(0, char::len_utf8),
        '$' if rest.starts_with("$(") => closed(text, at + 2, ('(', ')')),
        '$' if rest.starts_with("${") => closed(text, at + 2, ('{', '}')),
        '$' => name_at(text, at + 1),
        c => at + c.len_utf8(),
    }
}

// [`piece`] inside double quotes, where a single quote is a character.
fn quoted(text: &str, at: usize) -> usize {
    if text[at..].starts_with('\'') {
        return at + 1;
    }
    piece(text, at)
}

// The tokens of `text`.
fn tokens(text: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < text.len() {
        let rest = &text[i..];
        if rest.starts_with([' ', '\t']) {
            i += 1;
        } else if rest.starts_with('#') {
            i += rest.find('\n').unwrap_or(rest.len());
        } else if let Some(op) = OPS.iter().find(|o| rest.starts_with(**o)) {
            out.push(Token::Op(op));
            i += op.len();
        } else {
            let from = i;
            while i < text.len()
                && !text[i..].starts_with([' ', '\t', '\n', ';', '&', '|', '>', '(', ')'])
            {
                i = piece(text, i);
            }
            out.push(Token::Word(text[from..i].to_owned()));
        }
    }
    out
}

// Whether `text` is matched by the pattern `pattern`, its quotes read and an unquoted `*` standing for any run of characters.
fn matches(pattern: &[Option<char>], text: &[char]) -> bool {
    match pattern.split_first() {
        None => text.is_empty(),
        Some((None, more)) => (0..=text.len()).any(|i| matches(more, &text[i..])),
        Some((Some(c), more)) => text.first() == Some(c) && matches(more, &text[1..]),
    }
}

// What `printf` prints for one escape `c`, and `None` for one these scripts do not use.
fn escaped(c: char) -> char {
    match c {
        'n' => '\n',
        't' => '\t',
        '\\' => '\\',
        other => unknown(&format!("printf's \\{other}")),
    }
}

// `printf`'s output for `format` and `args`: the format again until every argument is used.
fn printed(format: &str, args: &[String]) -> String {
    let mut out = String::new();
    let mut args = args.iter();
    loop {
        let mut chars = format.chars();
        while let Some(c) = chars.next() {
            match c {
                '\\' => out.push(escaped(chars.next().unwrap_or('\\'))),
                '%' if chars.next() == Some('s') => {
                    out.push_str(args.next().map_or("", String::as_str));
                }
                '%' => unknown(&format!("printf's format {format}")),
                c => out.push(c),
            }
        }
        if args.len() == 0 || !format.contains("%s") {
            return out;
        }
    }
}

impl Sh {
    // A reader for `command`, whose program is `sh`, `bash` or a script: its environment, directory and arguments.
    //
    // # Errors
    //
    // The program or the directory is not there.
    pub fn of(command: &Command) -> io::Result<Self> {
        let mut env: BTreeMap<String, String> = std::env::vars().collect();
        for (k, v) in command.get_envs() {
            let k = k.to_string_lossy().into_owned();
            match v {
                Some(v) => env.insert(k, v.to_string_lossy().into_owned()),
                None => env.remove(&k),
            };
        }
        let cwd = command.get_current_dir().map(PathBuf::from);
        let cwd = cwd.unwrap_or_else(|| std::env::current_dir().unwrap());
        std::fs::metadata(&cwd)?;
        let program = command.get_program().to_string_lossy().into_owned();
        if program.starts_with('/') {
            std::fs::metadata(&program)?;
        }
        let own = std::iter::once(program)
            .chain(command.get_args().map(|a| a.to_string_lossy().into_owned()))
            .collect();
        Ok(Self {
            env,
            cwd,
            own,
            ..Self::default()
        })
    }

    // Runs the program this reader was made for ([`Sh::of`]).
    pub fn run_program(&mut self) {
        let own = self.own.clone();
        // a program of the system's, by its bare name or under `/bin`, is a command of this shell's
        let name = own[0].strip_prefix("/bin/").unwrap_or(&own[0]);
        if name.contains('/') || ["sh", "bash"].contains(&name) {
            return self.shell(&own);
        }
        let words: Vec<String> = std::iter::once(name.to_owned())
            .chain(own[1..].iter().cloned())
            .collect();
        if name == "sleep" && self.agent {
            self.blocked = Some(own);
            return;
        }
        let _ = self.command(&words);
    }

    // Runs the words `argv` as a shell's or a script's: `sh -c <text> <arguments>`, `sh <file> ..` or `<file> ..`.
    fn shell(&mut self, argv: &[String]) {
        let (shell, args) = argv.split_first().unwrap();
        let named = ["sh", "bash"].contains(&shell.as_str());
        let text = match args {
            [c, text, more @ ..] if named && c == "-c" => {
                self.args = match more {
                    [] => vec![shell.clone()],
                    more => more.to_vec(),
                };
                text.clone()
            }
            _ => {
                self.args = if named { args } else { argv }.to_vec();
                std::fs::read_to_string(self.cwd.join(&self.args[0])).unwrap_or_else(|_| {
                    self.status = 127;
                    "exit 127".to_owned()
                })
            }
        };
        let _ = self.list(&tokens(&text));
    }

    // Runs the commands of `all`; whether the script goes on past them.
    fn list(&mut self, all: &[Token]) -> bool {
        let mut i = 0;
        // the operator before the command, which with the last status says whether it runs
        let mut before = ";";
        while i < all.len() {
            let from = i;
            let mut depth = 0;
            while i < all.len() {
                match &all[i] {
                    Token::Word(w) if w == "case" => depth += 1,
                    Token::Word(w) if w == "esac" => depth -= 1,
                    Token::Op("\n" | ";" | ";;" | "&&" | "||" | "&") if depth == 0 => break,
                    _ => {}
                }
                i += 1;
            }
            let one = &all[from..i];
            let after = match all.get(i) {
                Some(Token::Op(op)) => op,
                _ => ";",
            };
            i += 1;
            let runs = match before {
                "&&" => self.status == 0,
                "||" => self.status != 0,
                _ => true,
            };
            // a command passed over leaves the status, which the next operator reads
            if !one.is_empty() {
                before = after;
                if runs && !self.one(one, after == "&") {
                    return false;
                }
            }
        }
        true
    }

    // Runs the one command `all`, left running where `behind`; whether the script goes on.
    fn one(&mut self, all: &[Token], behind: bool) -> bool {
        if all[0] == Token::Word("case".to_owned()) {
            return self.case(&all[1..all.len() - 1]);
        }
        let mut words = Vec::new();
        let mut to: Option<(bool, bool, String)> = None;
        let mut i = 0;
        while i < all.len() {
            match (&all[i], all.get(i + 1)) {
                (Token::Word(w), _) => words.extend(self.expanded(w)),
                (Token::Op(">&2"), _) => to = Some((false, false, "&2".to_owned())),
                (Token::Op(op @ (">" | ">>" | "2>")), Some(Token::Word(w))) => {
                    to = Some((*op == ">>", *op == "2>", self.expanded(w).concat()));
                    i += 1;
                }
                (other, _) => unknown(&format!("{other:?} in {all:?}")),
            }
            i += 1;
        }
        if behind {
            self.children.push(words);
            return true;
        }
        let (out, err) = (self.out.len(), self.err.len());
        let goes_on = self.command(&words);
        if let Some((append, errors, path)) = to {
            let said = if errors {
                self.err.split_off(err)
            } else {
                self.out.split_off(out)
            };
            match path.as_str() {
                "&2" => self.err.push_str(&said),
                "/dev/null" => {}
                file => {
                    let mut o = std::fs::OpenOptions::new();
                    o.create(true).append(append).write(true).truncate(!append);
                    let mut f = o.open(self.cwd.join(file)).unwrap();
                    f.write_all(said.as_bytes()).unwrap();
                }
            }
        }
        goes_on
    }

    // Runs `case <word> in <pattern>) <commands> ;; ...`, given what stands between `case` and `esac`.
    fn case(&mut self, all: &[Token]) -> bool {
        let Token::Word(word) = &all[0] else {
            unknown(&format!("{all:?}"))
        };
        let text: Vec<char> = self.expanded(word).concat().chars().collect();
        for arm in all[2..].split(|t| *t == Token::Op(";;")) {
            let Some(at) = arm.iter().position(|t| *t == Token::Op(")")) else {
                continue;
            };
            let found = arm[..at].iter().any(|t| match t {
                Token::Word(p) => matches(&self.pattern(p), &text),
                Token::Op(_) => false,
            });
            if found {
                self.status = 0;
                return self.list(&arm[at + 1..]);
            }
        }
        self.status = 0;
        true
    }

    // The word `raw` as a pattern: `None` for an unquoted `*`.
    fn pattern(&mut self, raw: &str) -> Vec<Option<char>> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < raw.len() {
            let end = piece(raw, i);
            if &raw[i..end] == "*" {
                out.push(None);
            } else {
                out.extend(self.expanded(&raw[i..end]).concat().chars().map(Some));
            }
            i = end;
        }
        out
    }

    // The words that the word `raw` stands for: one, except `"$@"`'s.
    fn expanded(&mut self, raw: &str) -> Vec<String> {
        if raw == "\"$@\"" {
            return self.args[1..].to_vec();
        }
        let mut out = String::new();
        let mut i = 0;
        while i < raw.len() {
            let end = piece(raw, i);
            let part = &raw[i..end];
            if let Some(rest) = part.strip_prefix('"') {
                let text = &rest[..rest.len() - 1];
                let mut j = 0;
                while j < text.len() {
                    let to = quoted(text, j);
                    let within = &text[j..to];
                    // a backslash in double quotes keeps itself before any other character
                    match within.strip_prefix('\\') {
                        Some(c) if "$`\"\\".contains(c) => out.push_str(c),
                        Some(_) => out.push_str(within),
                        None => out.push_str(&self.value(within)),
                    }
                    j = to;
                }
            } else if let Some(rest) = part.strip_prefix('\'') {
                out.push_str(&rest[..rest.len() - 1]);
            } else if let Some(c) = part.strip_prefix('\\') {
                out.push_str(c);
            } else {
                out.push_str(&self.value(part));
            }
            i = end;
        }
        vec![out]
    }

    // What the piece `part` of a word stands for: a `$(...)`'s output, a `${NAME-word}`'s or `$NAME`'s value, else itself.
    fn value(&mut self, part: &str) -> String {
        if let Some(text) = part.strip_prefix("$(") {
            let from = self.out.len();
            let _ = self.list(&tokens(&text[..text.len() - 1]));
            return self.out.split_off(from).trim_end_matches('\n').to_owned();
        }
        let Some(name) = part.strip_prefix('$') else {
            return part.to_owned();
        };
        let name = name.trim_start_matches('{').trim_end_matches('}');
        let (name, other) = name.split_once('-').unwrap_or((name, ""));
        match name {
            "*" => self.args[1..].join(" "),
            "PWD" => self.cwd.display().to_string(),
            n => match n.parse::<usize>() {
                Ok(at) => self.args.get(at).cloned().unwrap_or_default(),
                Err(_) => self.env.get(n).cloned().unwrap_or_else(|| other.to_owned()),
            },
        }
    }

    // Runs the command `words`; whether the script goes on past it.
    fn command(&mut self, words: &[String]) -> bool {
        let (name, args) = words.split_first().unwrap_or_else(|| unknown("no words"));
        let at = |sh: &Self, i: usize| sh.cwd.join(&args[i]);
        self.status = 0;
        match name.as_str() {
            "echo" => {
                self.out.push_str(&args.join(" "));
                self.out.push('\n');
            }
            "printf" => self.out.push_str(&printed(&args[0], &args[1..])),
            "cat" if args.is_empty() => {
                let input = std::mem::take(&mut self.input);
                self.out.push_str(&input);
            }
            "cat" => match std::fs::read_to_string(at(self, 0)) {
                Ok(text) => self.out.push_str(&text),
                Err(_) => self.status = 1,
            },
            "wc" => {
                let bytes = std::mem::take(&mut self.input).len();
                self.out.push_str(&format!("{bytes}\n"));
            }
            "true" | ":" => {}
            "false" => self.status = 1,
            "touch" => std::fs::write(at(self, 0), "").unwrap(),
            "cp" => {
                std::fs::copy(at(self, 0), at(self, 1)).unwrap();
            }
            "[" => self.status = i32::from(!tested(&args[..args.len() - 1])),
            "trap" => self.deaf = args[0].is_empty(),
            "exit" => {
                self.status = args.first().map_or(0, |c| c.parse().unwrap());
                return false;
            }
            "sleep" | "wait" if self.agent => {
                if name == "sleep" {
                    self.children.push(words.to_vec());
                }
                self.blocked = Some(self.own.clone());
                return false;
            }
            "exec" if args[0] == "sleep" && self.agent => {
                self.blocked = Some(args.to_vec());
                return false;
            }
            "exec" => {
                let _ = self.command(args);
                return false;
            }
            "sh" => {
                let outer = std::mem::take(&mut self.args);
                self.shell(words);
                self.args = outer;
            }
            "env" => {
                let mut rest = args;
                while let [u, name, more @ ..] = rest {
                    if u != "-u" {
                        break;
                    }
                    self.env.remove(name);
                    rest = more;
                }
                let outer = std::mem::take(&mut self.args);
                self.shell(rest);
                self.args = outer;
            }
            // the scratch directories hold no makefile, so make refuses any target
            "make" if !self.cwd.join("Makefile").exists() => {
                let said = format!("make: *** No rule to make target '{}'.  Stop.\n", args[0]);
                self.err.push_str(&said);
                self.status = 2;
            }
            // a real program: a lock is asked of the repository's answers, or of the system where a test holds a real one
            "flock" => {
                let mut c = Command::new(name);
                c.args(args).current_dir(&self.cwd);
                let o = karo_gate_core::spawn::output(&mut c).unwrap();
                self.status = o.status.code().unwrap_or(1);
            }
            _ => unknown(&words.join(" ")),
        }
        true
    }
}

// The end of the variable's name that starts at `at` in `raw`.
fn name_at(raw: &str, at: usize) -> usize {
    let rest = &raw[at..];
    if rest.starts_with(|c: char| c.is_ascii_digit() || "*@".contains(c)) {
        return at + 1;
    }
    let long = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'));
    at + long.unwrap_or(rest.len())
}

// What `[ <args> ]` answers.
fn tested(args: &[String]) -> bool {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        ["-z", a] => a.is_empty(),
        ["-n", a] => !a.is_empty(),
        [a, "=", b] => a == b,
        [a, "!=", b] => a != b,
        _ => unknown(&format!("[ {} ]", words.join(" "))),
    }
}
