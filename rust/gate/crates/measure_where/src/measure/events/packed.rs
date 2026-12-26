// One event, packed. A report of a week holds about a million log lines, and a line kept as a JSON object takes over a kilobyte: a hash
// table, a heap block a key and one a value. So a line is kept as one run of bytes, about 70 of them, and each value is read out of it
// when it is asked for.
//
// A field is its key's number in [`KEYS`], a byte saying how its value is written, and the value. Text that many lines repeat (a session, a
// tool, a step, a list of crates) is written once in [`TEXTS`] and named by its number; a time as its milliseconds, where they give its text back exactly;
// and anything else as its JSON. A call's id is such a text: its lines, its run and its command all name it. The two tables are kept to the program's end.

use std::hash::{BuildHasher as _, RandomState};
use std::num::NonZeroU32;
use std::sync::{LazyLock, PoisonError, RwLock};

use l7r_os::log::civil;
use serde_json::{Map, Value};

use super::ts;

// The longest text written to [`TEXTS`]: a longer one is a sentence or a path, which few lines repeat.
// PROCESS: NONE
const SHARED_MAX: usize = 80;
// The keys whose values are one line's or two: written where they stand, since a table entry would cost more than it saves.
const OWN: [&str; 3] = ["log", "why", "inflight"];

// Texts, each written once and named by its number. A week names about half a million, most of them a call's id, so they stand one after
// another in blocks and are found again through a table of their numbers alone.
#[derive(Default)]
struct Texts {
    all: Vec<&'static str>,
    // what is left of the last block
    room: &'static mut [u8],
    // A text's number and one, in the first free place at or after its hash's; 0 is a free place. Never over three quarters full.
    slots: Vec<u32>,
    hash: RandomState,
}

// How many bytes of texts are set aside at once. GUESS, a knob.
// PROCESS: NONE
const BLOCK: usize = 1 << 16;

impl Texts {
    // The number of `text`, else its free place in `slots`; none where there is no table yet.
    fn find(&self, text: &str) -> Result<u64, Option<usize>> {
        let n = self.slots.len();
        if n == 0 {
            return Err(None);
        }
        let mut at = self.hash.hash_one(text) as usize % n;
        loop {
            match self.slots[at] {
                0 => return Err(Some(at)),
                i if self.all[i as usize - 1] == text => return Ok(u64::from(i) - 1),
                _ => at = (at + 1) % n,
            }
        }
    }

    // `text`, which is not there yet, written with the next number.
    fn add(&mut self, text: &str) -> u64 {
        if self.all.len() * 4 >= self.slots.len() * 3 {
            self.slots = vec![0; (self.slots.len() * 2).max(64)];
            for i in 0..self.all.len() {
                self.place(self.all[i], i);
            }
        }
        if self.room.len() < text.len() {
            self.room = Box::leak(vec![0; BLOCK.max(text.len())].into_boxed_slice());
        }
        let (here, rest) = std::mem::take(&mut self.room).split_at_mut(text.len());
        here.copy_from_slice(text.as_bytes());
        self.room = rest;
        let n = self.all.len();
        self.place(text, n);
        self.all.push(std::str::from_utf8(here).unwrap_or_default());
        n as u64
    }

    fn place(&mut self, text: &str, n: usize) {
        if let Err(Some(at)) = self.find(text) {
            self.slots[at] = n as u32 + 1;
        }
    }
}

static KEYS: LazyLock<RwLock<Texts>> = LazyLock::new(RwLock::default);
static TEXTS: LazyLock<RwLock<Texts>> = LazyLock::new(RwLock::default);

// The number of `text` in `table`, none where it was never written there.
fn number(table: &RwLock<Texts>, text: &str) -> Option<u64> {
    let t = table.read().unwrap_or_else(PoisonError::into_inner);
    t.find(text).ok()
}

