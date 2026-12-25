// A `waits=GM` HOLDS ONLY WHILE AN OPEN GM QUESTION NAMES IT: otherwise a wait written for something the GM was never asked holds its
// task for good. An open question is one of the GM's list (`l7r_records::gm_questions`). The line names it `waits=GM:Q<n>`, the id `make
// gm-question` prints, or `GM:<feature>#<row>` for one asked before the list stood; a bare `waits=GM` is held by an open question that names
// one of its tasks. With none, the word holds NOTHING - the entry is READY and flagged ([`flag`]), so `make builder-next` and the pool-idle
// Stop guard hand it out - and `make queue-add` refuses it. A lane condition is no GM wait: it waits on the lane batch or repair whose
// landing ends it (`waits=lane:<batch|repair>`), which the flag and the refusal both name.

use std::path::Path;

use std::collections::{BTreeMap, BTreeSet};

use l7r_records::gm_questions;

use super::{Entry, Facts};

// The open question that holds entry `e` of the feature keyed `key`, by its id; none for an entry with no GM wait, or one no open
// question holds.
#[must_use]
pub fn asked(clone: &Path, key: &str, e: &Entry) -> Option<String> {
    if !e.gm {
        return None;
    }
    let moves = l7r_records::features::moved::moves(clone);
    let holds = |q: &gm_questions::Question| {
        if e.gm_row.is_empty() {
            e.tasks.iter().any(|t| q.asks_ever(&moves, key, t))
        } else {
            q.id == e.gm_row
        }
    };
    let mut open = gm_questions::open(clone).into_iter();
    open.find(holds).map(|q| q.id)
}

// [`asked`] for each GM wait of `entries`, by its line: what [`super::board`] fills [`Facts::gm_asked`] with.
#[must_use]
pub fn all(clone: &Path, key: &str, entries: &[Entry]) -> BTreeMap<usize, Option<String>> {
    let gm = entries.iter().filter(|e| e.gm);
    gm.map(|e| (e.line, asked(clone, key, e))).collect()
}

// What entry `e`'s GM wait holds it on: its question, named; nothing where [`Facts::gm_asked`] finds none; "the GM" where it was
// not asked (facts made by hand).
#[must_use]
pub fn waits(e: &Entry, f: &Facts) -> Option<String> {
    match f.gm_asked.get(&e.line).filter(|_| e.gm) {
        _ if !e.gm => None,
        None => Some("the GM".to_owned()),
        Some(Some(id)) => Some(format!("the GM (question {id})")),
        Some(None) => None,
    }
}

// THE STOP BLOCK'S FLAG for entry `i` of `b` ([`super::Idle::flag`]): the block says a flag IN PLACE of the command, since the
// mechanism flag names the commands to run; a GM wait's or a lane wait's flag alone refuses no brief, so `command` is put above it.
#[must_use]
pub fn at_stop(b: &super::Board, i: usize, known: &BTreeSet<String>, command: &str) -> String {
    let flagged = super::flagged(b, i, known, "  ");
    let e = &b.entries[i];
    let own = flag(e, b.facts.gm_asked.get(&e.line) == Some(&None), "  ")
        + &super::lane::flag(e, &b.facts, "  ");
    if !own.is_empty() && flagged == own {
        format!("  {command}\n{own}")
    } else {
        flagged
    }
}

// The flag on an entry whose GM wait no open question holds (`unasked`), `pad` before it; nothing otherwise.
#[must_use]
pub fn flag(e: &Entry, unasked: bool, pad: &str) -> String {
    if !e.gm || !unasked {
        return String::new();
    }
    format!("{pad}FLAG: {} waits=GM but no open GM question names it. Ask one (make gm-question ABOUT=<task> Q=<question> SOURCE=<source> LEVEL=, which prints its id) and hold the task on it (make pool-hold TASKS= ON=GM:<its id> REASON=); drop the word from the line either way. A task wait is waits=T<n>; a lane wait is ON=lane:lane-<n> or ON=lane:r<n>\n", e.name())
}
