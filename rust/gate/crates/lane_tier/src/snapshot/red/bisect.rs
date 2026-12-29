// The bisection of a red snapshot (`red.rs`'s doc, steps 2 to 2c): the prefixes run, `develop` moved on each green one outside a
// span, and the first red change charged. Two things end the search early. One is a hand-in on `staging` that mends the red
// (`fixed.rs`), asked for before each check of a prefix and once more before the charge: then nothing is ejected. A fix that names
// nothing is asked for beside the prefixes and before the charge, by its green (`tip/question.rs`). The other is a
// prefix red on another case of the snapshot's hook suite (`stray.rs`): then the snapshot's red checks are run once more.
//
// A prefix red only in other tests is not red for the search (`lane_base`'s `attribute/another.rs`). Where none of the tests it
// fails is one the snapshot fails, a later change cured them, so the search goes on past it as past a green one; `develop` is not
// moved to it, and its `run` line says `another`. Read as red, such a prefix would end the search on a change that has nothing to
// do with the snapshot's red.
//
// A prefix that adds nothing to a tree the search holds an answer for, only a spec-only filing to a green one, or nothing to a red one
// that its failing crates rest on, takes that answer and is not run (`known.rs`). Its `run` line names the commit answered for it (`same`), with no check, and `develop` moves to it
// as to any green prefix.

use std::collections::HashMap;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use karo_event_log::guards::event_log_hooks::now_stamp;
use karo_gate_land_base::branches::{self, short, DEVELOP};
use karo_gate_land_carry::eject_revert::alone::{alone, picked};
use karo_gate_land_filing::fast_track::{promote, Unmoved};
use karo_gate_rustc_base::built::rests_on;
use serde_json::{json, Value};

use super::cures::{self, apart, lacking, rooted, rootless, Cure};
use super::fixed::{self, Fixed};
use super::known::{Known, Runs};
use super::named;
use super::stray::{self, Stray};
use super::tip::question::Asker;
use super::tip::Answered;
use super::{
    ejectable, files_of, git, hand_ins, inside, is_merge, one, owe_develop, spans, stands, stuck,
    tip, Own, Repair, Snap, Span, Tier, REPORTED, REPORTED_STEPS,
};
use crate::attribute::{self, cases};
use crate::log;
use crate::place::Place;
use crate::snapshot::{closes, order, untested};
use crate::tier::line;

// Why a search stopped short of its first red change: the red mended on `staging`, or an error.
enum End {
    Fixed(Fixed),
    Failed(String),
}

impl From<String> for End {
    fn from(e: String) -> Self {
        Self::Failed(e)
    }
}

// What a search found: the chain index of the first red prefix's last commit, with the repair or cure charged in its place, or a
// prefix red on another case of the snapshot's suite (`stray.rs`), or the chain indexes of the changes one or more of which brought the red,
// where no run tells which (`bisect/brought.rs`), or a red that `develop` holds itself (`bisect/base.rs`).
enum Found {
    Red(usize, Option<String>),
    Stray(Stray),
    Untold(Range<usize>),
    Develops(Own),
}

// The repairs the prefix ending at chain index `last` lacks while holding their dependents (step 2b).
fn wanting(repairs: &[Repair], last: usize) -> Vec<&Repair> {
    repairs
        .iter()
        .filter(|r| r.from <= last && last < r.to)
        .collect()
}

// The fixed parts a prefix is run with: the chain's spans, its `[blocking]` cures, its dependents' repairs, the red units, and
// the checks it runs. A fix on `staging` may name one of the units, and those that are hook suites are run by name (`named.rs`).
// `known` holds the answers of the trees already run with these units and checks.
struct With<'a> {
    lane: &'a [Value],
    spans: &'a [Span],
    cures: &'a [Cure],
    repairs: &'a [Repair],
    units: &'a [String],
    checks: &'a [String],
    known: &'a Runs,
}

// `develop` as the search moves it: its tip, and the last green prefix it took. The two differ where a spec-only filing was
// merged onto develop, which leaves the prefix behind the tip.
struct Develop {
    tip: String,
    base: String,
}

// How a search ended: whether `staging` moved by an ejection, and what of its red it answered. A part that another rule took over, a red merge
// of main or a stuck search, is answered whole.
pub(super) struct Ended {
    pub moved: bool,
    pub of: Answered,
}

impl Ended {
    // One that ejected nothing.
    pub(super) fn unmoved(of: Answered) -> Self {
        Self { moved: false, of }
    }
}

