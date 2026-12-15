//! The summary (feature 483 T02; spec US2, FR-006, SC-004; plan D5, amended by 485 T54): `ident.json`'s optional `summary`, the
//! rule in one line, the first line of a new-layout ident's card. A citation no longer carries it (485 T54, the GM 2026-12-15:
//! "it's the wrong level of detail"): it is the bare `PROCESS: <IDENT>[.<rule>]`, and `make process-rule RULES=` (485 T53,
//! `expand.rs`) prints what it names.
//!
//! The field is one line, not empty, at most `LONGEST` characters and holding no `-->`. A citation carrying its ident's summary
//! copied word for word is refused with the bare line and `make process-cite` (`rewrite.rs`), which strips every copy; a new-layout
//! ident's CLAUDE.md opens with the summary alone, its first line with no `#` and no ident (plan D5 as amended 2026-12-09). An ident
//! with no summary passes as before (US2's named exception: the summary is optional until the rollout gives every ident one).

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

// The bare line a citation of `written` (an ident, or a rule's `<IDENT>.<rule>`, each as the citation names it) carries, in the
// comment form `marker` opens (485 T54) - a Rust doc marker (`///`, `//!`) as the one form, `//` (477 T576).
fn bare(marker: &str, written: &str) -> String {
    let close = if marker == "<!--" { " -->" } else { "" };
    let marker = if marker.starts_with("//") {
        "//"
    } else {
        marker
    };
    format!("{marker} PROCESS: {written}{close}")
}

/// A citation is bare, `PROCESS: <IDENT>[.<rule>]` (485 T54, the GM 2026-12-15: "Do we really need the whole thing?"): one
/// carrying its ident's summary word for word after its names is refused with the bare line and `make process-cite`, which strips
/// every copy. Other words after the names (a reason) and a line of several idents pass.
pub(super) fn citations(
    cited: &[Citation],
    idents: &BTreeMap<String, Ident>,
    problems: &mut Vec<String>,
) {
    for c in cited {
        let Some(said) = c.summary.as_deref() else {
            continue;
        };
        let copied = c
            .names
            .iter()
            .find(|name| idents.get(*name).and_then(|i| i.summary.as_deref()) == Some(said));
        let Some(name) = copied else {
            continue;
        };
        let written: Vec<&str> = c
            .names
            .iter()
            .map(|n| {
                c.rules
                    .iter()
                    .find(|r| r.split('.').next() == Some(n.as_str()))
                    .unwrap_or(n)
                    .as_str()
            })
            .collect();
        problems.push(format!(
            "{}:{} cites {name} with its summary copied - a citation is bare (485 T54): {} - or run make process-cite, which strips every copy",
            c.path,
            c.line,
            bare(&c.place.marker, &written.join(", "))
        ));
    }
}
