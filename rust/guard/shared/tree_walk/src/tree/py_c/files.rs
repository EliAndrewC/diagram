// Whether a Python program could change a file's text: the question a guard asks that judges a program by the files its literals name
// (`make-only`'s guard file). `only_reads` answers a wider one, whether the program may write anything where the shell stands, and
// so calls three things a writer that change no file a literal names, each seen in a script that only counted (S2340): a word of a
// printed text (`print("the files it moved")`), a git of the program's own (`subprocess.run(["git", "-C", T, *args])`), whose
// writes that guard leaves alone when the shell runs them, and a string's `replace` beside a mention of `os`.
//
// It fails closed as `only_reads` does: the same writers, sought in the program's code and in an f-string's fields; an `open` whose
// mode it cannot read; a module the directory answers. A git is read past only where no literal of the program is a git command that
// writes the tree or an option that names an output file.

use super::{
    argv_literal, call_args, call_reads, found, imports, list_items, opens_read, outside_dir,
    split_args, subprocess_masked, writes_flag, KWARG, PATHS, RE_COMPILE, SUBPROCESS_CALL,
    SUBPROCESS_KWARGS, WRITES, WRITES_WORD,
};
use crate::tree::git::GIT_WRITES;

// What reaches a writer by a name spelled in a string, beside those `WRITES` holds (`getattr(`, `exec`): CONVENTION, Python's names.
const BY_NAME: [&str; 3] = ["methodcaller", "attrgetter", "locals("];

// The git commands beside `GIT_WRITES` that rewrite files of the tree they stand in. `worktree`, `clone` and `init` are left out: they
// make a tree of their own, and a counting script asks `worktree list`.
const GIT_REWRITES: [&str; 5] = [
    "switch",
    "bisect",
    "read-tree",
    "checkout-index",
    "sparse-checkout",
];

// Whether the program `body`, run in `dir`, could change a file's text.
// PROCESS: GUARD_EDIT_STATES_REASON.shell_route
#[must_use]
pub fn changes_files(body: &str, dir: Option<&str>) -> bool {
    let Some((code, strings)) = parted(body) else {
        return true;
    };
    // a backslash in code that ends no line, a `$` or a backquote there is the shell's: the program Python receives is another
    let shells = code.contains(['$', '`']) || code.replace("\\\n", "").contains('\\');
    let past = without_git(body, &code, &strings);
    let past = subprocess_masked(&past);
    let past = RE_COMPILE.replace_all(&past, "re.pattern(");
    shells
        || found(&WRITES, &past)
        || found(&WRITES_WORD, &past)
        || BY_NAME.iter().any(|w| code.contains(w))
        || replaces_a_file(body, &code)
        || !opens_read(&spelled(body, &code))
        || imports(&code).is_none_or(|names| !outside_dir(&names, dir))
}

// The program byte for byte with its comments blank and each string's content `~` but an f-string's fields, which are code, and the
// content of each string. None where a string never closes: what follows it is then read as text or as code by a guess.
fn parted(body: &str) -> Option<(String, Vec<&str>)> {
    let b = body.as_bytes();
    let mut out = b.to_vec();
    let (mut strings, mut i) = (Vec::new(), 0);
    while let Some(&ch) = b.get(i) {
        if ch == b'#' {
            let end = body[i..].find('\n').map_or(b.len(), |n| i + n);
            out[i..end].fill(b' ');
            i = end;
        } else if matches!(ch, b'\'' | b'"') {
            let triple = b.get(i + 1..i + 3) == Some(&[ch, ch][..]);
            let start = i + if triple { 3 } else { 1 };
            let end = string_end(b, start, ch, triple);
            blank(&mut out[start..end], formatted(&body[..i]));
            strings.push(&body[start..end]);
            if b.get(end) != Some(&ch) {
                return None;
            }
            i = end + (start - i); // past the closing quotes, as many as opened it
        } else {
            i += 1;
        }
    }
    // every byte put in is ASCII, and a string's bytes are replaced all or by whole fields, which open and close at ASCII braces
    Some((String::from_utf8_lossy(&out).into_owned(), strings))
}

