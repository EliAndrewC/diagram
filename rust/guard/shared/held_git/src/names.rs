// The names git can write no ref by, and the form it prints a file's name in.

use std::borrow::Cow;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use super::state::{Repo, Words};

thread_local! {
    // Whether the command being answered was given `core.quotePath` off by its environment ([`set_by`]).
    static GIVEN_OFF: Cell<bool> = const { Cell::new(false) };
    // Whether git quotes a name that is not ASCII in the answer at hand ([`told_by`]); it does unless told otherwise.
    static QUOTES: Cell<bool> = const { Cell::new(true) };
}

// `ask` answered as git would with the environment of `cmd`, of which what it sets for the names git prints is read.
pub fn set_by<T>(cmd: &Command, ask: impl FnOnce() -> T) -> T {
    let mut set = cmd
        .get_envs()
        .filter(|(k, _)| *k == "GIT_CONFIG_PARAMETERS");
    let set = set.next().and_then(|(_, v)| v).unwrap_or_default();
    let set = set.to_string_lossy().to_lowercase();
    let before = GIVEN_OFF.replace(set.contains("'core.quotepath'='false'"));
    let said = ask();
    GIVEN_OFF.set(before);
    said
}

// Reads whether names are quoted, git's nearest word first: the command's own `-c`, its environment, the repository's `config`.
pub(super) fn told_by(options: &[&str], config: &BTreeMap<String, String>) {
    let names = |key: &str| key.eq_ignore_ascii_case("core.quotePath");
    let own = options.iter().filter_map(|o| o.split_once('='));
    let own = own.filter(|(k, _)| names(k)).last().map(|(_, v)| v);
    let own = own.or(GIVEN_OFF.get().then_some("false"));
    let held = || config.iter().find(|(k, _)| names(k)).map(|(_, v)| &**v);
    QUOTES.set(!matches!(own.or_else(held), Some("false" | "off")));
}

// `path` as git prints it in a line: in quotes, C's escapes in it, where it holds a quote, a backslash or a control character, or a
// letter that is not ASCII unless that is turned off.
pub(super) fn quoted(path: &str) -> Cow<'_, str> {
    let high = QUOTES.get();
    let plain = |b: u8| !(b < b' ' || b == 0x7f || b"\"\\".contains(&b) || (high && b > 0x7f));
    if path.bytes().all(plain) {
        return Cow::Borrowed(path);
    }
    let mut out = vec![b'"'];
    for b in path.bytes() {
        match b {
            b'"' | b'\\' => out.extend([b'\\', b]),
            7..=13 => out.extend([b'\\', b"abtnvfr"[usize::from(b - 7)]]),
            _ if plain(b) => out.push(b),
            _ => out.extend(format!("\\{b:03o}").bytes()),
        }
    }
    out.push(b'"');
    Cow::Owned(String::from_utf8(out).unwrap())
}

// `path` as a command of the words `w` prints it: with `-z` as it is, else [`quoted`].
pub(super) fn printed<'a>(w: &Words, path: &'a str) -> Cow<'a, str> {
    if w.has("-z") || w.has("-coz") {
        Cow::Borrowed(path)
    } else {
        quoted(path)
    }
}

// `path` as `status` prints it: [`printed`], and in quotes too where it holds a space.
pub(super) fn in_status<'a>(w: &Words, path: &'a str) -> Cow<'a, str> {
    let said = printed(w, path);
    if w.has("-z") || said.starts_with('"') || !path.contains(' ') {
        said
    } else {
        Cow::Owned(format!("\"{path}\""))
    }
}

impl Repo {
    // Why git can write no ref `name`, by those of its rules a fixture breaks: a ref above or below it, told in git's own words past the
    // ref it could not lock; `..` in it, or a file in the git directory where a directory of its path goes, told in none. None: it can.
    pub fn barred(&self, name: &str) -> Option<String> {
        let within = |a: &str, b: &str| a.strip_prefix(b).is_some_and(|r| r.starts_with('/'));
        let meets = |r: &&String| within(r, name) || within(name, r);
        if let Some(met) = self.refs.keys().find(meets) {
            return Some(format!(": '{met}' exists; cannot create '{name}'"));
        }
        let mut dirs = Path::new(name).ancestors().skip(1);
        let filed = dirs.any(|d| self.common.join(d).is_file());
        (filed || name.contains("..")).then(String::new)
    }
}
