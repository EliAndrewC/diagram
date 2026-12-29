// `karo-gate reviews agent-sync [--check]`, behind `make agent-sync` and answered by `karo-maps-reviews`: the one writer of the generated part of the agent files in
// [`SYNC`]: the three modal checks' guidelines, and what the map project's other checks repeat of the factory's rules for agents.
//
// PROCESS: AGENT_SHARED_PROMPT_IN_FILE.shared_text_in_agent_file
//
// The modal guidelines stand in the agent files and not in the bundles because an agent file is the agent's system prompt, the first
// thing in every dispatch: each dispatch of a type after the first reads it from the prompt cache. A bundle comes after the prompt,
// which differs from unit to unit, so any text in it is written to the cache anew each time.
//
// A section is the source's text between `<!-- generated: <source> -->` and `<!-- /generated: <source> -->`. Everything else in the
// agent file is the agent's own and is left as it is. Edit the source (its path is in the marker), never the copy.
// Line ends `\r\n` and `\r` are read as `\n`. Where a file cannot be read, is not UTF-8 or cannot be written, the command prints a
// `Traceback` line and exits 1, and the agent files written before it stay written.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use karo_gate_core::cohort::git;
use karo_gate_core::record::args::{parse, Spec};
use karo_gate_core::record::bundle::rstrip;
use karo_gate_core::record::repo::universal;
use karo_gate_core::Reply;
use karo_gate_reviews::reviews::reply;

// Each check carries the rules it judges by and no others: with every guide whole, the agent files would be over the size limit for a
// Markdown file. A particular modal's own rules come in its bundle (`rust/gate/crates/bundle/src/record/bundle/modal.rs`).
const COMMON: &str = "map-data/interactive/modals.md";
const ABOUT: &str = "map-data/interactive/modals/about.md";
const REFERENCES: &str = "map-data/interactive/modals/references.md";
const DEPICTION: &str = "map-data/interactive/modals/depiction.md";
// What agents of any project are told, kept on the factory's side; an agent of the map project's carries its copy.
const LOOKUPS: &str = "docs/instructions/agents/lookups-together.md";
const SINGLE: &str = "docs/instructions/agents/single-lookup.md";
const DEFECT: &str = "docs/instructions/agents/defect.md";
// Each agent file and the sources it carries, in order.
pub type SyncTable<'a> = &'a [(&'a str, &'a [&'a str])];
// The agent files this tool writes.
pub const SYNC: SyncTable<'static> = &[
    (".claude/agents/modal-form.md", &[COMMON, ABOUT]),
    (".claude/agents/modal-depiction.md", &[COMMON, DEPICTION]),
    (
        ".claude/agents/modal-research.md",
        &[COMMON, ABOUT, REFERENCES],
    ),
    (".claude/agents/building-review.md", &[LOOKUPS]),
    (".claude/agents/fix-check.md", &[LOOKUPS]),
    (".claude/agents/glyph-check.md", &[LOOKUPS]),
    (".claude/agents/impl-drift.md", &[LOOKUPS, DEFECT]),
    (".claude/agents/settlement-review.md", &[LOOKUPS]),
    (".claude/agents/size-audit.md", &[LOOKUPS]),
    (".claude/agents/source-reader.md", &[LOOKUPS, SINGLE]),
];
// This file, which holds the rule the copies are written by: a snapshot that changes it is left to the test ([`promoted`]).
pub const RULE: &str = "rust/maps/agent_sync/src/lib.rs";
// The heading the generated part opens under.
pub const HEAD: &str = "## The guidelines (generated - `make agent-sync` writes them from their sources; edit the source, not this copy)";

// A generated section left inside the agent's own part. The match is the shortest, so two sections are never taken as one.
static SECTION: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"(?s)\n<!-- generated: [^>]*-->.*?<!-- /generated: [^>]*-->\n?")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// The agent file with its generated part (HEAD and the sections after it) written from `sources`, in their order.
#[must_use]
pub fn render(agent_text: &str, sources: &[(&str, String)]) -> String {
    let own = agent_text
        .split_once(&format!("\n{HEAD}"))
        .map_or(agent_text, |(own, _)| own);
    let own = SECTION.replace_all(rstrip(own), "\n").into_owned();
    let sections: Vec<String> = sources
        .iter()
        .map(|(s, t)| {
            format!(
                "<!-- generated: {s} -->\n{}\n<!-- /generated: {s} -->\n",
                rstrip(t)
            )
        })
        .collect();
    format!("{}\n\n{HEAD}\n\n{}", rstrip(&own), sections.join("\n"))
}

// The file's text, strict UTF-8, its line ends read as `\n`.
fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path)
        .map(|t| universal(&t))
        .map_err(|e| format!("{}: {e}", path.display()))
}

// The agent file as it should be, and as it is.
fn wanted(root: &Path, agent: &str, sources: &[&str]) -> Result<(String, String), String> {
    let path = root.join(agent);
    let text = read(&path)?;
    let mut read_sources = Vec::with_capacity(sources.len());
    for s in sources {
        read_sources.push((*s, read(&root.join(s))?));
    }
    Ok((render(&text, &read_sources), read(&path)?))
}

