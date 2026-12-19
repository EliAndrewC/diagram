// THE FIX-UP'S ASK BEHIND THE SEAM (feature 491 T06; plan D1, D6, `plan/m1-runner-run.md`'s "The order inside it"): what a red
// attempt owes the batch's ONE fix-up ([`super`]'s doc), as [`crate::run::seam`]'s loop - the reader's [`Desc`], the decider [`next`],
// the actor [`Owing::act`]. The order is the one [`super::owed`] had inline, unchanged:
//
// 1. a fix-up owed while the gate ran (468 T18) answers the attempt whatever else it shows: its line written again, its head start
//    made and its builder briefed, or neither where the runner's builder started at the early red (468 T227);
// 2. an owed guard message no ejection answers, the one fix-up spent, stops the runner (464 T142);
// 3. a halving, a spent fix-up, a red with nothing one pass fixes or placed on no change goes on by the rules before it;
// 4. a red of another kind beside it goes on with the verdict narrowed to what no fix-up answers (461 T165);
// 5. else the fix-up is asked, its lint head start made, and its builder owed unless that head start was taken whole (468 T93).

use std::path::Path;

use serde_json::{json, Value};

use super::head::{self, Head};
use super::{ask, brief_of, early_at, shown, Fix, EARLY, FOLDED, KIND};
use crate::attribute::{self, Verdict};
use crate::dispatch::builder;
use crate::log;
use crate::run::seam::{drive, Action};
use crate::run::{stopped, HandIn, Lane, Redden};

// THE DESCRIPTION the reader reads before the step: whether the fix-up was owed while the gate ran, the halving under way, the one
// fix-up spent, and the red as the attempt left it (`review`: a red tier review rides it).
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "four independent facts the reader found, no state among them"
)]
pub(in crate::run) struct Desc {
    pub early: bool,
    pub halving: bool,
    pub spent: bool,
    pub units: Vec<String>,
    pub one_pass: Vec<String>,
    pub verdict: Verdict,
    pub stray: Verdict,
    pub review: bool,
}

impl Desc {
    // THE READER: the red attempt `out` as it stands, `early` whether a fix-up was owed while its gate ran, a halving under way and
    // the one fix-up spent.
    fn read(out: &Redden, early: bool, (halving, spent): (bool, bool)) -> Self {
        Self {
            early,
            halving,
            spent,
            units: out.units.clone(),
            one_pass: out.one_pass.clone(),
            verdict: out.verdict.clone(),
            stray: out.stray.clone(),
            review: !out.review.is_empty(),
        }
    }
}

// A fix-up owed while the gate ran: its repair, whether the runner holds its builder's brief (468 T93), and whether the runner's
// builder started at the early red (468 T227).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) struct Early {
    pub repair: String,
    pub free: bool,
    pub started: bool,
}

// A fix-up asked now: its repair, the ref's name and its builder's brief.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) struct Asked {
    pub repair: String,
    pub name: String,
    pub brief: String,
}

// Which fix-up a head start is made for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum For {
    Early(Early),
    Asked(Asked),
}

impl For {
    fn repair(&self) -> &str {
        match self {
            Self::Early(e) => &e.repair,
            Self::Asked(a) => &a.repair,
        }
    }

    // Whether a head start may be taken whole: no builder can be at work yet (468 T93).
    fn free(&self) -> bool {
        match self {
            Self::Early(e) => e.free,
            Self::Asked(_) => true,
        }
    }
}

// What the actor does, one call each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Do {
    // the early `fixup` line written again, the attempt's whole red on it
    Again,
    // the fix-up asked: its ref, entry and `fixup` line
    Ask,
    // the lane's lint head start
    Head(For),
    // the runner's builder of an early fix-up briefed, the head start's words said
    Brief(Early, String),
    // the head start's words said to a builder at work
    Say(Early, String),
    // the asked fix-up's builder owed
    Owe(Asked, String),
}

// What each call returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Outcome {
    Again(Early),
    // none where the ref cannot be kept
    Asked(Option<Asked>),
    Head(For, Head),
    Said,
}

