// A conflicted process reviewer's notes part, `docs/process/reviewer-notes/part-<n>.md` (484 T34), merged BY ITEM (477 T443):
// from its three whole sides, each cut into its opening and its items, an item the `<!-- item: RN-<n> -->` line with everything
// down to the next item's, KEYED BY ITS ID. An item's CAPTION - the one-line paragraph just before its marker, a heading's aside,
// ending `:` or `)` ("A spec-cycle round's time (the GM, 2026-12-12):") - is its own; any other line before a marker is the item
// before it's (a `## ` heading opens a run of items and stays where it stands).
//
// WHY: on 2026-12-12 `make file-staged` stopped on part-15.md where `staging` had held RN-190 back (removed it with its caption)
// and the clone had appended RN-191 after it; the words merge ([`super::words`]) read the removal and the append as one change of
// the same words. The session merged it by hand (ebad2a52ac), and 477 T427's replay through `take_main::merge_as` still stopped.
//
// THE RULE, each text judged against the base with the blank space around it ignored, as a plan's sections are
// ([`super::sections`]): the opening is the side's that changed it; the clone's order is kept; an item only one side changed is
// that side's; one a side removed stays out where the other left it alone; an item only the builder has is placed after the item
// before it on the builder's side (first, where none stands before it). It STOPS, saying which, where both sides changed the
// opening or one item differently, where one side removed an item the other changed, where both added one id differently, or
// where a side holds one id twice. An item after the one it followed on either side is joined as it stood, one in a new place a
// blank line after the text before it, and the file keeps its own ending byte for byte ([`ending`], 501 T26): any part merged
// with itself is itself, which the filing asks of each part it changes (`land_filing/src/file_staged/coverage.rs`).

// The rule's name, as the carry says it.
pub(super) const BY_ITEM: &str = "by item";

// Is `path` a part of the process reviewer's notes, `docs/process/reviewer-notes/part-<n>.md`?
#[must_use]
pub fn is_part(path: &str) -> bool {
    path.strip_prefix("docs/process/reviewer-notes/part-")
        .and_then(|rest| rest.strip_suffix(".md"))
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

// The id an item's marker line names, `RN-<n>`.
fn item_id(line: &str) -> Option<&str> {
    line.trim()
        .strip_prefix("<!-- item: ")?
        .strip_suffix(" -->")
}

// Is `line` an item's caption, a line of its own ending `:` or `)` that is no heading?
fn caption(line: &str) -> bool {
    let line = line.trim();
    !line.starts_with('#') && (line.ends_with(':') || line.ends_with(')'))
}

// An item: its id and its text.
type Item = (String, String);

// Where `lines`' trailing caption starts - the caption line and the blank lines after it - where it holds one.
fn caption_at(lines: &[&str]) -> Option<usize> {
    let blanks = lines
        .iter()
        .rev()
        .take_while(|l| l.trim().is_empty())
        .count();
    let at = lines.len().checked_sub(blanks + 1)?;
    let alone = at == 0 || lines[at - 1].trim().is_empty();
    (alone && caption(lines[at])).then_some(at)
}

// A part as its opening and its items in order - or the id it holds twice.
fn split(text: &str) -> Result<(String, Vec<Item>), String> {
    let mut items: Vec<Item> = Vec::new();
    let mut opening = String::new();
    // the item being read (none in the opening) and its lines so far
    let mut current: (Option<String>, Vec<&str>) = (None, Vec::new());
    for line in text.split_inclusive('\n') {
        if let Some(id) = item_id(line) {
            if items.iter().any(|i| i.0 == id) || current.0.as_deref() == Some(id) {
                return Err(id.to_owned());
            }
            let lead = caption_at(&current.1).map_or_else(Vec::new, |at| current.1.split_off(at));
            match std::mem::replace(&mut current, (Some(id.to_owned()), lead)) {
                (Some(was), lines) => items.push((was, lines.concat())),
                (None, lines) => opening = lines.concat(),
            }
        }
        current.1.push(line);
    }
    match current {
        (Some(was), lines) => items.push((was, lines.concat())),
        (None, lines) => opening = lines.concat(),
    }
    Ok((opening, items))
}

// Do two texts say the same, the blank space around them aside?
fn same(a: &str, b: &str) -> bool {
    a.trim() == b.trim()
}

// Of a text both sides hold, beside the base's: the side's that changed it, or none where both did, differently.
fn chosen<'a>(was: &str, ours: &'a str, theirs: &'a str) -> Option<&'a str> {
    if same(theirs, was) || same(theirs, ours) {
        Some(ours)
    } else if same(ours, was) {
        Some(theirs)
    } else {
        None
    }
}

// The part of the three sides merged by item, or why it is left to a hand.
pub fn merged(base: &str, ours: &str, theirs: &str) -> Result<String, String> {
    let (base_text, ours_text, theirs_text) = (base, ours, theirs);
    let side = |text: &str, whose: &str| {
        split(text).map_err(|id| format!("{whose} holds the item {id} twice"))
    };
    let (base_opening, base) = side(base, "the carried commit's parent")?;
    let (our_opening, ours) = side(ours, "the clone's side")?;
    let (their_opening, theirs) = side(theirs, "the builder's side")?;
    let of = |items: &[Item], id: &str| items.iter().find(|i| i.0 == id).map(|i| i.1.clone());
    let opening = chosen(&base_opening, &our_opening, &their_opening)
        .ok_or("both sides changed the text before the first item")?;
    let mut out: Vec<Item> = Vec::new();
    for (id, text) in &ours {
        let kept = match (of(&base, id), of(&theirs, id)) {
            (None, None) => Some(text.clone()),
            (Some(was), None) if same(text, &was) => None,
            (Some(_), None) => {
                return Err(format!(
                    "the builder removed the item {id}, which the clone changed"
                ))
            }
            (Some(was), Some(their)) => match chosen(&was, text, &their) {
                Some(t) => Some(t.to_owned()),
                None => return Err(format!("both sides changed the item {id}")),
            },
            (None, Some(their)) if same(text, &their) => Some(text.clone()),
            (None, Some(_)) => return Err(format!("both sides wrote the item {id}, differently")),
        };
        out.extend(kept.map(|t| (id.clone(), t)));
    }
    for (n, (id, text)) in theirs.iter().enumerate() {
        if of(&ours, id).is_some() {
            continue;
        }
        match of(&base, id) {
            None => {
                // after the item before it on the builder's side, where the merge holds it; first where none stands before it
                let at = theirs[..n]
                    .iter()
                    .rev()
                    .find_map(|(before, _)| out.iter().position(|o| o.0 == *before))
                    .map_or(0, |i| i + 1);
                out.insert(at, (id.clone(), text.clone()));
            }
            Some(was) if same(text, &was) => {}
            Some(_) => {
                return Err(format!(
                    "the builder changed the item {id}, which the clone removed"
                ))
            }
        }
    }
    // an item after the one it followed on a side is joined by the blank space that side had between them (the item before may be
    // the other side's text, the same but for that space); one in a new place gets its blank line
    let follows = |side: &[Item], before: &str, id: &str| {
        let pair = side.windows(2).find(|w| w[0].0 == before && w[1].0 == id);
        pair.map(|w| w[0].1[w[0].1.trim_end().len()..].to_owned())
    };
    let mut text = opening.to_owned();
    let mut before: Option<&str> = None;
    for (id, item) in &out {
        let gap = before.and_then(|b| follows(&ours, b, id).or_else(|| follows(&theirs, b, id)));
        if let Some(gap) = gap {
            text.truncate(text.trim_end().len());
            text.push_str(&gap);
        } else if before.is_some() && !text.ends_with("\n\n") {
            text.push('\n');
        }
        text.push_str(item);
        before = Some(id.as_str());
    }
    text.truncate(text.trim_end().len());
    text.push_str(ending(&[base_text, ours_text, theirs_text]));
    Ok(text)
}

// The blank space a text ends with, byte for byte: its trailing newlines, any number, or none.
fn end_of(text: &str) -> &str {
    &text[text.trim_end().len()..]
}

// The merged file's ending (501 T26), of the base, the clone's side and the builder's: the side's that changed it, the clone's where
// both did - kept byte for byte, never made one line end. WHY: the merge ended every file at one `\n`, so a part ending in a blank
// line (part-18.md after RN-223's append, 2026-12-21) merged with itself was not itself, and promotion's check-3483 and check-3484
// went red. DELIBERATE DEVIATION from the items' rule, which stops where both sides changed one text: a blank space's change is
// no choice a hand need make, so the clone's, the newer side, stands.
fn ending<'a>(sides: &[&'a str; 3]) -> &'a str {
    let [was, ours, theirs] = sides.map(end_of);
    if ours == was && theirs != was {
        theirs
    } else {
        ours
    }
}