// The number of `text` in `table`, written there where it is new.
fn numbered(table: &RwLock<Texts>, text: &str) -> u64 {
    if let Some(n) = number(table, text) {
        return n;
    }
    let mut t = table.write().unwrap_or_else(PoisonError::into_inner);
    // another thread may have written it since
    let found = t.find(text);
    found.unwrap_or_else(|_| t.add(text))
}

// The text numbered `n` in `table`.
fn text_at(table: &RwLock<Texts>, n: u64) -> &'static str {
    let t = table.read().unwrap_or_else(PoisonError::into_inner);
    usize::try_from(n)
        .ok()
        .and_then(|n| t.all.get(n).copied())
        .unwrap_or_default()
}

// A text of the events held as its number in [`TEXTS`], for what a report keeps one of for each run: four bytes, where a copy of it took
// about seventy. The empty text has no number.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Word(Option<NonZeroU32>);

impl Word {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        self.0
            .map_or("", |n| text_at(&TEXTS, u64::from(n.get()) - 1))
    }
}

impl From<&str> for Word {
    fn from(text: &str) -> Self {
        if text.is_empty() {
            return Self(None);
        }
        let n = u32::try_from(numbered(&TEXTS, text) + 1).ok();
        Self(n.and_then(NonZeroU32::new))
    }
}

impl From<String> for Word {
    fn from(text: String) -> Self {
        text.as_str().into()
    }
}

impl std::ops::Deref for Word {
    type Target = str;

    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl std::fmt::Debug for Word {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        (**self).fmt(f)
    }
}

impl std::fmt::Display for Word {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self)
    }
}

impl PartialEq<str> for Word {
    fn eq(&self, text: &str) -> bool {
        **self == *text
    }
}

impl PartialEq<&str> for Word {
    fn eq(&self, text: &&str) -> bool {
        **self == **text
    }
}

impl PartialEq<String> for Word {
    fn eq(&self, text: &String) -> bool {
        **self == **text
    }
}

impl PartialEq<Word> for String {
    fn eq(&self, word: &Word) -> bool {
        **self == **word
    }
}

// How a field's value is written.
// PROCESS: NONE
const NULL: u8 = 0;
// PROCESS: NONE
const FALSE: u8 = 1;
// PROCESS: NONE
const TRUE: u8 = 2;
// A text in [`TEXTS`], its number.
// PROCESS: NONE
const SHARED: u8 = 3;
// A text as it stands: its length, then its bytes.
// PROCESS: NONE
const TEXT: u8 = 4;
// `YYYY-MM-DDTHH:MM:SS.mmmZ`: its milliseconds.
// PROCESS: NONE
const MILLIS: u8 = 5;
// `YYYY-MM-DDTHH:MM:SSZ`: its milliseconds.
// PROCESS: NONE
const SECONDS: u8 = 6;
// A whole number from 0 up.
// PROCESS: NONE
const WHOLE: u8 = 7;
// Any other value, its JSON: its length, then its bytes.
// PROCESS: NONE
const JSON: u8 = 8;
// A short list that many lines repeat (a build's list of crates), its number in [`TEXTS`].
// PROCESS: NONE
const SHARED_JSON: u8 = 9;

// `n`, seven bits a byte, the lowest first, each byte but the last with its high bit set.
pub(super) fn put(out: &mut Vec<u8>, mut n: u64) {
    while n >= 0x80 {
        out.push((n & 0x7f) as u8 | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}

fn put_bytes(out: &mut Vec<u8>, tag: u8, bytes: &[u8]) {
    out.push(tag);
    put(out, bytes.len() as u64);
    out.extend_from_slice(bytes);
}

// The time `ms` milliseconds after the epoch, as a log line writes one.
fn time_text(tag: u8, ms: u64) -> String {
    let (y, mo, d, h, mi, s) = civil(ms / 1000);
    if tag == SECONDS {
        format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
    } else {
        let part = ms % 1000;
        format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}.{part:03}Z")
    }
}

// `text` as a time's tag and milliseconds, none where they would not give the very text back.
fn time_of(text: &str) -> Option<(u8, u64)> {
    let tag = match text.len() {
        24 => MILLIS,
        20 => SECONDS,
        _ => return None,
    };
    if !(text.ends_with('Z') && text.as_bytes()[10] == b'T') {
        return None;
    }
    let at = ts(text).ok().filter(|at| *at >= 0.0)?;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "milliseconds since the epoch, after it"
    )]
    let ms = (at * 1000.0).round() as u64;
    (time_text(tag, ms) == text).then_some((tag, ms))
}

