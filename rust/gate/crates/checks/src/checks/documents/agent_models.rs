// PROCESS: CHECK_AGENT_PINS_ITS_TIER.tier_pinned
// PROCESS: CHECK_AGENT_PINS_ITS_TIER.session_tier_named
// Every subagent check runs on the tier recorded for it: a model and an effort, both pinned in its file.
//
// Judgment runs on Opus. What is purely mechanical is a script and runs on no model. A downgrade stands only after the cheaper model is run
// on artifacts with known findings and finds them. `sonnet` is for a check where it did, and for an agent that only reads, counts or runs
// the commands it is given, or holds a short text against a fixed rubric.
//
// Nothing is inherited. An agent file with no `model:` runs on the session's model and one with no `effort:` at the session's effort, so a
// check's quality and cost would change with whatever the session happens to run on. Both keys are owed by every file but those of
// `SESSION_TIER`, and the roster is derived from the directory: a new agent owes its tier here the day it lands.
//
// PROCESS: AGENT_OMITS_ROOT_CLAUDE_MD.claude_md_omitted
// A defined agent is not handed the CLAUDE.md files: what a subagent should know belongs in its own specification, and the files cost tens
// of thousands of tokens at every launch. Every file carries `omitClaudeMd: true` but the ones `KEEPS_CLAUDE_MD` names.
//
// The GM may move a check ahead of its trial; its row says MOVED AHEAD OF ITS TRIAL and names the task that reads it.
//
// To change a tier, change the row here and the frontmatter together, and record why. For a downgrade that is the runs on known faults that
// justify it, three with each model, since one run of a check says little (the method, and every model tried so far:
// `docs/process/feature-work/part-2.md`, "Models tried").

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::{files_in, re, read, rel};
use crate::checks::frontmatter;

pub(super) type Pinned = BTreeMap<String, BTreeMap<String, String>>;

const MODELS: [&str; 2] = ["opus", "sonnet"];
const EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];

