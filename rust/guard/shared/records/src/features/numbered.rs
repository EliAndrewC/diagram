// REFERENCES BY PATH MADE NUMBERS: a feature or a task named by its path, which breaks when the file moves, written by its number:
//
// - `specs/498-standalone-tasks` is `F498`, a file in it `F498/spec.md`, a task's own file `F498.T06`, a standalone one's `S123`;
// - the pattern form, which names no number (`specs/<feature>/spec.md`, `specs/{name}/`), is the new layout's,
//   `specs/open/features/<feature>/spec.md`; as a regular expression, one that takes either folder.
// - in a command, which no lookup reads for its program, it is asked of the lookup: `cat $(scripts/gates/l7r-gate.sh find F498/spec.md)`.
//
// [`numbered`] turns one stretch of text. [`text`] turns a whole file by what kind it is ([`kind`]), leaving as written what is no
// reference of the project's own: a quotation, a block of the GM's notes, captured output, a review history, a test's strings.
//
// Read by the landing of work cut before the features moved (`land_carry`'s `relaid.rs`), and by the script that moves them.

use fancy_regex::Captures;
use l7r_text::map_data;
use l7r_text::regex::Lazy;

use super::lookup::{self, PathRead, Unit};
use super::re;

// Whether a text could hold any reference by path.
fn could(text: &str) -> bool {
    text.contains("specs/")
}

// A path to a feature, a file in one or a standalone task, with whatever stands before its spec root in the same word.
static PATH: Lazy = Lazy::new(could, || {
    re(
        r"(?<![\w./~${}-])(?:[\w.~-]*/)*(specs/(?:(?:open|closed)/(?:features|standalone-tasks)/)?(?:\d{3}-[\w*.-]+|S\d+\.md)(?:/[\w*.-]+)*/?)",
    )
});
// A Markdown link to such a path: its words, and the path.
static LINK: Lazy = Lazy::new(could, || {
    re(
        r"\[([^\]\n]*)\]\(([^)\s]*specs/(?:(?:open|closed)/(?:features|standalone-tasks)/)?(?:\d{3}-|S\d)[^)\s]*)\)",
    )
});
// The pattern form as a regular expression, one that reads both layouts already passed over.
static REGEX: Lazy = Lazy::new(could, || {
    re(r"specs/(?!\((?:\?:)?(?:\(\?:)?open)(?=\)?\(?(?:\(|\\[a-z]|\[\^|\[[^\]]*\][+{]))")
});
// The pattern form in every other spelling.
static PATTERN: Lazy = Lazy::new(could, || {
    re(r"specs/(?=<[^>]*>|\*|NNN|\[[^\]]*\]|\$\{?[A-Za-z_(]|\{(?!open|closed)[^}]*\})")
});

// The command that prints where a reference stands.
const FIND: &str = "scripts/gates/l7r-gate.sh find";

// A path's number form; none where it names no feature or task. `shared` says whether two features have a number, which are then told
// apart by their whole names.
fn of(path: &str, shared: &dyn Fn(&str) -> bool) -> Option<String> {
    let PathRead { unit, file, .. } = lookup::read(path)?;
    let name = match unit {
        Unit::Standalone(id) => return Some(id.to_owned()),
        Unit::Feature(name) => name,
    };
    let number = name.split('-').next().unwrap_or_default();
    let feature = if shared(number) {
        name.to_owned()
    } else {
        format!("F{number}")
    };
    let own = file.strip_prefix("tasks/");
    let own = own.map(|f| f.strip_prefix("closed/").unwrap_or(f));
    if let Some((_, id)) = own.and_then(lookup::task_file) {
        return Some(format!("{feature}.{id}"));
    }
    if file.is_empty() {
        return Some(feature);
    }
    let slash = if path.ends_with('/') { "/" } else { "" };
    Some(format!("{feature}/{file}{slash}"))
}

// Who reads a stretch of text, which says what a reference in it becomes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reader {
    // A person: a reference is its number, a pattern where a feature is written, the open folder.
    Human,
    // A program that asks the lookup: a pattern takes both folders, as it reached the closed features before.
    Code,
    // A shell, which knows no number, so the command asks the lookup for the path; with what opens a substitution in it, `$` or a
    // Makefile's `$$`.
    Shell(&'static str),
}

