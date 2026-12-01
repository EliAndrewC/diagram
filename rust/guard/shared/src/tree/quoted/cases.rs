//! A substitution's `case ... esac` as bash reads it (467 T37): a pattern's `)` - `$(case $x in a) echo;; esac)` - and its optional
//! opening `(` are no parenthesis of the substitution, so the scans that find where a `$(...)` closes (`Nest::sub`,
//! `substitution_end`) ask this reader of each unquoted character first. Found by 467 T12: the `)` after `a` closed the
//! substitution, the rest of the command then read across it.
//! GUARD_EDIT_OK: the shell walk reads a case pattern's paren inside a substitution as bash does, a guard misreading correct work fixed (467 T37)

/// Where a `case` the reader is inside stands: its subject word, the `in`, a pattern list, or a pattern's commands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Subject,
    In,
    Pattern,
    Body,
}

/// Words after which the next word is still a command's first: a `case` there opens one (bash's reserved words).
const LEADS: [&str; 10] = [
    "then", "do", "else", "elif", "if", "while", "until", "!", "{", "time",
];

/// The reader: the cases open, the word being read, whether it is a command's first, whether the last character was a `;`, whether
/// a pattern list's first word is yet to come (an `esac` there closes the case), and the extglob parentheses open in a pattern.
pub(super) struct Cases {
    open: Vec<Part>,
    word: String,
    filled: bool,
    command: bool,
    semi: bool,
    fresh: bool,
    glob: usize,
}

impl Cases {
    /// A reader at a substitution's start, where the first word is a command's.
    pub(super) fn new() -> Self {
        Self {
            open: Vec::new(),
            word: String::new(),
            filled: false,
            command: true,
            semi: false,
            fresh: false,
            glob: 0,
        }
    }

    /// A quoted string, an escape or a nested substitution read by the scan as part of the current word: no reserved word.
    pub(super) fn quoted(&mut self) {
        self.semi = false;
        self.filled = true;
        self.word.push('"');
    }

    /// Whether the unquoted character `c` is a case pattern's parenthesis - the scan neither counts nor closes at it.
    pub(super) fn paren(&mut self, c: char) -> bool {
        let was_semi = std::mem::replace(&mut self.semi, c == ';');
        if self.top() == Some(Part::Pattern) {
            if c == '(' {
                // a pattern's optional opening `(`, or an extglob's `@(` inside a pattern word
                if self.filled {
                    self.glob += 1;
                } else {
                    self.fresh = false;
                }
                return true;
            }
            if c == ')' && self.glob > 0 {
                self.glob -= 1;
                return true;
            }
        }
        if !matches!(
            c,
            ' ' | '\t' | '\n' | ';' | '&' | '|' | '(' | ')' | '<' | '>'
        ) {
            self.filled = true;
            self.word.push(c);
            return false;
        }
        self.end_word();
        match (self.top(), c) {
            (Some(Part::Pattern), ')') => {
                self.set(Part::Body);
                self.command = true;
                true
            }
            (Some(Part::Body), ';' | '&') if was_semi => {
                // `;;`, `;&` or `;;&` ends a pattern's commands: a pattern list follows
                self.enter_patterns();
                false
            }
            (_, ';' | '&' | '|' | '(' | ')' | '\n') => {
                self.command = true;
                false
            }
            _ => false,
        }
    }

    fn top(&self) -> Option<Part> {
        self.open.last().copied()
    }

    fn set(&mut self, part: Part) {
        if let Some(top) = self.open.last_mut() {
            *top = part;
        }
    }

    fn enter_patterns(&mut self) {
        self.set(Part::Pattern);
        self.fresh = true;
        self.glob = 0;
    }

    /// The current word read whole, at a blank or an operator: a `case` opens, an `in` starts its patterns, an `esac` closes it.
    fn end_word(&mut self) {
        if !std::mem::take(&mut self.filled) {
            return;
        }
        let word = std::mem::take(&mut self.word);
        match self.top() {
            Some(Part::Subject) => self.set(Part::In),
            Some(Part::In) if word == "in" => self.enter_patterns(),
            Some(Part::Pattern) => {
                if std::mem::take(&mut self.fresh) && word == "esac" {
                    self.open.pop();
                    self.command = false;
                }
            }
            Some(Part::Body) | None if self.command => {
                if word == "case" {
                    self.open.push(Part::Subject);
                    self.command = false;
                } else if word == "esac" && self.top() == Some(Part::Body) {
                    self.open.pop();
                    self.command = false;
                } else {
                    // a reserved word, or an assignment before a command, leaves the next word the command's
                    self.command = LEADS.contains(&word.as_str()) || word.contains('=');
                }
            }
            _ => {}
        }
    }
}
