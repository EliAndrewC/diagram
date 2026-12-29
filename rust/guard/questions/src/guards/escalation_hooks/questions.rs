// THE GM'S QUESTIONS AT HIS PROMPT AND AT THE STOP (`karo_records::gm_questions`, the one list). A question said to him once was forgotten when
// he missed it, and one he had answered stood open because nothing tied his message to it. So:
//
// - At his message the prompt hook hands the session the questions its answer must carry: the whole open list where he is back after hours
//   away, else those due that day. It names too the ones his message may answer, for the session to close.
// - At the Stop each question the final message puts to him is recorded as said, and the message is refused, once a message, while one that
//   is due is not in it, or one his message may answer is neither closed nor in it. A `know` one is never refused: it waits for his next
//   message. Nor is one refused as due whose `escalation-check` is out, since only the check's return can settle it.

use std::path::Path;

use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event};
use karo_os::iso::{epoch, now, utc};
use karo_os::session::Session;
use karo_records::gm_questions::{self as list, Level, Question, Status, Turn};
use karo_text::regex::Lazy;

use super::{get, gm_last_at, message_key, promise, re, read_state, refuse_stop, write_fields};

// The guards' state's fields: whether the GM opened the turn, whether his message was a return, and the ids it may answer.
const HIS: &str = "gm_turn";
const BACK: &str = "gm_back";
const ANSWERS: &str = "gm_may_answer";

// The words of a return, as he says it: "I'm back", "hey, how's it going?".
static RETURN: Lazy = Lazy::new(
    |t| {
        let t = t.to_lowercase();
        ["back", "how", "what", "catch", "where"]
            .iter()
            .any(|w| t.contains(w))
    },
    || {
        re(
            r"(?i)\b(i'?m|i am) back\b|\bhow('?s| is) (it|everything|that|this|all that) (going|coming along)\b|\bhow are things\b|\bwhat'?s up\b|\bwhat did i miss\b|\bcatch me up\b|\bwhere (are we|do things stand|do we stand)\b",
        )
    },
);

fn knob(name: &str, default: f64) -> f64 {
    karo_text::env::opt(name)
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

// The time `t` in whole seconds.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a clock's seconds, never negative"
)]
fn whole(t: f64) -> u64 {
    t as u64
}

// The time `t` as the list writes one.
fn stamp(t: f64) -> String {
    utc(whole(t))
}

// The turn as the guards' state in `clone` has it, `since` the GM's last message.
fn turn(clone: &Path, since: f64, now: f64) -> Turn {
    let state = read_state(clone);
    Turn {
        his: !get(&state, HIS).is_empty(),
        back: !get(&state, BACK).is_empty(),
        since,
        now,
        back_s: knob("KARO_GM_BACK_S", list::BACK_S),
        urgent_s: knob("KARO_GM_URGENT_S", list::URGENT_S),
    }
}

// Whether the GM's `prompt` may answer `q`: it names its id, a task or feature that its words name, or its subject (each word of four letters
// or more).
// PROCESS: GM_REVIEW_AFTER_LANDING.answer_closes
fn may_answer(q: &Question, prompt: &str) -> bool {
    let named = |word: &str| {
        let word = word.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        let own = word.rsplit(['.', ':']).next().unwrap_or(word);
        let task = own.len() > 1
            && own.starts_with(['F', 'S', 'T'])
            && own[1..].bytes().all(|b| b.is_ascii_digit());
        task && list::holds(prompt, own)
    };
    let mut words = [&q.about, &q.waits, &q.question]
        .into_iter()
        .flat_map(|t| t.split([' ', ',']));
    let mut subject = q
        .about
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| w.len() > 3)
        .peekable();
    list::holds(prompt, &q.id)
        || words.any(named)
        || (subject.peek().is_some() && subject.all(|w| list::holds(prompt, w)))
}

fn listed(questions: &[&Question]) -> String {
    let lines: Vec<String> = questions
        .iter()
        .map(|q| format!("  {}", q.line()))
        .collect();
    lines.join("\n")
}

const CLOSING: &str = "make gm-answered ID=<id> WORDS=\"<his words>\" WHERE=<the task or file that now holds them>; make gm-seen IDS=<ids> WORDS=\"<his words>\" for a `know` one; make gm-overtaken ID=<id> REASON=\"<why>\" for one events have settled";

// What is done with the questions of `may` that his message does not answer: nothing where the list of the due ones names each.
fn rest<T: AsRef<str>>(may: &[T], due: &[&Question]) -> &'static str {
    if may.iter().any(|id| due.iter().all(|q| q.id != id.as_ref())) {
        "; put the rest to him by id"
    } else {
        ""
    }
}

