// The record checks a delta owes, decided over plain text: what counts as changed, what each change owes, and each unit's
// fingerprint. It reads the record's text and nothing else; [`crate::record::owed`] reads the repository for it.

use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};
use l7r_base::html_text::unescape;
use l7r_base::py_text::strip;
use l7r_base::sha256;
use l7r_check_rounds::checks::pages::{read_page, words, Page};
use serde_json::{json, Value};

// The record's directory, its questions, and every directory of registry write-ups a check can be owed on.
pub const QUESTIONS: &str = "research/questions";
pub const SOURCE_DIRS: [&str; 2] = [
    "research/sources/010-works-cited",
    "research/sources/040-uncited-works",
];
// The words that open the line `record-owed --unanswered` prints for units answered only at `develop`'s content. The lane's runner
// looks for them in a record gate's refusal, to end a snapshot batch frozen before that content; writer and reader share the one
// string.
pub const AT_DEVELOP: &str = "answered only at develop's content, not this";
// An absence note's own words: it cites no page, so no source-reader round is owed on it.
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.absence_note_unread
const ABSENCE: &str = "no publicly readable source";

// Compiles a pattern the source spells out, which therefore always compiles.
#[must_use]
pub fn re(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static TAG: LazyLock<Regex> = LazyLock::new(|| re(r"<[^>]+>"));
pub static NOTE: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?s)<li data-note="([^"]+)">(.*?)</li>"#));
pub static ORIG_TOKEN: LazyLock<Regex> =
    LazyLock::new(|| re(r#"<span class="orig" data-orig="([^"]+)"></span>"#));
pub static ORIG_STORED: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?s)<li data-orig="([^"]+)">(.*?)</li>"#));
pub static STEM: LazyLock<Regex> = LazyLock::new(|| re(r"^(\d{4})-([^.]+)(\.drawing)?\.html$"));
static CODE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r#"<a href="[^"]*"(?: [^>]*)?>[\t-\r\x1c-\x1f \x85\xa0\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}]*<code>([a-z0-9][a-z0-9-]*)</code>[\t-\r\x1c-\x1f \x85\xa0\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}]*</a>"#,
    )
});
pub static HREF: LazyLock<Regex> = LazyLock::new(|| re(r#"<a href="([^"]+)""#));
pub static PASSAGE: LazyLock<Regex> =
    LazyLock::new(|| re("\"([^\"]+)\"|\u{201c}([^\u{201d}]+)\u{201d}"));
static SENTENCE_END: LazyLock<Regex> = LazyLock::new(|| {
    re("[.!?\u{3002}][\"\u{201d}\u{2019})]*((?: \\[\\^[\\w.-]+\\])*)(?= [A-Z\"\u{201c}(]|$)")
});
static QUOTED: LazyLock<Regex> = LazyLock::new(|| {
    re("\u{300c}([^\u{300c}\u{300d}]+)\u{300d}|\"([^\"]+)\"|\u{201c}([^\u{201d}]+)\u{201d}")
});

// Every match of a pattern of one or two groups, as its group 1 and its group 2, "" for one it has not.
#[must_use]
pub fn pairs_of(pattern: &Regex, text: &str) -> Vec<(String, String)> {
    pattern
        .captures_iter(text)
        .map_while(Result::ok)
        .map(|c| {
            (
                c.get(1).map_or_else(String::new, |g| g.as_str().to_owned()),
                c.get(2).map_or_else(String::new, |g| g.as_str().to_owned()),
            )
        })
        .collect()
}

// A map that keeps the order its keys were first set in, so that what is owed is listed in the record's order.
#[derive(Debug, Clone)]
pub struct Keyed<V> {
    keys: Vec<String>,
    map: HashMap<String, V>,
}

impl<V> Default for Keyed<V> {
    fn default() -> Self {
        Self {
            keys: Vec::new(),
            map: HashMap::new(),
        }
    }
}

impl<V> Keyed<V> {
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&V> {
        self.map.get(key)
    }

    pub fn insert(&mut self, key: String, value: V) {
        if !self.map.contains_key(&key) {
            self.keys.push(key.clone());
        }
        self.map.insert(key, value);
    }

    pub fn extend<I: IntoIterator<Item = (String, V)>>(&mut self, items: I) {
        for (k, v) in items {
            self.insert(k, v);
        }
    }

    #[must_use]
    pub fn contains(&self, key: &str) -> bool {
        self.map.contains_key(key)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &V)> {
        self.keys.iter().map(|k| (k, &self.map[k]))
    }
}

// Each `<li data-<attr>="KEY">BODY</li>` as (KEY, BODY), the same items [`NOTE`] and [`ORIG_STORED`] match. It searches for the
// plain text and uses neither pattern, since trying them byte by byte over whole notes files took a fifth of `make record-owed`'s
// processor time.
fn list_items(open: &str, text: &str) -> Vec<(String, String)> {
    let (mut out, mut at) = (Vec::new(), 0);
    while let Some(found) = text[at..].find(open) {
        let key = at + found + open.len();
        at = key;
        let Some((name, rest)) = text[key..].split_once('"') else {
            break;
        };
        let Some(body) = rest.strip_prefix('>').filter(|_| !name.is_empty()) else {
            continue;
        };
        let Some(end) = body.find("</li>") else {
            break;
        };
        out.push((name.to_owned(), body[..end].to_owned()));
        at = text.len() - body.len() + end;
    }
    out
}

// A notes file's notes, each `(key, body)` as [`NOTE`] finds them.
#[must_use]
pub fn notes_in(text: &str) -> Vec<(String, String)> {
    list_items(r#"<li data-note=""#, text)
}

// An originals file's stored originals, each `(key, text)` as [`ORIG_STORED`] finds them.
#[must_use]
pub fn originals_in(text: &str) -> Vec<(String, String)> {
    list_items(r#"<li data-orig=""#, text)
}

// The fingerprint of `parts`: 16 hex digits, a separator between the parts so that no two lists of them join into one text. The
// answers already recorded hold it, so a change of its form would make every check owed again.
#[must_use]
pub fn digest(parts: &[&str]) -> String {
    sha256::hex(parts.join("\x1f").as_bytes())
        .chars()
        .take(16)
        .collect()
}

fn digest_of<S: AsRef<str>>(parts: &[S]) -> String {
    digest(&parts.iter().map(AsRef::as_ref).collect::<Vec<_>>())
}

// A stored-originals file as a table, the last of a key winning.
#[must_use]
pub fn stored_table(originals: &str) -> HashMap<String, String> {
    originals_in(originals).into_iter().collect()
}

// The notes with their originals put back, token by token.
#[must_use]
pub fn restored<S: std::hash::BuildHasher>(
    notes: &str,
    table: &HashMap<String, String, S>,
) -> String {
    ORIG_TOKEN
        .replace_all(notes, |c: &Captures| {
            table.get(&c[1]).cloned().unwrap_or_default()
        })
        .into_owned()
}

// Each note's words by its key, its originals put back, so that a changed original counts as a changed note.
#[must_use]
pub fn read_notes(notes: &str, originals: &str) -> Keyed<String> {
    let body = restored(notes, &stored_table(originals));
    let mut out = Keyed::default();
    for (key, text) in notes_in(&body) {
        out.insert(key, words(&text));
    }
    out
}

// What `source-reader` reads of a note: the pages it opens and the passages it looks for on them; "" where it quotes nothing it can find.
pub fn reading<S: std::hash::BuildHasher>(
    body: &str,
    originals: &HashMap<String, String, S>,
) -> String {
    let origs: Vec<String> = ORIG_TOKEN
        .captures_iter(body)
        .map_while(Result::ok)
        .map(|c| originals.get(&c[1]).cloned().unwrap_or_default())
        .collect();
    let passages: Vec<String> = if origs.is_empty() {
        let token_free = ORIG_TOKEN.replace_all(body, "");
        let bare = TAG.replace_all(&token_free, "");
        pairs_of(&PASSAGE, &unescape(&bare))
            .into_iter()
            .map(|(a, b)| if a.is_empty() { b } else { a })
            .collect()
    } else {
        origs
    };
    if passages.is_empty() {
        return String::new();
    }
    let mut parts: Vec<String> = pairs_of(&HREF, body).into_iter().map(|p| p.0).collect();
    parts.push("\x1e".to_owned());
    parts.extend(passages.iter().map(|p| words(p)));
    digest_of(&parts)
}

// What one notes file holds: its notes' words, the keys each cites, what `source-reader` reads of each, the URLs each links.
#[derive(Clone)]
pub struct NotesParse {
    notes: Keyed<String>,
    cites: Keyed<Vec<String>>,
    readings: Keyed<String>,
    links: Keyed<Vec<String>>,
}

fn notes_parse(text: &str, originals: &str) -> NotesParse {
    let table = stored_table(originals);
    let (mut cites, mut readings, mut links) =
        (Keyed::default(), Keyed::default(), Keyed::default());
    for (key, body) in notes_in(text) {
        let mut keys: Vec<String> = Vec::new();
        for c in CODE.captures_iter(&body).map_while(Result::ok) {
            if !keys.iter().any(|k| k == &c[1]) {
                keys.push(c[1].to_owned());
            }
        }
        cites.insert(key.clone(), keys);
        readings.insert(key.clone(), reading(&body, &table));
        links.insert(
            key,
            pairs_of(&HREF, &body).into_iter().map(|p| p.0).collect(),
        );
    }
    NotesParse {
        notes: read_notes(text, originals),
        cites,
        readings,
        links,
    }
}

// The subject of a [`STEM`] match: its number, with `.drawing` where it has it.
fn subject_of(c: &Captures) -> String {
    format!(
        "{}{}",
        &c[1],
        if c.get(3).is_some() { ".drawing" } else { "" }
    )
}

// The subject and the slug a file's name holds, or None for a name that is no question page's.
pub fn stem_of(name: &str) -> Option<(String, String)> {
    STEM.captures(name)
        .ok()
        .flatten()
        .map(|c| (subject_of(&c), c[2].to_owned()))
}

// THE PARSES OF A RUN, KEPT BY THEIR TEXT. A run asks for one text more than once, at the merge base and in the tree and again for
// its listing, and nearly every file is the same in both, so each text is parsed once. The parses are kept in memory for the
// process alone, and a text is its own key, so nothing kept is ever stale.
static PAGES: LazyLock<std::sync::Mutex<HashMap<String, Page>>> = LazyLock::new(Default::default);
// A notes file's text and its originals'.
type NotesKey = (String, String);
static NOTES: LazyLock<std::sync::Mutex<HashMap<NotesKey, std::sync::Arc<NotesParse>>>> =
    LazyLock::new(Default::default);
// A kept table holding this many texts is emptied before the next, so that it cannot grow without end. A run reads two revisions of
// the record, far fewer texts than this.
const KEPT: usize = if cfg!(test) { 8 } else { 20_000 };

// The value kept for `key`, or the one `parse` gives, then kept. The table is locked only to look a text up and to keep its parse,
// never while it parses, since the pages are parsed side by side.
fn kept_or<K: std::hash::Hash + Eq, V: Clone>(
    table: &std::sync::Mutex<HashMap<K, V>>,
    key: K,
    parse: impl FnOnce() -> V,
) -> V {
    let lock = || {
        table
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    };
    if let Some(v) = lock().get(&key) {
        return v.clone();
    }
    let value = parse();
    let mut kept = lock();
    if kept.len() >= KEPT {
        kept.clear();
    }
    kept.insert(key, value.clone());
    value
}

// A question page as its checks read it, parsed once a process.
#[must_use]
pub fn page_kept(text: &str) -> Page {
    kept_or(&PAGES, text.to_owned(), || read_page(text))
}

fn notes_kept(text: &str, originals: &str) -> std::sync::Arc<NotesParse> {
    let key = (text.to_owned(), originals.to_owned());
    kept_or(&NOTES, key, || {
        std::sync::Arc::new(notes_parse(text, originals))
    })
}

// The text of the originals file that goes with a notes file's stem, or "".
fn originals_of<'a>(files: &'a Keyed<String>, stem: &str) -> &'a str {
    files
        .get(&format!("{stem}.originals.html"))
        .map_or("", String::as_str)
}

// THE PAGES PARSED SIDE BY SIDE: every question page and notes page given is parsed into the kept tables, dealt round the cores,
// before [`Record::of`] reads them in order. Some callers read the whole record, and its well over a thousand pages take over a
// second on one core.
fn warm(files: &Keyed<String>) {
    let entries: Vec<(&String, &String)> = files.iter().collect();
    // no more threads than there are pages: one started for nothing costs more than a small record's whole parse
    let cores = std::thread::available_parallelism()
        .map_or(1, std::num::NonZero::get)
        .min(entries.len());
    std::thread::scope(|s| {
        for k in 0..cores {
            let entries = &entries;
            s.spawn(move || {
                for (name, text) in entries.iter().skip(k).step_by(cores) {
                    match name.strip_suffix(".notes.html") {
                        Some(stem) => drop(notes_kept(text, originals_of(files, stem))),
                        None => drop(page_kept(text)),
                    }
                }
            });
        }
    });
}

// The record as the checks read it: pages and notes by their subject, write-ups by key.
#[derive(Default)]
pub struct Record {
    pub pages: Keyed<Page>,
    pub notes: Keyed<Keyed<String>>,
    pub slugs: Keyed<String>,
    pub sources: Keyed<String>,
    pub cites: Keyed<Keyed<Vec<String>>>,
    pub readings: Keyed<Keyed<String>>,
    pub links: Keyed<Keyed<Vec<String>>>,
}

impl Record {
    // From each question file's name and text, and each write-up's key and text.
    #[must_use]
    pub fn of(files: &Keyed<String>, sources: &Keyed<String>) -> Self {
        warm(files);
        let mut rec = Self::default();
        for (name, text) in files.iter() {
            if let Some(stem) = name.strip_suffix(".notes.html") {
                if let Some((subject, _)) = stem_of(&format!("{stem}.html")) {
                    let parsed = notes_kept(text, originals_of(files, stem));
                    rec.notes.insert(subject.clone(), parsed.notes.clone());
                    rec.cites.insert(subject.clone(), parsed.cites.clone());
                    rec.readings
                        .insert(subject.clone(), parsed.readings.clone());
                    rec.links.insert(subject, parsed.links.clone());
                }
                continue;
            }
            if let Some((subject, slug)) = stem_of(name) {
                rec.pages.insert(subject.clone(), page_kept(text));
                rec.slugs.insert(subject, slug);
            }
        }
        for (key, text) in sources.iter() {
            rec.sources.insert(key.clone(), words(text));
        }
        rec
    }
}

// A text's 128-bit mark, by two keyed hashes. The whole base is held as marks, since its words would take megabytes in every run.
type Mark = (u64, u64);

fn mark(text: &str) -> Mark {
    let one = |salt: u8| {
        let mut h = std::hash::DefaultHasher::new();
        (salt, text).hash(&mut h);
        h.finish()
    };
    (one(0), one(1))
}

// The marks of one question file: its heading, its blocks' words, its notes' words.
#[derive(Default)]
struct Marks {
    heading: Option<Mark>,
    blocks: Vec<Mark>,
    notes: Vec<Mark>,
}

impl Marks {
    // A page's file, or a notes file with its originals.
    fn of(text: &str, originals: Option<&str>) -> Self {
        if let Some(originals) = originals {
            let notes = read_notes(text, originals);
            return Self {
                notes: notes.iter().map(|(_, w)| mark(w)).collect(),
                ..Self::default()
            };
        }
        let page = read_page(text);
        Self {
            heading: Some(mark(&page.heading)),
            blocks: page.blocks.iter().map(|b| mark(&b.words)).collect(),
            notes: Vec::new(),
        }
    }
}

// A file's marks, kept as [`PAGES`] keeps the parses, but by the marks of its text and its originals: a run asks for the base's
// index again.
type MarksKey = (Mark, Option<Mark>);
static MARKS: LazyLock<std::sync::Mutex<HashMap<MarksKey, std::sync::Arc<Marks>>>> =
    LazyLock::new(Default::default);

fn marks_kept(text: &str, originals: Option<&str>) -> std::sync::Arc<Marks> {
    kept_or(&MARKS, (mark(text), originals.map(mark)), || {
        std::sync::Arc::new(Marks::of(text, originals))
    })
}

// Every heading, block and note's words in a record, by their marks: what "stands nowhere at the base" is asked of.
#[derive(Default)]
pub struct Index {
    headings: HashSet<Mark>,
    blocks: HashSet<Mark>,
    notes: HashSet<Mark>,
}

// How many threads [`Index::read`] reads with. Each holds one page at a time, and the parse is what takes the time.
// PROCESS: GUESS
const READERS: usize = 8;

impl Index {
    // Adds the question files `names`, each a bare file name. Each is read by `text` when its turn comes and let go again, so that
    // only marks are held of the whole base: bundles made at once, each holding the base's words, took some 200 MB apiece.
    pub fn read(&mut self, names: &[String], text: &(dyn Fn(&str) -> String + Sync)) {
        // a test's repositories in memory are its thread's own, and `text` asks them of git
        #[cfg(any(test, feature = "testkit"))]
        let share = l7r_base::testkit::git::sharing();
        let read_part = |k: usize| {
            #[cfg(any(test, feature = "testkit"))]
            share();
            let mut found = Vec::new();
            for name in names.iter().skip(k).step_by(READERS) {
                if name.ends_with(".originals.html") || question_file(name).is_none() {
                    continue;
                }
                let originals = name
                    .strip_suffix(".notes.html")
                    .map(|stem| text(&format!("{stem}.originals.html")));
                found.push(marks_kept(&text(name), originals.as_deref()));
            }
            found
        };
        let read_part = &read_part;
        std::thread::scope(|s| {
            let readers: Vec<_> = (0..READERS)
                .map(|k| s.spawn(move || read_part(k)))
                .collect();
            for reader in readers {
                for m in reader
                    .join()
                    .unwrap_or_else(|e| std::panic::resume_unwind(e))
                {
                    self.headings.extend(m.heading);
                    self.blocks.extend(&m.blocks);
                    self.notes.extend(&m.notes);
                }
            }
        });
    }
}

fn index_of(rec: &Record) -> Index {
    let mut ix = Index::default();
    for (_, page) in rec.pages.iter() {
        ix.headings.insert(mark(&page.heading));
        ix.blocks.extend(page.blocks.iter().map(|b| mark(&b.words)));
    }
    for (_, notes) in rec.notes.iter() {
        ix.notes.extend(notes.iter().map(|(_, v)| mark(v)));
    }
    ix
}

// The question and the slug a question file's name names, whichever of its files it is; None for no question's file.
#[must_use]
pub fn question_file(name: &str) -> Option<(String, String)> {
    let stem = [".notes.html", ".originals.html"]
        .iter()
        .find_map(|end| name.strip_suffix(end));
    let (subject, slug) = match stem {
        Some(stem) => stem_of(&format!("{stem}.html"))?,
        None => stem_of(name)?,
    };
    Some((question(&subject), slug))
}

// The question a subject belongs to: `0094.drawing#k` -> `0094`.
#[must_use]
pub fn question(subject: &str) -> String {
    let head = subject.split('#').next().unwrap_or("");
    head.split('.').next().unwrap_or("").to_owned()
}

// One owed check on one subject: `<check>:<subject>`, with what made it due and its fingerprint.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Unit {
    pub slug: String,
    pub occasion: String,
    pub fingerprint: String,
    pub reading: String,
    // A quote-check note's words and link together (`link_pair`); None for every other unit.
    pub links: Option<String>,
}

impl Unit {
    #[must_use]
    pub fn check(&self) -> &str {
        self.slug
            .split_once(':')
            .map_or(self.slug.as_str(), |p| p.0)
    }

    #[must_use]
    pub fn subject(&self) -> &str {
        self.slug.split_once(':').map_or("", |p| p.1)
    }

    // The unit as JSON; one whose slug has no colon has no `subject`.
    #[must_use]
    pub fn json(&self) -> Value {
        let mut v = json!({
            "slug": self.slug,
            "occasion": self.occasion,
            "fingerprint": self.fingerprint,
            "reading": self.reading,
            "check": self.check(),
        });
        if let (Some(m), Some((_, subject))) = (v.as_object_mut(), self.slug.split_once(':')) {
            m.insert("subject".to_owned(), json!(subject));
        }
        v
    }
}

// What the units owed so far say: the first occasion of each slug, and the slugs owed because a link moved.
#[derive(Default)]
struct Owing {
    out: Vec<(String, String)>,
    seen: HashSet<String>,
    moved: HashSet<String>,
}

impl Owing {
    fn owe(&mut self, slug: String, why: &str) {
        if self.seen.insert(slug.clone()) {
            self.out.push((slug, why.to_owned()));
        }
    }
}

fn notes_of<'a>(rec: &'a Record, stem: &str) -> Option<&'a Keyed<String>> {
    rec.notes.get(stem)
}

// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.change_owes
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.moved_link_owes
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.absence_note_unread
fn owe_page(now: &Record, base: &Record, ix: &Index, stem: &str, page: &Page, owing: &mut Owing) {
    let q = question(stem);
    if !stem.ends_with(".drawing") && !ix.headings.contains(&mark(&page.heading)) {
        owing.owe(format!("intro-check:{q}"), "the heading is new or changed");
    }
    for b in &page.blocks {
        if ix.blocks.contains(&mark(&b.words)) {
            continue;
        }
        owing.owe(format!("record-format:{q}"), "visible words new or changed");
        if b.intro {
            owing.owe(format!("intro-check:{q}"), "the intro is new or changed");
        } else if b.marks.is_empty() {
            owing.owe(
                format!("quote-check:{stem}#unfootnoted"),
                "a block with no note mark changed (an uncited claim?)",
            );
        } else {
            for k in &b.marks {
                owing.owe(
                    format!("quote-check:{stem}#{k}"),
                    "a block carrying this note changed (SUPPORTS)",
                );
            }
        }
    }
    let Some(notes) = notes_of(now, stem) else {
        return;
    };
    let base_links = base.links.get(stem);
    for (k, w) in notes.iter() {
        let is_new = !ix.notes.contains(&mark(w));
        let was = base_links.and_then(|l| l.get(k));
        let is = now.links.get(stem).and_then(|l| l.get(k));
        let link_moved =
            !is_new && notes_of(base, stem).is_some_and(|n| n.contains(k)) && was != is;
        if is_new {
            if !w.contains(ABSENCE) {
                owing.owe(
                    format!("source-reader:{stem}#{k}"),
                    "the note is new or changed",
                );
            }
            owing.owe(
                format!("quote-check:{stem}#{k}"),
                "the note is new or changed",
            );
            owing.owe(format!("record-format:{q}"), "visible words new or changed");
        }
        if link_moved {
            let slug = format!("quote-check:{stem}#{k}");
            owing.owe(
                slug.clone(),
                "the note's link changed (READABLE on the page it now opens)",
            );
            owing.moved.insert(slug);
        }
    }
}

