// THE HEAD START BEHIND THE SEAM (feature 491 T07; plan D1, D6): the lane's lint head start ([`super`]'s doc) as [`crate::run::seam`]'s
// loop - the reader's [`Desc`], the decider [`next`], the actor [`super::Making::act`]. The order is the one it had inline, unchanged:
//
// 1. nothing where no crate is red in lint or format, or the tree holds uncommitted tracked changes;
// 2. `make lint-fix` over each red crate up to the cap, one a call, a failing one named and the rest still run;
// 3. the tree and the repair read - nothing changed, no head start (491 T19: decided here, not inside the commit's git calls) - and
//    whether the commit may be taken whole ([`Whole`]) - the landing's first pass asked only where every other condition holds and
//    neither the tooling's crates nor whitespace alone settles it (468 T209);
// 4. what changed committed, its message saying why where it is whole;
// 5. a whole one taken at the batch's ref - or held, beside the review (468 T207) - and any other the builder's first pick.

use serde_json::{json, Value};

use super::super::{asked, units_of, EARLY, REF};
use super::{Lint, EVENT, HELD, KEPT, WHOLE};
use crate::run::seam::Action;
use crate::run::short;

// THE DESCRIPTION the reader reads before the fixes: the batch and its repair, the tree's uncommitted changes and its HEAD, the
// attempt's red crates, the cap on them, whether no builder can be at work (`free`) and whether a whole commit is taken now or held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) struct Desc {
    pub batch: String,
    pub repair: String,
    pub dirty: bool,
    pub base: String,
    pub lint: Lint,
    pub cap: usize,
    pub free: bool,
    pub take: bool,
}

impl Desc {
    // The crates fixed, and those past the cap left to the builder whole.
    fn split(&self) -> (&[String], &[String]) {
        let crates = &self.lint.crates;
        crates.split_at(crates.len().min(self.cap))
    }
}

// What the fixes left: whether they changed any tracked file (491 T19: read here, so nothing changed ends the head start before a
// commit is asked), whether whitespace alone changed, the repair's units as its entry now holds them, and whether the batch's
// `fixup` line is at this base and its ref.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) struct Left {
    pub changed: bool,
    pub spaces: bool,
    pub units: Vec<String>,
    pub asked: bool,
}

// What the actor does, one call each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Do {
    // `make lint-fix` over this crate
    Fix(String),
    Read,
    // the landing's first pass asked of the fixes, uncommitted, this message the commit's
    Pass(String),
    // the fixes committed on the base with this message, kept at the head start's ref, the tree put back
    Commit(String),
    // the batch's ref moved from the base onto this commit
    Take(String),
}

// What each call returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Outcome {
    // the crate, and whether its call exited 0
    Fixed(String, bool),
    Read(Left),
    Passed(bool),
    // none where nothing changed or a step failed
    Committed(Option<String>),
    Took(bool),
}

// What becomes of the commit: the builder's first pick, taken as the fix-up's, or held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::run) enum End {
    Pick,
    Taken,
    Held,
}

// A head start made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) struct Made {
    pub commit: String,
    pub failed: Vec<String>,
    pub end: End,
}

// Why a head start is taken whole ([`super`]'s doc): every crate the tooling's (468 T93), a format red alone fixed by whitespace alone
// in any crate (468 T207), or the landing's first pass clear of the fixes (468 T209).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::run) enum Whole {
    Tooling,
    Spaces,
    Passed,
}

// Whether the commit may be taken whole: settled, or the first pass's to say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum May {
    No,
    Yes(Whole),
    Ask,
}

// Whether crate `dir` lies in the tooling ([`WHOLE`]).
fn tooling(dir: &str) -> bool {
    WHOLE.iter().any(|w| {
        dir.strip_prefix(w)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    })
}

