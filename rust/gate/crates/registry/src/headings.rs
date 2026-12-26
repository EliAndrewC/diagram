// Every feature class's `Entry:` names research questions that exist.
//
// A broken one is refused, not only reported, because a class pointing at a question that is not there is never right, and nothing else
// would show it: `sources::research_questions` silently drops such a question, and the References tab is empty on every map that has the
// kind. `research/CLAUDE.md` asks whoever renames a question to mend the entries that point at it, and this check holds them to it. It runs
// at the push, because a change of research pages alone owes no gate.
//
// The one entry that may name no question is a section deliberately not written, `(no dedicated entry - recorded as silent)`. It is
// recognized by those words ([`SILENT`]) and never by the absence of a match, so a broken pointer and a declared silence cannot be
// confused, and `make audit` lists every entry that has them ([`silent_listing`]).
//
// Both registries are checked, the hamlet's first. A hamlet kind is named by its bare key and a building-map kind as
// `sheet/<slug of the key>`, because the two share four keys: `burial-ground`, `garden`, `notice-board` and `well`.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_research::pyre::py;
use l7r_gate_research::sources::entry_fragments;
use l7r_gate_research::Result;

use crate::about::{classes, compound_classes, slug, FeatureClass};
use crate::kinds::SHEET_REGISTRY;

// The name `usage_log` (the gate's `log usage`) records this check's runs under.
pub const USAGE_LOG_TOOL: &str = "check-entry-headings";

// The words of a declared silence.
// PROCESS: MODAL_ENTRY_DRIFT_CHECKED.silence_declared
pub static SILENT: LazyLock<Regex> =
    LazyLock::new(|| py(r"(?i)\(no dedicated entry\s*-\s*recorded as silent\)"));

// The record's questions, from the tree's root.
const QUESTIONS: &str = "research/questions";

// The fragments an entry names that the record does not hold - or the entry itself, when it names none.
#[must_use]
pub fn unresolved(root: &Path, entry: &str) -> Vec<String> {
    let named = entry_fragments(entry);
    if named.is_empty() {
        return vec![entry.to_owned()];
    }
    named
        .into_iter()
        .filter(|n| !root.join(QUESTIONS).join(n).is_file())
        .map(|n| format!("{QUESTIONS}/{n}"))
        .collect()
}

// The hamlet's kinds and the sheet's, each with the name the check gives it.
pub(crate) type Blocks = [Vec<(String, FeatureClass)>; 2];

// Both registries' kinds ([`named`]), or None where this tree has no engine, as in a repository the push's tests build: there is nothing
// there to be right or wrong about, so the check passes.
//
// # Errors
// A kind's modal file missing or refused, the hamlet registry's first.
fn loaded(root: &Path) -> Result<Option<Blocks>> {
    if !root.join(l7r_text::map_data::DIR).is_dir() {
        return Ok(None);
    }
    Ok(Some(named(root)?))
}

// Both registries' kinds under the names a report gives them: the hamlet's by their bare key and the sheet's as `sheet/<slug>`, each block sorted by key.
pub(crate) fn named(root: &Path) -> Result<Blocks> {
    let block = |mut kinds: Vec<FeatureClass>, name: &dyn Fn(&str) -> String| {
        kinds.sort_by(|a, b| a.key.cmp(&b.key));
        kinds
            .into_iter()
            .map(|fc| (name(&fc.key), fc))
            .collect::<Vec<_>>()
    };
    let hamlet = block(classes(root)?, &str::to_owned);
    let sheet = block(compound_classes(root)?, &|key| {
        format!("{}/{}", SHEET_REGISTRY.dir, slug(key))
    });
    Ok([hamlet, sheet])
}

// Every class whose `Entry:` names a question the record does not hold, or names none, and is not a declared silence.
//
// # Errors
// The registry not loading.
// PROCESS: MODAL_ENTRY_DRIFT_CHECKED.entry_resolves
pub fn broken(root: &Path) -> Result<Vec<String>> {
    let Some(all) = loaded(root)? else {
        return Ok(Vec::new());
    };
    let mut bad = Vec::new();
    for (name, fc) in all.into_iter().flatten() {
        if SILENT.is_match(&fc.entry).unwrap_or(false) {
            continue;
        }
        let missing = unresolved(root, &fc.entry);
        if !missing.is_empty() {
            bad.push(format!("{name}: Entry names {}", missing.join(", ")));
        }
    }
    Ok(bad)
}

