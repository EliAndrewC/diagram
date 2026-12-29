// The line's words and order are a template, `.settings/status-line.jinja` ([`FILE`]), so that they can be changed with no
// change of the code. Every tree reads the one file in the switch home (`karo_lane_facts::knobs::clone_of`). The code only fills the
// named fields, each with a plain value: a number, a flag, a time, a list, or a state's own name, which the template turns into
// the word a reader sees.
//
// The syntax is Jinja's, by the `minijinja` crate. A small language of our own would need its parser and evaluator kept, in a
// form that only this file has.
//
// - A line that opens with `#` is a comment ([`source`]). It is blanked and not removed, so that an error names the file's own
//   line number.
// - The layout is free ([`tidy`]): the template may stand on as many lines as it reads well on.
// - Every field has a value ([`NAMES`]): 0, false, an empty text or an empty list where there is nothing to say. Each is false in
//   an `if`, and arithmetic on a number never fails. A name that the build does not have reads as nothing, because the file may
//   be newer than the build that reads it. A misspelt name is therefore caught elsewhere: a test checks the tracked file against
//   [`NAMES`], and `make status-line` checks a draft ([`faults`]).
//
// A file that does not read, or that fails as it is filled, gives way to the last one that did ([`KEPT`]), and where there is
// none to [`BUILT_IN`], with a note after the line that says so. With no file at all the built-in template is used and nothing is
// said, as in a test's clone.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::LazyLock;

use minijinja::{Environment, Template};

pub(super) use minijinja::Value;

// PROCESS: STATUS_LINE_SAYS_EACH_ONCE.words_in_template
// The file under the switch home that holds the template.
pub(super) const FILE: &str = ".settings/status-line.jinja";

// The last template that read and filled, in the lane's directory of the git common directory.
pub(super) const KEPT: &str = "status-line-kept.jinja";

// The built-in template, for when no file can be used.
pub(super) const BUILT_IN: &str = include_str!("format/built_in.jinja");

// The template's name in an error, `(in status-line.jinja:12)`.
const NAME: &str = "status-line.jinja";

// What a field holds, and so what it reads as with nothing to say: 0, false, an empty text, an empty list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Number,
    Flag,
    Text,
    List,
}

impl Kind {
    // The value with nothing to say.
    fn empty(self) -> Value {
        match self {
            Self::Number => Value::from(0),
            Self::Flag => Value::from(false),
            Self::Text => Value::from(""),
            Self::List => Value::from(Vec::<Value>::new()),
        }
    }
}

