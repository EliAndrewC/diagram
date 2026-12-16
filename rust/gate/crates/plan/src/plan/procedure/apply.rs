// `make procedure-apply IDENT=<ident> VERDICT=<file>` (`l7r-gate plan procedure-apply <ident> <verdict>`, 485 T132): THE
// VERDICT-APPLY KIND'S OPENING CHECK (`docs/process/procedures/verdict-apply.md`). A process-format fix round was a whole builder's
// task - its rules read, a plan section, `make decide`, a plan review and claims triage, the checks and the hand-in - though the
// verdict already quotes each broken passage and its rule: on five close-outs each round took 14-59 turns and 220k-1,142k
// weighted tokens, 35% of their cost (485 T132's line). The `verdict-apply` agent (`.claude/agents/verdict-apply.md`) applies the
// verdict in its place, its input the verdict and the ident's files alone, and this is what it runs before its first edit.
//
// OPENS where the verdict file reads, its count line `process-format: <IDENT> - <n> finding(s)` names the ident with at least one
// rule ruled BROKEN, and `docs/process/<IDENT>/` is in the new layout (`CLAUDE.md` and `why.md`, no `decision.md`); it prints
// the directory's files, the apply step's whole scope, and each finding with where it was placed. A finding placed outside the
// directory (a test whose behavior the card must state) is still applied in the directory's text, so it is said, not refused.
// REFUSED otherwise, naming the route that stands: a fix-round builder (the close-out workflow's step 1) or the run again.
// PROCESS: NONE - 485 T132's kind, which no process decision holds yet.

use std::fmt::Write as _;
use std::path::Path;

use super::close::findings;

// `id` is written as an ident: a capital, then capitals, digits and underscores.
fn is_ident(id: &str) -> bool {
    id.len() > 1
        && id.starts_with(|c: char| c.is_ascii_uppercase())
        && id
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

// The files of `dir` under `root`, sorted, as paths from the root (`measurements/` and its runs left out: no verdict quotes them).
fn files_of(root: &Path, dir: &str) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(root.join(dir))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_file())
        .map(|e| format!("{dir}/{}", e.file_name().to_string_lossy()))
        .collect();
    out.sort();
    out
}

// The refusal's line, `why` said and the route that stands named.
fn refused(why: &str) -> (i32, String) {
    (1, format!("procedure-apply: refused - {why}; nothing to apply here: send it to a fix-round builder (.claude/workflows/close-out.js, step 1) or run process-format again\n"))
}

// `l7r-gate plan procedure-apply <ident> <verdict>`: (code, what to print).
pub(crate) fn run(root: &Path, words: &[String]) -> (i32, String) {
    let [id, path] = words else {
        return (2, "usage: l7r-gate plan procedure-apply <ident> <verdict file> (make procedure-apply IDENT= VERDICT=)\n".to_owned());
    };
    if !is_ident(id) {
        return (
            2,
            format!("procedure-apply: `{id}` is no ident (capitals, digits and underscores)\n"),
        );
    }
    let dir = format!("docs/process/{id}");
    let has = |f: &str| root.join(&dir).join(f).is_file();
    if !has("CLAUDE.md") || !has("why.md") || has("decision.md") {
        return refused(&format!(
            "{dir}/ is no new-layout directory (CLAUDE.md and why.md, no decision.md)"
        ));
    }
    let Ok(text) = std::fs::read_to_string(path) else {
        return refused(&format!("the verdict {path} cannot be read"));
    };
    let count = format!("process-format: {id} - ");
    if !text.lines().any(|l| {
        l.trim()
            .strip_prefix(&count)
            .is_some_and(|n| n.ends_with(" finding(s)"))
    }) {
        return refused(&format!("{path} has no `process-format: {id} - <n> finding(s)` line, so it is no process-format verdict on {id}"));
    }
    let found = findings(&text);
    if found.is_empty() {
        return refused(&format!("{path} rules no rule BROKEN"));
    }
    let files = files_of(root, &dir);
    let mut out = format!(
        "procedure-apply: open - {id}, {} BROKEN finding(s) of {path}; edit only {dir}/: {}\n",
        found.len(),
        files.join(", ")
    );
    let rules: Vec<&str> = text
        .lines()
        .filter_map(|l| l.trim().strip_suffix(": BROKEN"))
        .collect();
    for (n, ((at, words), rule)) in found.iter().zip(&rules).enumerate() {
        let at = at.unwrap_or("no AT: line");
        let mut notes: Vec<&str> = Vec::new();
        if !at.starts_with(&format!("{dir}/")) {
            notes.push("outside the directory: its FIX lands in the directory's text");
        }
        if words.is_none() {
            notes.push("no WORDS quoted");
        }
        let notes = if notes.is_empty() {
            String::new()
        } else {
            format!(" ({})", notes.join("; "))
        };
        let _ = writeln!(out, "  {}. {rule} at {at}{notes}", n + 1);
    }
    (0, out)
}

#[cfg(test)]
mod tests;
