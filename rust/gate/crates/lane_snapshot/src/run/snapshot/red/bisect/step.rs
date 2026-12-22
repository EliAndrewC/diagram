// THE BISECTION'S SEAM (feature 491 T11; plan D1, D6): a red placed on no change searched by prefix ([`super`]'s doc), as
// [`crate::run::seam`]'s loop - the reader's [`Desc`], the decider [`next`], the actor [`super::act`]. The order is the run's own:
//
// 1. `crate::bisect::first_red` over the chain's cuts ([`cuts`], 499 T35: none inside a repair chain), each prefix brought onto
//    main with the fix-up riding it and landed, or gated alone where it lies inside a span or holds no change left to land
//    ([`red::lands`]); a prefix that cannot be brought is red; what a landing says is [`red::prefix`]'s: pushed or green, red in its
//    units (green where the fix-up fixed them all), refused by the gate lock (gated again in the same tree) or by its first pass
//    (brought again and gated alone, or the batch over there, 497 T84; a refusal naming no change is the part's red, 499 T35);
// 2. the red asked once more of `staging`'s tip (489 T77): mended there, its line ends the batch;
// 3. the first change's prefix red: `origin/main` gated alone, the fix-up not riding it (477 T30); red there, the red is the base's;
// 4. the first red prefix's last commit: a merge files main's repair, a change still to land is ejected, any other ends the batch;
//    where that cut closes a whole repair chain, the change of the chain the red is read on is ejected ([`Replay::blamed`], 499 T43).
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
    // the units the batch's fix-up fixed (468 T119)
    pub fixed: Vec<String>,
    // each repair chain (499 T35, [`super::chains`]): no prefix the search runs ends inside one ([`cuts`])
    pub chains: Vec<Chain>,
    // the changes the red's units name where the record places them on several (`Verdict::Candidates`), none where a unit names none
    pub named: Vec<String>,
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
        let last = k - 1;
        let inside = |s: &&Span| s.0 <= last && last < s.2;
        let spans: Vec<Span> = self.d.spans.iter().filter(inside).cloned().collect();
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
            // the batch over at this part (497 T84): no prefix after it is asked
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

    // THE CHANGE A RED CUT IS READ ON (499 T43): the cut holds the places `from` to `found` past the green one before it - one commit,
    // or the repair chains it closes, whose last commit is only where the search may stop and no sign of who laid the red. Of the
    // chains' changes still to land, those the red's units name ([`Desc::named`]) where they name any, else all; of these the
    // earliest repair's hand-in, else the last change. Read wrong, the next search reads right: an ejected repair is no chain any
    // more, so the cuts run through its commits. WHY: lane-628's chain 22 to 113 (495 T77, its repair r663, menders 770b8aab7c,
    // c28b1759c6, 2311233f66) would have ejected 495 T85's 2311233f66, the last mender, for a red r663 laid.
    fn blamed(&self, from: usize, found: usize) -> Option<&'a String> {
        let d = self.d;
        let open = |k: usize| {
            let change = d.chain[k].change.as_ref();
            Some((k, change.filter(|c| !self.out.landed.contains(c))?))
        };
        let all: Vec<(usize, &String)> = (from..=found).filter_map(open).collect();
        let named = |c: &&(usize, &String)| d.named.contains(c.1);
        let of: Vec<_> = all.iter().filter(named).copied().collect();
        let of = if of.is_empty() { all } else { of };
        let repair = |c: &&(usize, &String)| d.chains.iter().any(|x| x.repair == c.0);
        of.iter().find(repair).or(of.last()).map(|c| c.1)
    }

    // Steps 2 to 4 of the first red cut, its places `from` to `found`; at `from` 0 it is the first cut, so the base is asked.
    fn ends(&mut self, from: usize, found: usize) -> Result<(), Do> {
        self.said(Do::Recheck)?;
        if self.out.end.is_some() {
            return Ok(());
        }
        // a base that cannot be brought reads as no base red
        if from == 0 && self.brought(0)? && !self.gated(0, Vec::new(), false)? {
            return self.said(Do::Base);
        }
        let bad = &self.d.chain[found];
        let change = self.blamed(from, found);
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

// THE CUTS A SPLIT MAY TAKE (499 T35, the GM's words of lane-628: "a batch is split only at a chain's ends"): the prefix lengths of a
// chain of `n` commits, ascending, that cut no repair chain of `chains` ([`super::chains`]) - a
// prefix of length `k` ends at place `k - 1`, so it cuts a chain that starts before `k` and ends at or past it. The whole, `n`, is
// always one. WHY: lane-628's first half ended at staging 0c350f4286, place 50 of the chain 22 (495 T77) to 113 (495 T85) its
// repair r663 laid and later commits mended, a state no change handed in; spec-lint refused it at attempts 4, 6, 8, 11, 13.
pub(in crate::run) fn cuts(n: usize, chains: &[Chain]) -> Vec<usize> {
    let inside = |k: usize| chains.iter().any(|c| c.first < k && k <= c.last);
    (1..=n).filter(|&k| k == n || !inside(k)).collect()
}

// WHAT A GATE RUN ALONE SAYS (464 T12, T88, 468 T119, 477 T755).
#[derive(Debug, PartialEq, Eq)]
pub(in crate::run) enum Judged<'a> {
    Green(bool),
    // refused before it judged anything, by the tree's gate lock or the disk floor, its line: answered, and gated again
    Lock(&'a str),
    Floor(&'a str),
}

// A gate of exit `code` that printed `output`, red in `red`: green too where the fix-up's `fixed` units are all it is red in.
pub(in crate::run) fn judged<'a>(
    code: i32,
    output: &'a str,
    red: &[String],
    fixed: &[String],
) -> Judged<'a> {
    use crate::run::{disk_floor, gate_lock};
    if code == 0 {
        return Judged::Green(true);
    }
    let floor = || disk_floor::refusal(output).map(Judged::Floor);
    let refused = gate_lock::refusal(output).map(Judged::Lock).or_else(floor);
    refused.unwrap_or_else(|| Judged::Green(fixed::only(fixed, red)))
}

#[cfg(test)]
mod tests;
