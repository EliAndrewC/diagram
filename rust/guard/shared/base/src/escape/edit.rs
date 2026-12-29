// The reason an Edit or a Write gives in its own text, told from one that stood in the text it replaces.

use serde_json::Value;

use super::{enough, named, reason};
use crate::state::field;

// The text an Edit replaces and the text it puts there; for a Write, the file as it stands on disk ("" where there is none) and the
// new content.
#[must_use]
pub fn edit_texts(input: &Value) -> (String, String) {
    let text = |key: &str| field(input, key).to_owned();
    if input.get("content").is_some() {
        let disk = std::fs::read_to_string(field(input, "file_path")).unwrap_or_default();
        return (disk, text("content"));
    }
    (text("old_string"), text("new_string"))
}

// The reason after each `token` in `text`, on the token's own line, in order; "" for a bare one.
fn reasons(text: &str, token: &str) -> Vec<String> {
    named(text, token)
        .map(|at| text[at..].split('\n').next().unwrap_or(""))
        .map(|line| reason(line, token))
        .collect()
}

// PROCESS: GUARD_EDIT_STATES_REASON.reason_stated
// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.gm_instruction_escape
// The reason an Edit or a Write itself gives for `token`'s escape: None where it brings no marker of its own, "" where the marker it
// brings has no reason. A marker the replaced text already held, word for word, is an earlier edit's and is not read; as many of
// them are passed over as stood there. A marker given new words is this edit's.
#[must_use]
pub fn edit_reason(input: &Value, token: &str) -> Option<String> {
    let (old, new) = edit_texts(input);
    let mut before = reasons(&old, token);
    let mut own = reasons(&new, token);
    own.retain(|why| {
        let at = before.iter().position(|b| b == why);
        at.map(|i| before.swap_remove(i)).is_none()
    });
    let stated = own.iter().position(|why| enough(why)).unwrap_or(0);
    (!own.is_empty()).then(|| own.swap_remove(stated))
}

#[cfg(test)]
mod tests {
    use super::edit_reason;
    use serde_json::json;

    // Catches a marker that already stood in the replaced text passing for a new edit's reason, or logged in its place.
    // Asserts GUARD_EDIT_STATES_REASON.reason_stated.
    // Asserts GM_SOURCE_BLOCKS_UNEDITABLE.gm_instruction_escape.
    #[test]
    fn an_edit_gives_its_own_reason_and_not_one_that_stood_before_it() {
        let old = "# A_OK: the old why";
        let table = [
            ("a", "b", None),
            ("a", "# A_OK: the first why\nb", Some("the first why")),
            (old, "# A_OK: the old why\nb", None),
            ("say \"A_OK\"; a", "say \"A_OK\"; b", None),
            (
                old,
                "# A_OK: the old why\n# A_OK: the new why",
                Some("the new why"),
            ),
            (old, "# A_OK: the new why", Some("the new why")),
            (
                old,
                "# A_OK: the old why\n# A_OK: the old why",
                Some("the old why"),
            ),
            (old, "# A_OK: the old why\n# A_OK", Some("")),
            ("a", "# NOT_A_OK: the longer token's why", None),
            ("a", "# A_OK\nthe next line of code", Some("")),
            ("a", "# A_OK\n# A_OK: the real why", Some("the real why")),
        ];
        for (old, new, want) in table {
            let got = edit_reason(&json!({"old_string": old, "new_string": new}), "A_OK");
            assert_eq!(got.as_deref(), want, "{old} -> {new}");
        }
    }

    // Catches a Write of a whole file read as if every marker in it were new.
    // Asserts GUARD_EDIT_STATES_REASON.reason_stated.
    // Asserts GM_SOURCE_BLOCKS_UNEDITABLE.gm_instruction_escape.
    #[test]
    fn a_write_is_read_against_the_file_on_disk() {
        let dir = karo_os::tempdir::TempDir::new("escape-write");
        let path = dir.join("a.rs");
        std::fs::write(&path, "// A_OK: the old why\na\n").unwrap();
        let of = |file: &std::path::Path, content: &str| {
            edit_reason(&json!({"file_path": file, "content": content}), "A_OK")
        };
        assert_eq!(of(&path, "// A_OK: the old why\nb\n"), None);
        assert_eq!(
            of(&path, "// A_OK: the new why\nb\n").unwrap(),
            "the new why"
        );
        let missing = dir.join("none.rs");
        assert_eq!(
            of(&missing, "// A_OK: the old why\n").unwrap(),
            "the old why"
        );
    }
}