// Step 2 over the red `units`; where a fix on `staging` ended the search, its line said.
pub(super) fn bisect(
    t: &Tier,
    snap: &Snap,
    lane: &[Value],
    hand_ins: &[log::HandIn],
    repairs: &[Repair],
    (units, asker): (&[String], &Asker),
) -> Result<Ended, String> {
    let all = |()| Ended::unmoved(Answered::All);
    let spans = spans(snap.chain, lane);
    let cures = cures::of(t.common, snap, lane, hand_ins)?;
    let known = Runs::of(snap);
    let part = snap.part.map(|p| p.runs.targets());
    let with = With {
        lane,
        spans: &spans,
        cures: &cures,
        repairs,
        units,
        checks: part.as_deref().unwrap_or(t.checks),
        known: &known,
    };
    let mut develop = Develop {
        tip: snap.d.to_owned(),
        base: snap.d.to_owned(),
    };
    let mut found = search(t, snap, &with, (&mut develop, asker));
    // an end that charges no change is reached with the tip's answer still to come
    if let Ok(Found::Stray(_) | Found::Develops(_)) = found {
        if let Some(f) = asker.waited()? {
            found = Err(End::Fixed(f));
        }
    }
    let (found, instead) = match found {
        Ok(Found::Red(found, instead)) => (found, instead),
        // the snapshot's checks run again would be red in `develop`'s part
        Ok(Found::Stray(_)) if snap.part.is_some() => {
            return super::unsearched(t, snap, snap.red).map(all)
        }
        Ok(Found::Stray(s)) => {
            let moved = stray::again(t, snap, &develop.tip, units, &s)?;
            return Ok(Ended {
                moved,
                of: Answered::All,
            });
        }
        Ok(Found::Untold(among)) => {
            let d = develop.tip.as_str();
            return hand_ins::untold(t, snap, hand_ins, (units, among, d)).map(all);
        }
        Ok(Found::Develops(own)) => {
            owe_develop(t, snap, &own)?;
            return Ok(Ended::unmoved(Answered::Units(own.units)));
        }
        Err(End::Fixed(f)) => {
            fixed::said(t, snap, &f)?;
            return Ok(Ended::unmoved(f.of));
        }
        Err(End::Failed(e)) => return Err(e),
    };
    // at a red merge of main two repairs may be owed: main's own red, and the snapshot's reds that its prefix lacks, which are
    // the hand-ins'
    let d = develop.tip.as_str();
    let sha = instead.as_ref().unwrap_or(&snap.chain[found]);
    if is_merge(snap.tree, sha) {
        return hand_ins::merge_red(t, snap, lane, hand_ins, (sha, found + 1, d)).map(all);
    }
    if !ejectable(snap.tree, sha, lane) {
        return stuck::first(t, snap, hand_ins, sha, d).map(all);
    }
    if let Some(f) = tip::beside(t, snap, sha, snap.red)? {
        fixed::said(t, snap, &f)?;
        return Ok(Ended::unmoved(f.of));
    }
    let moved = one(t, snap, hand_ins, sha, snap.red, d)?;
    Ok(Ended {
        moved,
        of: shown_at(snap, found + 1, units),
    })
}

// The `units` that the red prefix of length `k` shows, by which its change is charged: all of them where its output tells none apart, or where
// it is the snapshot itself, which no prefix's run asks.
fn shown_at(snap: &Snap, k: usize, units: &[String]) -> Answered {
    if k == snap.chain.len() {
        return Answered::All;
    }
    let read = |p: &Path| std::fs::read_to_string(p).unwrap_or_default();
    let (whole, now) = (read(snap.attempt), read(&attempt_of(snap, k, Run::Search)));
    let shown = |u: &&String| attribute::shown(&whole, &now, u);
    let own: Vec<String> = units.iter().filter(shown).cloned().collect();
    if own.is_empty() {
        Answered::All
    } else {
        Answered::Units(own)
    }
}