// agent, model, effort. A tier marked GUESS has not been measured; where it was taken from another check, the row names it.
const TIERS: &[(&str, &str, &str)] = &[
    ("record-format", "opus", "medium"), // Sonnet missed known findings at medium and at high
    ("source-reader", "opus", "high"),   // Sonnet missed known findings
    ("quote-check", "opus", "medium"),
    ("record-style", "opus", "high"),
    ("translation-check", "opus", "medium"), // a judgment of meaning; no lower tier tried
    ("intro-check", "opus", "medium"),       // a judgment about a reader; no lower tier tried
    ("impl-drift", "opus", "medium"),        // Sonnet missed known findings
    ("modal-form", "opus", "medium"),        // Sonnet missed known findings
    ("modal-research", "opus", "medium"),    // Sonnet missed known findings
    ("modal-depiction", "opus", "medium"),   // Sonnet missed known findings
    ("escalation-check", "opus", "medium"),
    ("round-arbiter", "opus", "high"), // judges a process in the GM's place at a round cap, and its ruling binds
    ("builder-step-check", "sonnet", "medium"), // MOVED AHEAD OF ITS TRIAL by the GM, 2026-12-28, read by S2582; doubts an author's figures for a step every builder would pay for
    ("restart-review", "opus", "high"), // judges in the session's place whether a stopped task's builders make progress; round-arbiter's tier (a GUESS)
    ("session-desk", "sonnet", "medium"), // MOVED AHEAD OF ITS TRIAL by the GM, 2026-12-28, read by S2582; does what a wake asked of the coordinating session, and says what is news
    ("desk-read", "opus", "medium"), // judges whether the desk's helpers did what they reported, their tier (a GUESS)
    ("question-miss", "opus", "medium"), // names the question that should have caught each of the GM's corrections, once a day (a GUESS)
    ("pace-look", "opus", "medium"), // judges what slowed the finished tasks, every four hours; question-miss's tier (a GUESS)
    ("complaint-count", "opus", "medium"), // chooses the number a complaint of the GM's is judged by, and counts its sources (a GUESS)
    ("complaint-read", "opus", "high"), // tries that number and proves a mend wrong, in the GM's place; restart-review's tier (a GUESS)
    ("rule-check", "sonnet", "high"), // MOVED AHEAD OF ITS TRIAL by the GM, 2026-12-28, read by S2592's looks: one change in five is read on Opus too
    ("spec-fidelity-verify", "opus", "high"), // medium effort missed known findings
    ("spec-fidelity", "opus", "high"), // Sonnet missed known findings
    ("source-applicability", "opus", "high"),
    ("size-audit", "opus", "high"),
    ("building-review", "opus", "high"), // Sonnet missed known findings
    ("settlement-review", "sonnet", "high"), // Sonnet found the seeded fault in every run, as Opus did
    ("glyph-check", "opus", "high"),         // Sonnet missed known findings
    ("fix-check", "sonnet", "high"), // Sonnet found the seeded fault in every run, as Opus did
    ("claims-triage", "opus", "medium"), // impl-drift's question pre-sorted, a judgment
    ("modal-triage", "opus", "medium"), // the pop-up checks' question pre-sorted, a judgment
    ("research-pass", "opus", "medium"), // judges what a source attests
    ("source-filter", "opus", "medium"), // judges a source with no question in hand
    ("work-budget", "opus", "high"), // judges a budget's arithmetic, and the landed code against it
    ("message-check", "sonnet", "medium"), // one short guard message against a fixed rubric
    ("size-exception", "opus", "high"), // an adversarial judgment that no split keeps a page's content
    ("spec-amend", "opus", "high"), // drafts the amendment spec-fidelity judges, on its tier; no lower tier tried (a GUESS)
    ("spec-cycle", "sonnet", "medium"), // MOVED AHEAD OF ITS TRIAL by the GM, 2026-12-28, read by S2582; runs the amend-and-judge loop, judging nothing itself
    ("tier-cycle", "sonnet", "medium"), // MOVED AHEAD OF ITS TRIAL by the GM, 2026-12-28, read by S2582; runs one tier review to its recorded reply, judging nothing itself
    ("close-out-runner", "sonnet", "medium"), // one mechanical step of the saved close-out workflow, judging nothing; process-measurer's tier (a GUESS)
    ("verdict-apply", "sonnet", "medium"), // MOVED AHEAD OF ITS TRIAL by the GM, 2026-12-28, read by S2582; applies a process-format verdict's quoted fixes to one ident's text; process-format's tier
    ("fix-reader", "sonnet", "medium"), // MOVED AHEAD OF ITS TRIAL by the GM, 2026-12-28, read by S2630; completes a set-aside finding's FIX from the code; verdict-apply's tier
    ("measure-reader", "sonnet", "medium"), // a read-only measurement: it reads and counts
    ("note-mark-check", "sonnet", "high"), // MOVED AHEAD OF ITS TRIAL by the GM, 2026-12-28, read by S2582; judges whether a decision speaks to a note's words
    ("process-drift", "opus", "medium"), // impl-drift's shape and tier, a process claim against its decision
    ("process-measurer", "sonnet", "medium"), // runs a run's recorded commands and reports each figure, judging nothing (a GUESS)
    ("process-format", "sonnet", "medium"), // MOVED AHEAD OF ITS TRIAL by the GM, 2026-12-28, read by S2630; an ident's format against the format's rules; record-format's shape and tier
    ("process-assessor", "opus", "high"), // rules a self-assessment checklist on the figures alone; no lower tier tried (a GUESS)
    ("decision-quiz-reader", "sonnet", "medium"), // answers a quiz from its bundle alone, reading; the tier of the trial's readers (a GUESS)
];

// The agents that run on the session's model and effort, pinning neither: the exception to "nothing is inherited". They are agents that
// build (`builder`), or whose judging was tried on the session's model (the decision quiz's writer and grader), and so they follow the
// model the GM sets for the session. A row here owes no `TIERS` row, and its file is held to carry neither key.
const SESSION_TIER: [&str; 3] = ["builder", "decision-quiz-writer", "decision-quiz-grader"];

// `pinned` without the [`SESSION_TIER`] agents, which the tier rules do not hold.
fn tiered(mut pinned: Pinned) -> Pinned {
    pinned.retain(|a, _| !SESSION_TIER.contains(&a.as_str()));
    pinned
}

