// THE LINE'S FORMAT, A TEMPLATE (499 T44; the GM 2026-12-20: "make it so that kind of formatting can be tweaked by config without any
// rust changes needed"; 502 T02, the GM 2026-12-22: "it would be nice if things like if statements and math could be done in the ...
// templating level so that we don't need new tasks in order to experiment with the status line"): the segment's words and order are
// `docs/settings/status-line.jinja` ([`FILE`]), read from the switch home every tree of the clone reads
// (`l7r_lane::tiers::clone_of`, as `switches.json` is), the code filling its named fields alone, each a PLAIN VALUE - a number, a
// flag, a time, a list, or a state's own name, which the template turns into the word a reader sees.
//
// THE SYNTAX IS JINJA'S, by the `minijinja` crate: ifs with `else`, comparisons, arithmetic, loops, `set` and macros. Weighed against
// growing 499 T44's own `{field}` and `[a|b]` syntax (measured 2026-12-22, `rust/Cargo.toml`'s line of it): the crate costs one
// build a target directory, and a language of our own would cost a parser and an evaluator to keep, in a form only this file has.
//
// - A LINE THAT OPENS WITH `#` IS A COMMENT ([`source`]), blanked so that an error's line number stays the file's.
// - THE LAYOUT IS FREE ([`tidy`]): the template stands on as many lines as it reads well on; every run of spaces and line ends
//   prints as one space, none before `,` `;` or `)` nor after `(`.
// - EVERY FIELD HAS A VALUE ([`NAMES`]): 0, false, an empty text or an empty list where there is nothing to say, each false in an `if`,
//   so arithmetic on a field never fails. A NAME THE BUILD DOES NOT HAVE reads as nothing (501 T02: the file is read at `staging`, the
//   build may be older), the tracked file held to [`NAMES`] by its test and a draft by `make status-line` ([`faults`]).
//
// A FILE THAT DOES NOT READ, or fails as it is filled, gives way to THE LAST ONE THAT DID ([`KEPT`], put by each write that read it),
// and with none of those to [`BUILT_IN`]; the line says so after it ([`line`]). No file at all is the built-in one unsaid, as a test's
// clone has none.

use std::collections::BTreeMap;
use std::path::Path;

use minijinja::{Environment, Template};

pub(super) use minijinja::Value;

// The file, under the switch home, that holds the template. NAMED `.jinja` where 499 T44's was `.txt`: a build from before 502 T02 reads
// the old name alone, finds none and shows its built-in format unsaid, where the new syntax would have read to it as a fault.
pub(super) const FILE: &str = "docs/settings/status-line.jinja";

// The last template that read and filled, in the lane's directory of the git common directory.
pub(super) const KEPT: &str = "status-line-kept.jinja";

// The built-in template: the line as the GM's words have it (470 T127 to 499 T44).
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

// The fields a template may name, each filled by `segment.rs`:
// - `builders` the builders active the count bounds, `doc` the light builders, `fix` the builders outside the count (499 T81: the sum of `lr`, `fu`, `cr`, the lane repairs',
//   fix-ups' and correctness-tier repairs' builders, each still a field), `max` the builders the system allows, `empty` the held trees with no builder in them (501 T68), `queued` the run list's tasks queued for one;
// - `promoting_state` an open snapshot's state (`checking`, `finding bad commit`, `rechecking`, `stuck`, `stopped`), empty with none open; `promoting` its
//   hand-ins, 0 beside a state where it carries filings alone (497 T89); `promoting_run` its run, 1 the first; `promoting_since` its
//   H:MM, `promoting_minutes` the minutes since; `promoting_causes` a stuck one's causes, each a `cause`, `repair` and `state`
//   ([`super::stuck::Held::value`]); and `promotion_queued` the hand-ins on `staging` alone after it, or all of them with none open;
// - `promotion_stuck`, `promotion_stuck_repair`, `promotion_stuck_state` what holds promotion with no snapshot open (494 T52): the
//   cause (`ejected change`), its repair and the repair's state (`running`), or `arbiter asked` with no repair;
// - `promotion_rebuilding` the flag of its runner rebuilding its tools (470 T134), `_since` and `_minutes` its start;
// - `main_waits` the flag of main's change waiting on a repair (494 T60), `main_waits_repair` and `main_waits_state` that repair
//   and its state where it is named;
// - `validating`, `validating_run`, `validating_since`, `validating_minutes` the open batch's likewise, `validating_state` its gate's name
//   (`gate`, `rechecking`) or end stage's (`pushing`, `splitting`, `ejecting`), empty where neither runs, `validating_also` the steps running
//   beside it, a list (`review`, `fix-up`, `fix-up check`); `validation_queued` the hand-ins queued; `validation_off` the flag of the switch off (489 T08), `validation_held` of `make lane-hold`, `validation_held_since` its day and time;
//   `validation_stuck`, `validation_stuck_repair`, `validation_stuck_state` the main conflict validation stands for (497 T31);
//   `validation_rebuilding`, `_since`, `_minutes` its runner's rebuild, or a hold of the lane's tree (470 T156);
// - `watchdog_down` the H:MM the coordinator's watchdog has been down since, while the lane runs, or `watchdog_stopped` that of the `make
//   watchdog-stop` that stands (502 T36).
pub(super) const NAMES: [(&str, Kind); 43] = [
    ("builders", Kind::Number),
    ("doc", Kind::Number),
    ("fix", Kind::Number),
    ("lr", Kind::Number),
    ("fu", Kind::Number),
    ("cr", Kind::Number),
    ("max", Kind::Number),
    ("empty", Kind::List),
    ("queued", Kind::Number),
    ("promoting", Kind::Number),
    ("promoting_since", Kind::Text),
    ("promoting_minutes", Kind::Number),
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
];

// The fields' values, every name of [`NAMES`] in it.
#[derive(Debug, Clone)]
pub(super) struct Fields(BTreeMap<&'static str, Value>);

impl Default for Fields {
    fn default() -> Self {
        Self(NAMES.into_iter().map(|(n, k)| (n, k.empty())).collect())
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
    let built_in = || fill(BUILT_IN, fields).unwrap_or_default();
    let Ok(text) = std::fs::read_to_string(home.join(FILE)) else {
        return (built_in(), None);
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
            (last.unwrap_or_else(built_in), Some(note))
        }
    }
}

// `text` put at `kept` by a rename, so that no reader meets half of it. One that could not be put leaves the one before.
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
    for (name, kind) in NAMES {
        match kind {
            Kind::Number => full.set(name, 2),
            Kind::Flag => full.set(name, true),
            Kind::Text => full.set(name, "3:24"),
            Kind::List if name == "promoting_causes" => full.set(name, vec![cause.clone(); 2]),
            Kind::List => full.set(name, vec!["b1", "b2"]),
        }
    }
    let mut out = Vec::new();
    for (name, kind) in NAMES {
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
        let fields = NAMES.map(|(n, _)| n).join(", ");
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
