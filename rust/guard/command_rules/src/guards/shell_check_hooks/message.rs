// PROCESS: SHELL_COMMAND_CHECKED_FIRST.coauthor_address
//
// The message texts of a command's commits, by every route git takes one: `-m`, `--trailer`, `-F -` (what the command itself puts on
// the commit's stdin) and `-F <file>`, their options bundled (`-aF`), glued (`-F<file>`) or long. A relative file is looked for where
// git would: past the command's own `cd`s, a subshell's ending with it, and git's `-C`.

use std::path::{Path, PathBuf};

use l7r_base::spelled;
use l7r_tree_walk::tree::{printed, steps, Step};

use super::disk_walk::{command_words, KEYWORDS};
use super::{commit_at, segments, Word};

// PROCESS: SHELL_COMMAND_CHECKED_FIRST.coauthor_address
// The largest `-F <file>` message read, a guess; a larger file is not judged.
const MESSAGE_FILE_BYTES: u64 = 200_000;

// What an option of `git commit` gives the message, or a value of no text (`Other`), read so the word is not taken for an option.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Gives {
    Message,
    File,
    Trailer,
    Other,
}

// The long options of `git commit` that take the next word where no `=` gives their value.
const LONG: [(&str, Gives); 12] = [
    ("message", Gives::Message),
    ("file", Gives::File),
    ("trailer", Gives::Trailer),
    ("author", Gives::Other),
    ("date", Gives::Other),
    ("template", Gives::Other),
    ("reuse-message", Gives::Other),
    ("reedit-message", Gives::Other),
    ("fixup", Gives::Other),
    ("squash", Gives::Other),
    ("cleanup", Gives::Other),
    ("pathspec-from-file", Gives::Other),
];

// What the short option `c` gives, and whether it takes the next word; None for one of no value. `-u` and `-S` take their value
// glued alone, so what follows them in their word is no option.
fn short(c: char) -> Option<(Gives, bool)> {
    match c {
        'm' => Some((Gives::Message, true)),
        'F' => Some((Gives::File, true)),
        'C' | 'c' | 't' => Some((Gives::Other, true)),
        'u' | 'S' => Some((Gives::Other, false)),
        _ => None,
    }
}

// The option word `w`: what it gives, its glued value and whether it takes the next word where it has none.
fn option(w: &str) -> Option<(Gives, Option<&str>, bool)> {
    if let Some(long) = w.strip_prefix("--") {
        let (name, value) = long
            .split_once('=')
            .map_or((long, None), |(n, v)| (n, Some(v)));
        let (_, gives) = LONG.iter().find(|(n, _)| *n == name)?;
        return Some((*gives, value, true));
    }
    let flags = w.strip_prefix('-')?;
    let (at, (gives, next)) = flags
        .char_indices()
        .find_map(|(at, c)| Some((at, short(c)?)))?;
    let glued = &flags[at + 1..];
    Some((gives, (!glued.is_empty()).then_some(glued), next))
}

// What the words after `commit` give, in order; a word after `--` is a path.
pub(super) fn given(words: &[Word]) -> Vec<(Gives, String)> {
    let mut out = Vec::new();
    let mut words = words.iter().map(|w| w.value.as_str());
    while let Some(w) = words.next().filter(|w| *w != "--") {
        let Some((gives, glued, next)) = option(w) else {
            continue;
        };
        let value = glued.or_else(|| if next { words.next() } else { None });
        out.push((gives, value.unwrap_or_default().to_owned()));
    }
    out
}

// A `--trailer` value as the line git writes for it: git takes its first `=` or `:` for the separator and writes `: `.
fn trailer_line(value: &str) -> String {
    value.replacen(['=', ':'], ": ", 1)
}

// A message file's text, if it is a small file.
fn file_text(path: &Path) -> Option<String> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() >= MESSAGE_FILE_BYTES {
        return None;
    }
    Some(String::from_utf8_lossy(&std::fs::read(path).ok()?).into_owned())
}

// How `steps` shows a `$(...)` inside a word, the commands in it steps of their own.
const SUBSTITUTED: &str = "$__sub_";

// A command whose text the command line itself holds, given on its stdin or printed by an `echo` or a `printf`: its words, that text, and
// whether it stands in a subshell.
struct Fed {
    words: Vec<Word>,
    text: String,
    nested: bool,
}

// The texts of those of `feeds` that `keep` takes.
fn texts_of(feeds: &[Fed], keep: impl Fn(&Fed) -> bool) -> Vec<String> {
    let kept = feeds.iter().filter(|f| keep(f));
    kept.map(|f| f.text.clone()).collect()
}