// What the prompt hook hands the session at `prompt`: nothing where the GM did not write it (`his`), whose turn is then marked as no answer
// to him where it opens one (`opens`).
// PROCESS: GM_REVIEW_AFTER_LANDING.whole_list_on_return
// PROCESS: GM_REVIEW_AFTER_LANDING.answer_closes
pub(super) fn note(
    clone: &Path,
    prompt: &str,
    (his, opens): (bool, bool),
    at: f64,
) -> Option<String> {
    if !his {
        if opens {
            write_fields(clone, &[(HIS, String::new()), (BACK, String::new())]);
        }
        return None;
    }
    let common = karo_text::layout::common_dir(clone)?;
    // a list that cannot be written is read as it stands; the commands that write it say why
    let _ = list::sync(clone);
    let open = list::open(clone);
    let away = list::gm_wrote(&common).is_some_and(|t| at - t >= turn(clone, t, at).back_s);
    let back = away || RETURN.is_match(&prompt.replace('\u{2019}', "'"));
    let answers: Vec<&Question> = open.iter().filter(|q| may_answer(q, prompt)).collect();
    let ids: Vec<&str> = answers.iter().map(|q| q.id.as_str()).collect();
    write_fields(
        clone,
        &[
            (list::GM_AT, stamp(at)),
            (HIS, "1".to_owned()),
            (BACK, if back { "1" } else { "" }.to_owned()),
            (ANSWERS, ids.join(" ")),
        ],
    );
    let now = turn(clone, at, at);
    let due: Vec<&Question> = open.iter().filter(|q| list::due(q, &now)).collect();
    let mut out = Vec::new();
    if !due.is_empty() {
        let why = if back {
            "THE GM IS BACK: put every question still open to him in this answer"
        } else {
            "QUESTIONS WAIT ON THE GM: put those still open to him in this answer"
        };
        out.push(format!(
            "{why}, as one list, each on a line with its id, its question and what waits on it:\n{}",
            listed(&due)
        ));
    }
    if !answers.is_empty() {
        out.push(format!(
            "HIS MESSAGE MAY ANSWER {}. Close each it answers ({CLOSING}){}.",
            ids.join(", "),
            rest(&ids, &due)
        ));
    }
    (!out.is_empty()).then(|| out.join("\n"))
}

// The Stop's reading: the questions the final message puts to the GM recorded, and the message refused once for those it owes him.
// PROCESS: GM_REVIEW_AFTER_LANDING.said_until_answered
// PROCESS: GM_REVIEW_AFTER_LANDING.answer_closes
pub(super) fn stop(event: &Event, session: &Session, clone: &Path, at: f64) -> Vec<Answer> {
    let Some(common) = karo_text::layout::common_dir(clone) else {
        return Vec::new();
    };
    let _ = list::sync(clone);
    let open = list::open(clone);
    if open.is_empty() {
        return Vec::new();
    }
    let input = &event.input;
    let (said, key) = (field(input, "last_assistant_message"), message_key(input));
    let (put, mut unput): (Vec<&Question>, Vec<&Question>) =
        open.iter().partition(|q| q.put_in(said));
    unput.retain(|q| q.level != Level::Know);
    let ids: Vec<String> = put.iter().map(|q| q.id.clone()).collect();
    let _ = list::say(&common, &ids, &key, &stamp(at));
    let state = read_state(clone);
    // a message he sent while a turn ran is in the transcript alone
    let last = gm_last_at(field(input, "transcript_path"));
    let since = list::gm_wrote(&common)
        .unwrap_or(0.0)
        .max(epoch(&format!("{last}Z")));
    if since <= 0.0 || get(&state, "kept_told") == key {
        return Vec::new();
    }
    let now = turn(clone, since, at);
    let answers = get(&state, ANSWERS);
    let judging = promise::filter_awaited(&state, whole(at));
    // an urgent one is said to him first and judged after
    let awaits = |q: &Question| judging && q.status == Status::Owed && q.level != Level::Urgent;
    let due: Vec<&Question> = unput
        .iter()
        .copied()
        .filter(|q| list::due(q, &now) && !awaits(q))
        .collect();
    let left: Vec<&str> = unput
        .iter()
        .map(|q| q.id.as_str())
        .filter(|id| now.his && answers.split(' ').any(|a| a == *id))
        .collect();
    let mut why = Vec::new();
    if !due.is_empty() {
        why.push(format!("QUESTIONS WAIT ON THE GM and your final message does not put them to him:\n{}\nPut those still open to him as one list, each on a line with its id, its question and what waits on it.", listed(&due)));
    }
    if !left.is_empty() {
        why.push(format!(
            "HIS MESSAGE MAY ANSWER {}. Close each it answers ({CLOSING}){}.",
            left.join(", "),
            rest(&left, &due)
        ));
    }
    if why.is_empty() {
        return Vec::new();
    }
    write_fields(clone, &[("kept_told", key)]);
    refuse_stop(event, session, "question-unsaid", why.join("\n"))
}

// [`note`] and [`stop`] by the live clock.
pub(super) fn note_now(clone: &Path, prompt: &str, whose: (bool, bool)) -> Option<String> {
    note(clone, prompt, whose, now())
}

pub(super) fn stop_now(event: &Event, session: &Session, clone: &Path) -> Vec<Answer> {
    stop(event, session, clone, now())
}

#[cfg(test)]
mod tests;
