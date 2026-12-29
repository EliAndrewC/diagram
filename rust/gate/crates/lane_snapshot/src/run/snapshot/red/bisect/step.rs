// The bisection's seam: the search, prefix by prefix, for a red placed on no change ([`super`]), as [`crate::run::seam`]'s loop of
// the reader's [`Desc`], the decider [`next`] and the actor [`super::act`]. In order:
//
// 1. `crate::bisect::first_red` searches the chain's cuts ([`cuts`]), none of them inside a repair chain. Each prefix is brought
//    onto main with the fix-up riding it and landed, or gated alone where it ends inside a span or holds no change left to land
//    ([`red::lands`]). A prefix that cannot be brought is red. [`red::prefix`] reads what a landing says:
//    - pushed, or green;
//    - red in its units, which is green where the fix-up fixed them all;
//    - refused by the gate lock: gated again in the same tree;
//    - refused by its first pass: brought again and gated alone, or the batch ends there. A refusal that names files but no change
//      makes the prefix red, unless a later commit of the chain fixed them (the prefix is then gated alone); one that names no file
//      stops the runner.
// 2. `staging`'s tip is asked once more whether it still has the red: mended there, its line ends the batch.
// 3. Where the first cut is red, `origin/main` is asked alone, without the fix-up: red there, the red is the base's. It is asked at
//    a later cut too where the red's own crates and suites, run afresh, answer it whole ([`Desc::afresh`]): the green prefixes
//    before that cut may have stood on a kept green, which says nothing of the machine.
// 4. Otherwise the last commit of the first red cut decides. A merge files main's repair. Else the change the cut is read on
//    ([`blamed`]) is ejected, and where the cut holds no change still to land, the batch ends.
//
// The search is replayed over the outcomes at each call, so the decider keeps no state of its own.

use super::super::step::{self as red, Prefix};
use super::super::Out;
use crate::run::fixup::fixed;
use crate::run::seam::Action;

// A commit of the chain: its sha, the batch's change it is (or a hold-out's copy of), and whether it is a merge.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::run) struct Point {
    pub sha: String,
    pub change: Option<String>,
    pub merge: bool,
}

// An ejected commit and its revert, both on the chain: each one's place and sha.
pub(in crate::run) type Span = (usize, String, usize, String);

// THE DESCRIPTION the reader reads before the search.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::run) struct Desc {
    pub chain: Vec<Point>,
    pub spans: Vec<Span>,
    // the units the batch's fix-up fixed
    pub fixed: Vec<String>,
    // each repair chain ([`super::chains`]): no prefix the search runs ends inside one ([`cuts`])
    pub chains: Vec<Chain>,
    // the changes the red's units name where the record places them on several (`Verdict::Candidates`), none where a unit names none
    pub named: Vec<String>,
    // whether the red's crates and suites, run afresh, answer every unit of it (`Redden::afresh`)
    pub afresh: bool,
}

// A repair chain's first and last place, and the place of the repair's own hand-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::run) struct Chain {
    pub first: usize,
    pub repair: usize,
    pub last: usize,
}

// What the actor does, one call each; `k` a prefix's length, 0 the base alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Do {
    Bring(usize),
    // `make land` over the changes the prefix holds that are not landed yet
    Land(Vec<String>),
    // `make done` with each span's revert applied; `again` a run more in the tree the lock refused
    Gate {
        k: usize,
        spans: Vec<Span>,
        again: bool,
    },
    Recheck,
    // the red filed as main's: the red merge's, or the base's
    Merge(String),
    Base,
    Eject(String),
    // the line of a first red commit the tier cannot eject
    Cannot(String),
}

// What each call returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Outcome {
    // false where main does not merge clean into the prefix
    Brought(bool),
    Landed(Prefix),
    Gated(bool),
    // the line of a red `staging`'s tip no longer has
    Recheck(Option<String>),
    // the batch's end line
    Said(String),
    Ejected(Out),
}

// What has been read so far, and the call owed where the list runs out.
struct Replay<'a> {
    d: &'a Desc,
    outs: std::slice::Iter<'a, Outcome>,
    out: Out,
}