// `texts` gives a shared text's number.
fn put_value(out: &mut Vec<u8>, key: &str, v: &Value, texts: &mut dyn FnMut(&str) -> u64) {
    match v {
        Value::Null => out.push(NULL),
        Value::Bool(b) => out.push(if *b { TRUE } else { FALSE }),
        Value::String(t) => {
            if let Some((tag, ms)) = time_of(t) {
                out.push(tag);
                put(out, ms);
            } else if t.len() > SHARED_MAX || OWN.contains(&key) {
                put_bytes(out, TEXT, t.as_bytes());
            } else {
                out.push(SHARED);
                put(out, texts(t));
            }
        }
        Value::Number(n) if n.is_u64() => {
            out.push(WHOLE);
            put(out, n.as_u64().unwrap_or_default());
        }
        v => {
            let json = v.to_string();
            if v.is_array() && json.len() <= SHARED_MAX && !OWN.contains(&key) {
                out.push(SHARED_JSON);
                put(out, texts(&json));
            } else {
                put_bytes(out, JSON, json.as_bytes());
            }
        }
    }
}

// The number of `text` in this process's table of shared texts.
pub(super) fn shared(text: &str) -> u64 {
    numbered(&TEXTS, text)
}

// The number of the key `name` in this process's table of them.
pub(super) fn key(name: &str) -> u64 {
    numbered(&KEYS, name)
}

// The bytes of a line of `fields`, its keys numbered by `keys` and its shared texts by `texts`: this process's own tables for an
// [`Event`], a kept block's for a line written to outlast the process (`super::kept_lines`).
pub(super) fn packed(
    fields: &Map<String, Value>,
    keys: &mut dyn FnMut(&str) -> u64,
    texts: &mut dyn FnMut(&str) -> u64,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(96);
    for (key, v) in fields {
        put(&mut out, keys(key));
        put_value(&mut out, key, v, texts);
    }
    out
}

// The event of `bytes`, a line whose keys and shared texts bear other tables' numbers, which `keys` and `texts` turn into this process's.
pub(super) fn renumbered(
    bytes: &[u8],
    keys: &mut dyn FnMut(u64) -> u64,
    texts: &mut dyn FnMut(u64) -> u64,
) -> Event {
    let mut out = Vec::with_capacity(bytes.len() + 16);
    let mut line = Fields::of(bytes);
    while !line.done() {
        put(&mut out, keys(line.number()));
        let from = line.at;
        match line.value() {
            Packed::Shared(n) => {
                out.push(SHARED);
                put(&mut out, texts(n));
            }
            Packed::SharedJson(n) => {
                out.push(SHARED_JSON);
                put(&mut out, texts(n));
            }
            _ => out.extend_from_slice(&bytes[from..line.at]),
        }
    }
    Event(out.into_boxed_slice())
}

// The time under the key numbered `key` in a line's bytes, as its text; none where it has none written as a time.
pub(super) fn time_in(bytes: &[u8], key: u64) -> Option<String> {
    match Fields::of(bytes).find(|(k, _, _)| *k == key)?.1 {
        Packed::Time(tag, ms) => Some(time_text(tag, ms)),
        _ => None,
    }
}

// The number of the shared text under the key numbered `key` in a line's bytes; none where it has none.
pub(super) fn shared_in(bytes: &[u8], key: u64) -> Option<u64> {
    match Fields::of(bytes).find(|(k, _, _)| *k == key)?.1 {
        Packed::Shared(n) => Some(n),
        _ => None,
    }
}

