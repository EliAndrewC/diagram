// The facts of one hook event's session, each read once a process and handed to every guard: the mirror ([`Session::main`], the
// repository's main checkout) and the session's clone ([`Session::clone_dir`]). The clone is given by the first of these that names
// one: the registry's coordinator tree, the claim map, the transcript's last `/rename`, the sessions json. Each read is counted, so
// a test pins it to once.
//
// The gate's guard log names its session through this module too (`karo-gate log guard`). A name is read as Python reads one:
// whitespace is `str.isspace`'s where the name is made kebab case, a name that is not a string is its `str()`, a dot file is passed
// over, and a record that is no JSON object ends the lookup with no name (in the transcript, only one standing after the last good
// record: [`last_title`]).

use std::cell::{Cell, OnceCell};
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};

use serde_json::Value;

use karo_text::py_text;
use karo_text::pyjson::{py_str, truthy};

// The `/proc` the session's process is read from; a test's own where set.
pub const PROC_ENV: &str = "KARO_SESSION_PROC";

// One event's session facts, read lazily and once.
pub struct Session {
    pub id: String,
    pub cwd: String,
    pub transcript: String,
    // The `CLONE_MAIN` and `CLONE_SESSIONS_DIR` test seams, read from the environment by `from_input`.
    pub main_seam: Option<String>,
    pub sessions_dir: PathBuf,
    main: OnceCell<PathBuf>,
    map: OnceCell<MapEntry>,
    coordinator: OnceCell<Option<PathBuf>>,
    clone: OnceCell<Option<PathBuf>>,
    named: OnceCell<String>,
    text: OnceCell<Option<String>>,
    messages: OnceCell<Vec<String>>,
    // The file reads made, for the tests that pin them.
    pub reads: Cell<u32>,
}

impl Session {
    // The facts of the hook `input`, with the test seams and `HOME` read through [`karo_text::env::opt`]: the process's own
    // environment, in a test build the test thread's map. So a test's `CLONE_MAIN` or `CLONE_SESSIONS_DIR` reaches it and the
    // host's never does. With the host's, a test's session would resolve to the host's own coordinator tree.
    #[must_use]
    pub fn from_input(input: &Value) -> Self {
        Self::with_env(input, karo_text::env::opt)
    }

    // The facts of `input` with the environment read through `env`.
    pub fn with_env(input: &Value, env: impl Fn(&str) -> Option<String>) -> Self {
        let field = |k: &str| {
            input
                .get(k)
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned()
        };
        // `${CLONE_SESSIONS_DIR:-${HOME:-/home/agent}/.claude/sessions}`: an empty seam is no seam
        let home = home_or_default(env("HOME"));
        let sessions_dir = match env("CLONE_SESSIONS_DIR").and_then(non_empty) {
            Some(d) => PathBuf::from(d),
            None => Path::new(&home).join(".claude/sessions"),
        };
        Self {
            id: field("session_id"),
            cwd: field("cwd"),
            transcript: field("transcript_path"),
            main_seam: env("CLONE_MAIN").and_then(non_empty),
            sessions_dir,
            main: OnceCell::new(),
            map: OnceCell::new(),
            coordinator: OnceCell::new(),
            clone: OnceCell::new(),
            named: OnceCell::new(),
            text: OnceCell::new(),
            messages: OnceCell::new(),
            reads: Cell::new(0),
        }
    }

