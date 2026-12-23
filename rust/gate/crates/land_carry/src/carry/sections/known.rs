// The base a plan's sections are read against, where git's own cannot say. A merge of two commits with two merge bases (a criss-cross)
// hands the section rule git's virtual base, the bases' own merge, which can hold their conflict as lines: with a `<<<<<<<`, `=======` or
// `>>>>>>>` line on its tail, a section neither side touched reads as changed by both. And a side that rolled a section over into a part
// (`plan/<nn>-...md`) or archived it holds it in another plan file, so where the other side has the section, the merge reads it as removed
// by one side and changed or added by the other.
//
// The rule: a section's base text is a side's own where that side's words equal any known copy of it - a real merge base's, or a copy in
// another plan file of either side (a roll-over part, an archive part) - so that this side did not change it. Where both sides' words are
// known and differ, or neither's is, git's base stands. The opening is judged the same way, against the real bases' openings alone. Where
// no section moves, git's base is handed back untouched.

use super::{same_words, section_id, Section};

// A plan's opening and its sections, a heading's later copies kept beside its first (a virtual base may hold one heading on both
// sides of its conflict).
pub(super) fn loose(text: &str) -> (String, Vec<Section>) {
    let mut opening = String::new();
    let mut sections: Vec<Section> = Vec::new();
    for line in text.split_inclusive('\n') {
        if section_id(line).is_some() {
            sections.push((line.trim_end().to_owned(), line.to_owned()));
        } else if let Some(last) = sections.last_mut() {
            last.1.push_str(line);
        } else {
            opening.push_str(line);
        }
    }
    (opening, sections)
}

// The base text of one section or opening: `ours`' or `theirs`' where its words alone are among `known`, else `was`.
fn pick<'a>(
    was: Option<&'a str>,
    ours: Option<&'a str>,
    theirs: Option<&'a str>,
    known: &[&str],
) -> Option<&'a str> {
    let at = |side: Option<&str>| side.is_some_and(|s| known.iter().any(|k| same_words(s, k)));
    match (at(ours), at(theirs)) {
        (true, true) if !same_words(ours.unwrap_or_default(), theirs.unwrap_or_default()) => was,
        (true, _) => ours,
        (false, true) => theirs,
        (false, false) => was,
    }
}

// The base `base` (git's) with each section's text taken from `ours` or `theirs` where that side's words equal a copy that `bases` (the
// real merge bases' texts of the file) or `copies` (other plan files of either side) hold.
pub fn based(base: &str, bases: &[String], copies: &[String], ours: &str, theirs: &str) -> String {
    let (base_opening, base_sections) = loose(base);
    let (our_opening, our_sections) = loose(ours);
    let (their_opening, their_sections) = loose(theirs);
    let real: Vec<(String, Vec<Section>)> = bases.iter().map(|b| loose(b)).collect();
    let other: Vec<Vec<Section>> = copies.iter().map(|c| loose(c).1).collect();
    let openings: Vec<&str> = real.iter().map(|r| r.0.as_str()).collect();
    let opening = pick(
        Some(&base_opening),
        Some(&our_opening),
        Some(&their_opening),
        &openings,
    )
    .unwrap_or_default();
    let mut moved = opening != base_opening;
    let first = |sections: &[Section], head: &str| {
        sections.iter().find(|s| s.0 == head).map(|s| s.1.clone())
    };
    let mut heads: Vec<&str> = Vec::new();
    for (head, _) in base_sections
        .iter()
        .chain(&our_sections)
        .chain(&their_sections)
    {
        if !heads.contains(&head.as_str()) {
            heads.push(head);
        }
    }
    let mut out = opening.to_owned();
    for head in heads {
        let known: Vec<String> = real
            .iter()
            .map(|r| r.1.as_slice())
            .chain(other.iter().map(Vec::as_slice))
            .flat_map(|sections| sections.iter().filter(|s| s.0 == head))
            .map(|s| s.1.clone())
            .collect();
        let known: Vec<&str> = known.iter().map(String::as_str).collect();
        let was = first(&base_sections, head);
        let (o, t) = (first(&our_sections, head), first(&their_sections, head));
        let text = pick(was.as_deref(), o.as_deref(), t.as_deref(), &known);
        moved |= text != was.as_deref();
        // a side's last section may end without its line end, and the next heading must start a line
        if let Some(text) = text {
            if !out.is_empty() && !out.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(text);
        }
    }
    if moved {
        out
    } else {
        base.to_owned()
    }
}

#[cfg(test)]
mod tests;
