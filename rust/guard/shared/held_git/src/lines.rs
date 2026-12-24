// Three texts joined line by line as git's own file merge joins them, for a merge, a pick, a revert and `merge-file` in memory.

use std::ops::Range;

use super::read::runs;

// One stretch of a merge's answer: lines both sides agree on or one side alone changed, or the two sides' texts where both changed them.
pub(super) enum Part {
    Joined(String),
    Stopped {
        ours: String,
        base: String,
        theirs: String,
    },
}

// What stands where both sides changed the same lines.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Style {
    // The two sides between git's marks.
    Marks,
    // The two sides and the base's lines between git's marks (`--diff3`).
    Base,
    // Both sides' lines, one after the other, and no mark (`--union`).
    Union,
}

// How many lines the two sides hold alike may stand between two stops before git makes them two.
// PROCESS: NONE (git's own number: `merge-file` joins two stops this near)
const NEAR: usize = 3;

type Run = (Range<usize>, Range<usize>);

// Where the base's lines `at` stand in the side whose changes are `runs`; no run lies partly inside `at`.
fn side(at: &Range<usize>, runs: &[Run]) -> Range<usize> {
    let moved = |to: usize, before: &dyn Fn(&Range<usize>) -> bool| {
        let last = runs.iter().rev().find(|(was, _)| before(was));
        last.map_or(to, |(was, now)| to - was.end + now.end)
    };
    moved(at.start, &|was| was.end < at.start)..moved(at.end, &|was| was.end <= at.end)
}

// The stop of `ours` against `theirs` with the lines both hold alike taken out of it, as git narrows one: more than [`NEAR`] of them in
// a row stand joined, fewer stay within one stop.
fn narrowed(ours: &[&str], theirs: &[&str]) -> Vec<Part> {
    let mut stops: Vec<Run> = Vec::new();
    for (mine, other) in runs(ours, theirs) {
        match stops.last_mut() {
            Some((m, o)) if mine.start - m.end <= NEAR => {
                m.end = mine.end;
                o.end = other.end;
            }
            _ => stops.push((mine, other)),
        }
    }
    let mut out = Vec::new();
    let mut at = 0;
    for (mine, other) in stops {
        out.push(Part::Joined(ours[at..mine.start].concat()));
        at = mine.end;
        out.push(Part::Stopped {
            ours: ours[mine].concat(),
            base: String::new(),
            theirs: theirs[other].concat(),
        });
    }
    out.push(Part::Joined(ours[at..].concat()));
    out
}

// The three texts joined. Changes that meet or touch are one stop unless both sides made the same one. Under [`Style::Base`] a stop is
// left whole, since git narrows none there.
pub(super) fn joined(base: &str, ours: &str, theirs: &str, style: Style) -> Vec<Part> {
    let [b, o, t] = [base, ours, theirs].map(|x| x.split_inclusive('\n').collect::<Vec<_>>());
    let (mine, other) = (runs(&b, &o), runs(&b, &t));
    let mut all: Vec<_> = mine.iter().chain(&other).map(|r| r.0.clone()).collect();
    all.sort_by_key(|r| (r.start, r.end));
    let mut spans: Vec<Range<usize>> = Vec::new();
    for r in all {
        match spans.last_mut() {
            Some(last) if r.start <= last.end => last.end = last.end.max(r.end),
            _ => spans.push(r),
        }
    }
    let mut out = Vec::new();
    let mut at = 0;
    for span in spans {
        out.push(Part::Joined(b[at..span.start].concat()));
        at = span.end;
        let (o, t) = (&o[side(&span, &mine)], &t[side(&span, &other)]);
        let was = &b[span];
        if t == was || o == t {
            out.push(Part::Joined(o.concat()));
        } else if o == was {
            out.push(Part::Joined(t.concat()));
        } else if style == Style::Base {
            out.push(Part::Stopped {
                ours: o.concat(),
                base: was.concat(),
                theirs: t.concat(),
            });
        } else {
            out.extend(narrowed(o, t));
        }
    }
    out.push(Part::Joined(b[at..].concat()));
    out
}

// `text` added to `out` on a line of its own: a side's last line may lack its newline.
fn put(out: &mut String, text: &str) {
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(text);
}

// The text `parts` make, each stop written in `style` under the names of its sides (ours, the base, theirs), and how many stops it holds.
pub(super) fn written(parts: &[Part], style: Style, names: [&str; 3]) -> (String, i32) {
    let (mut out, mut stops) = (String::new(), 0);
    for part in parts {
        match part {
            Part::Joined(text) => out.push_str(text),
            Part::Stopped { ours, theirs, .. } if style == Style::Union => {
                put(&mut out, ours);
                put(&mut out, theirs);
            }
            Part::Stopped { ours, base, theirs } => {
                stops += 1;
                put(&mut out, &format!("<<<<<<< {}\n{ours}", names[0]));
                if style == Style::Base {
                    put(&mut out, &format!("||||||| {}\n{base}", names[1]));
                }
                put(&mut out, &format!("=======\n{theirs}"));
                put(&mut out, &format!(">>>>>>> {}\n", names[2]));
            }
        }
    }
    (out, stops)
}