// What the search found (steps 2b and 2a; [`Found`]).
fn search(
    t: &Tier,
    snap: &Snap,
    with: &With,
    (develop, asker): (&mut Develop, &Asker),
) -> Result<Found, End> {
    // the repairs each prefix ran with, by its length: the first red one's read below (step 2b)
    let mut repaired_at: HashMap<usize, Vec<String>> = HashMap::new();
    let mut mended = None;
    // the snapshot's failing cases, against which each red prefix's are read
    let first = cases(&std::fs::read_to_string(snap.attempt).unwrap_or_default());
    let mut strayed = None;
    if let Some(own) = base::standing(t, snap, with)? {
        return Ok(Found::Develops(own));
    }
    let likely = likely(snap);
    let found = crate::bisect::first_red_from(snap.from, snap.chain.len(), &likely, &mut |k| {
        // the answer read between prefixes, and a tip that came since asked beside the next one
        if let Some(f) = asker.look()? {
            mended = Some(f);
            return Err(String::new());
        }
        asker.told(!repaired_at.is_empty())?;
        let ((ran, tree, repaired, at), judged) = match asked(t, snap, with, k) {
            Ok(ran) => ran,
            Err(End::Failed(e)) => return Err(e),
            Err(End::Fixed(f)) => {
                mended = Some(f);
                return Err(String::new());
            }
        };
        repaired_at.insert(k, repaired);
        if ran == Ran::Red {
            let here =
                cases(&std::fs::read_to_string(attempt_of(snap, k, judged)).unwrap_or_default());
            if let Some(s) = stray::strayed(with.units, &first, &here, k) {
                strayed = Some(s);
                return Err(String::new());
            }
        }
        // at staged-to-develop a prefix has no review, so it moves no develop: the bisection only finds the red change
        // nor does one whose part of the red alone was asked
        if ran == Ran::Green
            && snap.part.is_none()
            && !crate::snapshot::review::asked_here(t.common)
            && inside(with.spans, k - 1).is_empty()
            && lacking(with.cures, k).is_empty()
            && wanting(with.repairs, k - 1).is_empty()
        {
            take(t, snap, &tree, (k, &at), develop)?;
        }
        Ok(ran != Ran::Red)
    });
    if let Some(f) = mended {
        return Err(End::Fixed(f));
    }
    if let Some(s) = strayed {
        return Ok(Found::Stray(s));
    }
    let found = found?;
    // asked once more since the last prefix ended
    if let Some(f) = fixed::on_staging(t.common, snap, with.units) {
        return Err(End::Fixed(f));
    }
    if let Some(f) = asker.settled()? {
        return Err(End::Fixed(f));
    }
    if let Some(own) = base::under(t, snap, with, found)? {
        return Ok(Found::Develops(own));
    }
    if let Some(repair) = red_repair(t, snap, with, found, &repaired_at)? {
        return Ok(Found::Red(found, Some(repair.clone())));
    }
    // step 2a: the first red prefix lacks what a cure was built on, and was run alone already, red ([`asked`])
    let among = found..rooted(with.cures, found + 1);
    if among.end > found + 1 {
        let by = brought::by(t, snap, with, found)?;
        return Ok(by.map_or_else(|| Found::Untold(among), |i| Found::Red(i, None)));
    }
    // or it ran with a cure - run alone, green, the red is the cure's own with it
    if let Some(cure) = lacking(with.cures, found + 1).first() {
        if prefix(t, snap, &uncured(with), found + 1, Run::Alone)?.0 != Ran::Red {
            return Ok(Found::Red(found, Some(cure.commit.clone())));
        }
    }
    Ok(Found::Red(found, None))
}

// The changes past the prefix the search starts from (`Snap::from`), by their index, that touch what a red crate's tests rest on: asked first,
// since the change that broke a crate it left untouched most often altered one that crate is built on. The crates are read as the tier's tree
// holds them now, at whatever commit: a wrong guess costs a run and no wrong answer.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked
fn likely(snap: &Snap) -> Vec<usize> {
    let crates = snap.part.map_or(&[][..], |p| p.runs.crates());
    if snap.from == 0 || crates.is_empty() {
        return Vec::new();
    }
    let touches = |i: &usize| {
        let files = files_of(snap.tree, &snap.chain[*i]);
        let files: Vec<&str> = files.iter().map(String::as_str).collect();
        !files.is_empty() && crates.iter().any(|c| rests_on(snap.tree, c, &files))
    };
    (snap.from..snap.chain.len()).filter(touches).collect()
}

// `with`, its cures left out.
fn uncured<'a>(with: &With<'a>) -> With<'a> {
    With {
        cures: &[],
        ..*with
    }
}