// The text of the message file `file` of a commit run in `there`: what an earlier command of `feeds` writes to it, as
// `cat > <file> <<'EOF'` does, since the file is not there yet or holds an older text; else the file's own.
fn of_file(file: &str, there: &Path, feeds: &[Fed]) -> Vec<String> {
    let names = |w: &Word| w.value.trim_start_matches('>') == file;
    let written = texts_of(feeds, |f| f.words.iter().any(names));
    if written.is_empty() {
        file_text(&there.join(file)).into_iter().collect()
    } else {
        written
    }
}

// The texts that the commit `words`, run in `dir` with `fed` on its stdin, takes its message from; `feeds` are the commands before it.
fn of_commit(words: &[Word], dir: &Path, fed: Option<&str>, feeds: &[Fed]) -> Vec<String> {
    let grammar = |w: &&Word| KEYWORDS.contains(&w.value.as_str());
    let words = &words[words.iter().take_while(grammar).count()..];
    let Some((at, moves)) = commit_at(words) else {
        return Vec::new();
    };
    let there = moves.iter().fold(dir.to_path_buf(), |d, to| d.join(to));
    let mut texts = Vec::new();
    for (gives, value) in given(&words[at + 1..]) {
        // `-m "$(cat <<'EOF' ...)"`: the message is what a command inside it reads or prints
        if value.contains(SUBSTITUTED) {
            texts.extend(texts_of(feeds, |f| f.nested));
        }
        match (gives, fed) {
            (Gives::Message, _) => texts.push(value),
            (Gives::Trailer, _) => texts.push(trailer_line(&value)),
            (Gives::File, Some(own)) if value == "-" => texts.push(own.to_owned()),
            // `-F - < <file>`, the file perhaps one this command line writes
            (Gives::File, None) if value == "-" => texts.extend(texts_of(feeds, |_| true)),
            (Gives::File, _) => texts.extend(of_file(&value, &there, feeds)),
            (Gives::Other, _) => {}
        }
    }
    texts
}

// Every text of `cmd`, run from `base`, that could carry a trailer.
pub(super) fn messages(cmd: &str, base: &Path) -> Vec<String> {
    if !cmd.contains("commit") {
        return Vec::new();
    }
    let (mut texts, mut feeds) = (Vec::new(), Vec::new());
    let mut dir = base.to_path_buf();
    // where the shell stood as each open subshell began, since a subshell's `cd` ends with it
    let mut outer: Vec<PathBuf> = Vec::new();
    for step in steps(cmd) {
        match step {
            Step::Open => outer.push(dir.clone()),
            Step::Close => dir = outer.pop().unwrap_or(dir),
            Step::Run { text, fed } => {
                let command = command_words(&text);
                if command.first().is_some_and(|w| spelled::name_of(w) == "cd") {
                    let to = command.last().map(|to| dir.join(to));
                    dir = to.filter(|to| to.is_dir()).unwrap_or(dir);
                    continue;
                }
                let words = segments(&text).concat();
                texts.extend(of_commit(&words, &dir, fed.as_deref(), &feeds));
                let nested = !outer.is_empty();
                feeds.extend(fed.or_else(|| printed(&text)).map(|text| Fed {
                    words,
                    text,
                    nested,
                }));
            }
        }
    }
    texts
}

// PROCESS: SHELL_COMMAND_CHECKED_FIRST.message_moved
// Where the line `text` starts with ends for bash, which reads a heredoc's body from there: its first newline outside a quoted string
// and after no `\`, or its end. None where that is not certain: a `(` or a `$'` before the newline, whose own quoting this does not
// follow, a string left open, or a `\` that ends the text. A quote inside a string's `${...}` opens and closes nothing of the string's.
pub(super) fn line_end(text: &str) -> Option<usize> {
    let (mut quote, mut unsure, mut before) = (None, false, ' ');
    let mut braced = false;
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let next = chars.peek().map(|(_, c)| *c);
        match (quote, c) {
            (None | Some('"'), '\\') => {
                next?;
                chars.next();
                // a continued line: what stood before it stands before what follows it
                if next == Some('\n') {
                    continue;
                }
            }
            (Some('"'), '{') if before == '$' => braced = true,
            (Some('"'), '}') => braced = false,
            (Some('"'), '"') if braced => {}
            (Some(q), _) if q == c => quote = None,
            (None, '\n') => return (!unsure).then_some(at),
            (None, '\'' | '"') => quote = Some(c),
            // a comment's apostrophe opens no string
            (None, '#') if " \t;&|".contains(before) => {
                while chars.next_if(|(_, c)| *c != '\n').is_some() {}
            }
            (None | Some('"'), '(') => unsure = true,
            (None, '$') if next == Some('\'') => unsure = true,
            _ => {}
        }
        before = c;
    }
    quote.is_none().then_some(text.len())
}

#[cfg(test)]
mod tests;