// How the step ends, as the run reads it.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::run) enum Fin {
    // the run ends, the batch open for its fix-up
    Wait,
    // the red goes on by the rules before the fix-up, with this verdict
    On(Verdict),
    // the runner stops on these owed guard messages
    Stop(Vec<String>),
}

// THE DECIDER: the next call after `outs`, or the step's end (the module's doc, 1 to 5).
pub(in crate::run) fn next(d: &Desc, outs: &[Outcome]) -> Action<Do, Fin> {
    let Some(last) = outs.last() else {
        return first(d);
    };
    match last {
        Outcome::Again(e) if e.started => Action::End(Fin::Wait),
        Outcome::Again(e) => Action::Do(Do::Head(For::Early(e.clone()))),
        Outcome::Asked(None) => Action::End(Fin::On(d.verdict.clone())),
        Outcome::Asked(Some(a)) => Action::Do(Do::Head(For::Asked(a.clone()))),
        Outcome::Head(of, Head::Words(words)) => said(of, words),
        // taken whole as the fix-up's commit, no builder owed (468 T93)
        Outcome::Head(..) | Outcome::Said => Action::End(Fin::Wait),
    }
}

// The line a head start's `words` ask for.
fn said(of: &For, words: &str) -> Action<Do, Fin> {
    match of {
        For::Asked(a) => Action::Do(Do::Owe(a.clone(), words.to_owned())),
        For::Early(e) if e.free => Action::Do(Do::Brief(e.clone(), words.to_owned())),
        For::Early(e) => words
            .strip_prefix("; ")
            .map_or(Action::End(Fin::Wait), |w| {
                Action::Do(Do::Say(e.clone(), w.to_owned()))
            }),
    }
}

// The step's first reading (the module's doc, 1 to 5).
fn first(d: &Desc) -> Action<Do, Fin> {
    if d.early {
        return Action::Do(Do::Again);
    }
    let messages = unplaced_messages(&d.one_pass, &d.verdict);
    if d.spent && !d.halving && !messages.is_empty() {
        return Action::End(Fin::Stop(messages));
    }
    // a red review's units ride the red (464 T20): the fix-up answers them and every one-pass red, placed or not, since a
    // bisection, the road an unplaced red takes, pushes its prefixes with the review's findings open (batch lane-15, 2026-11-29);
    // and so does an owed guard message (464 T142): one the base holds is red in every prefix, so a bisection ejects a change of
    // the set for it - lane-42's nine no-branch-hooks wordings, none of its seven changes' (2026-11-30)
    let unplaced = d.verdict == Verdict::Unplaced && !d.review && riding(&d.one_pass).is_empty();
    if d.halving || d.spent || d.one_pass.is_empty() || unplaced {
        return Action::End(Fin::On(d.verdict.clone()));
    }
    let other = |u: &String| !d.one_pass.contains(u);
    if !d.units.iter().any(other) {
        return Action::Do(Do::Ask);
    }
    Action::End(Fin::On(match &d.verdict {
        Verdict::Placed(placed) => {
            let holds = |(_, units): &&(usize, Vec<String>)| units.iter().any(other);
            Verdict::Placed(placed.iter().filter(holds).cloned().collect())
        }
        // on several changes or none: the reds no fix-up answers read alone (461 T165 (a), (c)) - placed on one change each,
        // ejected directly; else their candidates or every change halved, a change red only in its one-pass reds held
        _ => d.stray.clone(),
    }))
}

// The units of `one_pass` the fix-up answers wherever the record places them, read by their unit's form: the owed guard messages
// (464 T142, `Red::rides`) and the first-pass rows a fix-up fixes (462 T627, only those of the rows are one-pass).
pub(in crate::run) fn riding(one_pass: &[String]) -> Vec<&String> {
    let rides =
        |u: &&String| u.starts_with(attribute::MESSAGE_UNIT) || u.starts_with(attribute::ROW_UNIT);
    one_pass.iter().filter(rides).collect()
}