// The prefix of length `k` as the search asks it, and the run it is judged by. One red with a cure whose base it lacks (step 2a,
// `cures.rs`) is run once more without its cures: not red then, the red is no change's of the prefix, and the search goes on past it. A
// cure that is red itself is found at its own place in the chain.
//
// Red then too, it may be red for two reasons, neither a change's of the prefix: the absent base with the cures, and without them the
// red they mend. The shortest prefix that holds the cures' base has neither. So this one is passed over as well where that one is not
// red, or where two of the three runs share no failing case ([`two_reds`]). Else it is red for the search, and which change brought the
// red is asked before the charge (`bisect/brought.rs`).
fn asked(t: &Tier, snap: &Snap, with: &With, k: usize) -> Result<(Prefixed, Run), End> {
    let cured = prefix(t, snap, with, k, Run::Search)?;
    if cured.0 != Ran::Red || !rootless(with.cures, k) {
        return Ok((cured, Run::Search));
    }
    let alone = prefix(t, snap, &uncured(with), k, Run::Alone)?;
    if alone.0 != Ran::Red {
        return Ok((alone, Run::Alone));
    }
    let cured = attempt_of(snap, k, Run::Search);
    let bare = attempt_of(snap, k, Run::Alone);
    let (_, tree, repaired, at) = alone;
    let passed = |ran| Ok(((ran, tree, repaired, at), Run::Alone));
    if two_reds(&cured, &bare, with.units) {
        return passed(Ran::Another);
    }
    let base = rooted(with.cures, k);
    let rooted = attempt_of(snap, base, Run::Search);
    if prefix(t, snap, with, base, Run::Search)?.0 != Ran::Red
        || two_reds(&cured, &rooted, with.units)
        || two_reds(&bare, &rooted, with.units)
    {
        return passed(Ran::Another);
    }
    passed(Ran::Red)
}

// Whether the runs of the attempt files `one` and `other` are red for two reasons in each of `units` ([`apart`]).
fn two_reds(one: &Path, other: &Path, units: &[String]) -> bool {
    let read = |p| std::fs::read_to_string(p).unwrap_or_default();
    let (one, other) = (read(one), read(other));
    !units.is_empty() && units.iter().all(|u| apart(&one, &other, u))
}

// `develop` moved to the green prefix of length `k`, whose tree was run at the commit `at`, in `tree`; kept where it stands over a
// conflict.
fn take(
    t: &Tier,
    snap: &Snap,
    tree: &Path,
    (k, at): (usize, &str),
    develop: &mut Develop,
) -> Result<(), String> {
    let (p, d) = (&snap.chain[k - 1], develop.tip.clone());
    // a prefix that closes a feature without what closing owes moves nothing: a later one may hold what it owes (`closes.rs`)
    let owing = closes::owing(tree, snap.d, p, &snap.chain[..k]);
    if !owing.is_empty() {
        return closes::noted(&attempt_of(snap, k, Run::Search), &owing);
    }
    let now = branches::tip(tree, DEVELOP)?.unwrap_or_else(|| d.clone());
    let to = match promote(tree, p, &develop.base, &now)? {
        Ok(to) => to,
        // the prefix stays green, `develop` waits for a later one or the next snapshot, and the search goes on
        Err(Unmoved::Conflict { stands, why }) => {
            return line(
                t.common,
                crate::snapshot::kept::KEPT,
                &json!({"id": snap.id, "snapshot": snap.s, "prefix": p, "k": k, "stands": stands, "why": why}),
            );
        }
        // develop is where it stood: the prefix lacks develop's own code, and no writer moved it
        Err(Unmoved::Moved(stands)) if stands == d => {
            return Err(format!(
                "develop {} stands unmoved, but snapshot {}'s green prefix {k} ({}) lacks its code beyond spec-only filings: staging's first-parent line does not run through develop (a clone's merge of staging taken as staging's tip, 477 T433), so the bisection cannot move develop - the tier waits for staging to move",
                short(&stands),
                snap.id,
                short(p)
            ))
        }
        Err(Unmoved::Moved(stands)) => {
            return Err(format!(
                "develop was moved by another writer (to {}) while snapshot {} was bisected - the correctness tier is its one writer",
                short(&stands),
                snap.id
            ))
        }
    };
    line(
        t.common,
        "moved",
        // `ran`, the commit run green: `to` differs from it where a filing's merge took it, or where the prefix is that commit with
        // filings no check ran, which the filings batch reads
        &json!({"id": snap.id, "snapshot": snap.s, "to": to, "from": d, "prefix": k, "ran": at}),
    )?;
    untested::owe(t, snap.id, &to)?;
    (t.refresh)(t.common);
    crate::snapshot::direct::after(t, tree, snap.id, &d, &to)?;
    crate::snapshot::promoted::said(t, tree, snap.id, (&d, &to))?;
    develop.base.clone_from(p);
    develop.tip = to;
    Ok(())
}