// Each [`SESSION_TIER`] agent that has no file or pins a model or an effort.
fn session_pinned(pinned: &Pinned) -> Vec<String> {
    SESSION_TIER
        .iter()
        .filter(|a| pinned.get(**a).is_none_or(|fm| fm.contains_key("model") || fm.contains_key("effort")))
        .map(|a| format!("{a}: a SESSION_TIER agent has a file and pins neither `model:` nor `effort:` (it runs on the session's) - drop the keys, or the row"))
        .collect()
}

// agent -> why it keeps the CLAUDE.md files. An entry here is a measured case that the GM approved, never a session's convenience: the
// session shows what leaving the files out cost that check on recorded findings, and the row says so. It is empty: no check has been found
// to miss anything without them.
const KEEPS_CLAUDE_MD: [(&str, &str); 0] = [];

// Each `*.md` of the agents directory by its stem, and a problem for each that has no frontmatter.
pub(super) fn pinned(agents: &Path) -> (Pinned, Vec<String>) {
    let mut out = Pinned::new();
    let mut bad = Vec::new();
    for p in files_in(agents, ".md") {
        let stem = p
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        match frontmatter(&read(&p)) {
            Some(fm) => {
                out.insert(stem, fm);
            }
            None => bad.push(format!("{stem}.md: no YAML frontmatter - open the file with a `---` block holding name, model, effort and omitClaudeMd")),
        }
    }
    (out, bad)
}

fn found(pinned: &Pinned) -> Vec<String> {
    // PROCESS: CHECK_PROVEN_TO_FIRE.subjects_counted
    if pinned.len() >= 11 {
        return Vec::new();
    }
    vec![format!("only {} agent files found - the roster is derived from .claude/agents/, so the repository root resolved wrong", pinned.len())]
}

fn untiered(pinned: &Pinned, tiers: &[(&str, &str, &str)]) -> Vec<String> {
    let files: BTreeSet<&str> = pinned.keys().map(String::as_str).collect();
    let table: BTreeSet<&str> = tiers.iter().map(|t| t.0).collect();
    let mut bad = Vec::new();
    let no_row: Vec<&&str> = files.difference(&table).collect();
    if !no_row.is_empty() {
        bad.push(format!("agent files with no recorded tier - add a row to TIERS in rust/gate/crates/checks/src/checks/documents/agent_models.rs: {no_row:?}"));
    }
    let no_file: Vec<&&str> = table.difference(&files).collect();
    if !no_file.is_empty() {
        bad.push(format!(
            "tiers recorded for agents that do not exist - drop their rows from TIERS: {no_file:?}"
        ));
    }
    bad
}

// Each agent whose `key` is not one of `legal`, with what it says (`<missing>` for none).
fn not_pinned(pinned: &Pinned, key: &str, legal: &[&str]) -> BTreeMap<String, String> {
    pinned
        .iter()
        .filter(|(_, fm)| !fm.get(key).is_some_and(|v| legal.contains(&v.as_str())))
        .map(|(a, fm)| {
            (
                a.clone(),
                fm.get(key).map_or("<missing>", String::as_str).to_owned(),
            )
        })
        .collect()
}

fn inherited_model(pinned: &Pinned) -> Vec<String> {
    let wrong = not_pinned(pinned, "model", &MODELS);
    if wrong.is_empty() {
        return Vec::new();
    }
    vec![format!("a check runs on opus or sonnet, pinned - never inherit, never absent, never fable; set `model:` in the frontmatter: {wrong:?}")]
}

fn inherited_effort(pinned: &Pinned) -> Vec<String> {
    let wrong = not_pinned(pinned, "effort", &EFFORTS);
    if wrong.is_empty() {
        return Vec::new();
    }
    vec![format!("a check pins its effort ({}) - an absent one is the session's; set `effort:` in the frontmatter: {wrong:?}", EFFORTS.join(", "))]
}

fn disagreeing(pinned: &Pinned, tiers: &[(&str, &str, &str)]) -> Vec<String> {
    let field = |fm: &BTreeMap<String, String>, k: &str| fm.get(k).cloned().unwrap_or_default();
    tiers
        .iter()
        .filter_map(|&(a, m, e)| pinned.get(a).map(|fm| (a, m, e, field(fm, "model"), field(fm, "effort"))))
        .filter(|(_, m, e, fm_m, fm_e)| (fm_m.as_str(), fm_e.as_str()) != (*m, *e))
        .map(|(a, m, e, fm_m, fm_e)| format!("{a}: the frontmatter says ({fm_m}, {fm_e}), TIERS says ({m}, {e}) - change both together, recording why"))
        .collect()
}