// The owed guard messages of `one_pass` that `verdict` places on no one change: none the run's ejection answers.
fn unplaced_messages(one_pass: &[String], verdict: &Verdict) -> Vec<String> {
    let on_one = |u: &String| match verdict {
        Verdict::Placed(placed) => placed.iter().any(|(_, units)| units.contains(u)),
        _ => false,
    };
    riding(one_pass)
        .into_iter()
        .filter(|u| u.starts_with(attribute::MESSAGE_UNIT) && !on_one(u))
        .cloned()
        .collect()
}

// Whether a first-pass refusal whose rows naming no change are `rows` is the one fix-up's ([`super::refused`]'s doc): there are some,
// each and every other red of `units` is one pass's, and the fix-up is not `spent`.
pub(in crate::run) fn fixes(
    rows: &[String],
    units: &[String],
    one_pass: &[String],
    spent: bool,
) -> bool {
    let one = |u: &String| one_pass.contains(u);
    !spent && !rows.is_empty() && rows.iter().all(one) && units.iter().all(one)
}

// The early `fixup` line `line` as the attempt's end writes it again: the attempt's whole red `units` on it, and `ended`.
fn again(line: &Value, units: &[String]) -> Value {
    let mut line = line.clone();
    if let Some(fields) = line.as_object_mut() {
        for k in ["utc", "event", EARLY] {
            fields.remove(k);
        }
        fields.insert("units".to_owned(), json!(units));
        fields.insert("ended".to_owned(), json!(true));
    }
    line
}

// The `owed` line of a fix-up asked over the `changes` changes of batch `id`'s red attempt `out`, its head start's words `head`.
fn asked_words(id: &str, out: &Redden, changes: usize, a: &Asked, head: &str) -> String {
    format!(
        "lane: batch {id} red at attempt {} only in what one pass fixes ({}) - nothing ejected, the batch open with its {changes} change(s) carried at {}: ONE fix-up builder is owed (repair {}, kind fixup), its one commit on top of that ref the batch's next attempt: {} - brief it: {}{head}",
        out.n,
        shown(&out.units),
        a.name,
        a.repair,
        out.attempt,
        a.brief
    )
}

// The `owed` line of an early fix-up (its `fixup` line `line`, repair `r`, brief `brief`) the runner briefs at its gate's end: the
// one line a session may read where the runner's brief or start fails (f168), the early line's brief and fold words, deferred and so
// never read, said again with the head start's `words`.
fn early_words(
    id: &str,
    out: &Redden,
    (line, r, brief): (&Value, &str, &str),
    words: &str,
) -> String {
    format!(
        "lane: batch {id}'s fix-up (repair {r}), its gate ended ({}): {} - ONE fix-up builder is owed (repair {r}, kind fixup), its one commit on top of {} the batch's next attempt - brief it: {brief}{}{words}",
        shown(&out.units),
        out.attempt,
        line["ref"].as_str().unwrap_or_default(),
        line[FOLDED].as_str().unwrap_or_default(),
    )
}

// The runner's line where batch `id`'s red `out` holds owed guard `messages` no ejection answers and its one fix-up is spent (464
// T142): nothing ejected - a bisection would eject a change for the base's wording - and the review named whole, run where its
// renderings are: the lane's `tree`. Its verdicts reach the candidate only through `origin/main` (the lane's tree is brought there
// at every attempt), so the line says so.
fn spent_on_messages(id: &str, out: &Redden, messages: &[String], tree: &Path) -> String {
    format!(
        "lane: batch {id} red at attempt {} in guard message(s) owed a review that no change of the set carries ({}), its one fix-up spent - the runner stopped, the batch open, nothing ejected: in {} run make guard-messages BUNDLE=1, dispatch ONE message-check on its bundle, record each verdict (make guard-messages KEY=<key> VERDICT=PASS|FAIL BY=\"<the agent's id>\"), land that record on main, then make lane-start: {}",
        out.n,
        shown(messages),
        tree.display(),
        out.attempt
    )
}