// Step 2b's charge: the first red prefix, of length `found + 1`, wanted a dependency's repair. The red is the repair's where the
// repair did not apply there (`repaired_at` holds each run's repairs by the prefix's length), or where the prefix just before its
// dependent (`develop`, for the chain's first) is red with the repair alone. The dependent is not charged for its repair's red.
fn red_repair<'a>(
    t: &Tier,
    snap: &Snap,
    with: &With<'a>,
    found: usize,
    repaired_at: &HashMap<usize, Vec<String>>,
) -> Result<Option<&'a String>, End> {
    for r in wanting(with.repairs, found) {
        let c = &r.commit;
        let by_itself = [Repair {
            from: 0,
            to: usize::MAX,
            ..r.clone()
        }];
        // an unreverted change's repair is written over that change: run with it, not before it
        let k = if r.own { r.from + 1 } else { r.from };
        let only = With {
            cures: &[],
            repairs: &by_itself,
            ..*with
        };
        if !repaired_at.get(&(found + 1)).is_some_and(|r| r.contains(c))
            || prefix(t, snap, &only, k, Run::Alone)?.0 == Ran::Red
        {
            return Ok(Some(c));
        }
    }
    Ok(None)
}

// What a run of a prefix gives ([`prefix`]).
type Prefixed = (Ran, PathBuf, Vec<String>, String);

// One prefix of length `k` run (step 2), each repair it wants applied (step 2b) and each cure it lacks (step 2a), as `run` says
// ([`Run`]), or answered without a run (`known.rs`): what it came to ([`Ran`]), the tier's tree, left clean at the prefix, the
// repairs applied, and the commit its tree was run at. Length 0 is `develop`, run with every repair `with` holds.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.absence_not_charged
fn prefix(t: &Tier, snap: &Snap, with: &With, k: usize, run: Run) -> Result<Prefixed, End> {
    let With {
        spans,
        cures,
        repairs,
        ..
    } = *with;
    let began = (t.now)();
    let p = k.checked_sub(1).map_or(snap.d, |l| snap.chain[l].as_str());
    let tree = (t.tree)(p)?;
    let applied: Vec<String> = within(spans, k)
        .iter()
        .map(|(_, e, _, r)| apply_revert(&tree, e, r).map(|()| r.clone()))
        .collect::<Result<_, _>>()?;
    let mut repaired: Vec<String> = Vec::new();
    let want = k
        .checked_sub(1)
        .map_or_else(|| repairs.iter().collect(), |l| wanting(repairs, l));
    for r in want {
        mended(&tree, spans, k, r, &mut repaired)?;
    }
    let mut picked: Vec<String> = Vec::new();
    for Cure { commit: c, .. } in lacking(cures, k) {
        // `-X theirs`: a hunk that conflicts takes the cure's side. Hand-ins append to the same tasks.md, so a plain pick of the
        // cure onto a prefix lacking an earlier box conflicts there
        if git(&tree, &["cherry-pick", "--no-commit", "-X", "theirs", c]).is_some() {
            picked.push(c.clone());
            continue;
        }
        // a cure that does not apply here is left out: the tree back at the prefix, its reverts, repairs and earlier cures applied
        // again
        back(&tree, spans, k, &repaired)?;
        for done in &picked {
            let _ = git(&tree, &["cherry-pick", "--no-commit", "-X", "theirs", done]);
        }
    }
    let attempt = attempt_of(snap, k, run);
    std::fs::File::create(&attempt).map_err(|e| format!("lane: {}: {e}", attempt.display()))?;
    let id = git(&tree, &["write-tree"])
        .unwrap_or_default()
        .trim()
        .to_owned();
    let answer = with.known.answer(&tree, &id);
    let same = answer.as_ref().map(|k| k.sha.clone());
    // a prefix with the very tree of a run is as good as run; one that adds filings to it is not
    let at = answer
        .as_ref()
        .filter(|k| k.tree != id)
        .map_or(p, |k| k.sha.as_str())
        .to_owned();
    let (came, checked) = if let Some(k) = answer {
        // the charge reads the red prefix's own attempt file
        std::fs::write(&attempt, &k.output)
            .map_err(|e| format!("lane: {}: {e}", attempt.display()))?;
        (
            k.came,
            Checked {
                ran: Vec::new(),
                ..k.checked
            },
        )
    } else {
        let t0 = now_stamp(SystemTime::now());
        let c = checked(t, snap, with, &tree, &attempt)?;
        let t1 = now_stamp(SystemTime::now());
        let came = match c.code {
            0 => Ran::Green,
            _ if snap.part.is_some() => {
                let now = std::fs::read_to_string(&attempt).unwrap_or_default();
                if snap.shown(&now) {
                    Ran::Red
                } else {
                    Ran::Another
                }
            }
            // red in no check the snapshot is red in: the snapshot passes it, or its run ended before it (`early.rs`) and the next one asks it
            _ if !c.red.iter().any(|r| snap.red.contains(r)) => Ran::Another,
            _ if !c.silent && other(t, snap, with, (&tree, &attempt), (&t0, &t1)) => Ran::Another,
            _ => Ran::Red,
        };
        with.known.add(Known {
            tree: id,
            sha: p.to_owned(),
            came,
            checked: c.clone(),
            output: std::fs::read_to_string(&attempt).unwrap_or_default(),
        });
        (came, c)
    };
    let Checked { code, red, ran, .. } = checked;
    let _ = git(&tree, &["reset", "-q", "--hard"]);
    let without = match run {
        Run::Without(i) => Some(&snap.chain[i]),
        _ => None,
    };
    let minutes = (((t.now)() - began) / 6.0).round() / 10.0;
    let alone = matches!(run, Run::Alone | Run::Ask(_, true));
    let before = matches!(run, Run::Before | Run::Ask(..));
    line(
        t.common,
        "run",
        &json!({"id": snap.id, "snapshot": snap.s, "prefix": p, "k": k, "code": code, "red": red, "minutes": minutes, "checks": ran,
                "attempt": attempt.to_string_lossy(), "reverted": applied, "repaired": repaired, "cured": picked,
                "without": without, "alone": alone, "before": before, "another": came == Ran::Another, "same": same}),
    )?;
    Ok((came, tree, repaired, at))
}