fn claude_md(pinned: &Pinned, keeps: &[(&str, &str)]) -> Vec<String> {
    let kept: BTreeSet<&str> = keeps.iter().map(|k| k.0).collect();
    let omits = |a: &str| {
        pinned
            .get(a)
            .and_then(|fm| fm.get("omitClaudeMd"))
            .is_some_and(|v| v == "true")
    };
    let mut bad: Vec<String> = kept
        .iter()
        .filter(|a| !pinned.contains_key(**a) || omits(a))
        .map(|a| format!("KEEPS_CLAUDE_MD names an agent that is gone or that carries the field after all - drop the row: {a}"))
        .collect();
    let wrong: Vec<&String> = pinned
        .keys()
        .filter(|a| !kept.contains(a.as_str()) && !omits(a))
        .collect();
    if !wrong.is_empty() {
        bad.push(format!("a defined agent carries `omitClaudeMd: true` in its frontmatter (feature 256, GM 2026-09-19: what a subagent should know belongs in its own specification, not in CLAUDE.md or the memory index) - missing in: {wrong:?}. Add the field, and write into the contract each project rule the check's job depends on."));
    }
    bad
}

fn malformed(tiers: &[(&str, &str, &str)]) -> Vec<String> {
    tiers
        .iter()
        .filter(|(_, m, e)| !MODELS.contains(m) || !EFFORTS.contains(e))
        .map(|(a, m, e)| {
            format!(
                "TIERS row {a} is ({m}, {e}): a model of {MODELS:?} and an effort of {EFFORTS:?}"
            )
        })
        .collect()
}

// The settings that would put subagents on the 1-hour prompt cache. It doubles the price of every write a subagent makes in its whole run,
// only to keep a prefix of a few thousand tokens warm; the default 5 minutes covers a fan-out.
fn hour_ttl(paths: &[std::path::PathBuf], root: &Path) -> Vec<String> {
    let hour = re(
        r#"(?i)(?:cacheTtl|CLAUDE_CODE_SUBAGENT_PROMPT_CACHE_TTL)["']?\s*[:=]\s*["']?(?:1h|60m|3600)"#,
    );
    paths
        .iter()
        .filter(|p| hour.is_match(&read(p)).unwrap_or(false))
        .map(|p| format!("{}: a 1-hour subagent cache doubles every write a subagent makes - remove it (feature 383 FR-038)", rel(p, root)))
        .collect()
}

fn ttl_sources(root: &Path) -> Vec<std::path::PathBuf> {
    let mut out: Vec<std::path::PathBuf> = [".claude/settings.json", ".claude/settings.local.json"]
        .iter()
        .map(|p| root.join(p))
        .filter(|p| p.is_file())
        .collect();
    out.extend(files_in(&root.join(".claude/agents"), ".md"));
    out.extend(files_in(&root.join("scripts/container"), ""));
    out.extend(files_in(&root.join("docs/instructions"), ".md"));
    out
}

// The scan: the tier table well formed, every agent file pinned to its row of it and launched without the CLAUDE.md files, and no setting
// that keeps a subagent's cache for an hour.
pub(in crate::checks) fn scan(root: &Path) -> Vec<String> {
    let (all, mut bad) = pinned(&root.join(".claude/agents"));
    bad.extend(malformed(TIERS));
    bad.extend(found(&all));
    bad.extend(session_pinned(&all));
    bad.extend(claude_md(&all, &KEEPS_CLAUDE_MD));
    let held = tiered(all);
    bad.extend(untiered(&held, TIERS));
    bad.extend(inherited_model(&held));
    bad.extend(inherited_effort(&held));
    bad.extend(disagreeing(&held, TIERS));
    bad.extend(hour_ttl(&ttl_sources(root), root));
    bad
}

#[cfg(test)]
mod tests {
    use super::*;