// Whether the head start over `d`, its fixes leaving `left` and the crates `failed`, may be taken whole ([`super`]'s doc, TAKEN WHOLE):
// every call exited 0 over every red crate, no builder at work, the repair's every unit among the attempt's red lint and format
// lines and the batch's `fixup` line at that base and its ref - then every crate the tooling's, or every unit a format's and
// whitespace alone changed, else the first pass's to say.
fn may(d: &Desc, failed: &[String], left: &Left) -> May {
    let (now, past) = d.split();
    let among = |of: &[String]| left.units.iter().all(|u| of.contains(u));
    let clean = failed.is_empty() && past.is_empty() && !now.is_empty();
    let own = !left.units.is_empty() && among(&d.lint.units);
    if !(clean && own && d.free && left.asked) {
        May::No
    } else if now.iter().all(|c| tooling(c)) {
        May::Yes(Whole::Tooling)
    } else if left.spaces && among(&d.lint.formats) {
        May::Yes(Whole::Spaces)
    } else {
        May::Ask
    }
}

// The crates whose call failed among `outs`.
fn failed(outs: &[Outcome]) -> Vec<String> {
    let of = |o: &Outcome| match o {
        Outcome::Fixed(c, false) => Some(c.clone()),
        _ => None,
    };
    outs.iter().filter_map(of).collect()
}

// Why the commit is taken whole as `outs` have it, where it is.
fn whole(d: &Desc, outs: &[Outcome]) -> Option<Whole> {
    let of = |o: &Outcome| match o {
        Outcome::Read(left) => Some(may(d, &failed(outs), left)),
        Outcome::Passed(true) => Some(May::Yes(Whole::Passed)),
        _ => None,
    };
    match outs.iter().filter_map(of).next_back() {
        Some(May::Yes(w)) => Some(w),
        _ => None,
    }
}

// THE DECIDER: the next call after `outs`, or the head start's end - none where none was made ([`super`]'s doc, 1 to 5 above).
pub(in crate::run) fn next(d: &Desc, outs: &[Outcome]) -> Action<Do, Option<Made>> {
    let (now, _) = d.split();
    let made = |commit: &str, end: End| {
        let commit = commit.to_owned();
        let failed = failed(outs);
        Action::End(Some(Made {
            commit,
            failed,
            end,
        }))
    };
    match outs.last() {
        None if d.dirty || d.lint.crates.is_empty() => Action::End(None),
        // the fixes: one outcome a crate so far
        None | Some(Outcome::Fixed(..)) => {
            let c = now.get(outs.len()).cloned();
            Action::Do(c.map_or(Do::Read, Do::Fix))
        }
        // nothing changed: no commit, and no first pass asked of it
        Some(Outcome::Read(left)) if !left.changed => Action::End(None),
        Some(Outcome::Read(left)) if may(d, &failed(outs), left) == May::Ask => {
            Action::Do(Do::Pass(message(d, None)))
        }
        Some(Outcome::Read(_) | Outcome::Passed(_)) => {
            Action::Do(Do::Commit(message(d, whole(d, outs))))
        }
        Some(Outcome::Committed(None)) => Action::End(None),
        Some(Outcome::Committed(Some(sha))) => match whole(d, outs) {
            Some(_) if d.take => Action::Do(Do::Take(sha.clone())),
            Some(_) => made(sha, End::Held),
            None => made(sha, End::Pick),
        },
        Some(Outcome::Took(ok)) => {
            let end = if *ok { End::Taken } else { End::Pick };
            made(&kept_sha(outs), end)
        }
    }
}

// The commit made among `outs`.
fn kept_sha(outs: &[Outcome]) -> String {
    let of = |o: &Outcome| match o {
        Outcome::Committed(sha) => sha.clone(),
        _ => None,
    };
    outs.iter().find_map(of).unwrap_or_default()
}