// THE DECISION: every unit `now` owes against `base`, each with its occasion and fingerprint, sorted by slug.
pub fn owed(now: &Record, base: &Record) -> Vec<Unit> {
    owed_against(now, base, &index_of(base))
}

// [`owed`] where `now` and `base` hold only the questions the delta touches, and `ix` the whole base's words. A page the delta
// leaves as the base has it owes nothing, since each of its words stands at the base.
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.words_compared
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.change_owes
pub fn owed_against(now: &Record, base: &Record, ix: &Index) -> Vec<Unit> {
    let mut owing = Owing::default();
    for (stem, page) in now.pages.iter() {
        owe_page(now, base, ix, stem, page, &mut owing);
    }
    let mut held: HashMap<&str, &str> = HashMap::new();
    for (s, _) in now.pages.iter().filter(|(s, _)| !s.ends_with(".drawing")) {
        held.insert(now.slugs.get(s).map_or("", String::as_str), s);
    }
    for (stem, page) in base
        .pages
        .iter()
        .filter(|(s, p)| !s.ends_with(".drawing") && !p.intro().is_empty())
    {
        let slug = base.slugs.get(stem).map_or("", String::as_str);
        if let Some(h) = held.get(slug) {
            if now.pages.get(h).map_or("", Page::intro) != page.intro() {
                owing.owe(
                    format!("intro-check:{}", question(h)),
                    "the intro is removed or changed",
                );
            }
        }
    }
    for (key, w) in now.sources.iter() {
        if base.sources.get(key) != Some(w) {
            owing.owe(
                format!("source-applicability:{key}"),
                "the write-up is new or its visible words changed",
            );
        }
    }
    let mut out: Vec<Unit> = owing
        .out
        .iter()
        .map(|(slug, why)| {
            if owing.moved.contains(slug) && why.starts_with("the note's link changed") {
                let (stem, note) = slug
                    .split_once(':')
                    .map_or(("", ""), |p| p.1.split_once('#').unwrap_or((p.1, "")));
                let mut parts = vec![fingerprint(now, slug), "\x1e".to_owned()];
                if let Some(links) = now.links.get(stem).and_then(|l| l.get(note)) {
                    parts.extend(links.iter().cloned());
                }
                return Unit {
                    slug: slug.clone(),
                    occasion: why.clone(),
                    fingerprint: digest_of(&parts),
                    reading: String::new(),
                    links: link_pair(now, slug),
                };
            }
            Unit {
                slug: slug.clone(),
                occasion: why.clone(),
                fingerprint: fingerprint(now, slug),
                reading: reading_of(now, slug),
                links: link_pair(now, slug),
            }
        })
        .collect();
    out.sort_by(|a, b| a.slug.cmp(&b.slug));
    out
}

