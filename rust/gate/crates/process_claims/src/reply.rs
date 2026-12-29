// The verdict lines of a claims check's reply, read.

use std::collections::HashMap;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_hooks::guards::house_style_hooks::americanize_record;
use karo_text::py_text::strip;

use crate::re;

// A verdict line, read also where a reply sets the verdict off with a dash or closes it with a colon.
pub static VERDICT: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"\AVERDICT\s+(\S.*?)\s+(?:-\s+)?(IN-STEP|DRIFTED|NEEDS-RESEARCH|MISLABELED|UNCLAIMED|CANNOT-TELL)(?:\s+-\s+|:\s+)(.*)\z",
    )
});
static UNCLAIMED: LazyLock<Regex> =
    LazyLock::new(|| re(r"\AUNCLAIMED\s+(\S+?::\S.*?)\s+-\s+(.*)\z"));
// A reply line as the readers take it: stripped of whitespace, then of backticks.
pub fn bare(raw: &str) -> &str {
    strip(raw).trim_matches('`')
}

// A reply parsed: (verdict, note) by key, and each UNCLAIMED (uid, decision).
pub type Parsed = (HashMap<String, (String, String)>, Vec<(String, String)>);

// The verdicts by key, and each UNCLAIMED (uid, decision), from a check's reply. The notes are put in the house style a JSON record
// takes, where a straight-quoted word is corrected too: the delta check does not read the claims index as prose.
// PROCESS: HOUSE_STYLE_CORRECTED.tool_writes_corrected
pub fn parse_reply(text: &str) -> Parsed {
    let mut verdicts = HashMap::new();
    let mut unclaimed = Vec::new();
    for raw in text.split('\n') {
        let line = bare(raw);
        if let Some(m) = VERDICT.captures(line).ok().flatten() {
            let key = m[1].trim_matches('`').to_owned();
            verdicts.insert(key, (m[2].to_owned(), americanize_record(strip(&m[3]))));
        } else if let Some(m) = UNCLAIMED.captures(line).ok().flatten() {
            unclaimed.push((
                m[1].trim_matches('`').to_owned(),
                americanize_record(strip(&m[2])),
            ));
        }
    }
    (verdicts, unclaimed)
}

// This module's patterns, for a command's start to compile side by side.
pub static WARM: [&LazyLock<Regex>; 2] = [&VERDICT, &UNCLAIMED];

#[cfg(test)]
mod tests;