// The fields that a template may name, each filled by `segment.rs`:
//
// - `builders` the builders at work that the count bounds, `doc` the light builders, `fix` the builders outside the count, the
//   sum of `lr`, `fu` and `cr` (of lane repairs, of fix-ups, of correctness-tier repairs), `max` the builders the system allows,
//   `handing_in` and `filing` the held trees with no builder in them whose own hand-in or filing still runs, `waiting` those with
//   neither whose every task `make pool-hold` holds, `asking` those whose builder's question to the session has stood 15 minutes and `asked`
//   those whose question is younger, `empty` the rest and `empty_why` their tasks, each with why nobody works on it, `queued` the tasks that wait for a builder,
//   `designated` whether `make designate` stands, when `queued` counts its work alone,
//   `on_hold` each category of tasks on hold with how many wait for it (`97 research`);
// - `promoting_state` an open snapshot's state (`checking`, `finding bad commit`, `rechecking`, `stuck`, `stopped`), empty with
//   none open; `promoting` its hand-ins, 0 beside a state where it carries filings alone; `promoting_run` its run, 1 the first;
//   `promoting_since` its H:MM and `promoting_minutes` the minutes since; `landed_at` and `landed_minutes` the same of
//   promotion's last move of `develop`, beside an open snapshot; `promoting_causes` a stuck one's causes, each a
//   `cause`, `repair` and `state` ([`super::stuck::Held::value`]); `promotion_queued` the other hand-ins on `staging` alone,
//   which with no snapshot open is all of them;
// - `promotion_stuck`, `promotion_stuck_repair`, `promotion_stuck_state` what holds promotion with no snapshot open: the cause
//   (`ejected change`), its repair and the repair's state, or `arbiter asked` with no repair;
// - `promotion_rebuilding` the flag of its runner rebuilding its tools, `_since` and `_minutes` the start of that;
// - `main_waits` the flag of main's change waiting on a repair, `main_waits_repair` and `main_waits_state` that repair and its
//   state, where one is named;
// - `validating`, `validating_run`, `validating_since`, `validating_minutes` the open batch's likewise; `validating_state` the
//   word of its gate (`gate`, `rechecking`) or its end stage (`pushing`, `splitting`, `ejecting`), empty where neither runs;
//   `validating_also` the steps that run beside it (`review`, `fix-up`, `fix-up check`); `validation_queued` the hand-ins queued;
//   `validation_off` the flag of the switch being off, `validation_held` that of `make lane-hold` and `validation_held_since` its
//   day and time; `validation_stuck`, `validation_stuck_repair`, `validation_stuck_state` the main conflict that validation waits
//   for; `validation_rebuilding`, `_since`, `_minutes` its runner's rebuild, or a hold of the lane's tree;
// - `watchdog_down` the H:MM since when the coordinator's watchdog has been down while the lane runs, or `watchdog_stopped` that
//   of the `make watchdog-stop` that stands;
// - `turns_today` the coordinating session's turns, set only on a day past the bar, `turns_bar` the bar, and `turns_causes` its three
//   largest causes, a list ([`crate::turns`]).
// no setting: `max` here is a field's name, no effort
pub(super) const NAMES: &[(&str, Kind)] = &[
    ("builders", Kind::Number),
    ("doc", Kind::Number),
    ("fix", Kind::Number),
    ("lr", Kind::Number),
    ("fu", Kind::Number),
    ("cr", Kind::Number),
    ("max", Kind::Number),
    ("handing_in", Kind::List),
    ("filing", Kind::List),
    ("waiting", Kind::List),
    ("empty", Kind::List),
    ("empty_why", Kind::List),
    ("asking", Kind::List),
    ("asked", Kind::List),
    ("queued", Kind::Number),
    ("designated", Kind::Flag),
    ("on_hold", Kind::List),
    ("promoting", Kind::Number),
    ("promoting_since", Kind::Text),
    ("promoting_minutes", Kind::Number),
    ("landed_at", Kind::Text),
    ("landed_minutes", Kind::Number),
    ("promoting_state", Kind::Text),
    ("promoting_run", Kind::Number),
    ("promoting_causes", Kind::List),
    ("promotion_queued", Kind::Number),
    ("promotion_stuck", Kind::Text),
    ("promotion_stuck_repair", Kind::Text),
    ("promotion_stuck_state", Kind::Text),
    ("promotion_rebuilding", Kind::Flag),
    ("promotion_rebuilding_since", Kind::Text),
    ("promotion_rebuilding_minutes", Kind::Number),
    ("main_waits", Kind::Flag),
    ("main_waits_repair", Kind::Text),
    ("main_waits_state", Kind::Text),
    ("validating", Kind::Number),
    ("validating_since", Kind::Text),
    ("validating_minutes", Kind::Number),
    ("validating_state", Kind::Text),
    ("validating_run", Kind::Number),
    ("validating_also", Kind::List),
    ("validation_queued", Kind::Number),
    ("validation_off", Kind::Flag),
    ("validation_held", Kind::Flag),
    ("validation_held_since", Kind::Text),
    ("validation_stuck", Kind::Text),
    ("validation_stuck_repair", Kind::Text),
    ("validation_stuck_state", Kind::Text),
    ("validation_rebuilding", Kind::Flag),
    ("validation_rebuilding_since", Kind::Text),
    ("validation_rebuilding_minutes", Kind::Number),
    ("watchdog_down", Kind::Text),
    ("watchdog_stopped", Kind::Text),
    ("turns_today", Kind::Number),
    ("turns_bar", Kind::Number),
    ("turns_causes", Kind::List),
];

