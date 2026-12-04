//! A TRIVIAL FINDING IS NO TASK OF ITS OWN (468 T152; the GM 2026-12-04: a defect counts "only if defect means a real defect and
//! not a lint error we're trivially fixing which shouldn't even be its own task"): 14 of the 103 tasks filed from 2026-12-03 02:00Z
//! were a lint, a wording, a doc line or a test nit, each costing a brief, a builder launch, a hand-in and a lane batch for a
//! one-line change. [`class`] reads a title as trivial by its words, and both filings ask it: `make task-add` refuses such a title,
//! nothing written ([`refusal`]: fix it in the filer's own commit, escape `TRIVIAL_TASK_OK="<why it cannot be done in place>"`),
//! and the tier review's carry (the lane crate's `review::carry`) FOLDS such a finding into the next fix-up's list in place of
//! filing it (`tier_review::fold`).
//!
//! WHY THE TITLE'S HEAD ONLY ([`HEAD`] characters, its leading `[tag]`s dropped): a real defect names a lint in passing - 468 T93
//! ("a fix-up red only in lint/format ... waits for a builder"), T100 (a redo finding) and T109 ("a gate's lint list understates a
//! batch", `doc_markdown` deep in it) each say `clippy` past the head - while a trivial one opens with it (T96 "clippy `doc_markdown`
//! red in ...", 472 T36 "unused #[`must_use`] return ...", T135 "make pool-hold's usage line says ..."), and the carry's title states
//! its class within the head (`finding f172 (prose, ...`). Over the 103 lines as filed on `staging` (T152's builder, 2026-12-04):
//! 8 of the 14 trivial read so, none of the 89 others. The other six (T125, T128, T149, 470 T94, T96, 472 T38) are judgments no word
//! decides: their escape is the filer's own reading.
//!
//! WHY `typo` AND `wording` ONLY AS THE TITLE'S SUBJECT (`a typo in`, `the wording of`; 468 T152's fix-up, review f222): matched
//! anywhere in the head they refused real work - over every box in `specs/*/tasks.md` on 2026-12-04, 10 matched and at least 7 were
//! real (375 T05, 385 T65, T118, 405 T87, 311 T10, 318 T15 and 468 T152 itself, "wording" in its list of nits).

use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_shared::escape::enough;

use crate::tick::text::re;
use crate::tick::Env;
use crate::{reply, Reply};

/// How many characters of a title, its leading tags dropped, [`class`] reads (the module's doc).
pub const HEAD: usize = 140;

/// The escape that files a title [`class`] reads as trivial.
pub const ESCAPE: &str = "TRIVIAL_TASK_OK";

static WORDS: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)^(?:an? |the )?(?:typos? (?:in|at)|wording (?:of|in))\b|\b(?:clippy|doc_markdown|must_use|rustfmt|lint red|warns? at every build|doc comments?|doc line|usage (?:line|text))\b|\(prose, ",
    )
});
static TAGS: LazyLock<Regex> = LazyLock::new(|| re(r"^(?:\s*\[[^\]]*\])*\s*"));

/// The word that reads `title` as a trivial finding (the module's doc), found in its first [`HEAD`] characters past its tags.
#[must_use]
pub fn class(title: &str) -> Option<String> {
    let start = TAGS.find(title).ok().flatten().map_or(0, |m| m.end());
    let head: String = title[start..].chars().take(HEAD).collect();
    let found = WORDS.find(&head).ok().flatten()?;
    Some(found.as_str().trim_matches(['(', ',', ' ']).to_owned())
}

/// `make task-add`'s refusal, nothing written, of a `title` [`class`] reads as trivial; [`ESCAPE`]`="<reason>"` files it anyway,
/// recorded (`make guard-log GUARD=task-add`).
pub(super) fn refusal(title: &str, env: Env) -> Option<Reply> {
    let word = class(title)?;
    let escape = env(ESCAPE).map(|w| w.trim().to_owned()).unwrap_or_default();
    if enough(&escape) {
        super::record("escaped", &escape, ESCAPE);
        return None;
    }
    super::record("blocked", title, "trivial-title");
    Some(reply(
        String::new(),
        format!(
            "task-add: refused, nothing written - the title reads as a trivial finding (`{word}`: a lint, a wording, a doc line; 468 T152): fix it in your own commit, or leave it to the batch's fix-up, rather than filing a task; one that cannot be done in place: {ESCAPE}=\"<why>\"\n"
        ),
        2,
    ))
}

#[cfg(test)]
mod tests;