// What a prefix's run came to: green, red in the snapshot's red (or in what its output does not settle), or red in another test
// alone (the module's doc).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Ran {
    Green,
    Red,
    Another,
}

// Whether the prefix run in `tree` over `span`, its output `attempt`, is red in other tests than the snapshot's alone: its red units, a
// reported check's left out, read from the event logs only where its failing cases do not settle it.
fn other(
    t: &Tier,
    snap: &Snap,
    with: &With,
    (tree, attempt): (&Path, &Path),
    span: (&str, &str),
) -> bool {
    let read = |p: &Path| std::fs::read_to_string(p).unwrap_or_default();
    let now = read(attempt);
    let units = || units_of(t, tree, span, &now);
    attribute::another((&read(snap.attempt), with.units), &now, &units)
}

// The red units of a prefix run in `tree` over `span`, its output `now`, a reported check's left out.
fn units_of(t: &Tier, tree: &Path, span: (&str, &str), now: &str) -> Vec<String> {
    let events = super::events(t.common, span);
    attribute::reds(&events, span, &Place::read(tree, &events), now)
        .into_iter()
        .filter(|r| !REPORTED_STEPS.iter().any(|s| r.of_step(s)))
        .map(|r| r.unit)
        .collect()
}

// Which run of a prefix: the search's; one again without its cures, or with a repair alone (steps 2a and 2b; its attempt file
// `-alone`); the one before a change the record placed a suite's red on ([`stands_before`]; `-before`); or the one with the change at a
// chain index reverted (`bisect/brought.rs`; `-without-<index>`); or one before a placed change for its other units, the snapshot's red
// checks (0) or a crate's probe (from 1), and whether without its cures (`bisect/ahead.rs`; `-ask<n>`, `-ask<n>-alone`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Run {
    Search,
    Alone,
    Before,
    Without(usize),
    Ask(usize, bool),
}

// The attempt file of the prefix of length `k` run before a placed change ([`stands_before`]).
pub(super) fn before_attempt(snap: &Snap, k: usize) -> PathBuf {
    attempt_of(snap, k, Run::Before)
}

// The attempt file of the search's run of the prefix of length `k`.
pub(super) fn searched_attempt(snap: &Snap, k: usize) -> PathBuf {
    attempt_of(snap, k, Run::Search)
}

// The attempt file of the `run` of the prefix of length `k`; a later search of the snapshot's red (`Snap::nth`) keeps its own.
fn attempt_of(snap: &Snap, k: usize, run: Run) -> PathBuf {
    let tail = match run {
        Run::Search => String::new(),
        Run::Alone => "-alone".to_owned(),
        Run::Before => "-before".to_owned(),
        Run::Without(i) => format!("-without-{i}"),
        Run::Ask(n, false) => format!("-ask{n}"),
        Run::Ask(n, true) => format!("-ask{n}-alone"),
    };
    let nth = if snap.nth == 0 {
        String::new()
    } else {
        format!("-part{}", snap.nth)
    };
    snap.attempt
        .with_file_name(format!("{}-p{k}{tail}{nth}.log", snap.id))
}

// What a prefix's checks came to ([`checked`]).
#[derive(Clone)]
pub(super) struct Checked {
    code: i32,
    red: Vec<String>,
    ran: Vec<Value>,
    // whether a red check's own output named no failing case
    silent: bool,
}

impl Checked {
    // One known without a prefix's run: its exit and red checks alone.
    pub(super) fn said(code: i32, red: &[String]) -> Self {
        Self {
            code,
            red: red.to_vec(),
            ran: Vec::new(),
            silent: false,
        }
    }