    // The mirror: `CLONE_MAIN`, else the main checkout of the work tree that `cwd` stands in. The tree is found by walking up for
    // `.git`, which gives the answer of `git rev-parse --show-toplevel` with no process started. The walk starts from the
    // directory's real path, as git's answer is one. A `cwd` that is no directory has no work tree, as `git -C` fails on it: an
    // empty one would otherwise be walked up from the process's own directory.
    // A scratch repository inside a tree is not the project: the project around it answers (`Layout::project_of`).
    pub fn main(&self) -> &Path {
        self.main.get_or_init(|| {
            if let Some(m) = &self.main_seam {
                return PathBuf::from(m);
            }
            let real = std::fs::canonicalize(&self.cwd).ok().filter(|p| p.is_dir());
            let top = real.as_deref().and_then(|r| {
                r.ancestors()
                    .find(|d| d.join(".git").exists())
                    .map(Path::to_path_buf)
            });
            match top {
                // the layout resolver's main checkout; for a `.git` that names no common directory, the tree itself cut at
                // `/.clones/`
                Some(t) => karo_text::layout::Layout::project_of(&t)
                    .or_else(|| karo_text::layout::Layout::of(&t))
                    .filter(|l| l.common().is_dir())
                    .map_or_else(
                        || {
                            t.to_string_lossy()
                                .split("/.clones/")
                                .next()
                                .map_or(t.clone(), PathBuf::from)
                        },
                        |l| l.main_checkout(),
                    ),
                // no work tree: the tree the guard runs from (`karo_text::env`: a test reads its own environment, never the tree that a
                // session exports)
                None => karo_text::env::opt("KARO_GUARD_TREE")
                    .map_or_else(|| PathBuf::from("/karo"), PathBuf::from),
            }
        })
    }

    // The session's clone, or None where it does not resolve: the registry's coordinator tree first, the claim map and the
    // session's name only where the registry names none.
    pub fn clone_dir(&self) -> Option<&Path> {
        self.clone.get_or_init(|| self.resolve()).as_deref()
    }

    // The clone's directory name, which the guard log records as `session_name`, or "" where it does not resolve. Where the
    // registry names the coordinator's tree it is that tree's own name, as [`Session::clone_dir`] follows it there. The two part
    // where a claim map stands and is not UTF-8 or cannot be read: `clone_dir` goes on to the session's name, and this gives the
    // map's own text, or "".
    pub fn name(&self) -> String {
        self.named
            .get_or_init(|| {
                if let Some(c) = self.coordinator() {
                    return c
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                }
                self.claimed_or_named()
            })
            .clone()
    }

    // `name`'s answer where the registry names no coordinator: the claim map's last line, its part after its last `/`, else the
    // clone that the session's name gives. A byte that is not UTF-8 is kept as one character, as Python's `surrogateescape` reads
    // it. A map that stands and cannot be read gives no name.
    fn claimed_or_named(&self) -> String {
        match self.map_entry() {
            MapEntry::Text(raw) => {
                let mut text: &[u8] = raw;
                text = text.strip_suffix(b"\n").unwrap_or(text);
                let line = text.rsplit(|b| *b == b'\n').next().unwrap_or_default();
                let base = line.rsplit(|b| *b == b'/').next().unwrap_or_default();
                let kept: Vec<u8> = base.iter().copied().filter(|b| *b != 0).collect();
                crate::log::surrogate_escaped(&kept)
            }
            MapEntry::Unreadable => String::new(),
            MapEntry::Absent => self
                .canonical()
                .and_then(|c| c.file_name().map(|n| n.to_string_lossy().into_owned()))
                .unwrap_or_default(),
        }
    }

    // The coordinator's tree where the registry names one (`Shape::Layout`), read once and shared by `clone_dir` and `name`; None
    // with no session id, as both answer nothing without one.
    fn coordinator(&self) -> Option<&Path> {
        self.coordinator
            .get_or_init(|| {
                if self.id.is_empty() {
                    return None;
                }
                karo_text::layout::Layout::of(self.main())
                    .filter(|l| l.shape() == karo_text::layout::Shape::Layout)
                    .map(|l| l.coordinator())
            })
            .as_deref()
    }

    // The claim map's entry for this session, read once.
    fn map_entry(&self) -> &MapEntry {
        self.map.get_or_init(|| {
            if self.id.is_empty() {
                return MapEntry::Absent;
            }
            let map = karo_text::session_claims::file(self.main(), &self.id);
            if !map.is_file() {
                return MapEntry::Absent;
            }
            self.reads.set(self.reads.get() + 1);
            std::fs::read(&map).map_or(MapEntry::Unreadable, MapEntry::Text)
        })
    }