// The fields' values, every name of [`NAMES`] in it.
#[derive(Debug, Clone)]
pub(super) struct Fields(BTreeMap<&'static str, Value>);

impl Default for Fields {
    fn default() -> Self {
        Self(NAMES.iter().map(|(n, k)| (*n, k.empty())).collect())
    }
}

impl Fields {
    // `name` set to `value`.
    pub(super) fn set(&mut self, name: &'static str, value: impl Into<Value>) {
        self.0.insert(name, value.into());
    }

    // `name` set to the count `n`.
    pub(super) fn count(&mut self, name: &'static str, n: usize) {
        self.set(name, n);
    }

    // The count `name` holds, 0 where nothing set it.
    pub(super) fn number(&self, name: &str) -> usize {
        let n = self
            .0
            .get(name)
            .and_then(|v| usize::try_from(v.clone()).ok());
        n.unwrap_or_default()
    }

    // The text `name` holds, none where nothing set it.
    pub(super) fn text(&self, name: &str) -> Option<String> {
        self.0.get(name).and_then(|v| v.as_str().map(str::to_owned))
    }

    // The texts of the list `name` holds.
    pub(super) fn list(&self, name: &str) -> Vec<String> {
        let items = self.0.get(name).and_then(|v| v.try_iter().ok());
        items
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect()
    }

    // The fields as the template reads them.
    fn context(&self) -> Value {
        Value::from_pairs(self.0.iter().map(|(n, v)| (*n, v.clone())))
    }
}

// The template of the file's `text`: each `#` line blanked, so that the lines keep their numbers.
fn source(text: &str) -> String {
    let own = |l| {
        if str::starts_with(l, '#') {
            ""
        } else {
            l
        }
    };
    text.lines().map(own).collect::<Vec<_>>().join("\n")
}

// What `read` answers of `text` as a template, or why it does not read.
fn compiled<T>(
    text: &str,
    read: impl FnOnce(&Environment<'_>, &Template<'_, '_>) -> T,
) -> Result<T, String> {
    let source = source(text);
    let env = Environment::new();
    let template = env
        .template_from_named_str(NAME, &source)
        .map_err(|e| e.to_string())?;
    Ok(read(&env, &template))
}

// `template` filled with `fields` as the one line it prints, or why not: it fails, or prints nothing.
fn filled(template: &Template<'_, '_>, fields: &Fields) -> Result<String, String> {
    let said = template
        .render(fields.context())
        .map_err(|e| e.to_string())?;
    let line = tidy(&said);
    if line.is_empty() {
        return Err("it prints nothing".to_owned());
    }
    Ok(line)
}

// `text` as a template filled with `fields`, or why it does not read or fill.
pub(super) fn fill(text: &str, fields: &Fields) -> Result<String, String> {
    compiled(text, |_, t| filled(t, fields))?
}

// PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten
// The built-in template, read once a process. A refresh of the status line draws one line, but a test program draws hundreds, and
// reading the template was the dearest step of each (S2333). One that does not read leaves this empty, which the tests catch.
static BUILT: LazyLock<Environment<'static>> = LazyLock::new(|| {
    static SOURCE: LazyLock<String> = LazyLock::new(|| source(BUILT_IN));
    let mut env = Environment::new();
    let _ = env.add_template(NAME, &SOURCE);
    env
});

// The built-in template's line of `fields`.
fn built_in(fields: &Fields) -> String {
    let template = BUILT.get_template(NAME).ok();
    let line = template.and_then(|t| filled(&t, fields).ok());
    line.unwrap_or_default()
}