impl<'a> Replay<'a> {
    // The outcome of `ask`, or `ask` itself where it has not been made.
    fn of(&mut self, ask: Do) -> Result<&'a Outcome, Do> {
        self.outs.next().ok_or(ask)
    }

    fn brought(&mut self, k: usize) -> Result<bool, Do> {
        Ok(*self.of(Do::Bring(k))? == Outcome::Brought(true))
    }

    fn gated(&mut self, k: usize, spans: Vec<Span>, again: bool) -> Result<bool, Do> {
        Ok(*self.of(Do::Gate { k, spans, again })? == Outcome::Gated(true))
    }

    // Whether the prefix of length `k` is green (1).
    fn green(&mut self, k: usize) -> Result<bool, Do> {
        let spans = inside(&self.d.spans, k);
        let held = self.d.chain[..k].iter().filter_map(|p| p.change.clone());
        let set: Vec<String> = held.filter(|c| !self.out.landed.contains(c)).collect();
        if !self.brought(k)? {
            return Ok(false);
        }
        if !red::lands(!spans.is_empty(), set.is_empty()) {
            return self.gated(k, spans, false);
        }
        match self.of(Do::Land(set.clone()))? {
            Outcome::Landed(Prefix::Landed) => {
                self.out.landed.extend(set);
                Ok(true)
            }
            Outcome::Landed(Prefix::Red(units)) => Ok(fixed::only(&self.d.fixed, units)),
            Outcome::Landed(Prefix::Gate) => self.gated(k, Vec::new(), true),
            Outcome::Landed(Prefix::Alone) => {
                Ok(self.brought(k)? && self.gated(k, Vec::new(), false)?)
            }
            // the batch is over at this part: no prefix after it is asked
            Outcome::Landed(Prefix::Over(line)) => {
                self.out.end = Some(line.clone());
                Ok(false)
            }
            // a green gate whose push failed, or refused only on the ledger row before the push
            _ => Ok(true),
        }
    }

    // The line of `ask`, which ends the batch.
    fn said(&mut self, ask: Do) -> Result<(), Do> {
        if let Outcome::Said(line) | Outcome::Recheck(Some(line)) = self.of(ask)? {
            self.out.end = Some(line.clone());
        }
        Ok(())
    }

    // Steps 2 to 4 of the first red cut, its places `from` to `found`; at `from` 0 it is the first cut.
    fn ends(&mut self, from: usize, found: usize) -> Result<(), Do> {
        self.said(Do::Recheck)?;
        if self.out.end.is_some() {
            return Ok(());
        }
        // a base that cannot be brought reads as no base red
        let asked = from == 0 || self.d.afresh;
        if asked && self.brought(0)? && !self.gated(0, Vec::new(), false)? {
            return self.said(Do::Base);
        }
        let bad = &self.d.chain[found];
        let change = blamed(self.d, &self.out.landed, from, found);
        match (red::found(bad.merge, change.is_some()), change) {
            (red::Found::Merge, _) => self.said(Do::Merge(bad.sha.clone())),
            (red::Found::Eject, Some(c)) => {
                if let Outcome::Ejected(one) = self.of(Do::Eject(c.clone()))? {
                    let landed = std::mem::take(&mut self.out.landed);
                    self.out = Out {
                        landed,
                        ..one.clone()
                    };
                }
                Ok(())
            }
            _ => self.said(Do::Cannot(bad.sha.clone())),
        }
    }
}

