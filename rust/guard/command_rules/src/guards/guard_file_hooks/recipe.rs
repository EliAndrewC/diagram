// PROCESS: RECIPE_COMMENT_NEVER_RUNS.comment_runs_nothing
// PROCESS: RECIPE_COMMENT_NEVER_RUNS.safe_forms_pass
// Where the `:` of each recipe comment stands in a command the shell is handed: every place the shell looks for a command,
// told from a quoted `: "` by the shell's own quoting. A Makefile's text is read as written, so `$$` is the shell's `$`, and
// `$(` or `${` is make's own reference, whose text is passed over.

// Commands, up to the byte that ends them (`)`, a backtick, or none for the whole command); how many `case` are open,
// whose patterns end at a `)` of their own; whether what ends is a word of the command around it; and whether the word
// being read is an assignment (`A="b"`), after which the command's name is still to come.
#[derive(Clone, Copy)]
struct Commands {
    end: Option<u8>,
    cases: usize,
    word: bool,
    assigns: bool,
}

// What the walk stands inside.
enum Inside {
    Commands(Commands),
    Double,
    // `$${ }`; whether it stands in double quotes, where a single quote is a plain character.
    Braces { quoted: bool },
}

// The words a command follows.
const BEFORE_A_COMMAND: [&str; 10] = [
    "if", "then", "elif", "else", "while", "until", "do", "!", "{", "time",
];

struct Walk<'a> {
    text: &'a str,
    at: usize,
    // Whether the next word is a command's name.
    opens: bool,
    inside: Vec<Inside>,
    found: Vec<usize>,
}

// The byte offset in `command` of each `:` that stands where a command begins and is a word of its own.
pub(super) fn colons(command: &str) -> Vec<usize> {
    let mut walk = Walk {
        text: command,
        at: 0,
        opens: true,
        inside: vec![commands(None, false)],
        found: Vec::new(),
    };
    while let Some(byte) = walk.byte(0) {
        match walk.inside.last() {
            Some(&Inside::Commands(within)) => walk.in_commands(byte, within),
            Some(&Inside::Braces { quoted }) => walk.in_braces(byte, quoted),
            _ => walk.in_double(byte),
        }
    }
    walk.found
}

const fn commands(end: Option<u8>, word: bool) -> Inside {
    Inside::Commands(Commands {
        end,
        cases: 0,
        word,
        assigns: false,
    })
}