// A value as it is written in a line's bytes.
#[derive(Clone, Copy)]
pub(super) enum Packed<'a> {
    Plain(u8),
    // its number in [`TEXTS`], looked up only where the value is asked for: a search for one field passes over the others
    Shared(u64),
    Text(&'a str),
    Time(u8, u64),
    Whole(u64),
    Json(&'a [u8]),
    SharedJson(u64),
}

// The fields of a line's bytes, each its key's number, its value, and where it starts and ends.
pub(super) struct Fields<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Fields<'a> {
    pub(super) fn of(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }

    pub(super) fn done(&self) -> bool {
        self.at >= self.bytes.len()
    }

    fn byte(&mut self) -> u8 {
        self.at += 1;
        self.bytes[self.at - 1]
    }

    pub(super) fn number(&mut self) -> u64 {
        let (mut n, mut shift) = (0, 0);
        loop {
            let b = self.byte();
            n |= u64::from(b & 0x7f) << shift;
            if b < 0x80 {
                return n;
            }
            shift += 7;
        }
    }

    pub(super) fn slice(&mut self) -> &'a [u8] {
        let n = self.number() as usize;
        self.at += n;
        &self.bytes[self.at - n..self.at]
    }

    // The value here, its key passed.
    fn value(&mut self) -> Packed<'a> {
        match self.byte() {
            SHARED => Packed::Shared(self.number()),
            TEXT => Packed::Text(std::str::from_utf8(self.slice()).unwrap_or_default()),
            tag @ (MILLIS | SECONDS) => Packed::Time(tag, self.number()),
            WHOLE => Packed::Whole(self.number()),
            JSON => Packed::Json(self.slice()),
            SHARED_JSON => Packed::SharedJson(self.number()),
            tag => Packed::Plain(tag),
        }
    }
}

impl<'a> Iterator for Fields<'a> {
    type Item = (u64, Packed<'a>, (usize, usize));

    fn next(&mut self) -> Option<Self::Item> {
        if self.done() {
            return None;
        }
        let from = self.at;
        let key = self.number();
        let v = self.value();
        Some((key, v, (from, self.at)))
    }
}

impl Packed<'_> {
    fn value(self) -> Value {
        match self {
            Self::Plain(NULL) => Value::Null,
            Self::Plain(tag) => Value::Bool(tag == TRUE),
            Self::Shared(n) => Value::String(text_at(&TEXTS, n).to_owned()),
            Self::Text(t) => Value::String(t.to_owned()),
            Self::Time(tag, ms) => Value::String(time_text(tag, ms)),
            Self::Whole(n) => Value::from(n),
            Self::Json(b) => serde_json::from_slice(b).unwrap_or_default(),
            Self::SharedJson(n) => serde_json::from_str(text_at(&TEXTS, n)).unwrap_or_default(),
        }
    }
}

// One event: the object a log line or a transcript row became, its fields in their order.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Event(Box<[u8]>);

impl Event {
    // Its bytes, for a file that this process reads back ([`super::stored`]).
    pub(super) fn bytes(&self) -> &[u8] {
        &self.0
    }

    pub(super) fn of_bytes(bytes: &[u8]) -> Self {
        Self(bytes.into())
    }

