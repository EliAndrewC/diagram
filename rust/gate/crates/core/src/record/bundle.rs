// What the check bundles are built with. A bundle is the files one check agent reads, copied out of the repository with a manifest
// that names each copy's origin; `l7r-gate record check-bundle` and `record modal-bundle` make them, and refuse one for a check
// that nothing owes. Here are the run's output, and the text, path and pattern helpers the bundles and the record's other tools
// share.
//
// Several helpers keep a rule of Python's: how it spells a path, splits a text, prints a value or reads `\s`. The record's stored
// names, fingerprints and messages were first written by those rules, so another rule here would change them.

use std::fmt::Write as _;
use std::path::{Component, Path, PathBuf};

use crate::record::repo::{fail, Fail};
use crate::Reply;

// Where a bundle goes by default: outside the repository, so that no `CLAUDE.md` sits above it for the agent to load.
#[cfg(not(any(test, feature = "testkit")))]
const DEFAULT_ROOT: &str = "/tmp/l7r-check";

#[cfg(not(any(test, feature = "testkit")))]
#[must_use]
pub fn default_root() -> PathBuf {
    PathBuf::from(DEFAULT_ROOT)
}

// The tests' default directory, so that a test of the default never writes among a session's real bundles. It is the test process's
// own shared directory (`beside_binary`), which `make rust-test` removes with the rest of the run's temp directory.
#[cfg(any(test, feature = "testkit"))]
#[must_use]
pub fn default_root() -> PathBuf {
    static ROOT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    ROOT.get_or_init(|| l7r_base::tempdir::beside_binary("l7r-check-tests"))
        .clone()
}
pub const MANIFEST: &str = "MANIFEST.md";

// What a run has printed so far, carried to its reply.
pub struct Run {
    pub out: String,
    pub err: String,
}

impl Run {
    // A run that has printed nothing; it reads nothing of `_root`.
    #[must_use]
    pub fn new(_root: &Path) -> Self {
        Self {
            out: String::new(),
            err: String::new(),
        }
    }

    // Prints `text` as a line on stdout.
    pub fn say(&mut self, text: &str) {
        self.out.push_str(text);
        self.out.push('\n');
    }

    // Prints `text` as a line on stderr.
    pub fn warn(&mut self, text: &str) {
        self.err.push_str(text);
        self.err.push('\n');
    }

    // The reply: what was printed and the run's exit code, or, for a run that failed, its failure after what was printed and exit
    // 1.
    #[must_use]
    pub fn reply(self, done: Result<i32, Fail>) -> Reply {
        match done {
            Ok(code) => Reply {
                stdout: self.out,
                stderr: self.err,
                code,
            },
            Err(why) => Reply {
                stdout: self.out,
                stderr: self.err + &why + if why.ends_with('\n') { "" } else { "\n" },
                code: 1,
            },
        }
    }
}

// A path in the one spelling the bundles compare and print: no `.` component, no doubled or trailing separator, `.` for an empty
// one.
#[must_use]
pub fn py_path(text: &str) -> PathBuf {
    let mut out = PathBuf::new();
    for c in Path::new(text).components() {
        if c != Component::CurDir {
            out.push(c.as_os_str());
        }
    }
    if out.as_os_str().is_empty() {
        out.push(".");
    }
    out
}

// The real path of `text`, or the absolute one where it does not exist.
#[must_use]
pub fn resolve(text: &str) -> PathBuf {
    std::fs::canonicalize(text).unwrap_or_else(|_| {
        let p = py_path(text);
        if p.is_absolute() {
            p
        } else {
            std::env::current_dir().unwrap_or_default().join(p)
        }
    })
}

