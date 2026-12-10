//! The summary on every citation (feature 483 T02; spec US2, FR-006, FR-007, SC-004; plan D5): `ident.json`'s optional `summary`,
//! the rule in one line, which every citation of its ident carries after the ident, `PROCESS: <IDENT> - <summary>`, so a builder
//! reading the citation sees the rule without the ident's files loading.
//!
//! The field is one line, not empty, at most `LONGEST` characters and holding no `-->` (it would close an HTML citation). Every
//! citation naming an ident with a summary names that ident alone and carries the summary word for word, or is refused with the
//! line to paste and `make process-cite` (`rewrite.rs`), which writes it; a new-layout ident's CLAUDE.md opens with it alone,
//! its first line the summary with no `#` and no ident (plan D5 as amended 2026-12-09). An ident with no summary passes as before (US2's named exception: the summary is
//! optional until the rollout gives every ident one).

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use super::cite::Citation;
use super::ident::Ident;
use super::place;

/// The longest summary (spec FR-006: a GUESS bound on "about 80 characters").
// PROCESS: GUESS
pub(super) const LONGEST: usize = 120;
/// What a summary is, as each refusal of the field says it.
const WANTS: &str =
    "one line of about 80 characters, at most 120, holding no -->, the rule in words (483 plan D5)";

/// `name`'s summary where its `ident.json` holds a well-formed one; a malformed one refused, and none returned.
pub(super) fn field(name: &str, v: &Value, problems: &mut Vec<String>) -> Option<String> {
    let said = v.get("summary")?;
    let why = match said.as_str() {
        None => "is not a string".to_owned(),
        Some(s) if s.trim().is_empty() => "is empty".to_owned(),
        Some(s) if s.contains('\n') || s.contains('\r') => "spans more than one line".to_owned(),
        Some(s) if s.chars().count() > LONGEST => {
            format!("is {} characters, over {LONGEST}", s.chars().count())
        }
        Some(s) if s.contains("-->") => "holds -->".to_owned(),
        Some(s) => return Some(s.trim().to_owned()),
    };
    problems.push(format!("{name}'s summary {why} - {WANTS}"));
    None
}

/// A new-layout ident's CLAUDE.md opens with its summary alone, a plain line with no `#` and no ident (US5 scenario 3; plan D5 as
/// amended 2026-12-09); an old-layout ident has no card to ask it of.
pub(super) fn card(name: &str, dir: &Path, summary: &str, problems: &mut Vec<String>) {
    let Ok(text) = std::fs::read_to_string(dir.join("CLAUDE.md")) else {
        return;
    };
    if text.lines().next().unwrap_or("").trim() != summary {
        problems.push(format!(
            "{}CLAUDE.md's first line is not its summary alone - open it with the summary as a plain line, no # and no ident: {summary}",
            place(name)
        ));
    }
}

/// The line a citation of `name` carries, in the comment form `marker` opens.
pub(super) fn line(marker: &str, name: &str, summary: &str) -> String {
    let close = if marker == "<!--" { " -->" } else { "" };
    format!("{marker} PROCESS: {name} - {summary}{close}")
}

/// Every citation of an ident with a summary names it alone and carries the summary (US2 scenarios 1 and 4).
pub(super) fn citations(
    cited: &[Citation],
    idents: &BTreeMap<String, Ident>,
    problems: &mut Vec<String>,
) {
    for c in cited {
        for name in &c.names {
            let Some(summary) = idents.get(name).and_then(|i| i.summary.as_deref()) else {
                continue;
            };
            // a rule's citation keeps its rule (483 T11, plan D11)
            let written = c
                .rules
                .iter()
                .find(|r| r.split('.').next() == Some(name))
                .unwrap_or(name);
            let paste = line(&c.place.marker, written, summary);
            let fix = format!("make process-cite IDENT={name}");
            if c.names.len() > 1 {
                let others: Vec<&str> = c
                    .names
                    .iter()
                    .filter(|n| *n != name)
                    .map(String::as_str)
                    .collect();
                problems.push(format!(
                    "{}:{} cites {name} beside {} - an ident with a summary is cited alone, on a line of its own above: {paste} - or run {fix}, which splits the line",
                    c.path,
                    c.line,
                    others.join(", ")
                ));
            } else if c.summary.as_deref() != Some(summary) {
                problems.push(format!(
                    "{}:{} cites {name} without its summary word for word - the line to paste: {paste} - or run {fix}",
                    c.path, c.line
                ));
            }
        }
    }
}