// THE NOTES' OWN CHECK AT THE FILING (501 T26): a part's text merged with itself must be itself, or why not - the id it holds twice,
// or the first line the merge changed. `make file-staged` asks it of each part a filing changes (`land_filing`'s
// `file_staged/coverage.rs`), so a part the carry would rewrite is refused in seconds, not at promotion. WHY: the walk of the live
// notes stood in the unit tests (RN-225: a unit test reads no live repo data) and went red on part-18.md at promotion after 88 min.
pub fn holds_itself(text: &str) -> Result<(), String> {
    itself(text, &merged(text, text, text)?)
}

// Whether `again`, `text` merged with itself, is `text`: else the first line the merge changed.
fn itself(text: &str, again: &str) -> Result<(), String> {
    changed_from(text, again).map_or(Ok(()), |line| {
        Err(format!(
            "merged with itself by item it is not itself, from line {line}"
        ))
    })
}

// The first line, counted from 1, where `again` is not `text`; none where they are the same.
fn changed_from(text: &str, again: &str) -> Option<usize> {
    (text != again).then(|| {
        1 + text
            .split_inclusive('\n')
            .zip(again.split_inclusive('\n'))
            .take_while(|(a, b)| a == b)
            .count()
    })
}

#[cfg(test)]
mod tests {
    // The line a rewrite first changed: the same text none, a changed line its number, an ending cut the line after the last kept.
    #[test]
    fn the_first_changed_line_is_named() {
        assert_eq!(super::changed_from("a\nb\n", "a\nb\n"), None);
        assert_eq!(super::changed_from("a\nb\n", "a\nc\n"), Some(2));
        assert_eq!(super::changed_from("a\n\n", "a\n"), Some(2));
        assert_eq!(super::itself("a\n", "a\n"), Ok(()));
        let why = super::itself("a\nb\n", "a\nc\n").unwrap_err();
        assert!(why.ends_with("it is not itself, from line 2"), "{why}");
    }
}
