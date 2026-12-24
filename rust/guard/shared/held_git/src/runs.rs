// The lines that left one text and came in another, as git's own diff finds them: the longest lines in common, then each run of changed
// lines moved to where git moves it (`xdl_change_compact`), since where a run stands decides whether two sides of a merge meet.

use std::collections::HashMap;
use std::ops::Range;

// A run of changed lines, or the empty place between two lines that stand.
#[derive(Clone, Copy)]
struct Group {
    start: usize,
    end: usize,
}

// One text's lines, and which of them are changed.
struct Side<'a> {
    lines: &'a [&'a str],
    changed: Vec<bool>,
}

impl Side<'_> {
    fn from(&self, start: usize) -> Group {
        let run = self.changed[start..].iter().take_while(|c| **c);
        let end = start + run.count();
        Group { start, end }
    }

    fn next(&self, g: Group) -> Option<Group> {
        (g.end < self.lines.len()).then(|| self.from(g.end + 1))
    }

    // The group before `g`; there is one wherever this is asked, since the two texts' groups are walked in step.
    fn previous(&self, g: Group) -> Group {
        let end = g.start - 1;
        let run = self.changed[..end].iter().rev().take_while(|c| **c);
        let start = end - run.count();
        Group { start, end }
    }

    // `g` moved a line down where its first line is the one below it, joined with a run it then meets.
    fn down(&mut self, g: Group) -> Option<Group> {
        if g.end == self.lines.len() || self.lines[g.start] != self.lines[g.end] {
            return None;
        }
        self.changed[g.start] = false;
        self.changed[g.end] = true;
        Some(self.from(g.start + 1))
    }

    // `g` moved a line up where its last line is the one above it, joined with a run it then meets.
    fn up(&mut self, g: Group) -> Option<Group> {
        if g.start == 0 || self.lines[g.start - 1] != self.lines[g.end - 1] {
            return None;
        }
        self.changed[g.end - 1] = false;
        self.changed[g.start - 1] = true;
        let run = self.changed[..g.start].iter().rev().take_while(|c| **c);
        let start = g.start - run.count();
        let end = g.end - 1;
        Some(Group { start, end })
    }

    // Each run of this side moved as far down as it goes, or to the last place where the other side has a run beside it.
    fn compact(&mut self, other: &Side) {
        let (mut g, mut o) = (self.from(0), other.from(0));
        loop {
            if g.end > g.start {
                (g, o) = self.settled(other, g, o);
            }
            let Some(next) = self.next(g) else {
                return;
            };
            (g, o) = (next, other.next(o).unwrap());
        }
    }

    fn settled(&mut self, other: &Side, mut g: Group, mut o: Group) -> (Group, Group) {
        let met = |o: Group| o.end > o.start;
        loop {
            let size = g.end - g.start;
            while let Some(up) = self.up(g) {
                (g, o) = (up, other.previous(o));
            }
            let mut beside = met(o);
            while let Some(down) = self.down(g) {
                (g, o) = (down, other.next(o).unwrap());
                beside |= met(o);
            }
            // one that met another run on its way is moved again as the larger run
            if g.end - g.start == size {
                while beside && !met(o) {
                    (g, o) = (self.up(g).unwrap(), other.previous(o));
                }
                return (g, o);
            }
        }
    }
}