    // The builder's agent runs on the session's model and effort: its file pins neither, and the tier rules pass over it.
    // Asserts CHECK_AGENT_PINS_ITS_TIER.session_tier_named.
    #[test]
    fn a_session_tier_agent_pins_neither_key() {
        let mut seeded = Pinned::new();
        seeded.insert(
            "builder".to_owned(),
            [("model".to_owned(), "opus".to_owned())].into(),
        );
        seeded.insert("x".to_owned(), BTreeMap::new());
        assert!(session_pinned(&seeded)[0].starts_with("builder: a SESSION_TIER agent"));
        assert!(session_pinned(&Pinned::new())[0].starts_with("builder: "));
        assert_eq!(tiered(seeded).keys().collect::<Vec<_>>(), ["x"]);
    }

    #[test]
    fn the_tier_table_itself_is_well_formed() {
        assert_eq!(malformed(TIERS), Vec::<String>::new());
    }

    #[test]
    fn a_file_without_frontmatter_is_named_and_one_with_it_pinned() {
        let dir = crate::checks::scratch("agent-models");
        crate::checks::tests::put(&dir, "a.md", "---\nmodel: opus\n---\n");
        crate::checks::tests::put(&dir, "b.md", "no frontmatter");
        let (got, bad) = pinned(&dir);
        assert_eq!(got.keys().collect::<Vec<_>>(), ["a"]);
        assert!(bad[0].starts_with("b.md: no YAML frontmatter"), "{bad:?}");
    }

    // Asserts CHECK_AGENT_PINS_ITS_TIER.tier_pinned.
    // Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
    // Asserts AGENT_OMITS_ROOT_CLAUDE_MD.claude_md_omitted.
    #[test]
    fn every_defect_of_the_roster_is_named_with_its_fix() {
        let fm = |pairs: &[(&str, &str)]| {
            pairs
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect()
        };
        let mut seeded = Pinned::new();
        seeded.insert(
            "a".to_owned(),
            fm(&[("model", "inherit"), ("effort", "high")]),
        );
        seeded.insert(
            "b".to_owned(),
            fm(&[("model", "opus"), ("omitClaudeMd", "true")]),
        );
        let tiers = [("a", "opus", "high"), ("c", "fable", "high")];
        assert!(found(&seeded)[0].contains("only 2 agent files found"));
        let missing = untiered(&seeded, &tiers);
        assert!(missing[0].contains("no recorded tier") && missing[0].contains("\"b\""));
        assert!(missing[1].contains("do not exist") && missing[1].contains("\"c\""));
        assert!(inherited_model(&seeded)[0].contains("\"a\": \"inherit\""));
        assert!(inherited_effort(&seeded)[0].contains("\"b\": \"<missing>\""));
        assert_eq!(disagreeing(&seeded, &tiers), ["a: the frontmatter says (inherit, high), TIERS says (opus, high) - change both together, recording why"]);
        let keeps = claude_md(&seeded, &[("b", "carries it"), ("gone", "no file")]);
        assert!(keeps[0].ends_with("drop the row: b") && keeps[1].ends_with("drop the row: gone"));
        assert!(keeps[2].contains("missing in: [\"a\"]"), "{keeps:?}");
        assert_eq!(claude_md(&seeded, &[("a", "measured")]).len(), 0);
        assert!(malformed(&tiers)[0].starts_with("TIERS row c is (fable, high)"));
    }

    #[test]
    fn a_seeded_hour_long_cache_is_found() {
        let dir = crate::checks::scratch("agent-ttl");
        crate::checks::tests::put(
            &dir,
            ".claude/settings.json",
            r#"{"env": {"CLAUDE_CODE_SUBAGENT_PROMPT_CACHE_TTL": "1h"}, "experimental": {"cacheTtl": "1h"}}"#,
        );
        crate::checks::tests::put(&dir, "scripts/container/x.sh", "cacheTtl: 5m\n");
        crate::checks::tests::put(&dir, "docs/instructions/x.md", "cacheTtl: 1h\n");
        let got = hour_ttl(&ttl_sources(&dir), &dir);
        let said = "a 1-hour subagent cache doubles every write a subagent makes - remove it (feature 383 FR-038)";
        assert_eq!(
            got,
            [".claude/settings.json", "docs/instructions/x.md"].map(|p| format!("{p}: {said}"))
        );
    }
}