    // Whether it was red in one check alone.
    pub(super) fn one(&self) -> bool {
        self.red.len() == 1
    }
}

// `with`'s checks run in `tree`, their output to `attempt`, each hook suite of its units by name (`named.rs`): the first red
// check's exit (0 for none), the red checks, as `with` holds them, and each check run with its exit and minutes. They run in a
// snapshot's order, the quick ones first (`order.rs`). Where one of those is red, the ones that can compile are asked only if the snapshot
// is red in one of them, and then by its red crates and suites alone ([`compiling`]): the prefix is not green, and that is all it can tell.
fn checked(
    t: &Tier,
    snap: &Snap,
    with: &With,
    tree: &Path,
    attempt: &Path,
) -> Result<Checked, End> {
    let mut red = Vec::new();
    let mut code = 0;
    // each check of the prefix is named with its exit and minutes, as the snapshot's own run line names them
    let mut ran = Vec::new();
    let mut silent = false;
    let read = || std::fs::read_to_string(attempt).unwrap_or_default();
    let order = order::of(t, tree, with.checks);
    let whole = |checks: &[String]| -> Vec<Asking> {
        let ask = |c: &String| (named::target(c, with.units), vec![c.clone()]);
        checks.iter().map(ask).collect()
    };
    for quick in [true, false] {
        let asks = match (quick, red.is_empty() || snap.part.is_some()) {
            (true, _) => whole(&order.quick),
            (false, true) => whole(&order.slow),
            (false, false) => {
                compiling(t, snap, tree, &order.slow).unwrap_or_else(|red| whole(&red))
            }
        };
        for (target, of) in asks {
            // the red mended on `staging` meanwhile ends the search, the tree left clean
            if let Some(f) = fixed::on_staging(t.common, snap, with.units) {
                let _ = git(tree, &["reset", "-q", "--hard"]);
                return Err(End::Fixed(f));
            }
            let before = read().len();
            let words = untested::words(&target, snap.since);
            let (c, said) = crate::snapshot::timed(t, tree, &words, attempt);
            ran.push(said);
            // a reported check's red turns no prefix red: the bisection would charge it to the first change that runs the check
            if c != 0 && !of.iter().any(|o| REPORTED.contains(&o.as_str())) {
                let new: Vec<String> = of.into_iter().filter(|o| !red.contains(o)).collect();
                red.extend(new);
                silent |= cases(read().get(before..).unwrap_or_default()).is_empty();
                if code == 0 {
                    code = c;
                }
            }
        }
    }
    Ok(Checked {
        code,
        red,
        ran,
        silent,
    })
}

// A target asked of a prefix, and the checks that its red is a red of.
type Asking = (String, Vec<String>);

// What a prefix that a quick check has turned red is asked of the `slow` checks. It can move no `develop`, so only the snapshot's own red is
// asked of it, by the crates and suites that was in: whole, the check took 10 to 15 minutes on each of five such prefixes, and the red crates
// 0.6 to 6 (check-4457, 2026-12-28). Nothing where the snapshot is red in none of the checks. The red checks themselves, to be run whole,
// where no such run answers them all, or `tree` lacks a red crate, whose tests may stand in another directory there.
// PROCESS: GATE_PREFLIGHT_FIRST.promotion_cheap_first
fn compiling(
    t: &Tier,
    snap: &Snap,
    tree: &Path,
    slow: &[String],
) -> Result<Vec<Asking>, Vec<String>> {
    let red = slow.iter().filter(|c| snap.red.contains(c));
    let red: Vec<String> = red.cloned().collect();
    if red.is_empty() {
        return Ok(Vec::new());
    }
    let runs = tip::answering(t, snap, &red).filter(|r| r.held_by(tree));
    let Some(runs) = runs else { return Err(red) };
    let ask = |target: String| {
        let hooks = named::runs_hooks(&target);
        let alike = red.iter().filter(|c| named::runs_hooks(c) == hooks);
        let of = alike.cloned().collect();
        (target, of)
    };
    Ok(runs.targets().into_iter().map(ask).collect())
}

