// The list of the knobs: each one's name, what it takes, its default and what it sets. It is a settings file, `.settings/knobs.json`
// ([`LIST`]), read as the tools run from the tree that holds the knobs' values, so that a knob added or reworded compiles nothing: a
// change of this crate compiles every crate built on it.
//
// `tiers/built_in.json` is compiled in: the names, the values taken and the defaults of the knobs that this crate's code names, with
// no words on what they set. It serves where the tree has no list, as a test's repository and a coordinator's tree that stands behind
// this build have none, and for a name the tree's list lacks. A test holds its rows equal to the tracked list's.

use std::cell::RefCell;
use std::path::Path;
use std::sync::{Arc, LazyLock};

use karo_text::kept_text;
use serde_json::{Map, Value};

use crate::builds_outside;

// The list, under the tree that holds the record.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.row_not_a_constant
pub const LIST: &str = ".settings/knobs.json";

// The sheets of figures a setting's value is judged by, a page a setting or for several that share one, and the general one for a setting with none of its own.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.placed_when_added
pub const SHEETS: &str = ".settings/sheets";

// The rows of the knobs this crate's code names.
pub(super) const BUILT_IN: &str = include_str!("built_in.json");

// The built-in rows, parsed once a process.
static BUILT_IN_ROWS: LazyLock<Arc<Map<String, Value>>> =
    LazyLock::new(|| Arc::new(rows(BUILT_IN).unwrap_or_default()));

// The last text read of a settings file and the rows it gave ([`kept_text`]): a knob is asked many times in one step of a tool.
pub(super) type Last = kept_text::Last<Map<String, Value>>;

thread_local! {
    static LAST: Last = const { RefCell::new(None) };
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
    // `number`: a number, 0 or more, a decimal point allowed.
    Number,
    // `trees`: pool trees by name, a space between, none of them a tool's; or `none`.
    Trees,
    // `folder`: an absolute path.
    Folder,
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
            "number" => Some(Self::Number),
            "trees" => Some(Self::Trees),
            "folder" => Some(Self::Folder),
            _ => None,
        }
    }
}

// Where a setting stands among those that are tuned: a row's `place`.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.placed_when_added
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    // A page under [`SHEETS`], by its name: `sheet` is one of the setting's own, `sheet: <page>` one that several share.
    Sheet(String),
    // `general`: the general sheet.
    General,
    // `never moved: <why>`: moved by nobody to see how it goes, and why.
    Never(String),
}

impl Place {
    // The `place` of the row `name`; none where it has none or one of no such form.
    fn read(name: &str, v: &Value) -> Option<Self> {
        match v.as_str()? {
            "sheet" => Some(Self::Sheet(name.to_owned())),
            "general" => Some(Self::General),
            other => {
                if let Some(page) = other.strip_prefix("sheet:") {
                    let page = page.trim();
                    return target(page).then(|| Self::Sheet(page.to_owned()));
                }
                let why = other.strip_prefix("never moved:")?.trim();
                (!why.is_empty()).then(|| Self::Never(why.to_owned()))
            }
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
    // None for a built-in row, and for a row that owes one.
    pub place: Option<Place>,
    // The command that sets it, where that is not `make tiers SET=`.
    pub set_by: Option<String>,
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
            Takes::Number => "a number, 0 or more (2.5)".to_owned(),
            Takes::Trees => {
                "builders' and runners' trees, a space between (b1 b2 land check check-develop), or none; never the coordinator's"
                    .to_owned()
            }
            Takes::Folder => "a folder's absolute path".to_owned(),
        }
    }

    // How the knob is set, the fix a refusal of its value ends on.
    #[must_use]
    pub fn setting(&self) -> String {
        match &self.set_by {
            Some(command) => command.clone(),
            None => format!("make tiers SET={}=<value> REASON=\"<why>\"", self.name),
        }
    }

    // Where the knob is placed, in words; a row that owes its place says how to give it one.
    #[must_use]
    pub fn placed(&self) -> String {
        match &self.place {
            Some(Place::Sheet(page)) if *page == self.name => {
                format!("judged by its own sheet, {SHEETS}/{page}.md")
            }
            Some(Place::Sheet(page)) => format!("judged by a shared sheet, {SHEETS}/{page}.md"),
            Some(Place::General) => format!("no sheet of its own: judged by {SHEETS}/general.md"),
            Some(Place::Never(why)) => format!("never moved: {why}"),
            None => format!(
                "NO PLACE: give its row of {LIST} a place - sheet, sheet: <page>, general or never moved: <why>"
            ),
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
            Takes::Number => value
                .parse::<f64>()
                .is_ok_and(|n| n.is_finite() && n >= 0.0),
            Takes::Trees => value
                .split(' ')
                .all(|t| target(t) && builds_outside::may_move(t)),
            Takes::Folder => value.len() > 1 && Path::new(value).is_absolute(),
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

// Is `word` a make target's name, or a page's: letters, digits and hyphens, at least one.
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
        let all = LAST.with(|last| kept_text::kept(last, text, with_built_in));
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
            return Err(format!("the {name} row of {LIST} is MALFORMED: it needs takes (a list of words, or seconds, targets, count, whole, number, trees or folder) and default (a string)"));
        };
        Ok(Knob {
            name: name.to_owned(),
            takes,
            default: default.to_owned(),
            sets: row["sets"].as_str().unwrap_or_default().to_owned(),
            place: Place::read(name, &row["place"]),
            set_by: row["set-by"].as_str().map(str::to_owned),
        })
    }
}