// The change a red cut of `d`'s chain is read on, `landed` those already pushed. The cut holds the places `from` to `found` past the
// green one before it: one commit, or the repair chains it closes, whose last commit is only where the search may stop and no sign of
// who laid the red. Of its changes still to land, those the red's units name ([`Desc::named`]) are read where they name any, else all.
// Of these it is the earliest repair's hand-in, because the last change may only have mended what the repair laid; where none is a
// repair, it is the last change. Where this reads wrong, the next search puts it right: an ejected repair makes no chain any more, so
// the cuts run through its commits.
// PROCESS: RED_BATCH_SEARCH.chain_red_read_on_repair
pub(in crate::run) fn blamed<'a>(
    d: &'a Desc,
    landed: &[String],
    from: usize,
    found: usize,
) -> Option<&'a String> {
    let open = |k: usize| {
        let change = d.chain[k].change.as_ref();
        Some((k, change.filter(|c| !landed.contains(c))?))
    };
    let all: Vec<(usize, &String)> = (from..=found).filter_map(open).collect();
    let named = |c: &&(usize, &String)| d.named.contains(c.1);
    let of: Vec<_> = all.iter().filter(named).copied().collect();
    let of = if of.is_empty() { all } else { of };
    let repair = |c: &&(usize, &String)| d.chains.iter().any(|x| x.repair == c.0);
    of.iter().find(repair).or(of.last()).map(|c| c.1)
}

// Those of `spans` that the prefix of length `k` ends inside: it holds the ejected commit and lacks its revert.
pub(in crate::run) fn inside(spans: &[Span], k: usize) -> Vec<Span> {
    let last = k - 1;
    let inside = |s: &&Span| s.0 <= last && last < s.2;
    spans.iter().filter(inside).cloned().collect()
}

// THE DECIDER: the next call after `outs`, or the bisection's reading; an error over a chain of no commit.
pub(in crate::run) fn next(d: &Desc, outs: &[Outcome]) -> Action<Do, Result<Out, String>> {
    let mut r = Replay {
        d,
        outs: outs.iter(),
        out: Out::default(),
    };
    let mut owed = None;
    let at = cuts(d.chain.len(), &d.chains);
    let found = crate::bisect::first_red(at.len(), &mut |i| {
        let green = r.green(at[i - 1]).map_err(|ask| {
            owed = Some(ask);
            String::new()
        })?;
        match &r.out.end {
            Some(_) => Err(String::new()),
            None => Ok(green),
        }
    });
    match (owed, found) {
        (Some(ask), _) => Action::Do(ask),
        (None, Err(_)) if r.out.end.is_some() => Action::End(Ok(r.out)),
        (None, Err(e)) => Action::End(Err(e)),
        (None, Ok(i)) => match r.ends(i.checked_sub(1).map_or(0, |j| at[j]), at[i] - 1) {
            Err(ask) => Action::Do(ask),
            Ok(()) => Action::End(Ok(r.out)),
        },
    }
}

// The cuts a split may take: the prefix lengths of a chain of `n` commits, ascending, that cut no repair chain of `chains`
// ([`super::chains`] says why). A prefix of length `k` ends at place `k - 1`, so it cuts a chain that starts before `k` and ends at
// or past it. The whole, `n`, is always one.
// PROCESS: RED_BATCH_SEARCH.cut_at_chain_ends
pub(in crate::run) fn cuts(n: usize, chains: &[Chain]) -> Vec<usize> {
    let inside = |k: usize| chains.iter().any(|c| c.first < k && k <= c.last);
    (1..=n).filter(|&k| k == n || !inside(k)).collect()
}

// What a gate run alone says.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::run) enum Judged<'a> {
    Green(bool),
    // refused before it judged anything, by the tree's gate lock or the disk floor, its line: answered, and gated again
    Lock(&'a str),
    Floor(&'a str),
    // the external drive went away under it
    Drive(&'a str),
}

// A gate of exit `code` that printed `output`, red in `red`: green too where the fix-up's `fixed` units are all it is red in.
pub(in crate::run) fn judged<'a>(
    code: i32,
    output: &'a str,
    red: &[String],
    fixed: &[String],
) -> Judged<'a> {
    use crate::run::attempt::{stop_of, Stop};
    if code == 0 {
        return Judged::Green(true);
    }
    match stop_of(output) {
        Some(Stop::Lock(line)) => Judged::Lock(line),
        Some(Stop::Floor(line)) => Judged::Floor(line),
        Some(Stop::Drive(line)) => Judged::Drive(line),
        None => Judged::Green(fixed::only(fixed, red)),
    }
}

#[cfg(test)]
mod tests;
