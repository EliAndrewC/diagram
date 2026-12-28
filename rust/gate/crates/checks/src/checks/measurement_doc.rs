// `l7r-gate check measurement-doc [ROOT]`: `docs/process/measurement.md` names every measurement make target and every measurement
// module, and every other Makefile target is recorded as ruled out with its reason.
//
// PROCESS: MEASURING_DESCRIBED_ONCE.one_document, MEASURING_DESCRIBED_ONCE.asked_late
// WHY: the document is kept whole by this check and not by remembering. A measurement target or module added without a word in the
// document fails here, and any other target added fails until `.tooling/logs/measurement-ruled-out.jsonl` records why it reports no figure.
//
// The sets: a Makefile target is a name a line `^[a-z][a-z0-9-]*:` defines, but a `:=` or a `: export` line. The measurement targets are
// rule 1's, a target with a recipe line holding `l7r-gate.sh" measure `, and rule 2's, the targets [`NAMED`]'s
// entries find - a gate subcommand or a script (every target with a recipe line running it) or a target's name - each entry stale, and
// refused, where it finds none. Every other target is on the ruled-out list, whose entries are refused with an empty reason, naming a
// measurement target or naming no target. The modules are the `.rs` files directly in the `src/measure/` of any crate of the gate, found by
// [`modules`] and kept in no list, their submodules not asked.
// "Named" is the document's text - its head and each `.md` part under `docs/process/measurement/` - holding `make <target>`, or the
// module's repository path, as a whole word.
//
// A tree with no measure crate ([`CRATE`]) is not this project's measured tree, and the whole check stands down there: the push also runs
// in the hook suites' fixture repositories (`tests/hooks/test-sync-with-main.sh`), which hold no crate, no document and sometimes a
// Makefile of two targets. It keys on the crate, never the document: where the crate stands, a missing `docs/process/measurement.md` fails.
//
// Known limit: a target wrongly ruled out is caught by no check. This check runs in `make quick` and the push; a run is recorded by
// `usage_log` under `USAGE_LOG_TOOL`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::Outcome;

pub(super) const USAGE_LOG_TOOL: &str = "check-measurement-doc";
const MAKEFILE: &str = "Makefile";
const DOC: &str = "docs/process/measurement.md";
// The document's parts, which keep it within the size bar on a .md: the head lists them, and a target or module may be named in any.
const PARTS: &str = "docs/process/measurement";
// Where a name is looked for, as the problems say it.
const NAMED_IN: &str = "docs/process/measurement.md or its parts under docs/process/measurement/";
const RULED_OUT: &str = l7r_text::logs_dir::RULED_OUT;
// PROCESS: MEASURING_DESCRIBED_ONCE.measured_tree_only
// The measure crate: a tree without it is not the measured tree, and the check stands down.
const CRATE: &str = "rust/gate/crates/measure";
// The gate's crates, any of which may hold measurement modules in its [`MODULES`].
const CRATES: &str = "rust/gate/crates";
const MODULES: &str = "src/measure";
const HERE: &str = "rust/gate/crates/checks/src/checks/measurement_doc.rs";
// PROCESS: MEASURING_DESCRIBED_ONCE.report_named
// Rule 1's recipe pattern.
const RULE_ONE: &str = "l7r-gate.sh\" measure ";
const RULE_ONE_WHY: &str = "rule 1: its recipe runs the gate's measure subcommand";