// Proves the check still bites: it names a question that does not exist, stays quiet on a real one, and takes no broken pointer for a
// declared silence. The pointers it must not resolve are built from parts, so that the research-pointer check does not read them here as
// real ones.
// PROCESS: MODAL_ENTRY_DRIFT_CHECKED.selftest_first
fn selftest(root: &Path) -> Result<std::result::Result<String, String>> {
    let real = "research/questions/0023-the-dike-pond-hamlet-its-houses-boats-and-manure-jars.html";
    let silence = format!(
        "research/contents.json#fields ({} - recorded as silent)",
        "no dedicated entry"
    );
    let missing = format!("{QUESTIONS}/{}-a-question-that-does-not-exist.html", "0999");
    let retired = format!(
        "research/contents.json#{} - 'a page and a heading, the form retired by feature 301'",
        "field-archetypes"
    );
    let silent = |t: &str| SILENT.is_match(t).unwrap_or(false);
    // these three always run: telling a declared silence from a broken pointer needs no engine
    let mut checks = vec![
        (silent(&silence), "the declared silence must be recognized"),
        (
            !silent(real),
            "a real entry must not read as a declared silence",
        ),
        (
            !silent(&format!("{QUESTIONS}/{}-not-there.html", "0999")),
            "a broken pointer must not read as a declared silence",
        ),
    ];
    let engine = loaded(root)?.is_some();
    if engine {
        checks.extend([
            (
                unresolved(root, real).is_empty(),
                "the checker cannot see a question that exists - its matching surface is dead",
            ),
            (
                !unresolved(root, &missing).is_empty(),
                "a broken pointer must be named",
            ),
            (
                !unresolved(root, &retired).is_empty(),
                "an entry naming no fragment is broken",
            ),
        ]);
    }
    Ok(match checks.iter().find(|(ok, _)| !ok) {
        Some((_, why)) => Err((*why).to_owned()),
        None if engine => Ok("check-entry-headings selftest ok\n".to_owned()),
        None => Ok("check-entry-headings selftest ok (form only - no diagram skill in this tree to resolve against)\n".to_owned()),
    })
}

// `l7r-gate check entry-headings [ROOT] | --selftest`: exit 1 naming each broken entry; a failed self-test exits 1 with its reason. The
// second value says whether the run is recorded in the usage log: one whose registry did not load, or whose self-test failed, is not.
#[must_use]
pub fn cli(args: &[String], tool_root: &Path) -> (l7r_gate_core::Reply, bool) {
    let reply = |stdout: String, stderr: String, code: i32| l7r_gate_core::Reply {
        stdout,
        stderr,
        code,
    };
    let crashed = |e: l7r_gate_research::Error| {
        (
            reply(String::new(), format!("{}: {}\n", e.kind, e.message), 1),
            false,
        )
    };
    if args.first().map(String::as_str) == Some("--selftest") {
        return match selftest(tool_root) {
            Ok(Ok(said)) => (reply(said, String::new(), 0), true),
            Ok(Err(why)) => (
                reply(String::new(), format!("AssertionError: {why}\n"), 1),
                false,
            ),
            Err(e) => crashed(e),
        };
    }
    let root = l7r_gate_research::resolve(Path::new(args.first().map_or(".", String::as_str)));
    match broken(&root) {
        Ok(bad) if bad.is_empty() => (reply(String::new(), String::new(), 0), true),
        Ok(bad) => {
            let mut err =
                "a class entry names a research question the record does not hold:\n".to_owned();
            for line in bad {
                let _ = writeln!(err, "  {line}");
            }
            err.push_str("\nRename an anchor and you owe its inbound links - `research/CLAUDE.md` says so and this is what\nchecks it. Fix the `Entry:` tag (`make fragment-move` rewrites it for you), or restore the question. A section deliberately not written is written\nas `research/contents.json#<section> (no dedicated entry - recorded as silent)`.\n");
            (reply(String::new(), err, 1), true)
        }
        Err(e) => crashed(e),
    }
}

// What `make audit` lists of the declared silences: each hamlet class that has one, with their count, then the building-map kinds' the same
// way. Each block pads its names to a width of its own: 29, the longest `sheet/<slug>`, for the building-map kinds, and 22 for the
// hamlet's, one short of the longest key.
//
// # Errors
// The registry not loading.
// PROCESS: MODAL_ENTRY_DRIFT_CHECKED.silence_declared
pub fn silent_listing(root: &Path) -> Result<String> {
    let [hamlet, sheet] = named(root)?;
    let mut out = String::new();
    for (kinds, width, what) in [
        (&hamlet, 22, "entries"),
        (&sheet, 29, "building-map entries"),
    ] {
        let total = kinds.len();
        let mut rows = 0;
        for (name, fc) in kinds
            .iter()
            .filter(|(_, fc)| SILENT.is_match(&fc.entry).unwrap_or(false))
        {
            let _ = writeln!(out, "  {name:<width$} {}", fc.entry);
            rows += 1;
        }
        let _ = writeln!(
            out,
            "  {rows} of {total} {what} name no section; the other {} must RESOLVE, checked at the push.",
            total - rows
        );
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