    // The transcript's text, read once; None where it cannot be read.
    pub fn transcript_text(&self) -> Option<&str> {
        self.text
            .get_or_init(|| self.read(Path::new(&self.transcript)))
            .as_deref()
    }

    // Every message the GM wrote in this session (`transcript::gm_messages`), read once.
    pub fn gm_messages(&self) -> &[String] {
        self.messages.get_or_init(|| {
            self.transcript_text()
                .map(super::transcript::gm_messages)
                .unwrap_or_default()
        })
    }

    fn read(&self, p: &Path) -> Option<String> {
        self.reads.set(self.reads.get() + 1);
        std::fs::read_to_string(p).ok()
    }

    fn resolve(&self) -> Option<PathBuf> {
        if self.id.is_empty() {
            return None;
        }
        // the registry's word first: where it names the coordinator's tree, a session needs no particular name
        if let Some(c) = self.coordinator() {
            return Some(c.to_path_buf());
        }
        if let MapEntry::Text(raw) = self.map_entry() {
            if let Ok(c) = std::str::from_utf8(raw) {
                return Some(PathBuf::from(c.trim()));
            }
        }
        self.canonical()
    }

    // The clone that the session's name gives: the transcript's last `/rename`, else the sessions json. The claim map is left out,
    // because the clone-sync guard asks which clone the name gives, and a claim must not answer for it.
    pub fn canonical(&self) -> Option<PathBuf> {
        if self.id.is_empty() {
            return None;
        }
        let (name, source) = match self.titled() {
            Found::Name(n) => n,
            Found::Ended => return None,
            Found::Nothing => match self.listed() {
                Found::Name(n) => n,
                Found::Ended | Found::Nothing => return None,
            },
        };
        let name = if source == "derived" || py_text::strip(&name).is_empty() {
            self.main()
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        } else {
            name
        };
        let kept: String = name
            .to_lowercase()
            .chars()
            .filter(|c| {
                c.is_ascii_lowercase() || c.is_ascii_digit() || py_text::is_space(*c) || *c == '-'
            })
            .collect();
        let kebab = py_text::split(&kept).join("-");
        (!kebab.is_empty()).then(|| self.main().join(".clones").join(kebab))
    }

    // The transcript's last `custom-title` record (the session's `/rename`), read from the transcript's END ([`last_title`]).
    fn titled(&self) -> Found {
        self.reads.set(self.reads.get() + 1);
        let path = Path::new(&self.transcript);
        if self.transcript.is_empty() || !path.is_file() {
            return Found::Nothing;
        }
        // a file that stands and cannot be opened, or read, ends the lookup with no name
        std::fs::File::open(path)
            .and_then(|mut f| last_title(&mut f, BLOCK))
            .unwrap_or(Found::Ended)
    }

    // The sessions json that names this session: the files of `glob("*.json")` in the directory's order, a dot file not among them.
    fn listed(&self) -> Found {
        let Ok(entries) = std::fs::read_dir(&self.sessions_dir) else {
            return Found::Nothing;
        };
        for p in entries.filter_map(Result::ok).map(|e| e.path()) {
            let file = p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            if file.starts_with('.') || p.extension().is_none_or(|x| x != "json") {
                continue;
            }
            let Some(d) = self
                .read(&p)
                .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            else {
                continue;
            };
            if !d.is_object() {
                return Found::Ended;
            }
            let ids = ["id", "sessionId", "session_id"]
                .map(|k| d.get(k).and_then(Value::as_str).unwrap_or(""));
            if ids.contains(&self.id.as_str()) {
                let source = d.get("nameSource").and_then(Value::as_str).unwrap_or("");
                return Found::Name((
                    d.get("name").map(named).unwrap_or_default(),
                    source.to_owned(),
                ));
            }
        }
        Found::Nothing
    }
}

// The claim map's entry for a session: no file there, a file that cannot be read, or its bytes.
enum MapEntry {
    Absent,
    Unreadable,
    Text(Vec<u8>),
}

// What a lookup of the session's name found: a name and its source, nothing (the next source is asked), or a record that is no JSON
// object or a transcript that cannot be read, which end the lookup with no name at all.
enum Found {
    Name((String, String)),
    Nothing,
    Ended,
}

