// A TRIVIAL FINDING IS NO TASK OF ITS OWN. A lint, a wording, a doc line or a test nit is a one-line change, and as a task it would
// cost a brief, a builder, a hand-in and a lane batch. [`class`] reads a title as trivial by its words, and both ways of filing ask
// it. `make task-add` refuses such a title, nothing written ([`refusal`]): it is to be fixed in the filer's own commit, and the
// escape is `TRIVIAL_TASK_OK="<why it cannot be done in place>"`. The tier review's carry (the lane's `review::carry`) folds such a
// finding into the next fix-up's list and files no task for it (`tier_review::fold`).
//
// WHY THE TITLE'S HEAD ONLY ([`HEAD`] characters, its leading `[tag]`s dropped): a real defect may name a lint in passing further
// on, while a trivial one opens with it, and the carry's titles state their class within the head (`finding f172 (prose, ...`).
// Some trivial titles hold none of the words [`class`] looks for. No word decides them, so they are filed unless their filer judges
// otherwise.
//
// WHY `typo` AND `wording` ONLY AS THE TITLE'S SUBJECT (`a typo in`, `the wording of`): real work names them too, and matched
// anywhere in the head they refused more real tasks than trivial ones.

use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_base::escape::enough;

use crate::re;
use crate::tick::Env;
use crate::{reply, Reply};

// How many characters of a title, its leading tags dropped, [`class`] reads.
pub const HEAD: usize = 140;

// The escape that files a title [`class`] reads as trivial.
pub const ESCAPE: &str = "TRIVIAL_TASK_OK";

static WORDS: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)^(?:an? |the )?(?:typos? (?:in|at)|wording (?:of|in))\b|\b(?:clippy|doc_markdown|must_use|rustfmt|lint red|warns? at every build|doc comments?|doc line|usage (?:line|text))\b|\(prose, ",
    )
});
static TAGS: LazyLock<Regex> = LazyLock::new(|| re(r"^(?:\s*\[[^\]]*\])*\s*"));

// The word that makes `title` read as a trivial finding, found in its first [`HEAD`] characters past its tags; None for any other
// title.
#[must_use]
pub fn class(title: &str) -> Option<String> {
    let start = TAGS.find(title).ok().flatten().map_or(0, |m| m.end());
    let head: String = title[start..].chars().take(HEAD).collect();
    let found = WORDS.find(&head).ok().flatten()?;
    Some(found.as_str().trim_matches(['(', ',', ' ']).to_owned())
}

// `make task-add`'s refusal of a `title` that [`class`] reads as trivial, nothing written. [`ESCAPE`]`="<reason>"` files it anyway;
// both are recorded (`make guard-log GUARD=task-add`).
pub(super) fn refusal(title: &str, env: Env) -> Option<Reply> {
    let word = class(title)?;
    let escape = env(ESCAPE).map(|w| w.trim().to_owned()).unwrap_or_default();
    if enough(&escape) {
        // ESCAPE RECORDED HERE: TRIVIAL_TASK_OK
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