// The prefix before a placed change (`named.rs`): the suite units among `units` that are red on the prefix of length `k`, the one
// ending just before the change the record charged them to (`develop` for 0). Only its hook checks are run, each suite by name,
// with the chain's spans, cures and the `repairs` its prefix wants, as the bisection runs one. None where no check runs suites,
// where no unit is a suite's, or where a fix on `staging` mends the red meanwhile; the record's charge then stands. A prefix that lacks
// what a cure was built on is run once more without its cures, and a suite counts only where it is red both times and
// not for two reasons (`cures.rs`).
// PROCESS: RED_BATCH_SEARCH.red_suite_run_on_prefix
pub(super) fn stands_before(
    t: &Tier,
    snap: &Snap,
    (lane, hand_ins, repairs): (&[Value], &[log::HandIn], &[Repair]),
    k: usize,
    units: &[String],
) -> Result<Vec<String>, String> {
    let hooks: Vec<String> = t
        .checks
        .iter()
        .filter(|c| named::runs_hooks(c))
        .cloned()
        .collect();
    let suites: Vec<String> = units
        .iter()
        .filter(|u| named::is_suite(u))
        .cloned()
        .collect();
    if hooks.is_empty() || suites.is_empty() {
        return Ok(Vec::new());
    }
    let spans = spans(snap.chain, lane);
    let cures = cures::of(t.common, snap, lane, hand_ins)?;
    let with = With {
        lane,
        spans: &spans,
        cures: &cures,
        repairs,
        units: &suites,
        checks: &hooks,
        known: &Runs::default(),
    };
    let red_of = |with: &With, run: Run, asked: Vec<String>| -> Result<Vec<String>, String> {
        match prefix(t, snap, with, k, run) {
            Ok(_) => {}
            Err(End::Fixed(_)) => return Ok(Vec::new()),
            Err(End::Failed(e)) => return Err(e),
        }
        let output = std::fs::read_to_string(attempt_of(snap, k, run)).unwrap_or_default();
        let red = crate::attribute::suites(&output);
        Ok(asked.into_iter().filter(|u| red.contains(u)).collect())
    };
    let red = red_of(&with, Run::Before, suites.clone())?;
    if red.is_empty() || !rootless(&cures, k) {
        return Ok(red);
    }
    let mut red = red_of(&uncured(&with), Run::Alone, red)?;
    let (before, bare) = (before_attempt(snap, k), attempt_of(snap, k, Run::Alone));
    red.retain(|u| !two_reds(&before, &bare, std::slice::from_ref(u)));
    Ok(red)
}

// The repair `r` applied uncommitted in `tree`, at the prefix of length `k`, behind each red change it is fixed on top of that the prefix
// lacks, oldest first; what was applied is added to `repaired`. A red change that does not apply here is left out and the repair tried
// without it. A repair that does not apply is left out, as a cure is, and the red changes brought for it with it.
fn mended(
    tree: &Path,
    spans: &[Span],
    k: usize,
    r: &Repair,
    repaired: &mut Vec<String>,
) -> Result<(), String> {
    let held = repaired.len();
    let under = r.under.iter().filter(|(i, _)| *i >= k).map(|(_, c)| c);
    for c in under.chain([&r.commit]) {
        if repaired.contains(c) {
            continue;
        }
        if git(tree, &["cherry-pick", "--no-commit", "-X", "theirs", c]).is_some() {
            repaired.push(c.clone());
            continue;
        }
        if *c == r.commit {
            repaired.truncate(held);
        }
        // the tree back at the prefix, its reverts and repairs again
        back(tree, spans, k, repaired)?;
    }
    Ok(())
}

// A pick that stopped undone: the tree back at the prefix of length `k`, its spans' reverts and the repairs `repaired` applied
// again.
fn back(tree: &Path, spans: &[Span], k: usize, repaired: &[String]) -> Result<(), String> {
    let _ = git(tree, &["cherry-pick", "--abort"]);
    let _ = git(tree, &["reset", "-q", "--hard"]);
    for (_, e, _, r) in within(spans, k) {
        apply_revert(tree, e, r)?;
    }
    for done in repaired {
        let _ = git(tree, &["cherry-pick", "--no-commit", "-X", "theirs", done]);
    }
    Ok(())
}

// The revert `r` of the ejected commit `e` applied uncommitted in `tree` (step 2): its own diff picked, else `e` reverted, what an earlier
// span's revert left there kept.
pub(super) fn apply_revert(tree: &Path, e: &str, r: &str) -> Result<(), String> {
    if picked(tree, r)? || alone(tree, e, false)? {
        return Ok(());
    }
    Err(format!(
        "neither the revert {} nor a revert of {} applies at this prefix - the bisection cannot run it without that change's code",
        short(r),
        short(e)
    ))
}

// The spans the prefix of length `k` lies inside: none for `develop` (length 0).
fn within(spans: &[Span], k: usize) -> Vec<&Span> {
    k.checked_sub(1).map_or_else(Vec::new, |l| inside(spans, l))
}

pub(super) mod ahead;
mod base;
pub(super) mod beyond;
mod brought;
pub(super) mod placed;

#[cfg(test)]
mod tests;