// Where the content of a string opened by `quote` ends: at its closing quote, else at its line's end or the text's.
fn string_end(b: &[u8], start: usize, quote: u8, triple: bool) -> usize {
    let mut i = start;
    while let Some(&c) = b.get(i) {
        let closes = c == quote && (!triple || b.get(i + 1..i + 3) == Some(&[quote, quote][..]));
        if closes || (!triple && c == b'\n') {
            return i;
        }
        i += if c == b'\\' { 2 } else { 1 };
    }
    b.len()
}

// Whether the string whose quote follows `before` is an f-string.
fn formatted(before: &str) -> bool {
    let prefix = before
        .rsplit(|c: char| !(c.is_alphanumeric() || c == '_'))
        .next()
        .unwrap_or_default();
    prefix.len() <= 2 && prefix.contains(['f', 'F'])
}

// A string's content as `~`, an f-string's fields kept (`{{` is a brace, no field).
fn blank(content: &mut [u8], fields: bool) {
    let (mut depth, mut i) = (0usize, 0);
    while i < content.len() {
        let c = content[i];
        let doubled = depth == 0 && c == b'{' && content.get(i + 1) == Some(&b'{');
        if fields && c == b'{' && !doubled {
            depth += 1;
        } else if depth > 0 && c == b'}' {
            depth -= 1;
        } else if depth == 0 {
            content[i] = b'~';
            if doubled {
                content[i + 1] = b'~';
                i += 1;
            }
        }
        i += 1;
    }
}

// `code` with the `subprocess` of each call that runs git, or a read-only command, renamed, so the writers are sought past it.
fn without_git(body: &str, code: &str, strings: &[&str]) -> String {
    let writes_tree = strings.iter().any(|s| {
        let first = s.split_whitespace().next().unwrap_or_default();
        GIT_WRITES.contains(&first)
            || GIT_REWRITES.contains(&first)
            || first.starts_with("alias.")
            || writes_flag("git", first)
    });
    let mut out = code.to_owned();
    let calls: Vec<(usize, usize)> = SUBPROCESS_CALL
        .find_iter(code)
        .map_while(Result::ok)
        .map(|m| (m.start(), m.end()))
        .collect();
    for (start, end) in calls.into_iter().rev() {
        if call_reads(body, end) || (!writes_tree && runs_git(body, end)) {
            out.replace_range(start..start + "subprocess".len(), "sp_ro");
        }
    }
    out
}

// Whether the subprocess call whose `(` ends at `from` runs git by a list display, its other arguments `SUBPROCESS_KWARGS` alone.
fn runs_git(body: &str, from: usize) -> bool {
    let args = call_args(body, from);
    let git = args
        .first()
        .and_then(|argv| list_items(argv))
        .and_then(|items| argv_literal(items.first()?))
        .is_some_and(|cmd| cmd == "git");
    git && args.iter().skip(1).all(|a| {
        found(&KWARG, a)
            && SUBPROCESS_KWARGS.contains(&a.split('=').next().unwrap_or_default().trim())
    })
}

// Whether a `replace(` may be `os.replace` or a `Path`'s, in a program that names either. A method's with two arguments is a string's
// (`s.replace('a', 'b')`), a `Path`'s taking one, unless `os` goes by another name.
fn replaces_a_file(body: &str, code: &str) -> bool {
    let renamed = code
        .split_whitespace()
        .collect::<Vec<_>>()
        .windows(2)
        .any(|w| w == ["os", "as"]);
    found(&PATHS, code)
        && code.match_indices("replace(").any(|(at, word)| {
            let owner = code[..at].strip_suffix('.');
            renamed
                || owner.is_none_or(|o| o.ends_with("os"))
                || call_args(body, at + word.len()).len() < 2
        })
}

// The program as `opens_read` takes it: `code`, with each string of an `open`'s own arguments as the program spells it, so that a mode
// is read and an `open(` quoted in a text is none.
fn spelled(body: &str, code: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut from = 0;
    for (at, word) in code.match_indices("open(") {
        let start = at + word.len();
        let close = split_args(body, start).1.unwrap_or(body.len());
        if start < from {
            continue; // inside the open before it, its arguments spelled already
        }
        out.push_str(&code[from..start]);
        out.push_str(&body[start..close]);
        from = close;
    }
    out + &code[from..]
}

#[cfg(test)]
mod tests;