// `n` with a comma between its thousands.
#[must_use]
pub fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[must_use]
pub fn shown(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

// `path` as it stands under `root`, or the path itself where it is outside.
#[must_use]
pub fn relative(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .map_or_else(|_| shown(path), |p| shown(&py_path(&shown(p))))
}

// Sorted part by part, not as strings, so that a directory's files stand together whatever its neighbors are called.
pub fn sort_paths(paths: &mut [PathBuf]) {
    paths.sort_by(|a, b| a.components().cmp(b.components()));
}

// `text` with its case folded, for what the record's names hold: lowercase, and the German sharp s as `ss`.
#[must_use]
pub fn casefold(text: &str) -> String {
    text.to_lowercase().replace('\u{df}', "ss")
}

// `text` with each run of anything but `a-z0-9` as one `-`, none at either end.
#[must_use]
pub fn dashed(text: &str) -> String {
    dash_runs(text, |c| c.is_ascii_lowercase() || c.is_ascii_digit())
}

// Each run of characters `keep` refuses as one `-`, none at either end.
pub fn dash_runs(text: &str, keep: fn(&char) -> bool) -> String {
    let mut out = String::new();
    let mut gap = false;
    for c in text.chars() {
        if keep(&c) {
            if gap && !out.is_empty() {
                out.push('-');
            }
            gap = false;
            out.push(c);
        } else {
            gap = true;
        }
    }
    out
}

// [`dashed`], whatever the case of `text`.
#[must_use]
pub fn slug(text: &str) -> String {
    dashed(&casefold(text))
}

// What Python's `\s` matches: Unicode whitespace and the four separators `\x1c`-`\x1f`, which the `regex` crate's `\s` leaves out.
const PY_SPACE: &str =
    r"\t-\r\x1c-\x1f \x85\xa0\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}";

// A pattern read as Python's `re` reads it: `\s` and `\S` by its whitespace, `\Z` as the end of the text.
#[must_use]
pub fn pyre(pattern: &str) -> fancy_regex::Regex {
    let mut out = String::with_capacity(pattern.len() + 32);
    let (mut chars, mut class) = (pattern.chars().peekable(), false);
    while let Some(c) = chars.next() {
        match (c, class) {
            ('\\', _) => match chars.next().unwrap_or('\\') {
                's' if class => out.push_str(PY_SPACE),
                's' => {
                    let _ = write!(out, "[{PY_SPACE}]");
                }
                'S' if !class => {
                    let _ = write!(out, "[^{PY_SPACE}]");
                }
                'Z' => out.push_str(r"\z"),
                n => {
                    out.push('\\');
                    out.push(n);
                }
            },
            ('[', false) => {
                class = true;
                out.push('[');
                if chars.peek() == Some(&'^') {
                    out.push('^');
                    chars.next();
                }
                if chars.peek() == Some(&']') {
                    out.push_str("\\]");
                    chars.next();
                }
            }
            (']', true) => {
                class = false;
                out.push(']');
            }
            (c, _) => out.push(c),
        }
    }
    crate::record::units::re(&out)
}

// Every match of `pattern`, none overlapping, by its group `g` (0 for the whole match); a group that took no part is empty.
#[must_use]
pub fn findall(pattern: &fancy_regex::Regex, text: &str, g: usize) -> Vec<String> {
    pattern
        .captures_iter(text)
        .map_while(Result::ok)
        .map(|c| c.get(g).map_or_else(String::new, |m| m.as_str().to_owned()))
        .collect()
}

// `text` cut at each match of `pattern`, the matches left out.
#[must_use]
pub fn split_on<'a>(pattern: &fancy_regex::Regex, text: &'a str) -> Vec<&'a str> {
    let (mut out, mut at) = (Vec::new(), 0);
    for m in pattern.find_iter(text).map_while(Result::ok) {
        out.push(&text[at..m.start()]);
        at = m.end();
    }
    out.push(&text[at..]);
    out
}

// Whether `pattern` matches somewhere in `text`.
#[must_use]
pub fn hit(pattern: &fancy_regex::Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

// Today's date as `YYYY-MM-DD`, in the local zone: `date(1)` is asked because the standard library knows no time zone,
// through `l7r_base::spawn`, so that a test can say the day.
#[must_use]
pub fn today() -> String {
    let done = l7r_base::spawn::output(std::process::Command::new("date").arg("+%F"));
    done.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_default()
}

// `text` without the whitespace, as Python counts it, at its end.
pub fn rstrip(text: &str) -> &str {
    text.trim_end_matches(l7r_base::py_text::is_space)
}

// The first `n` characters of `text`, never cut inside one.
#[must_use]
pub fn head(text: &str, n: usize) -> &str {
    text.char_indices().nth(n).map_or(text, |(i, _)| &text[..i])
}

// A JSON value as Python's `str()` prints it. The one copy is in the guards' base crate, where the guards' event-log reader, which
// names an edit's path by it, can reach it too; no guard can reach this crate.
pub use l7r_base::pyjson::py_str;

// A string as Python's `repr` prints it. The one copy is in the guards' base crate too, for the review ledger's lint, which names a
// cell by it.
pub use l7r_base::py_text::repr as py_repr;

// Writes `text` at `dest`, its directory made first.
pub fn write(dest: &Path, text: &str) -> Result<(), Fail> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(fail)?;
    }
    std::fs::write(dest, text).map_err(|e| format!("{}: {e}", dest.display()))
}

// Copies `src` into `out` as `name`, or under its own name, the directory made first; gives the copy's path under `out`.
pub fn copy(src: &Path, out: &Path, name: Option<&str>) -> Result<String, Fail> {
    let name = name.map_or_else(
        || {
            src.file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
        },
        str::to_owned,
    );
    let dest = out.join(&name);
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(fail)?;
    }
    std::fs::copy(src, &dest).map_err(|e| format!("{}: {e}", src.display()))?;
    Ok(relative(&dest, out))
}

pub fn remove_tree(path: &Path) -> Result<(), Fail> {
    std::fs::remove_dir_all(path).map_err(|e| format!("{}: {e}", path.display()))
}

// The refusal of a wrong call: exit 2, nothing on stdout.
#[must_use]
pub fn usage(verb: &str, complaint: &str) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: format!("usage: l7r-gate record {verb}: {complaint}\n"),
        code: 2,
    }
}

#[cfg(any(test, feature = "testkit"))]
pub mod tests;