    fn fields(&self) -> Fields<'_> {
        Fields::of(&self.0)
    }

    fn find(&self, key: &str) -> Option<(Packed<'_>, (usize, usize))> {
        let n = number(&KEYS, key)?;
        self.fields()
            .find(|(k, _, _)| *k == n)
            .map(|(_, v, span)| (v, span))
    }

    // The value of `key`, none where the event has no such field.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<Value> {
        self.find(key).map(|(v, _)| v.value())
    }

    // The text of `key` where the event holds it as one, read in place: none where it has no such field, or a time or no text there.
    #[must_use]
    pub fn text(&self, key: &str) -> Option<&str> {
        match self.find(key) {
            Some((Packed::Shared(n), _)) => Some(text_at(&TEXTS, n)),
            Some((Packed::Text(t), _)) => Some(t),
            _ => None,
        }
    }

    // [`Event::text`], as a [`Word`]: the empty one where it has none.
    #[must_use]
    pub fn word(&self, key: &str) -> Word {
        self.text(key).unwrap_or_default().into()
    }

    // Whether the value of `key` is the text `text`; no value is built for the answer.
    #[must_use]
    pub fn is(&self, key: &str, text: &str) -> bool {
        match self.find(key) {
            Some((Packed::Shared(n), _)) => text_at(&TEXTS, n) == text,
            Some((Packed::Text(t), _)) => t == text,
            Some((Packed::Time(tag, ms), _)) => time_text(tag, ms) == text,
            _ => false,
        }
    }

    // The seconds since the epoch of the time under `key`, where it is written as one ([`time_of`]).
    #[must_use]
    pub fn seconds(&self, key: &str) -> Option<f64> {
        match self.find(key) {
            #[expect(
                clippy::cast_precision_loss,
                reason = "microseconds since the epoch, inside f64's exact range: as `ts` reads the text"
            )]
            Some((Packed::Time(_, ms), _)) => Some((ms * 1000) as f64 / 1e6),
            _ => None,
        }
    }

    // `key` set to `v`: in its place where the event has the field, else last.
    pub fn insert(&mut self, key: &str, v: &Value) {
        let (from, to) = self
            .find(key)
            .map_or((self.0.len(), self.0.len()), |(_, span)| span);
        let mut out = Vec::with_capacity(self.0.len() + 16);
        out.extend_from_slice(&self.0[..from]);
        put(&mut out, numbered(&KEYS, key));
        put_value(&mut out, key, v, &mut shared);
        out.extend_from_slice(&self.0[to..]);
        self.0 = out.into_boxed_slice();
    }

    // `key` taken out, the other fields in their order.
    pub fn remove(&mut self, key: &str) {
        if let Some((_, (from, to))) = self.find(key) {
            self.0 = [&self.0[..from], &self.0[to..]].concat().into_boxed_slice();
        }
    }

    // The event as a JSON object.
    #[must_use]
    pub fn object(&self) -> Map<String, Value> {
        self.fields()
            .map(|(k, v, _)| (text_at(&KEYS, k).to_owned(), v.value()))
            .collect()
    }
}

impl From<Map<String, Value>> for Event {
    fn from(fields: Map<String, Value>) -> Self {
        let bytes = packed(&fields, &mut |k| numbered(&KEYS, k), &mut shared);
        Self(bytes.into_boxed_slice())
    }
}

impl std::fmt::Debug for Event {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.object().fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn event(v: &Value) -> Event {
        v.as_object().unwrap().clone().into()
    }

    #[test]
    fn every_kind_of_value_comes_back_as_it_was_written() {
        let long = "x".repeat(SHARED_MAX + 1);
        let v = json!({
            "none": null, "no": false, "yes": true, "sid": "s1", "id": "toolu_1", "said": long, "empty": "",
            "t": "2026-12-23T01:58:20.538Z", "t0": "2026-12-23T01:58:20Z", "zone": "2026-12-23T01:58:20+00:00",
            // as long as a time each, and none of them one that its milliseconds would give back
            "odd": ["2026-12-23 01:58:20.538Z", "2026-12-23T25:58:20.538Z"], "space": "2026-12-23 01:58:20.538Z",
            "hour": "2026-12-23T25:58:20.538Z", "old": "1960-12-23T01:58:20.538Z", "comma": "2026-12-23T01:58:20,538Z",
            "n": 0, "big": u64::MAX, "below": -5, "part": 0.1, "list": [{"id": "b"}], "inflight": [{"id": "b"}], "o": {"k": 300}
        });
        let e = event(&v);
        assert_eq!(Value::Object(e.object()), v);
        assert_eq!(format!("{e:?}"), format!("{:?}", v.as_object().unwrap()));
        for (k, x) in v.as_object().unwrap() {
            assert_eq!(e.get(k).as_ref(), Some(x), "{k}");
        }
        assert_eq!(e.get("a key no line holds"), None);
        assert_eq!(Event::default().get("sid"), None);
    }