// `said` as one line: each run of spaces and line ends one space, none before a `,`, `;` or `)` nor after a `(`.
fn tidy(said: &str) -> String {
    let mut out = String::new();
    for word in said.split_whitespace() {
        if !(out.is_empty() || out.ends_with('(') || word.starts_with([',', ';', ')'])) {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}

// The line of `fields` by the switch home `home`'s template, and the note that says another stands in for a file that does not read:
// the last that did, kept under `common`, or the built-in one; the built-in one unsaid where there is no file.
pub(super) fn line(home: &Path, common: &Path, fields: &Fields) -> (String, Option<String>) {
    let Ok(text) = std::fs::read_to_string(home.join(FILE)) else {
        return (built_in(fields), None);
    };
    let kept = common.join(crate::log::DIR).join(KEPT);
    let before = std::fs::read_to_string(&kept).ok();
    match fill(&text, fields) {
        Ok(line) => {
            if before.as_ref() != Some(&text) {
                keep(&kept, &text);
            }
            (line, None)
        }
        Err(why) => {
            let last = before.and_then(|t| fill(&t, fields).ok());
            let stands = if last.is_some() {
                "the last one that did is used"
            } else {
                "the built-in one is used"
            };
            let note = format!("{FILE} does not read ({why}): {stands}");
            (last.unwrap_or_else(|| built_in(fields)), Some(note))
        }
    }
}

// `text` put at `kept` by a rename, so that no reader meets half of it. An error is ignored, because the template kept earlier
// stays in place.
fn keep(kept: &Path, text: &str) {
    let draft = kept.with_extension(std::process::id().to_string());
    let _ = std::fs::create_dir_all(kept.parent().unwrap_or(Path::new(".")))
        .and_then(|()| std::fs::write(&draft, text))
        .and_then(|()| std::fs::rename(&draft, kept));
}

// The names a state's field takes, for [`samples`]: each value the code gives it.
pub(super) const STATES: [(&str, &[&str]); 5] = [
    (
        "promoting_state",
        &[
            "checking",
            "finding bad commit",
            "rechecking",
            "stuck",
            "stopped",
        ],
    ),
    (
        "validating_state",
        &["gate", "rechecking", "pushing", "splitting", "ejecting"],
    ),
    (
        "promotion_stuck_state",
        &[
            "queued",
            "running",
            "handed in",
            "ended, coordinator alerted",
            "arbiter asked",
        ],
    ),
    ("main_waits_state", REPAIR),
    ("validation_stuck_state", REPAIR),
];

// A repair's states.
const REPAIR: &[&str] = &[
    "queued",
    "running",
    "handed in",
    "ended, coordinator alerted",
];

// Lines a template may be asked to fill, each with its name in an error: no field set, every field set, each field alone, every field
// but each, and each state's value - so an error inside an `if` is met before the lane reaches that state.
fn samples() -> Vec<(String, Fields)> {
    let bare = Fields::default();
    let mut full = Fields::default();
    let cause = Value::from_pairs([
        ("cause", "develop red"),
        ("repair", "r2"),
        ("state", "running"),
    ]);
    for &(name, kind) in NAMES {
        match kind {
            Kind::Number => full.set(name, 2),
            Kind::Flag => full.set(name, true),
            Kind::Text => full.set(name, "3:24"),
            Kind::List if name == "promoting_causes" => full.set(name, vec![cause.clone(); 2]),
            Kind::List => full.set(name, vec!["b1", "b2"]),
        }
    }
    let mut out = Vec::new();
    for &(name, kind) in NAMES {
        let (mut alone, mut without) = (bare.clone(), full.clone());
        alone.set(name, full.0[name].clone());
        without.set(name, kind.empty());
        out.push((format!("with `{name}` alone"), alone));
        out.push((format!("with every field but `{name}`"), without));
    }
    for (name, values) in STATES {
        for value in values {
            for on in [&bare, &full] {
                let mut f = on.clone();
                f.set(name, *value);
                out.push((format!("with `{name}` \"{value}\""), f));
            }
        }
    }
    out.push(("with every field".to_owned(), full));
    out.push(("with no field".to_owned(), bare));
    out
}

// What is wrong with `text` as a template, nothing where it is good: why it does not read, each name no field has, and each error a
// line of [`samples`] meets, said once.
pub(super) fn faults(text: &str) -> Vec<String> {
    let found = compiled(text, |env, template| {
        let given: Vec<&str> = env.globals().map(|(n, _)| n).collect();
        let mut names: Vec<String> = template
            .undeclared_variables(false)
            .into_iter()
            .filter(|n| !given.contains(&n.as_str()) && !NAMES.iter().any(|(k, _)| k == n))
            .collect();
        names.sort();
        let fields = NAMES.iter().map(|(n, _)| *n).collect::<Vec<_>>().join(", ");
        let mut out: Vec<String> = names
            .into_iter()
            .map(|n| format!("no field `{n}` (the fields: {fields})"))
            .collect();
        let mut met: Vec<String> = Vec::new();
        for (with, f) in samples() {
            let Err(why) = filled(template, &f) else {
                continue;
            };
            if !met.contains(&why) {
                out.push(format!("{why}, {with}"));
                met.push(why);
            }
        }
        out
    });
    found.unwrap_or_else(|why| vec![why])
}

#[cfg(test)]
mod tests;