// The bytes of a transcript read at a time from its end. GUESS: a `custom-title` record recurred every 56 KB of the transcript
// measured, so one block usually holds the last. Any size reads the same name (the tests sweep it).
const BLOCK: u64 = 64 * 1024;

// The last `custom-title` record of a transcript, read backward a block at a time and stopped at the first line that answers. The
// record stands near the end, and a transcript grows to hundreds of megabytes: read whole, one of 274 MB cost every Edit and Write
// 383 ms.
//
// Lines end as Python's text mode ends them (`\r` too), and only whole lines are decoded: a block's unfinished head waits in
// `later` for the block before it, so a record or a character cut by a block's edge is read whole. The last line counts with no
// newline after it; one still being written parses as no JSON and is passed over.
//
// A line that holds `custom-title` and is JSON but no object ends the lookup with no name where it stands after the last good
// record, or where there is none. One before it is never reached.
fn last_title(file: &mut std::fs::File, block: u64) -> std::io::Result<Found> {
    let ends = |b: &u8| matches!(*b, b'\n' | b'\r');
    let mut at = file.metadata()?.len();
    // the blocks after the one in hand that hold the rest of its last line, the latest read (the earliest in the file) last
    let mut later: Vec<Vec<u8>> = Vec::new();
    while at > 0 {
        let size = block.min(at);
        at -= size;
        let mut buf = vec![0; usize::try_from(size).unwrap_or(usize::MAX)];
        file.seek(SeekFrom::Start(at))?;
        file.read_exact(&mut buf)?;
        let cut = buf.iter().rposition(ends);
        if cut.is_none() && at > 0 {
            // no line ends in this block: all of it is the middle of the line `later` holds the end of
            later.push(buf);
            continue;
        }
        let mut line = buf[cut.map_or(0, |c| c + 1)..].to_vec();
        line.extend(later.drain(..).rev().flatten());
        if let Some(found) = title_line(&line) {
            return Ok(found);
        }
        // the whole lines before it, the last first; the first of them is unfinished unless the file starts here
        let mut parts: Vec<&[u8]> = buf[..cut.unwrap_or(0)].split(ends).collect();
        let head = (at > 0).then(|| parts.remove(0).to_vec());
        if let Some(found) = parts.iter().rev().find_map(|p| title_line(p)) {
            return Ok(found);
        }
        later.extend(head);
    }
    Ok(Found::Nothing)
}

// What one whole line of a transcript says of the session's title: its name where it is a `custom-title` record with one, the
// lookup's end where it holds `custom-title` and is JSON but no object, None for any other line. Only a line holding `custom-title`
// is parsed; a title that is not a string is named by its `str()`.
fn title_line(part: &[u8]) -> Option<Found> {
    let line = String::from_utf8_lossy(part);
    if !line.contains("custom-title") {
        return None;
    }
    let r = serde_json::from_str::<Value>(&line).ok()?;
    if !r.is_object() {
        return Some(Found::Ended);
    }
    let title = r.get("customTitle").map(named).unwrap_or_default();
    (r.get("type").and_then(Value::as_str) == Some("custom-title")
        && !py_text::strip(&title).is_empty())
    .then(|| Found::Name((title, "transcript".to_owned())))
}

// A name as Python's `str(name or "")` writes it: "" for a false value, a string as it is, `str()` of anything else.
fn named(v: &Value) -> String {
    if truthy(v) {
        py_str(v)
    } else {
        String::new()
    }
}

// `HOME`, else `/home/agent`, as the shell's `${HOME:-/home/agent}`. It stands outside the generic `with_env` so that its fallback
// is one line to cover, not one that some instantiation never reaches.
fn home_or_default(home: Option<String>) -> String {
    home.and_then(non_empty)
        .unwrap_or_else(|| "/home/agent".to_owned())
}

// `s`, unless it is empty (an exported but empty seam is no seam).
fn non_empty(s: String) -> Option<String> {
    (!s.is_empty()).then_some(s)
}

#[cfg(test)]
mod tests;