// The sentences of a block that carry `[^note]`: what a quote-check of that note judges the quotation against.
pub fn claims_of(block_words: &str, note: &str) -> Vec<String> {
    let (mut out, mut start) = (Vec::new(), 0);
    let mark = format!("[^{note}]");
    for m in SENTENCE_END.find_iter(block_words).map_while(Result::ok) {
        let sentence = strip(&block_words[start..m.end()]);
        if sentence.contains(&mark) {
            out.push(sentence.to_owned());
        }
        start = m.end();
    }
    let tail = strip(&block_words[start..]);
    if tail.contains(&mark) {
        out.push(tail.to_owned());
    }
    out
}

fn note_of<'a>(rec: &'a Record, stem: &str, note: &str) -> &'a str {
    rec.notes
        .get(stem)
        .and_then(|n| n.get(note))
        .map_or("", String::as_str)
}

fn blocks_carrying(rec: &Record, stem: &str, note: &str) -> Vec<String> {
    rec.pages.get(stem).map_or_else(Vec::new, |p| {
        p.blocks
            .iter()
            .filter(|b| b.marks.iter().any(|m| m == note))
            .map(|b| b.words.clone())
            .collect()
    })
}

fn stem_note(subject: &str) -> (&str, &str) {
    subject.split_once('#').unwrap_or((subject, ""))
}