// `text` with each reference by path in it by its number, as `reader` takes it, `shared` as [`of`] asks it.
#[must_use]
pub fn numbered(text: &str, reader: Reader, shared: &dyn Fn(&str) -> bool) -> String {
    // a sentence's full stop is no part of the path it ends with
    let turned = |path: &str| {
        let bare = path.trim_end_matches('.');
        of(bare, shared).map(|n| n + &path[bare.len()..])
    };
    let text = LINK.replace_all(text, |c: &Captures| {
        let path = c[2].find("specs/").map_or("", |at| &c[2][at..]);
        let path = path.split('#').next().unwrap_or_default();
        turned(path).map_or_else(|| c[0].to_owned(), |n| format!("{} ({n})", &c[1]))
    });
    let text = PATH.replace_all(&text, |c: &Captures| match (turned(&c[1]), reader) {
        (Some(n), Reader::Shell(dollar)) => format!("{dollar}({FIND} {n})"),
        (Some(n), _) => n,
        (None, _) => c[0].to_owned(),
    });
    let text = REGEX.replace_all(&text, "specs/.{4,6}/features/");
    let turned = PATTERN.replace_all(&text, |c: &Captures| {
        let next = c.get(0).map_or("", |m| &text[m.end()..]);
        // a command's `<feature>` is a word for its reader to fill in, as a document's is
        let open =
            reader == Reader::Human || (reader != Reader::Code && next.starts_with(['<', 'N']));
        // `?*` is one or more characters of a glob: `open` or `closed`
        format!("specs/{}/features/", if open { "open" } else { "?*" })
    });
    turned.into_owned()
}

// What a file is, by its path, for the places in it that are left as written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Markdown,
    // Code whose comments open with these letters; `test`: its strings are fixtures, and its comments alone are turned.
    Code {
        comment: &'static str,
        test: bool,
        reader: Reader,
    },
}

// Paths of records, whose text stays as it was written: a folder's, wherever it stands, and a file's name.
const RECORD_DIRS: [&str; 7] = [
    "/docs/records/",
    "/.tooling/logs/",
    "/docs/generated/",
    "/measurements/",
    "/fixtures/",
    "/archive/",
    "/tasks/closed/",
];
const RECORDS: [&str; 4] = ["request.md", "history.md", "plan-done.md", "tasks-done.md"];

// The building types' declaration, which `make building-programs` renders into `map-data/buildings/programs/`.
const BUILDING_TYPES: &str = "l7r/diagram/buildings/types.json";

// The kind of the file at `path`; none where its text is left as written whole: a record, or no text these tools write.
#[must_use]
pub fn kind(path: &str) -> Option<Kind> {
    let (dir, name) = path.rsplit_once('/').unwrap_or(("", path));
    let within = format!("/{dir}/");
    if RECORDS.contains(&name) || RECORD_DIRS.iter().any(|d| within.contains(d)) {
        return None;
    }
    let test = ["/tests/", "/case_tables/"]
        .iter()
        .any(|d| within.contains(d))
        || ["tests.rs", "testkit.rs"].contains(&name)
        || name.ends_with("_tests.rs")
        || name.starts_with("test-");
    let code = |comment, reader| {
        Some(Kind::Code {
            comment,
            test,
            reader,
        })
    };
    match name.rsplit_once('.').map_or(name, |(_, ext)| ext) {
        "md" => Some(Kind::Markdown),
        "rs" | "js" | "mjs" => code("//", Reader::Code),
        "sh" => code("#", Reader::Shell("$")),
        "Makefile" | "mk" => code("#", Reader::Shell("$$")),
        "py" | "toml" | "yml" | "yaml" => code("#", Reader::Code),
        // the settings' lines name features; every other list is a record's
        "json" | "jsonl" if l7r_text::settings_dir::holds(path) => code("#", Reader::Code),
        // a page's tables are rendered from its text, so it is turned as the page is, or the page is stale beside it
        "json" if map_data::named(path) == BUILDING_TYPES => code("#", Reader::Human),
        _ => None,
    }
}

// The programs whose name opens a command in a fenced block.
const PROGRAMS: [&str; 16] = [
    "make", "git", "cd", "ls", "cat", "sed", "grep", "head", "tail", "wc", "diff", "cp", "mv",
    "rm", "bash", "export",
];
// A command between backticks.
static INLINE: Lazy = Lazy::new(could, || {
    re(&format!(r"`(?:\$ )?(?:{}) [^`\n]*`", PROGRAMS.join("|")))
});
// The words after a fence that mark its block as a shell's, and those that mark it as captured output or do not say: of that, its
// commands alone are turned. A block of any other mark holds code, configuration or a template.
const SHELLS: [&str; 4] = ["sh", "bash", "shell", "zsh"];
const OUTPUT: [&str; 6] = ["", "text", "txt", "output", "log", "console"];

