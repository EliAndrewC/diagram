// The list of the knobs: each one's name, what it takes, its default and what it sets. It is a settings file, `docs/settings/knobs.json`
// ([`LIST`]), read as the tools run from the tree that holds the knobs' values, so that a knob added or reworded compiles nothing: a
// change of this crate compiles every crate built on it.
//
// `tiers/built_in.json` is compiled in: the names, the values taken and the defaults of the knobs that this crate's code names, with
// no words on what they set. It serves where the tree has no list, as a test's repository and a coordinator's tree that stands behind
// this build have none, and for a name the tree's list lacks. A test holds its rows equal to the tracked list's.

use std::cell::RefCell;
use std::path::Path;
use std::sync::{Arc, LazyLock};

use serde_json::{Map, Value};

// The list, under the tree that holds the record.
pub const LIST: &str = "docs/settings/knobs.json";

// The rows of the knobs this crate's code names.
pub(super) const BUILT_IN: &str = include_str!("built_in.json");

// The built-in rows, parsed once a process.
static BUILT_IN_ROWS: LazyLock<Arc<Map<String, Value>>> =
    LazyLock::new(|| Arc::new(rows(BUILT_IN).unwrap_or_default()));

// The last text read of a settings file and the rows it gave, one a thread. A knob is asked many times in one step of a tool, and the
// file seldom changes between two of them. The whole text is the key, and the file is read at every call, so a change is seen at once.
pub(super) type Last = RefCell<Option<(String, Arc<Map<String, Value>>)>>;

thread_local! {
    static LAST: Last = const { RefCell::new(None) };
}

// The rows of `text`: the ones `last` keeps where it is the same text, else what `parse` gives, kept in their place. None, and
// nothing new kept, where it does not parse.
pub(super) fn kept(
    last: &Last,
    text: String,
    parse: impl FnOnce(&str) -> Option<Map<String, Value>>,
) -> Option<Arc<Map<String, Value>>> {
    if let Some((_, rows)) = last.borrow().as_ref().filter(|(was, _)| *was == text) {
        return Some(Arc::clone(rows));
    }
    let rows = Arc::new(parse(&text)?);
    *last.borrow_mut() = Some((text, Arc::clone(&rows)));
    Some(rows)
}

// What a knob takes: a row's `takes`, a list of words or the name of a kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Takes {
    // One of these words.
    Words(Vec<String>),
    // `seconds`: a whole number of seconds.
    Seconds,
    // `targets`: make targets, in order, a space between.
    Targets,
    // `count`: a whole number, at least one.
    Count,
    // `whole`: a whole number, 0 or more.
    Whole,
}

impl Takes {
    // A row's `takes`; none where it is no list of words and no kind this build knows.
    fn read(v: &Value) -> Option<Self> {
        if let Some(words) = v.as_array() {
            let words: Option<Vec<String>> = words
                .iter()
                .map(|w| w.as_str().map(str::to_owned))
                .collect();
            return words.filter(|w| !w.is_empty()).map(Self::Words);
        }
        match v.as_str()? {
            "seconds" => Some(Self::Seconds),
            "targets" => Some(Self::Targets),
            "count" => Some(Self::Count),
            "whole" => Some(Self::Whole),
            _ => None,
        }
    }
}

// One knob of the record: its name (the file's key), what it takes, where it starts and what it sets, which is empty for a row read
// from the built-in list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Knob {
    pub name: String,
    pub takes: Takes,
    pub default: String,
    pub sets: String,
}

impl Knob {
    // The knob's values in words: its list, or what kind of value it takes.
    #[must_use]
    pub fn values(&self) -> String {
        match &self.takes {
            Takes::Words(words) => words.join(", "),
            Takes::Seconds => "a whole number of seconds".to_owned(),
            Takes::Targets => "make targets, a space between (rust-test hooks-test)".to_owned(),
            Takes::Count => "a whole number, at least 1".to_owned(),
            Takes::Whole => "a whole number, 0 or more".to_owned(),
        }
    }

    // `value` as the knob takes it, else the refusal naming its values.
    //
    // # Errors
    // A value the knob does not take, in words that list what it takes.
    pub fn takes(&self, value: &str) -> Result<(), String> {
        let fits = match &self.takes {
            Takes::Words(words) => words.iter().any(|w| w == value),
            Takes::Seconds | Takes::Whole => value.parse::<u64>().is_ok(),
            Takes::Targets => !value.is_empty() && value.split(' ').all(target),
            Takes::Count => value.parse::<usize>().is_ok_and(|n| n >= 1),
        };
        if fits {
            return Ok(());
        }
        Err(format!(
            "{} takes {}, not {value:?}",
            self.name,
            self.values()
        ))
    }
}

// Is `word` a make target's name: letters, digits and hyphens, at least one.
fn target(word: &str) -> bool {
    !word.is_empty() && word.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

// The list's text as rows by name; none where it is no JSON object.
pub(super) fn rows(text: &str) -> Option<Map<String, Value>> {
    serde_json::from_str(text).ok()
}

// The rows of a tree's list, then the built-in rows it lacks.
fn with_built_in(text: &str) -> Option<Map<String, Value>> {
    let mut all = rows(text)?;
    for (name, row) in BUILT_IN_ROWS.iter() {
        if !all.contains_key(name) {
            all.insert(name.clone(), row.clone());
        }
    }
    Some(all)
}

// The knobs of one tree: its list's rows in their order, then the built-in rows it lacks.
pub struct Knobs(pub(super) Arc<Map<String, Value>>);

impl Knobs {
    // The knobs the tree `clone` lists.
    //
    // # Errors
    // A list that is no JSON object, its file named.
    pub fn of(clone: &Path) -> Result<Self, String> {
        let path = clone.join(LIST);
        let Ok(text) = std::fs::read_to_string(&path) else {
            return Ok(Self(Arc::clone(&BUILT_IN_ROWS)));
        };
        let all = LAST.with(|last| kept(last, text, with_built_in));
        all.map(Self).ok_or_else(|| {
            format!(
                "{} is MALFORMED (no JSON object), so no knob reads: mend it",
                path.display()
            )
        })
    }

    // Every knob's name, in the list's order.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }

    // Is `name` a knob of the list.
    #[must_use]
    pub fn has(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    // The knob `name`.
    //
    // # Errors
    // A name the list does not hold, in words that list the ones it does; a row that does not read.
    pub fn knob(&self, name: &str) -> Result<Knob, String> {
        let Some(row) = self.0.get(name) else {
            return Err(format!(
                "no knob {name:?}: the knobs are {}",
                self.names().collect::<Vec<_>>().join(", ")
            ));
        };
        let (Some(takes), Some(default)) = (Takes::read(&row["takes"]), row["default"].as_str())
        else {
            return Err(format!("the {name} row of {LIST} is MALFORMED: it needs takes (a list of words, or seconds, targets, count or whole) and default (a string)"));
        };
        Ok(Knob {
            name: name.to_owned(),
            takes,
            default: default.to_owned(),
            sets: row["sets"].as_str().unwrap_or_default().to_owned(),
        })
    }
}