// THE FIX-UP ASKED ([`super`]'s doc): true where the red attempt `out` of `todo` in `tree` is red only in what one pass fixes, each
// red naming a change - the batch as carried kept at its ref, the one entry filed, the `fixup` line and the one `owed` line written,
// the fix told to end the run with the batch open (`halving`: a halving under way; 464 T02 asks it of a snapshot batch too) - or
// where the fix-up owed while its gate ran answers it. False where the red goes on by today's rules, `out`'s verdict the decider's.
//
// # Errors
//
// The entry or a line that could not be written; a set whose filing feature has no spec directory in the tree (`spec_of`); the
// runner's stop on owed guard messages.
pub(in crate::run) fn owed(
    l: &Lane,
    id: &str,
    tree: &Path,
    todo: &[&HandIn],
    out: &mut Redden,
    halving: bool,
    fix: &mut Fix,
) -> Result<bool, String> {
    let early = early_at(l.common, id, out.n, &out.attempt);
    let desc = Desc::read(out, early.is_some(), (halving, fix.spent));
    let of = Owing {
        l,
        id,
        tree,
        todo,
        out,
        line: early.unwrap_or_default(),
    };
    match drive(&desc, next, |a| of.act(a))? {
        Fin::Wait => {
            fix.spent = true;
            fix.waiting = true;
            Ok(true)
        }
        Fin::On(verdict) => {
            out.verdict = verdict;
            Ok(false)
        }
        Fin::Stop(messages) => stopped(l, id, spent_on_messages(id, out, &messages, tree)),
    }
}

// What the actor acts on: the red attempt, and the early `fixup` line (null where none).
struct Owing<'a> {
    l: &'a Lane<'a>,
    id: &'a str,
    tree: &'a Path,
    todo: &'a [&'a HandIn],
    out: &'a Redden,
    line: Value,
}

impl Owing<'_> {
    // THE ACTOR: one call, its outcome; no `if` over the repository's state.
    fn act(&self, a: Do) -> Result<Outcome, String> {
        let (l, id, out) = (self.l, self.id, self.out);
        match a {
            Do::Again => {
                l.append(KIND, &again(&self.line, &out.units))?;
                // an early line names its repair (`early_at` takes no other)
                let r = self.line["repair"].as_str().unwrap_or_default().to_owned();
                // no builder can be at work only where the runner holds its brief: the early `owed` line woke no session (468 T93)
                let free = builder::deferred(l.common, (id, &r));
                // 468 T227: the runner's builder started at the early red, its head start made then in a tree of its own - none
                // again here, where its cherry-pick would meet the builder's own fixes
                let started = !free && builder::started(&log::read(l.common), id, &r).is_some();
                return Ok(Outcome::Again(Early {
                    repair: r,
                    free,
                    started,
                }));
            }
            Do::Ask => {
                let red = (out.n, &out.units[..], &out.attempt[..]);
                return Ok(Outcome::Asked(ask(
                    l,
                    (id, self.tree),
                    self.todo,
                    red,
                    None,
                )?));
            }
            Do::Head(of) => {
                let made = head::start(
                    l,
                    (id, of.repair()),
                    (self.tree, &out.lint),
                    &out.attempt,
                    of.free(),
                )?;
                return Ok(Outcome::Head(of, made));
            }
            // 468 T87: the runner's builder, its brief held to the gate's end (`dispatch::builder`, BEFORE THE GATE ENDS), started now
            Do::Brief(e, words) => {
                let brief = brief_of(l, &e.repair);
                let said = early_words(id, out, (&self.line, &e.repair, &brief), &words);
                builder::owe(l.common, l.env, (id, &e.repair), &brief, &said)?;
            }
            Do::Say(e, words) => {
                let said = format!(
                    "lane: batch {id}'s fix-up (repair {}), its gate ended: {words}",
                    e.repair
                );
                l.append("owed", &json!({"batch": id, "line": said}))?;
            }
            // 468 T87: started by the runner where the knob says so, its lint head start made above
            Do::Owe(a, words) => {
                let said = asked_words(id, out, self.todo.len(), &a, &words);
                let brief = brief_of(l, &a.repair);
                builder::owe(l.common, l.env, (id, &a.repair), &brief, &said)?;
            }
        }
        Ok(Outcome::Said)
    }
}

#[cfg(test)]
mod tests;