// Where a reading of a Markdown file stands, line after line.
#[derive(Default)]
struct Reading {
    // inside a fenced block: how many backticks opened it, and its mark
    fence: Option<(usize, String)>,
    // inside a block of the GM's notes
    source: bool,
    // under the heading of a review history
    history: bool,
    // inside a quotation the lines before opened
    quoted: bool,
}

impl Reading {
    // Who reads `line`; none where it is left as written whole.
    fn of(&mut self, line: &str) -> Option<Reader> {
        let bare = line.trim();
        self.source |= bare.contains("<!-- SOURCE:");
        if self.source {
            self.source = !(bare.contains("<!-- END SOURCE") || bare.contains("<!-- /SOURCE"));
            return None;
        }
        let info = bare.trim_start_matches('`');
        let ticks = bare.len() - info.len();
        if let Some((opened, mark)) = &self.fence {
            if ticks >= *opened && info.is_empty() {
                self.fence = None;
                return None;
            }
            let word = bare.split_whitespace().next().unwrap_or_default();
            let command = word == "$" || PROGRAMS.contains(&word);
            let mark = mark.as_str();
            let reader = if SHELLS.contains(&mark) || (command && OUTPUT.contains(&mark)) {
                Some(Reader::Shell("$"))
            } else {
                (!OUTPUT.contains(&mark)).then_some(Reader::Human)
            };
            return reader.filter(|_| !self.history);
        }
        if ticks >= 3 && !info.contains('`') {
            let mark = info.split_whitespace().next().unwrap_or_default();
            self.fence = Some((ticks, mark.to_owned()));
            return None;
        }
        if line.starts_with("## ") {
            self.history = bare == "## Review history";
        }
        self.quoted &= !bare.is_empty();
        (!self.history && !bare.starts_with('>')).then_some(Reader::Human)
    }

    // `line` turned by `turn` but for its quotations; one left open goes on in the next line.
    fn unquoted(&mut self, line: &str, turn: &dyn Fn(&str) -> String) -> String {
        let mut out = String::new();
        for piece in line.split_inclusive(['"', '\u{201c}', '\u{201d}']) {
            if self.quoted {
                out += piece;
            } else {
                out += &turn(piece);
            }
            self.quoted ^= piece.ends_with(['"', '\u{201c}', '\u{201d}']);
        }
        out
    }
}

// Whether the Rust file `text` is a test module, which its parent declares under `#[cfg(test)]`: it holds a test and no such mark before
// it. Its name need not say so (`held.rs`, `flow.rs`).
fn tests_alone(text: &str) -> bool {
    let mut lines = text.lines().map(str::trim);
    lines.find(|l| ["#[test]", "#[cfg(test)]"].contains(l)) == Some("#[test]")
}

// The whole text `text` of a file of kind `kind` with its references by path made numbers. `keep` is asked of each line that would
// change, with the line as it would be, and answers whether it stays as written: how a caller turns only the lines a change made.
#[must_use]
pub fn text(
    text: &str,
    kind: Kind,
    shared: &dyn Fn(&str) -> bool,
    keep: &dyn Fn(&str, &str) -> bool,
) -> String {
    if !could(text) {
        return text.to_owned();
    }
    let turn = |t: &str, reader| numbered(t, reader, shared);
    // a command between backticks in prose is a command still
    let prose = |t: &str| {
        let inline = INLINE.replace_all(t, |c: &Captures| turn(&c[0], Reader::Shell("$")));
        turn(&inline, Reader::Human)
    };
    let (mut reading, mut tests) = (Reading::default(), tests_alone(text));
    let mut out = String::new();
    for line in text.split_inclusive('\n') {
        let turned = match kind {
            Kind::Markdown => match reading.of(line) {
                None => line.to_owned(),
                Some(reader) if reading.fence.is_some() => turn(line, reader),
                Some(_) => reading.unquoted(line, &prose),
            },
            Kind::Code {
                comment,
                test,
                reader,
            } => {
                tests |= test || line.trim() == "#[cfg(test)]";
                if line.trim_start().starts_with(comment) {
                    Reading::default().unquoted(line, &prose)
                } else if tests {
                    line.to_owned()
                } else {
                    turn(line, reader)
                }
            }
        };
        out += if turned != line && keep(line, &turned) {
            line
        } else {
            &turned
        };
    }
    out
}

#[cfg(test)]
mod tests;