// The commit's message, `whole` why it is taken as the fix-up's.
fn message(d: &Desc, whole: Option<Whole>) -> String {
    let why = match whole {
        None => "",
        Some(Whole::Tooling) => ", taken whole as the fix-up (468 T93): every crate lints clean after it\n\nGUARD_EDIT_OK: 468 T93 - clippy's machine fixes and the format alone, made by the lane",
        Some(Whole::Spaces) => ", taken whole as the fix-up (468 T207): a format red alone, its fix whitespace alone\n\nGUARD_EDIT_OK: 468 T207 - the format alone, whitespace alone, made by the lane",
        Some(Whole::Passed) => ", taken whole as the fix-up (468 T209): the landing's first pass asks nothing of it\n\nGUARD_EDIT_OK: 468 T209 - clippy's machine fixes and the format alone, made by the lane, the first pass clear",
    };
    format!(
        "lane: clippy --fix and format of {} - the head start of fix-up {} (batch {}, 468 T73){why}",
        d.split().0.join(" "),
        d.repair,
        d.batch
    )
}

// The [`EVENT`] line of the head start `m`: naming the batch's ref where it was taken there, and the reds it answers where held.
pub(in crate::run) fn fields(d: &Desc, m: &Made) -> Value {
    let (now, left) = d.split();
    let mut fields = json!({"repair": d.repair, "batch": d.batch, "commit": m.commit, "base": d.base, "crates": now, "failed": m.failed, "left": left});
    match m.end {
        End::Pick => {}
        End::Taken => fields["fixup"] = json!(format!("{REF}{}", d.batch)),
        End::Held => {
            fields[HELD] = json!(true);
            fields["units"] = json!(d.lint.units);
        }
    }
    fields
}

// The words the `owed` line adds for the head start `m`, its builder's first pick.
pub(in crate::run) fn words(d: &Desc, m: &Made) -> String {
    let (now, left) = d.split();
    let rest = if left.is_empty() {
        String::new()
    } else {
        format!(", {} crate(s) past its cap left whole", left.len())
    };
    format!(
        "; the lane's clippy --fix and format of {} crate(s) committed at {} ({KEPT}{}{rest}): its builder takes it first - git cherry-pick -n {} - and mends only what is still red",
        now.len(),
        short(&m.commit),
        d.batch,
        m.commit
    )
}

// Where a held head start stands at the poll ([`super::held`]'s doc): none of the batch's, held still, or the `linted` line of one to
// take now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Stand<'a> {
    None,
    Held,
    Take(&'a Value),
}

// Batch `id`'s held head start among the lane's `lines`, `units` the units a repair's entry now holds and `reviewing` whether the
// review's reply is still waited for.
pub(in crate::run) fn stand<'a>(
    lines: &'a [Value],
    id: &str,
    units: impl Fn(&str) -> Vec<String>,
    reviewing: bool,
) -> Stand<'a> {
    let Some(early) = asked(lines, id).filter(|x| x[EARLY] == true) else {
        return Stand::None;
    };
    let r = early["repair"].as_str().unwrap_or_default();
    let mut linted = lines.iter().rev();
    let last = linted.find(|x| x["event"] == EVENT && x["repair"] == r);
    let Some(kept) = last.filter(|x| x[HELD] == true) else {
        return Stand::None;
    };
    // a later red or a red reply joined the repair: the builder's, the head start its first pick
    let whole = units_of(kept);
    if !units(r).iter().all(|u| whole.contains(u)) {
        return Stand::None;
    }
    if !super::super::unbriefed::ended(lines, early) || reviewing {
        return Stand::Held;
    }
    Stand::Take(kept)
}

// The held line `kept` as one taken at the ref `at`: without its hold.
pub(in crate::run) fn taken(kept: &Value, at: &str) -> Value {
    let mut fields = kept.clone();
    if let Some(m) = fields.as_object_mut() {
        m.retain(|k, _| !["utc", "event", HELD, "units"].contains(&k.as_str()));
        m.insert("fixup".to_owned(), json!(at));
    }
    fields
}

#[cfg(test)]
mod tests;