impl Walk<'_> {
    fn byte(&self, ahead: usize) -> Option<u8> {
        self.text.as_bytes().get(self.at + ahead).copied()
    }

    // Past `n` bytes, and on to the start of a character.
    fn skip(&mut self, n: usize) {
        let to = self.at + n;
        self.at = (to..self.text.len())
            .find(|&k| self.text.is_char_boundary(k))
            .unwrap_or(self.text.len());
    }

    // Past every byte up to and with the next `end`, or to the end of the text.
    fn past(&mut self, end: u8) {
        let rest = &self.text.as_bytes()[self.at..];
        self.at += rest
            .iter()
            .position(|b| *b == end)
            .map_or(rest.len(), |k| k + 1);
    }

    // Enters what opens `skip` bytes on.
    fn enter(&mut self, skip: usize, what: Inside) {
        self.opens = matches!(what, Inside::Commands(_));
        self.at += skip;
        self.inside.push(what);
    }

    // What reads the same in and out of quotes: an escape, a backtick, a `$`. Whether it was one of them.
    fn shared(&mut self, byte: u8) -> bool {
        match (byte, self.byte(1), self.byte(2)) {
            (b'`', _, _) => self.enter(1, commands(Some(b'`'), true)),
            (b'$', Some(b'$'), Some(b'(')) => self.enter(3, commands(Some(b')'), true)),
            (b'$', Some(b'$'), Some(b'{')) => {
                let quoted = matches!(
                    self.inside.last(),
                    Some(Inside::Double | Inside::Braces { quoted: true })
                );
                self.enter(3, Inside::Braces { quoted });
            }
            (b'\\', _, _) | (b'$', Some(b'$'), _) => {
                self.skip(2);
                self.opens = false;
            }
            (b'$', Some(b'('), _) => self.reference(b'(', b')'),
            (b'$', Some(b'{'), _) => self.reference(b'{', b'}'),
            // One of make's one-letter references (`$@`).
            (b'$', _, _) => self.skip(2),
            _ => return false,
        }
        true
    }

    // Past a make reference, its brackets matched as make matches them. A command's name can still follow it, since it may
    // hold a prefix (`$(Q): "..."`) or whole commands.
    fn reference(&mut self, open: u8, close: u8) {
        let mut depth = 0_usize;
        self.at += 1;
        while let Some(byte) = self.byte(0) {
            self.at += 1;
            if byte == open {
                depth += 1;
            } else if byte == close {
                depth -= 1;
                if depth == 0 {
                    return;
                }
            }
        }
    }

    fn in_double(&mut self, byte: u8) {
        if byte == b'"' {
            self.inside.pop();
            self.at += 1;
            self.opens = false;
        } else if !self.shared(byte) {
            self.at += 1;
        }
    }

    fn in_braces(&mut self, byte: u8, quoted: bool) {
        match byte {
            b'}' => {
                self.inside.pop();
                self.at += 1;
                self.opens = false;
            }
            b'"' => self.enter(1, Inside::Double),
            b'\'' if !quoted => {
                self.at += 1;
                self.past(b'\'');
            }
            _ => {
                if !self.shared(byte) {
                    self.at += 1;
                }
            }
        }
    }

    fn in_commands(&mut self, byte: u8, within: Commands) {
        if within.end == Some(byte) && (byte != b')' || within.cases == 0) {
            self.inside.pop();
            self.at += 1;
            self.opens = !within.word;
            return;
        }
        if self.shared(byte) {
            return;
        }
        match byte {
            b' ' | b'\t' => {
                self.at += 1;
                self.opens |= within.assigns;
                self.assigns(false);
            }
            b'\n' | b';' | b'&' | b'|' | b')' => {
                self.at += 1;
                self.opens = true;
                self.assigns(false);
            }
            b'(' => self.enter(1, commands(Some(b')'), false)),
            b'"' => self.enter(1, Inside::Double),
            b'\'' => {
                self.at += 1;
                self.past(b'\'');
                self.opens = false;
            }
            b'#' if self.starts_a_word() => {
                self.past(b'\n');
                self.opens = true;
            }
            b'@' | b'+' | b'-' if self.opens => self.at += 1,
            _ => self.word(),
        }
    }

    fn starts_a_word(&self) -> bool {
        self.text[..self.at]
            .bytes()
            .last()
            .is_none_or(|b| b" \t\n;&|()`".contains(&b))
    }

    // A run of plain characters: the comment's `:`, a word a command follows, an assignment, or any other word.
    fn word(&mut self) {
        let from = self.at;
        let rest = &self.text[from..];
        let word = rest
            .find(|c: char| " \t\n;&|()\"'`\\$".contains(c))
            .map_or(rest, |k| &rest[..k]);
        self.at += word.len();
        if !self.opens {
            return;
        }
        if word == ":" {
            self.found.push(from);
        }
        if let Some(Inside::Commands(Commands { cases, .. })) = self.inside.last_mut() {
            match word {
                "case" => *cases += 1,
                "esac" => *cases = cases.saturating_sub(1),
                _ => {}
            }
        }
        self.opens = BEFORE_A_COMMAND.contains(&word);
        self.assigns(word.split_once('=').is_some_and(|(name, _)| {
            !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        }));
    }

    fn assigns(&mut self, now: bool) {
        if let Some(Inside::Commands(Commands { assigns, .. })) = self.inside.last_mut() {
            *assigns = now;
        }
    }
}