// Which lines of `a` and of `b` stand in no longest run of lines in common.
fn apart(a: &[&str], b: &[&str]) -> [Vec<bool>; 2] {
    let head = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let ends = a[head..].iter().rev().zip(b[head..].iter().rev());
    let tail = ends.take_while(|(x, y)| x == y).count();
    let mut out = [vec![false; a.len()], vec![false; b.len()]];
    let (a, b) = (&a[head..a.len() - tail], &b[head..b.len() - tail]);
    let mut common = vec![vec![0_u32; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            common[i][j] = if a[i] == b[j] {
                common[i + 1][j + 1] + 1
            } else {
                common[i + 1][j].max(common[i][j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i] == b[j] {
            (i, j) = (i + 1, j + 1);
        } else if j == b.len() || (i < a.len() && common[i + 1][j] >= common[i][j + 1]) {
            out[0][head + i] = true;
            i += 1;
        } else {
            out[1][head + j] = true;
            j += 1;
        }
    }
    out
}

// Lines met more often than this are too common for [`rarest`] to stand on.
// PROCESS: NONE (git's own number: `xhistogram.c`'s longest chain)
const COMMON: usize = 64;

// The run of lines the two stretches share that holds the rarest line of `a`'s, the longest of those: as `a`'s lines, and where it starts in
// `b`. An error where all they share is too common.
fn rarest(a: &[&str], b: &[&str]) -> Result<Option<(Range<usize>, usize)>, ()> {
    let mut places: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, line) in a.iter().enumerate() {
        places.entry(line).or_default().push(i);
    }
    let (mut best, mut fewest, mut share): (Option<(Range<usize>, usize)>, _, _) =
        (None, COMMON + 1, false);
    let mut at = 0;
    while at < b.len() {
        let mut next = at + 1;
        let held = places.get(b[at]).map_or(&[][..], Vec::as_slice);
        share |= !held.is_empty();
        let mut past = 0;
        let tried = if held.len() <= fewest { held } else { &[] };
        for place in tried {
            // one inside the run just tried is that run again
            if *place < past {
                continue;
            }
            let above = a[..*place].iter().rev().zip(b[..at].iter().rev());
            let above = above.take_while(|(x, y)| x == y).count();
            let below = a[*place..].iter().zip(&b[at..]);
            let run = place - above..place + below.take_while(|(x, y)| x == y).count();
            let count = a[run.clone()].iter().map(|l| places[l].len()).min();
            let count = count.unwrap();
            next = next.max(at + run.end - place);
            past = run.end;
            if best.as_ref().map_or(0, |(r, _)| r.len()) < run.len() || count < fewest {
                fewest = count;
                best = Some((run, at - above));
            }
        }
        at = next;
    }
    match best {
        None if share => Err(()),
        best => Ok(best),
    }
}

// [`apart`], by the rarest lines the two share: git's histogram diff, by which its merges join two sides.
fn apart_by_rarest(a: &[&str], b: &[&str]) -> [Vec<bool>; 2] {
    match rarest(a, b) {
        Err(()) => apart(a, b),
        Ok(None) => [vec![true; a.len()], vec![true; b.len()]],
        Ok(Some((run, to))) => {
            let [mut left, mut came] = apart_by_rarest(&a[..run.start], &b[..to]);
            let [after, new] = apart_by_rarest(&a[run.end..], &b[to + run.len()..]);
            left.extend(vec![false; run.len()]);
            came.extend(vec![false; run.len()]);
            left.extend(after);
            came.extend(new);
            [left, came]
        }
    }
}

pub(super) type Run = (Range<usize>, Range<usize>);

// The runs of lines that left `a` and came in `b`: each as its lines in the one and in the other.
pub(super) fn runs(a: &[&str], b: &[&str]) -> Vec<Run> {
    placed(a, b, apart(a, b))
}

// [`runs`] as git's merges find them.
pub(super) fn merged_runs(a: &[&str], b: &[&str]) -> Vec<Run> {
    placed(a, b, apart_by_rarest(a, b))
}

fn placed(a: &[&str], b: &[&str], [left, came]: [Vec<bool>; 2]) -> Vec<Run> {
    let mut left = Side {
        lines: a,
        changed: left,
    };
    let mut came = Side {
        lines: b,
        changed: came,
    };
    left.compact(&came);
    came.compact(&left);
    let mut out = Vec::new();
    let mut at = Some((left.from(0), came.from(0)));
    while let Some((l, c)) = at {
        if l.end > l.start || c.end > c.start {
            out.push((l.start..l.end, c.start..c.end));
        }
        at = left.next(l).zip(came.next(c));
    }
    out
}