    // Red if a text were lost or written twice as the table grows, or one longer than a block were cut.
    #[test]
    fn a_text_is_written_once_however_many_there_are() {
        let table = RwLock::default();
        assert_eq!(number(&table, "0"), None);
        let long = "x".repeat(BLOCK + 1);
        let texts: Vec<String> = (0..20_000).map(|i| i.to_string()).chain([long]).collect();
        for _ in 0..2 {
            for (n, text) in texts.iter().enumerate() {
                assert_eq!(numbered(&table, text), n as u64);
                assert_eq!(text_at(&table, n as u64), text);
            }
        }
        assert_eq!(number(&table, "20000"), None);
    }

    #[test]
    fn a_word_reads_as_the_text_it_was_made_of() {
        let w = Word::from("s1".to_owned());
        assert!(w == "s1" && w == *"s1" && w == "s1".to_owned() && w != Word::from("s2"));
        assert_eq!(format!("{w} {w:?}"), "s1 \"s1\"");
        assert!(Word::from("") == Word::default() && Word::default().is_empty());
        assert_eq!(size_of::<Word>(), 4);
    }

    #[test]
    fn a_field_is_asked_by_its_text_and_by_its_time() {
        let e = event(&json!({"sid": "s1", "id": "i", "t": "2026-12-23T01:58:20.538Z", "n": 5}));
        assert!(e.is("sid", "s1") && e.is("id", "i") && e.is("t", "2026-12-23T01:58:20.538Z"));
        assert!(!e.is("sid", "s2") && !e.is("n", "5") && !e.is("none", ""));
        assert_eq!(e.seconds("t"), ts("2026-12-23T01:58:20.538Z").ok());
        assert_eq!(e.seconds("sid"), None);
        assert_eq!((e.text("sid"), e.text("id")), (Some("s1"), Some("i")));
        assert!(e.word("id") == "i" && e.word("n").is_empty());
        assert_eq!(
            (e.text("t"), e.text("n"), e.text("none")),
            (None, None, None)
        );
    }

    #[test]
    fn a_field_is_set_in_its_place_and_taken_out() {
        let mut e = event(&json!({"sid": "s1", "task": "T1", "t": "2026-12-23T01:58:20Z"}));
        e.insert("task", &json!("T2"));
        e.insert("feature", &json!("499"));
        let said =
            json!({"sid": "s1", "task": "T2", "t": "2026-12-23T01:58:20Z", "feature": "499"});
        assert_eq!(Value::Object(e.object()).to_string(), said.to_string());
        e.remove("task");
        e.remove("task");
        let left = json!({"sid": "s1", "t": "2026-12-23T01:58:20Z", "feature": "499"});
        assert_eq!(e, event(&left));
    }

    #[test]
    fn a_line_of_a_log_takes_a_tenth_of_its_object() {
        // a `Phase` line as `make rust-test` writes one: 13 fields, over a kilobyte as an object
        let e = event(
            &json!({"ev": "Phase", "src": "rust", "step": "build", "t0": "2026-12-23T01:58:20.538Z",
            "t1": "2026-12-23T01:58:28.101Z", "t": "2026-12-23T01:58:28.101Z", "code": 0, "make": "builder-checks",
            "clone": "/diagram/.worktrees/b7", "crates": ["rust/gate/crates/measure_where"], "sid": "6ddc94a3-605e-4bc1-a559-0fba087c7420", "task": "S128", "run": 12}),
        );
        assert!(e.0.len() <= 80, "{} bytes", e.0.len());
    }
}
