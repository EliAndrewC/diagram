// News for the GM that a helper handed the session, on the owed list since the runner wrote it there (`l7r_lane::owed_due::keep_news`). The
// session is woken with it once, and one that judged it could wait let it go: on 2026-12-26 a question for the GM, asleep then, was answered
// "NOT NEEDED" and stood nowhere after. So it stays till a message that was shown to them holds it, which is read here at each Stop, and no
// command closes it.

use std::path::Path;

use l7r_base::state::field;
use l7r_hooks::protocol::Event;
use l7r_lane::owed_due::GM_NEWS;
use l7r_lane_facts::shown::marked;

use super::super::{backward, SAID};
use super::{boundary, change, close, is_news, open_rows, parts, record, words, Part, SHARED};

// How it is closed, as the session is told.
pub(crate) const HOW: &str = "say it to the GM in these words or near them, under a mark (`CHANGED:`, `QUESTION:`) in a turn they did not start, and it closes by itself";

// The part of the news' words that a message must share to hold it, one in so many. The session may tell it shorter than the helper did, but a
// line that only names its subject does not tell it.
// PROCESS: GUESS
const PART: usize = 3;

// The sentences of `text` that ask something, as one text.
fn asks(text: &str) -> String {
    let all = text
        .split_inclusive(['?', '\n'])
        .filter(|s| s.ends_with('?'));
    // a stop ends a sentence where a space follows it: `status.rs` is one word
    let last = all.map(|s| s.rsplit(". ").next().unwrap_or(s));
    last.collect::<Vec<_>>().join(" ")
}

// Whether `message` tells `news`, and asks what it asks: the facts told with their question left out would lose the question.
fn holds(message: &str, news: &str) -> bool {
    let asked = asks(news);
    shares(message, news) && (asked.is_empty() || shares(&asks(message), &asked))
}

// Whether `message` has enough of the words of `news`.
fn shares(message: &str, news: &str) -> bool {
    let of = words(news);
    if of.is_empty() {
        return message.contains(news.trim());
    }
    let said = words(message);
    let shared = of.iter().filter(|w| said.contains(w)).count();
    shared >= of.len().div_ceil(PART).max(SHARED).min(of.len())
}

// What the GM was shown of the turn that `event` ends: each text of it, or in a turn they did not start (`quiet`) those under a mark.
fn told(event: &Event, quiet: bool) -> Vec<String> {
    let mut texts = vec![field(&event.input, SAID).to_owned()];
    let _ = backward(field(&event.input, "transcript_path"), &mut |rec| {
        texts.extend(parts(rec).into_iter().filter_map(|p| match p {
            Part::Said(text) => Some(text),
            _ => None,
        }));
        boundary(rec)
    });
    texts.retain(|t| !quiet || marked(t).is_some());
    texts
}

// Closes the news that the turn `event` ends has told the GM.
// PROCESS: GM_ESCALATIONS_FILTERED.gm_news_kept
pub(crate) fn said(event: &Event, clone: &Path, quiet: bool) {
    let mut waiting = open_rows(clone);
    waiting.retain(|(_, r)| is_news(r));
    // the transcript is read only where news stands open; a subagent tells the GM nothing
    if waiting.is_empty() || !field(&event.input, "agent_id").is_empty() {
        return;
    }
    let shown = told(event, quiet);
    waiting.retain(|(_, r)| shown.iter().any(|t| holds(t, field(r, GM_NEWS))));
    if waiting.is_empty() {
        return;
    }
    let (closed, _) = change(clone, |items| {
        let mut all = Vec::new();
        for (id, _) in &waiting {
            all.extend(items.get_mut(id - 1).map(|r| close(r, "said to the GM")));
        }
        all.join("; ")
    });
    record("owed", "done", &closed, "said to the GM");
}

#[cfg(test)]
mod tests;
