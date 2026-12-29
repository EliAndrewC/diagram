// PROCESS: BUILDER_SCHEDULING_POLICY.priority_asked
// WHETHER THE GM CALLED IT A PRIORITY IS ASKED AT FILING. A task he had called one was filed on a line that neither quoted nor named him,
// and waited as plain work. No reading of the title would have caught that, so every `make task-add` says it (`PRIORITY=`), and its task
// takes its place as it is filed:
//
// - `first`: at the head of the priority's list, as `make prioritize` puts it;
// - `last: <reason>`: at its end, where the word in his quote is said of something else, where he put the work off himself, or where its kind
//   is on hold. A name on the list already is not moved;
// - `no`: his words do not call it a priority, and it gets no place. Refused where the title quotes him (`the GM, <date>: '...'`) and
//   the quote holds one of [`WORDS`], and where it quotes him of the last days or names a message of his of then, whatever the words
//   ([`called_out::fresh`]): what he noticed enough to call out goes first, behind owed repairs and `[blocking]` work alone.
//
// Not asked: a filing that is not `make task-add`'s own (`need` false, as the lane's carry is), and a close-out's fix round
// (`CLOSE_OUT=`), which its close-out alone briefs and which so takes no place. A note under another box (`FOLD_INTO=`) is asked, and the
// place is that box's.

use karo_gate_core::record::repo::utc_now;
use karo_gate_task_brief::pool_hold::run::prioritize;
use karo_queue::builder_queue::called_out;
use karo_text::py_text::strip;

use crate::tick::Env;
use crate::{reply, Reply};

// What the GM calls a priority by.
const WORDS: [&str; 7] = [
    "priorit",
    "critical",
    "crucial",
    "urgent",
    "as soon as possible",
    "front of the queue",
    "blocker",
];

// The place a filing takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Place {
    First,
    // At the end, with the reason.
    Last(String),
    // None, as the filing says.
    No,
    // Not asked.
    Unasked,
}

fn refusal(why: &str) -> Reply {
    reply(
        String::new(),
        format!("task-add: refused, nothing written - {why}\n"),
        2,
    )
}

// The word of [`WORDS`] in what `title` quotes of the GM.
fn called(title: &str) -> Option<&'static str> {
    called_out::quoted(title)
        .into_iter()
        .map(|(_, his)| his.to_lowercase())
        .find_map(|his| WORDS.into_iter().find(|w| his.contains(w)))
}

// Why `PRIORITY=no` is refused of `title` at `now`, if it is.
fn not_no(title: &str, now: f64) -> Option<String> {
    if let Some(w) = called(title) {
        return Some(format!("PRIORITY=no, and the GM's words it quotes hold `{w}`: PRIORITY=first, or where the word is said of something else PRIORITY=\"last: <reason>\""));
    }
    let date = called_out::fresh(title, now)?;
    Some(format!("PRIORITY=no, and it holds what the GM called out on {date}: PRIORITY=first; or, where he put it off himself or its kind of work is on hold (research, map work), PRIORITY=\"last: <his words, or the hold>\""))
}

// The place `title`'s filing asks for (`TASK_PRIORITY`), or its refusal.
pub(super) fn asked(title: &str, env: Env, need: bool) -> Result<Place, Reply> {
    let given = |name: &str| strip(&env(name).unwrap_or_default()).to_owned();
    let said = given("TASK_PRIORITY");
    let closing = !given("TASK_CLOSE_OUT").is_empty();
    if !need || (closing && matches!(said.as_str(), "" | "no")) {
        return Ok(Place::Unasked);
    }
    if closing {
        return Err(refusal("PRIORITY= gives a close-out's fix round no place: its close-out briefs it. Leave PRIORITY= out"));
    }
    let (word, reason) = said.split_once(':').unwrap_or((&said, ""));
    match (word.trim(), reason.trim()) {
        ("first", "") => Ok(Place::First),
        ("last", "") => Err(refusal("PRIORITY=last gives its reason, that the word is said of something else than this task: PRIORITY=\"last: <reason>\"; else PRIORITY=first")),
        ("last", why) => Ok(Place::Last(why.to_owned())),
        ("no", "") => not_no(title, karo_os::iso::now())
            .map_or(Ok(Place::No), |why| Err(refusal(&why))),
        _ => Err(refusal("say whether the GM's words call this a priority: PRIORITY=first (the head of make prioritize's list), PRIORITY=\"last: <reason>\" (its end: the word is said of something else) or PRIORITY=no (they do not)")),
    }
}

// `said`, a filing's end, with the task `tid` (its box `title`, or the box a note was folded into) of the feature directory `d` given its
// `place` and that said. Where it cannot be written that is said too, and the filing stands.
pub(super) fn put(
    (root, d): (&std::path::Path, &std::path::Path),
    (tid, title): (&str, &str),
    place: &Place,
    mut said: Reply,
) -> Reply {
    if said.code != 0 {
        return said;
    }
    let (last, why) = match place {
        Place::First => (false, String::new()),
        Place::Last(why) => (true, format!(" (last: {why})")),
        Place::No => {
            said.stdout
                .push_str("task-add: given no place on the priority's list (PRIORITY=no)\n");
            return said;
        }
        Place::Unasked => return said,
    };
    let dir = d.file_name().unwrap_or_default().to_string_lossy();
    let number = karo_text::names::key_of(&dir);
    let put = prioritize::filed(root, (&number, tid, title), last, &utc_now());
    if put.code == 0 {
        said.stdout
            .push_str(&format!("task-add: its place{why} - {}", put.stdout));
    } else {
        said.stderr.push_str(&format!("task-add: {tid} filed, but given no place on the priority's list - {}make prioritize T={tid} F={number} puts it first\n", put.stderr));
    }
    said
}
