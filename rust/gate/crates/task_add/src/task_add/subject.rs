// WHAT A TASK'S WORK IS ON, asked where its types say only what is done to it. `Speed-up`, `Token-efficiency` and `Move` say that a thing becomes
// faster, costs fewer tokens or stands elsewhere, and not which thing, so the questions of a hook, a check or the lane are never asked of it. Of the 181 tasks typed by
// their filer on 2026-12-25, 8 were filed as Speed-up alone (S1711). `Measurement` alone stands: a figure can be the whole of the work.
//
// Asked of `make task-add` itself and of no program's filing that has nobody to ask, a tier review's carry.

use karo_records::features::work_type::PAGE;

// The types that say what the work is on.
pub(super) const SUBJECTS: [&str; 8] = [
    "Hook",
    "Lane",
    "Task handling",
    "Check",
    "Review",
    "Rule text",
    "Research",
    "Map",
];

// What a refusal of a type says beforehand, so that one of them taken alone is not refused in its turn.
pub(super) const BESIDE: &str =
    "; Speed-up, Token-efficiency and Move say what is done, so give what the work is on beside them";

// Whether `types` may be filed.
//
// # Errors
// Each says what is done and none on what.
// PROCESS: TASK_IS_ITS_OWN_FILE.subject_asked
pub(super) fn asked(types: &str, need: bool) -> Result<(), String> {
    let mut each = types.split(',').map(str::trim);
    let done = |t: &str| {
        ["Speed-up", "Token-efficiency", "Move"]
            .iter()
            .any(|d| d.eq_ignore_ascii_case(t))
    };
    if !need || !each.all(done) {
        return Ok(());
    }
    Err(format!(
        "TYPE=\"{types}\" says what is done and not on what: add what the work is on, one or more of {} ({PAGE})",
        SUBJECTS.join(", ")
    ))
}

#[cfg(test)]
mod tests {
    use super::asked;

    // Would catch a speed-up or a move filed with no word of what it is on, and a sound filing refused.
    // Asserts TASK_IS_ITS_OWN_FILE.subject_asked.
    #[test]
    fn types_that_say_only_what_is_done_are_refused() {
        for types in ["Speed-up", "Move", "move, Speed-up, token-efficiency"] {
            assert!(asked(types, true).unwrap_err().contains("not on what"));
            assert_eq!(asked(types, false), Ok(()), "{types}");
        }
        for types in ["", "Hook, Speed-up", "Move, Lane", "Measurement"] {
            assert_eq!(asked(types, true), Ok(()), "{types}");
        }
    }
}