// An entry of rule 2's list, each kind finding its targets and going stale its own way.
pub(super) enum Entry {
    // A gate subcommand: every target with a recipe line running `l7r-gate.sh" <it>`.
    Subcommand(&'static str),
    // A script: every target with a recipe line holding its path.
    Script(&'static str),
    // A target judged a measurement target whose recipe runs nothing to key on: the target of that name.
    Name(&'static str),
}

// PROCESS: MEASURING_DESCRIBED_ONCE.report_named, MEASURING_DESCRIBED_ONCE.lists_kept_true
// Rule 2's entries: the reports that rule 1's pattern misses.
pub(super) const NAMED: &[Entry] = &[
    Entry::Subcommand("record agent-census"),
    Entry::Subcommand("budget-change sheets"),
    Entry::Subcommand("reviews census"),
    Entry::Subcommand("reviews review-cost"),
    Entry::Subcommand("reviews calibration"),
    Entry::Subcommand("rust test-times"),
    // what each step of a builder cost on a day
    Entry::Name("builder-steps-cost"),
    // the share of the coordinator watchdog's wakes the session acted on
    Entry::Subcommand("lane watchdog report"),
    // the restart reviews by verdict, and how many the session overrode
    Entry::Subcommand("lane restart-reviews"),
    // the session's turns by day and cause, and those that drew a line on the GM's screen
    Entry::Subcommand("lane watchdog turns"),
    Entry::Subcommand("lane watchdog screen-turns"),
    // everything drawn on the GM's screen that they did not ask for
    Entry::Subcommand("lane watchdog screen-drawn"),
    // the share of the starts that passed over a weightier free task
    Entry::Subcommand("lane watchdog passed-over"),
    // a slow run's figures, one for each question asked of it
    Entry::Subcommand("lane watchdog slow-run"),
    // the open tasks counted, by category on hold
    Entry::Subcommand("open-tasks"),
    // the GM's complaints with their numbers, asked of the guard by a recipe that names no verb
    Entry::Name("complaints"),
    // the finished tasks held to their limits, its recipe running the gate from a shell variable
    Entry::Name("pace"),
    // the figures of a process change's looks, its recipe's flag chosen by `COUNT=`
    Entry::Name("process-looks"),
    // a setting's trial judged by its figures, its recipe running the gate from a shell variable
    Entry::Name("trial-look"),
    // what the shipped guard spends on one tool call, its two scripts run from a shell variable
    Entry::Name("call-cost"),
    // whether the changes to a rule count their past cases, the recipe's flag chosen by `COUNT=`
    Entry::Name("past-cases"),
    // whether the sums of the speed-ups hold
    Entry::Subcommand("plan speed-aims"),
    // a gate tool's total instructions at a commit
    Entry::Script("scripts/gates/callgrind.sh"),
];

// What the check found: each problem a line with its fix, and the counts' line.
pub(super) struct Verdict {
    pub problems: Vec<String>,
    pub summary: String,
}

// The Makefile as the check reads it: its targets and each recipe line under the target last named.
#[derive(Default)]
struct Make {
    targets: BTreeSet<String>,
    recipes: Vec<(String, String)>,
}

fn is_rule_line(line: &str) -> Option<&str> {
    let name = line.split(':').next()?;
    let mut chars = name.chars();
    let ok = line.contains(':')
        && chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    ok.then_some(name)
}

fn parse(text: &str) -> Make {
    let mut make = Make::default();
    let mut at: Option<String> = None;
    for line in text.lines() {
        if let Some(name) = is_rule_line(line) {
            at = Some(name.to_owned());
            let after = line[name.len() + 1..].trim_start();
            if !line.contains(":=") && !after.starts_with("export") {
                make.targets.insert(name.to_owned());
            }
        } else if let (Some(t), true) = (&at, line.starts_with('\t')) {
            make.recipes.push((t.clone(), line.to_owned()));
        }
    }
    make
}

fn word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-' || c == '_'
}

// Whether `text` holds `needle` with no word character either side of it.
fn whole(text: &str, needle: &str) -> bool {
    text.match_indices(needle).any(|(i, _)| {
        !text[..i].chars().next_back().is_some_and(word)
            && !text[i + needle.len()..].chars().next().is_some_and(word)
    })
}

impl Make {
    fn running(&self, holds: impl Fn(&str) -> bool) -> BTreeSet<String> {
        self.recipes
            .iter()
            .filter(|(_, line)| holds(line))
            .map(|(t, _)| t.clone())
            .collect()
    }
}

impl Entry {
    fn finds(&self, make: &Make) -> BTreeSet<String> {
        match self {
            Self::Subcommand(s) => make.running(|line| whole(line, &format!("l7r-gate.sh\" {s}"))),
            Self::Script(p) => make.running(|line| line.contains(p)),
            Self::Name(n) => make.targets.iter().filter(|t| t == n).cloned().collect(),
        }
    }

    fn said(&self) -> (&str, &str, &str) {
        match self {
            Self::Subcommand(s) => (
                s,
                "a gate subcommand",
                "no Makefile recipe runs the gate with it",
            ),
            Self::Script(p) => (p, "a script path", "no Makefile recipe runs it"),
            Self::Name(n) => (n, "a target name", "no Makefile target has that name"),
        }
    }

    fn why(&self) -> String {
        match self {
            Self::Subcommand(s) => format!("rule 2: its recipe runs the gate subcommand `{s}`"),
            Self::Script(p) => format!("rule 2: its recipe runs the script `{p}`"),
            Self::Name(_) => "rule 2: a target entered by its name".to_owned(),
        }
    }
}

// PROCESS: MEASURING_DESCRIBED_ONCE.others_ruled_out, MEASURING_DESCRIBED_ONCE.lists_kept_true
// The ruled-out list's targets, and each malformed or contradicting line refused.
fn ruled_out(
    text: &str,
    make: &Make,
    required: &BTreeMap<String, String>,
    problems: &mut Vec<String>,
) -> BTreeSet<String> {
    let mut listed = BTreeSet::new();
    for (n, line) in text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
    {
        let at = format!("{RULED_OUT}:{}", n + 1);
        let v: Value = serde_json::from_str(line).unwrap_or(Value::Null);
        let (Some(target), Some(reason)) = (v["target"].as_str(), v["reason"].as_str()) else {
            problems.push(format!("{at}: not a JSON object with a string `target` and `reason` - write {{\"target\": \"<name>\", \"reason\": \"<why>\"}}"));
            continue;
        };
        if !listed.insert(target.to_owned()) {
            problems.push(format!("{at}: `{target}` is listed twice - drop this line"));
        } else if reason.trim().is_empty() {
            problems.push(format!("{at}: `{target}` has an empty reason - say why it reports no figure of the project's or the engine's work"));
        } else if let Some(why) = required.get(target) {
            problems.push(format!("{at}: `{target}` is a measurement target ({why}), so it cannot be ruled out - drop this line"));
        } else if !make.targets.contains(target) {
            problems.push(format!(
                "{at}: `{target}` names no Makefile target - drop this line"
            ));
        }
    }
    listed
}

// The head's text and, after it, each `.md` part under [`PARTS`] in name order, a newline between so no word joins across a file.
fn with_parts(root: &Path, mut doc: String) -> String {
    let mut parts: Vec<PathBuf> = std::fs::read_dir(root.join(PARTS))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .collect();
    parts.sort();
    for part in parts {
        doc.push('\n');
        doc.push_str(&std::fs::read_to_string(part).unwrap_or_default());
    }
    doc
}

// PROCESS: MEASURING_DESCRIBED_ONCE.module_named
// Every measurement module's repository path, in order. WHY the crates are read and not listed: a list by hand missed three crates that
// held such modules, and nothing said so (S72).
fn modules(root: &Path) -> Vec<String> {
    let names = |dir: &str| -> Vec<String> {
        std::fs::read_dir(root.join(dir))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect()
    };
    let mut found: Vec<String> = names(CRATES)
        .into_iter()
        .map(|krate| format!("{CRATES}/{krate}/{MODULES}"))
        .flat_map(|dir| names(&dir).into_iter().map(move |n| format!("{dir}/{n}")))
        .filter(|m| Path::new(m).extension().is_some_and(|x| x == "rs") && root.join(m).is_file())
        .collect();
    found.sort();
    found
}

// The check over the tree at `root`, rule 2 by `named`.
pub(super) fn judge(root: &Path, named: &[Entry]) -> Verdict {
    let read = |p: &str| std::fs::read_to_string(root.join(p)).ok();
    if !root.join(CRATE).is_dir() {
        return Verdict {
            problems: Vec::new(),
            summary: format!("no {CRATE}: not the measured tree, nothing to check"),
        };
    }
    let mut problems = Vec::new();
    let make = l7r_text::makefile::text(root).ok().map_or_else(
        || {
            problems.push(format!(
                "{MAKEFILE} cannot be read - the check reads its targets there"
            ));
            Make::default()
        },
        |t| parse(&t),
    );
    let doc = read(DOC).unwrap_or_else(|| {
        problems.push(format!("{DOC} cannot be read - the measurement document the check holds the targets and modules to"));
        String::new()
    });
    let doc = with_parts(root, doc);
    let mut required: BTreeMap<String, String> = make
        .running(|line| line.contains(RULE_ONE))
        .into_iter()
        .map(|t| (t, RULE_ONE_WHY.to_owned()))
        .collect();
    let by_one = required.len();
    for entry in named {
        let found = entry.finds(&make);
        if found.is_empty() {
            let (v, kind, how) = entry.said();
            problems.push(format!("rule 2's entry `{v}` ({kind}) is stale: {how} - drop or re-key it in NAMED, {HERE}"));
        }
        for t in found {
            required.entry(t).or_insert_with(|| entry.why());
        }
    }
    for (t, why) in &required {
        if !whole(&doc, &format!("make {t}")) {
            problems.push(format!(
                "`make {t}` ({why}) is not named in {NAMED_IN} - add its line to section 6"
            ));
        }
    }
    let modules = modules(root);
    if modules.is_empty() {
        problems.push(format!(
            "no crate under {CRATES} holds a module in its {MODULES} - re-point MODULES in {HERE}"
        ));
    }
    for m in modules.iter().filter(|m| !whole(&doc, m)) {
        problems.push(format!("{m} is not named in {NAMED_IN} - name it by that path in the reference table, or in its report's line"));
    }
    let listed = ruled_out(
        &read(RULED_OUT).unwrap_or_default(),
        &make,
        &required,
        &mut problems,
    );
    for t in make
        .targets
        .iter()
        .filter(|t| !required.contains_key(*t) && !listed.contains(*t))
    {
        problems.push(format!("Makefile target `{t}` is neither a measurement target nor ruled out - if its help line says it reports a figure of the project's or the engine's work, enter it in NAMED ({HERE}, by the gate subcommand or script its recipe runs, else by its name) and give it a line in {DOC}'s section 6 (its part is listed there); else add {{\"target\": \"{t}\", \"reason\": \"<why it reports no figure>\"}} to {RULED_OUT}"));
    }
    let summary = format!(
        "{} measurement targets named ({by_one} by rule 1, {} by rule 2), {} modules named, {} targets ruled out",
        required.len(),
        required.len() - by_one,
        modules.len(),
        listed.len(),
    );
    Verdict { problems, summary }
}

// `l7r-gate check measurement-doc [ROOT]`, rule 2 by `named`.
pub(super) fn cli(args: &[String], named: &[Entry]) -> Outcome {
    if args.len() > 1 || args.first().is_some_and(|a| a.starts_with("--")) {
        return Outcome::usage("usage: l7r-gate check measurement-doc [ROOT]\n");
    }
    let root = PathBuf::from(args.first().map_or(".", String::as_str));
    let v = judge(&root, named);
    if v.problems.is_empty() {
        return Outcome::out(format!("check-measurement-doc: clean - {}\n", v.summary));
    }
    let n = v.problems.len();
    let mut said = String::new();
    for p in &v.problems {
        let _ = writeln!(said, "check-measurement-doc: {p}");
    }
    let _ = writeln!(
        said,
        "check-measurement-doc: {n} problem{}; {}",
        if n == 1 { "" } else { "s" },
        v.summary
    );
    Outcome::refuse(said)
}

// The check as a scan of the tree (`tree_scans.rs`), where the measured tree must be there to judge.
pub(super) fn scan(root: &Path) -> Vec<String> {
    let mut problems = judge(root, NAMED).problems;
    if !root.join(CRATE).is_dir() {
        problems.push(format!("{CRATE} is gone, so no measurement was judged - re-point CRATE in {HERE} at the measures' crate"));
    }
    problems
}

#[cfg(test)]
mod tests;
