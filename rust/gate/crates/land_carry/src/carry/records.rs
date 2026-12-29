// A line-per-record file (`.jsonl`) that both sides appended to or pruned, such as `.tooling/logs/claims-triage-skips.jsonl`, merged from
// its three whole sides: the base's records neither side removed, in the base's order, then the records the clone appended, then the
// builder's.
//
// Each appended record is kept, an identical line too: a log's writer may put only the date on a line (the skip log's does), so two
// identical lines can be two events, and nothing in the file says otherwise. A side that changed a record in place, or added one
// anywhere but the end, stops: that is no append and no prune, and where it belongs is a choice.

use karo_gate_core::difflib::{opcodes, Tag};

// What one side did to the base's records: which it removed, and what it appended - or why it is left to a hand.
fn side<'t>(base: &[&str], lines: &[&'t str]) -> Result<(Vec<bool>, Vec<&'t str>), String> {
    let mut gone = vec![false; base.len()];
    let mut appended = Vec::new();
    for (tag, i1, i2, j1, j2) in opcodes(base, lines) {
        if tag == Tag::Equal {
            continue;
        }
        // a replace is a record changed where it stood, which stops even for the last record: read as a removal and an append, it would
        // move
        if tag == Tag::Replace || j2 < lines.len() && j1 < j2 {
            return Err(
                "a record changed in place or added inside the file, not appended".to_owned(),
            );
        }
        gone[i1..i2].fill(true);
        appended.extend(&lines[j1..j2]);
    }
    Ok((gone, appended))
}

// The three sides merged by record - or why not.
pub fn merged(base: &str, ours: &str, theirs: &str) -> Result<String, String> {
    let b: Vec<&str> = base.lines().collect();
    let (mine, added) = side(&b, &ours.lines().collect::<Vec<_>>())?;
    let (yours, more) = side(&b, &theirs.lines().collect::<Vec<_>>())?;
    let kept = b
        .iter()
        .enumerate()
        .filter(|(n, _)| !mine[*n] && !yours[*n])
        .map(|(_, line)| *line);
    Ok(kept
        .chain(added)
        .chain(more)
        .fold(String::new(), |all, line| all + line + "\n"))
}
