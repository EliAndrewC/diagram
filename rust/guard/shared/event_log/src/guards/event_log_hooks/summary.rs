// The counts a check agent's reply opens with (`process-drift: 6 claims - IN-STEP 5, DRIFTED 1`), read for whether the reply holds a
// finding. Three agents' instructions give their counts line with no check's name (`BARE`). A check quotes the words it judges, so its reply can hold any verdict word: only its own counts say what it found.

use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{found, re, CLEAN_SAID, FINDING_COUNT};

// How many of a reply's written lines may stand before its counts: a process-format reply names its bundle first.
// PROCESS: HOOK_EVENTS_LOGGED.line_fields
// GUESS: a line for the bundle and one of prose.
const BEFORE: usize = 2;

pattern!(
    SUMMARY,
    r"^[*`#\s]*(process-format|process-drift|impl-drift|quote-check|record-format|record-style|source-applicability|source-reader|translation-check|intro-check|modal-form|modal-research|modal-depiction): (.+)$"
);
// the counts lines that `translation-check`, `intro-check` and `record-style` are told to open with, which name no check; each is taken
// with its first label, so that no line of prose reads as one. The match stands for the check's name
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds
pattern!(
    BARE,
    r"^[*`#\s]*((pairs(?= \d+: FAITHFUL )|questions(?= \d+: NO-INTRO-NEEDED )|rules judged(?= \d+, FAIL )).+)$"
);
// a count that is no finding: of what was judged, or of what passed. A label this list lacks reads as a finding, so that a new one is
// never logged clean
pattern!(
    NO_FINDING,
    r"(?x)
    (?<![\w.-]) (?:\d+\ of\ )? \d+ \s+ (?:distinct\ |prepass\ )?
        (?:claims?|notes?|pairs?|questions?|keys?|words?|candidates|listings|citations?|absences?|grounds?
          |IN-STEP|READ|READABLE|VERBATIM|SUPPORTS|FAITHFUL|APPLICABLE|HONEST|RIGHT|NO-INTRO-NEEDED|INTRO-OK) (?![\w-])
    | (?<![\w-]) (?:claims|notes|pairs|questions|rules\ judged|IN-STEP|READ|FAITHFUL|NO-INTRO-NEEDED|INTRO-OK) \s+ \d+ (?= \s* (?:[,;:.()*`]|-\s|$))"
);
// a count, and no part of a name (`0147-rice`) nor a question's zero-padded id (`0470`)
pattern!(COUNT, r"(?<![\w.-])(?:0|[1-9]\d*)(?![\w-])");

// a word of prose, and so no label: a count line that goes on in words (`0 CONTRADICTED. One wording to fix`) may tell a finding there
pattern!(
    PROSE,
    r"(?<![\w-])(?!(?:ruled|on|and|of|merge|findings?|s|unfootnoted|assertions?|tags|limits|edits?)\b)[A-Z]?[a-z]+(?![\w-])"
);

pattern!(NONE_FOUND, r"(?<![\w.-])0 findings?\b");
// the correction a check writes out for the session to apply, whatever its counts say
pattern!(EDIT, r"(?m)^[*`#\s]*EDIT\s");

// The check that a count line names, and whether the line tells of a finding.
fn counted(line: &str) -> Option<(String, bool)> {
    let (name, counts) = match SUMMARY.captures(line).ok().flatten() {
        Some(c) => (c.get(1)?.as_str(), c.get(2)?.as_str()),
        None => {
            let c = BARE.captures(line).ok().flatten()?;
            (c.get(2)?.as_str(), c.get(1)?.as_str())
        }
    };
    if !found(&COUNT, counts) {
        return None;
    }
    let any = if found(&FINDING_COUNT, counts) {
        true
    } else if found(&CLEAN_SAID, counts) {
        false
    } else {
        let left = NO_FINDING.replace_all(counts, "");
        let said = left.split_once(" - ").map_or(&*left, |(_, after)| after);
        numbers_left(&left) || (found(&PROSE, said) && !found(&NONE_FOUND, said))
    };
    Some((name.to_owned(), any))
}

// Whether a count other than 0 stands in what is left of a line.
fn numbers_left(left: &str) -> bool {
    COUNT
        .find_iter(left)
        .map_while(Result::ok)
        .any(|m| m.as_str() != "0")
}

// Whether a check's reply holds a finding by its own counts, those of every unit it judged, or by an EDIT it writes out; none where
// it opens with no counts.
pub(super) fn has_findings(text: &str) -> Option<bool> {
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let (name, any) = lines.by_ref().take(BEFORE + 1).find_map(counted)?;
    Some(
        any || found(&EDIT, text)
            || lines
                .filter_map(counted)
                .any(|(unit, has)| unit == name && has),
    )
}