// The agent files whose generated part differs from their sources.
//
// # Errors
//
// An agent file or a source unreadable.
pub fn stale<'a>(
    root: &Path,
    sync: SyncTable<'a>,
) -> Result<Vec<(&'a str, &'a [&'a str])>, String> {
    let mut out = Vec::new();
    for (agent, sources) in sync {
        let (want, have) = wanted(root, agent, sources)?;
        if want != have {
            out.push((*agent, *sources));
        }
    }
    Ok(out)
}

// Each stale agent file written from its sources; the ones written.
//
// # Errors
//
// A file unreadable or an agent file unwritable; the ones written before it stay written.
pub fn write<'a>(root: &Path, sync: SyncTable<'a>) -> Result<Vec<&'a str>, String> {
    let changed = stale(root, sync)?;
    for (agent, sources) in &changed {
        let (want, _) = wanted(root, agent, sources)?;
        let path = root.join(agent);
        std::fs::write(&path, want).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(changed.into_iter().map(|(agent, _)| agent).collect())
}

// What a promotion is to write again ([`promoted`]).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Promoted {
    // the paths changed since `develop` that have to do with the copies
    pub changed: Vec<String>,
    // each stale agent file and its text
    pub files: Vec<(String, String)>,
}

// The agent files stale at the commit `s`, `staging`'s tip over `develop` `d`, and their text, read from git's objects, so that no tree is
// touched for it. This program is `develop`'s build, whose rule of writing may be older than `s`'s: it answers with none where `s` changes
// the rule's file, or `d`'s own copies are not as this build writes them. None too where a page is gone, which the test tells of.
// PROCESS: AGENT_SHARED_PROMPT_IN_FILE.copy_written_at_promotion
#[must_use]
pub fn promoted(root: &Path, d: &str, s: &str, sync: SyncTable<'_>) -> Promoted {
    let mut asked = vec!["diff", "--name-only", "--no-renames", d, s, "--", RULE];
    for (agent, sources) in sync {
        asked.push(agent);
        asked.extend(*sources);
    }
    let changed: Vec<String> = git(root, &asked).1.lines().map(str::to_owned).collect();
    if changed.is_empty() || changed.iter().any(|c| c == RULE) {
        return Promoted::default();
    }
    match (stale_at(root, d, sync), stale_at(root, s, sync)) {
        (Some(before), Some(files)) if before.is_empty() && !files.is_empty() => {
            Promoted { changed, files }
        }
        _ => Promoted::default(),
    }
}

// Each agent file that differs from its sources at the commit `rev`, with the text it should have; none where one of them is not there.
fn stale_at(root: &Path, rev: &str, sync: SyncTable<'_>) -> Option<Vec<(String, String)>> {
    let at = |path: &str| {
        let (found, text) = git(root, &["show", &format!("{rev}:{path}")]);
        found.then(|| universal(&text))
    };
    let mut out = Vec::new();
    for (agent, sources) in sync {
        let have = at(agent)?;
        let texts: Option<Vec<_>> = sources.iter().map(|s| Some((*s, at(s)?))).collect();
        let want = render(&have, &texts?);
        if want != have {
            out.push(((*agent).to_owned(), want));
        }
    }
    Some(out)
}

// The answer where a file could not be read or written, `why` its path and the error.
fn raised(why: &str) -> Reply {
    let said =
        format!("Traceback (most recent call last):\n  karo-gate reviews agent-sync\n{why}\n");
    reply(String::new(), said, 1)
}

// The command line over the clone at `root`: writes the stale agent files and says which, or with `--check` names each and exits 1.
#[must_use]
pub fn cli(args: &[String], root: &Path, sync: SyncTable<'_>) -> Reply {
    let p = match parse(args, &[Spec::flag("--check")]) {
        Ok(p) => p,
        Err(why) => {
            return reply(
                String::new(),
                format!("usage: karo-gate reviews agent-sync [--check]\nkaro-gate reviews agent-sync: error: {why}\n"),
                2,
            )
        }
    };
    if p.on("--check") {
        return match stale(root, sync) {
            Ok(bad) => {
                let mut out = String::new();
                for (agent, sources) in &bad {
                    let _ = writeln!(
                        out,
                        "agent-sync: {agent} differs from {} - run `make agent-sync` and commit the agent file",
                        sources.join(", ")
                    );
                }
                reply(out, String::new(), i32::from(!bad.is_empty()))
            }
            Err(why) => raised(&why),
        };
    }
    match write(root, sync) {
        Ok(changed) => {
            let tail = if changed.is_empty() {
                " - all in step".to_owned()
            } else {
                format!(": {}", changed.join(", "))
            };
            reply(
                format!(
                    "agent-sync: {} agent file(s) written{tail}\n",
                    changed.len()
                ),
                String::new(),
                0,
            )
        }
        Err(why) => raised(&why),
    }
}

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests;
