// A manifest's keys, each under its full path, whichever way TOML lets it be written: `[a.b]` then `c = 1`, `a.b.c = 1` and
// `a = { b = { c = 1 } }` all give `a`, `b`, `c`. It reads what cargo accepts and judges nothing: a text cargo refuses gives some
// keys or none, and always ends.

use std::iter::Peekable;
use std::str::Chars;

// One key or `[header]`: its path, its value where that is a string (else empty), and its 1-based line.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Key {
    pub(super) path: Vec<String>,
    pub(super) value: String,
    pub(super) line: usize,
}

struct Reader<'a> {
    rest: Peekable<Chars<'a>>,
    line: usize,
    out: Vec<Key>,
}

// Every key of `text`, in order, a header's own among them.
pub(super) fn keys(text: &str) -> Vec<Key> {
    let mut reader = Reader {
        rest: text.chars().peekable(),
        line: 1,
        out: Vec::new(),
    };
    let mut table = Vec::new();
    while let Some(c) = reader.next_token() {
        if c == '[' {
            table = reader.header();
        } else {
            reader.pair(&table);
        }
    }
    reader.out
}

impl Reader<'_> {
    fn take(&mut self) -> Option<char> {
        let c = self.rest.next();
        self.line += usize::from(c == Some('\n'));
        c
    }

    fn take_if(&mut self, wanted: char) -> bool {
        self.rest.peek() == Some(&wanted) && self.take().is_some()
    }

    // The next character that is no space, line end, comma or comment, left untaken.
    fn next_token(&mut self) -> Option<char> {
        while let Some(&c) = self.rest.peek() {
            if c == '#' {
                while self.rest.peek().is_some_and(|c| *c != '\n') {
                    self.take();
                }
            } else if c.is_whitespace() || c == ',' {
                self.take();
            } else {
                return Some(c);
            }
        }
        None
    }

    // A `[header]` or `[[header]]`: its path, given as a key of its own.
    fn header(&mut self) -> Vec<String> {
        while self.take_if('[') {}
        let line = self.line;
        let path = self.dotted();
        while self.take_if(']') {}
        self.out.push(Key {
            path: path.clone(),
            value: String::new(),
            line,
        });
        path
    }

    // `key = value` under `table`; a value's own keys follow it.
    fn pair(&mut self, table: &[String]) {
        let line = self.line;
        let mut path = table.to_vec();
        path.extend(self.dotted());
        // a character no key holds is passed over, so that a text that is no TOML ends too
        self.take();
        let at = self.out.len();
        self.out.push(Key {
            path: path.clone(),
            value: String::new(),
            line,
        });
        self.out[at].value = self.value(&path);
    }

    // A key's parts, up to the `=`, bracket or line end after it, a dot inside quotes kept (`target.'cfg(x = "a.b")'`).
    fn dotted(&mut self) -> Vec<String> {
        let (mut parts, mut part) = (Vec::new(), String::new());
        while let Some(&c) = self.rest.peek() {
            match c {
                '=' | ']' | '}' | '\n' => break,
                '"' | '\'' => part.push_str(&self.string(c)),
                '.' => {
                    self.take();
                    parts.push(std::mem::take(&mut part));
                }
                _ => {
                    self.take();
                    if !c.is_whitespace() {
                        part.push(c);
                    }
                }
            }
        }
        parts.push(part);
        parts
    }

    // The value at hand: a string's text, else nothing, an inline table's or an array's keys given under `path`.
    fn value(&mut self, path: &[String]) -> String {
        while self.rest.peek().is_some_and(|c| matches!(c, ' ' | '\t')) {
            self.take();
        }
        match self.rest.peek() {
            Some(&c @ ('"' | '\'')) => return self.string(c),
            Some('{') => {
                self.take();
                while self.next_token().is_some_and(|c| c != '}') {
                    self.pair(path);
                }
                self.take();
            }
            Some('[') => {
                self.take();
                while self.next_token().is_some_and(|c| c != ']') {
                    self.value(path);
                }
                self.take();
            }
            _ => self.bare(),
        }
        String::new()
    }

    // A number, a date or a boolean, passed over. One character always goes, so that a text that is no TOML ends too.
    fn bare(&mut self) {
        self.take();
        while self
            .rest
            .peek()
            .is_some_and(|c| !matches!(c, ',' | ']' | '}' | '#' | '\n'))
        {
            self.take();
        }
    }

    // The string that `quote` opens: one quote or three, and in a `"` string a backslash keeps the character after it.
    fn string(&mut self, quote: char) -> String {
        let mut opened = 0;
        while opened < 3 && self.take_if(quote) {
            opened += 1;
        }
        let mut text = String::new();
        // two quotes are an empty string
        if opened == 2 {
            return text;
        }
        let end = quote.to_string().repeat(opened);
        while let Some(c) = self.take() {
            text.push(c);
            if c == '\\' && quote == '"' {
                text.extend(self.take());
            } else if text.ends_with(&end) {
                text.truncate(text.len() - end.len());
                break;
            }
        }
        text
    }
}