// A unit's `reading`, the narrower words an answer still holds for under another fingerprint; "" for every other check.
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.answer_stands
#[must_use]
pub fn reading_of(rec: &Record, slug: &str) -> String {
    let (check, subject) = slug.split_once(':').unwrap_or(("", ""));
    let (stem, note) = stem_note(subject);
    if check == "quote-check" && note != "unfootnoted" {
        let mut parts = vec![
            "quote-check".to_owned(),
            note_of(rec, stem, note).to_owned(),
        ];
        for w in blocks_carrying(rec, stem, note) {
            parts.extend(claims_of(&w, note));
        }
        return digest_of(&parts);
    }
    if check == "source-reader" {
        return rec
            .readings
            .get(stem)
            .and_then(|r| r.get(note))
            .cloned()
            .unwrap_or_default();
    }
    String::new()
}

// PROCESS: QUOTE_CHECK_SETTLED_BY_OTHER_FIX.quotation_and_claim
// What quote-check judges of a note, and nothing else of it, in two halves joined by `@`: the digest of its quotation, the sources it
// cites and the claim it backs, then the digest of the pages it links ("" where the record has no such note). An answer recorded
// before the links were in the key kept the first half alone, with no `@`.
pub fn quotation_key(rec: &Record, slug: &str) -> String {
    let (stem, note) = stem_note(slug.split_once(':').map_or("", |p| p.1));
    let w = note_of(rec, stem, note);
    let mut parts = vec!["quotation".to_owned()];
    if let Some(keys) = rec.cites.get(stem).and_then(|c| c.get(note)) {
        parts.extend(keys.iter().cloned());
    }
    parts.push("\x1e".to_owned());
    for c in QUOTED.captures_iter(w).map_while(Result::ok) {
        parts.push(
            (1..=3)
                .find_map(|i| c.get(i))
                .map_or_else(String::new, |g| g.as_str().to_owned()),
        );
    }
    parts.push("\x1e".to_owned());
    for b in blocks_carrying(rec, stem, note) {
        parts.extend(claims_of(&b, note));
    }
    format!("{}@{}", digest_of(&parts), links_digest(rec, stem, note))
}

