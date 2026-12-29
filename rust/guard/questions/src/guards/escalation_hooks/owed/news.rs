// News for the GM that a helper handed the session, on the owed list since the runner wrote it there (`karo_lane::owed_due::news`). It is told
// at their next message or some hours on, and a session that judged it could wait longer let it go: on 2026-12-26 a question for the GM,
// asleep then, was answered "NOT NEEDED" and stood nowhere after. So it stays till a message to them holds it, which is read here at each
// Stop, or till the session quotes their answer to it, which is looked up in the transcripts (`make owed-done ID= ANSWERED=`). A reason of
// the session's own closes nothing.

use std::path::Path;

use karo_base::state::field;
use karo_hooks::protocol::Event;
use karo_lane::owed_due::{stamp, GM_NEWS};
use karo_lane_facts::turns::transcripts;
use serde_json::{json, Value};

use super::super::complaint::moment::{holds as quotes, utc};
use super::super::lapse::human;
use super::super::{backward, backward_where, names, SAID};
use super::{
    boundary, change, close, dir, is_news, now, open_rows, parts, record, words, Part, SHARED,
};

// The field of an item that was told to the GM with its question left out: when, last.
const UNASKED: &str = "unasked";

// What the GM may be called in another session's message.
const CALLED: [&str; 2] = ["gm", "eli"];

// How the item `id` is closed, as the session is told, and why its last telling did not close it.
pub(crate) fn how(id: impl std::fmt::Display, row: &Value) -> String {
    let say = match field(row, UNASKED) {
        "" => "say it to the GM in these words or near them, and it closes by itself".to_owned(),
        at => format!("told at {at} without its question, so it stays: ask the GM that question, and it closes by itself"),
    };
    format!("{say}; answered already: make owed-done ID={id} ANSWERED=\"<their words>\"")
}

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

// Whether `quote` is enough of `message` to be an answer: two words or more of it, or all of it.
fn quoted(message: &str, quote: &str) -> bool {
    let bare = |t: &str| t.trim().trim_end_matches(['.', '!']).to_lowercase();
    let enough = quote.split_whitespace().count() > 1;
    quotes(message, quote) && (enough || bare(message) == bare(quote))
}

// Another session's message in `rec`, sent or queued: its name and words.
fn relayed(rec: &Value) -> Option<(&str, &str)> {
    let sent = rec.get("origin");
    let from = sent.or_else(|| rec.pointer("/attachment/origin"))?;
    (field(from, "kind") == "peer").then(|| (field(from, "name"), field(from, "body")))
}

// Whose words `quote` are in `rec`: the GM's own, or those of another session that name the GM; None where they are not in it.
fn whose(rec: &Value, quote: &str) -> Option<String> {
    if let Some(own) = human(rec) {
        return quoted(&own, quote).then(|| "the GM".to_owned());
    }
    let (name, body) = relayed(rec)?;
    let mut said = quote.split(|c: char| !c.is_alphanumeric());
    let of_gm = said.any(|w| CALLED.contains(&w.to_lowercase().as_str()));
    (of_gm && quoted(body, quote)).then(|| format!("the GM, as the session {name} said,"))
}

// The GM's answer to the item `row`, quoted in `quote`: the note it closes with. They may answer in another session, whose message then says
// so. An answer comes after what it answers, so words older than the item are none.
//
// # Errors
// No message since the item holds the words.
// PROCESS: GM_ESCALATIONS_FILTERED.gm_news_kept
pub(super) fn answer(clone: &Path, row: &Value, quote: &str) -> Result<String, String> {
    let since = field(row, "utc");
    let keep = |raw: &[u8]| names(raw, r#""human""#) || names(raw, r#""peer""#);
    let mut found = None;
    for path in transcripts(&dir(clone)) {
        let _ = backward_where(&path.to_string_lossy(), &keep, &mut |rec| {
            let at = utc(rec);
            if at.as_str() < since {
                return true;
            }
            let by = whose(rec, quote);
            found = by.map(|by| format!("answered by {by} at {at}: {quote}"));
            found.is_some()
        });
        if found.is_some() {
            break;
        }
    }
    found.ok_or_else(|| format!("no message since {since} holds ANSWERED=\"{quote}\". Copy two words or more from the GM's own message, a cut marked [...]; answered in another session: from its message to you, the words that name the GM"))
}

// What the GM was told in the turn that `event` ends: each text of it.
fn told(event: &Event) -> Vec<String> {
    let mut texts = vec![field(&event.input, SAID).to_owned()];
    let _ = backward(field(&event.input, "transcript_path"), &mut |rec| {
        texts.extend(parts(rec).into_iter().filter_map(|p| match p {
            Part::Said(text) => Some(text),
            _ => None,
        }));
        boundary(rec)
    });
    texts
}

// Closes the news that the turn `event` ends has told the GM.
// PROCESS: GM_ESCALATIONS_FILTERED.gm_news_kept
pub(crate) fn said(event: &Event, clone: &Path) {
    let mut waiting = open_rows(clone);
    waiting.retain(|(_, r)| is_news(r));
    // the transcript is read only where news stands open; a subagent tells the GM nothing
    if waiting.is_empty() || !field(&event.input, "agent_id").is_empty() {
        return;
    }
    let shown = told(event);
    let told = |r: &Value, by: fn(&str, &str) -> bool| {
        let news = field(r, GM_NEWS);
        shown.iter().any(|t| by(t, news))
    };
    let (waiting, mut left): (Vec<_>, Vec<_>) =
        waiting.into_iter().partition(|(_, r)| told(r, holds));
    left.retain(|(_, r)| told(r, shares));
    if !left.is_empty() {
        unasked(clone, &left);
    }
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

// Marks `told`, items whose facts the GM was told without their question.
fn unasked(clone: &Path, told: &[(usize, Value)]) {
    change(clone, |items| {
        for (id, _) in told {
            items[id - 1][UNASKED] = json!(stamp(now()));
        }
    });
}

#[cfg(test)]
mod tests;
