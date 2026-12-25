// A file's text as an Edit would leave it, for a guard that judges the result and not the new text alone.

use serde_json::Value;

use crate::state::field;

// `text` as the Edit tool reads it where an anchor is not in the file as written: curly quotes straight, line ends `\n`.
fn plain(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace(['\u{2018}', '\u{2019}'], "'")
        .replace(['\u{201c}', '\u{201d}'], "\"")
}

// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.blocks_kept
// PROCESS: RECIPE_COMMENT_NEVER_RUNS.comment_runs_nothing
// `disk`, a file's text, before and after the Edit `input` makes in it, both as the tool reads them (`plain` where the
// anchor needs it). None where the tool would find nothing to replace.
#[must_use]
pub fn edited_file(input: &Value, disk: &str) -> Option<(String, String)> {
    let (old, new) = (field(input, "old_string"), field(input, "new_string"));
    if old.is_empty() {
        return None;
    }
    let all = input.get("replace_all").and_then(Value::as_bool) == Some(true);
    let count = if all { usize::MAX } else { 1 };
    if disk.contains(old) {
        return Some((disk.to_owned(), disk.replacen(old, new, count)));
    }
    let (disk, old) = (plain(disk), plain(old));
    let after = disk.replacen(&old, &plain(new), count);
    disk.contains(&old).then_some((disk, after))
}

#[cfg(test)]
mod tests {
    use super::edited_file;
    use serde_json::json;

    // Catches an edit's result read from the wrong place, or one the tool would refuse read as made.
    // Asserts GM_SOURCE_BLOCKS_UNEDITABLE.blocks_kept.
    // Asserts RECIPE_COMMENT_NEVER_RUNS.comment_runs_nothing.
    #[test]
    fn an_edit_is_made_on_the_text_as_the_tool_makes_it() {
        let table = [
            ("a b a", "a", "c", false, Some(("a b a", "c b a"))),
            ("a b a", "a", "c", true, Some(("a b a", "c b c"))),
            (
                "say \"a\"\r\nb",
                "\u{201c}a\u{201d}\nb",
                "\u{2018}c\u{2019}",
                false,
                Some(("say \"a\"\nb", "say 'c'")),
            ),
            ("a", "b", "c", false, None),
            ("a", "", "c", false, None),
        ];
        for (disk, old, new, all, want) in table {
            let input = json!({"old_string": old, "new_string": new, "replace_all": all});
            let want = want.map(|(b, a)| (b.to_owned(), a.to_owned()));
            assert_eq!(edited_file(&input, disk), want, "{old} -> {new}");
        }
    }
}