fn links_digest(rec: &Record, stem: &str, note: &str) -> String {
    let links = rec.links.get(stem).and_then(|l| l.get(note));
    links.map_or_else(String::new, |l| digest_of(l))
}

// What a quote-check note's answer read, its link with the words it was read beside: `<reading>@<digest of the pages it links>`; None for a
// unit that is no such note. A link is no word, so no fingerprint but a moved link's own says which page the note opens.
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.moved_link_owes
#[must_use]
pub fn link_pair(rec: &Record, slug: &str) -> Option<String> {
    let (check, subject) = slug.split_once(':')?;
    let (stem, note) = stem_note(subject);
    let links = || links_digest(rec, stem, note);
    (check == "quote-check" && note != "unfootnoted")
        .then(|| format!("{}@{}", reading_of(rec, slug), links()))
}

// The links half of a [`quotation_key`]; None for one kept before the links were in it.
#[must_use]
pub fn links_half(key: &str) -> Option<&str> {
    key.split_once('@').map(|p| p.1)
}

// A hash of exactly the words the unit's check reads.
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.answer_at_words_read
pub fn fingerprint(rec: &Record, slug: &str) -> String {
    let (check, subject) = slug.split_once(':').unwrap_or(("", ""));
    let (stem, note) = stem_note(subject);
    let q = question(subject);
    let empty = Page::default();
    if check == "intro-check" {
        let page = rec.pages.get(&q).unwrap_or(&empty);
        return digest(&[&page.heading, page.intro()]);
    }
    if check == "record-format" {
        let mut parts: Vec<String> = Vec::new();
        for s in [q.clone(), format!("{q}.drawing")] {
            let page = rec.pages.get(&s).unwrap_or(&empty);
            parts.push(page.heading.clone());
            parts.extend(page.blocks.iter().map(|b| b.words.clone()));
            if let Some(notes) = rec.notes.get(&s) {
                let mut kv: Vec<_> = notes.iter().collect();
                kv.sort_by(|a, b| a.0.cmp(b.0));
                parts.extend(kv.iter().map(|(k, v)| format!("{k}={v}")));
            }
        }
        return digest_of(&parts);
    }
    if check == "source-applicability" {
        return digest(&[rec.sources.get(subject).map_or("", String::as_str)]);
    }
    let page = rec.pages.get(stem).unwrap_or(&empty);
    let note_text = note_of(rec, stem, note);
    if check == "source-reader" {
        return digest(&[note_text]);
    }
    if note == "unfootnoted" {
        return digest_of(
            &page
                .blocks
                .iter()
                .filter(|b| b.marks.is_empty() && !b.intro)
                .map(|b| b.words.clone())
                .collect::<Vec<_>>(),
        );
    }
    let mut parts = vec![note_text.to_owned()];
    parts.extend(
        page.blocks
            .iter()
            .filter(|b| b.marks.iter().any(|m| m == note))
            .map(|b| b.words.clone()),
    );
    digest_of(&parts)
}

#[cfg(test)]
mod tests;
