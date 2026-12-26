// PROCESS: BUILDER_SCHEDULING_POLICY.rank_order
// THE TAGS A TASK'S LINE OPENS WITH, read here alone: by them the scheduling policy ranks the task.

// Does `title` (a task line after its id) carry `tag` (`[word]`) among the bracketed tags it opens with, never one its prose only quotes?
// Each tag is `[...]`, a space inside one too, followed by a space or the line's end. A moved task's old reference
// ([`super::moved::is_old_reference`]) is passed over wherever it stands among them: a task's own file is read with its fields first, so the
// reference its title opens with comes after their tags. Any other parenthesis ends the tags. The one reading of a line's tags, which
// the task's classes (`l7r_lane::class_tags`) ask too: with a second one, a moved task kept its class by one and lost it by the other.
#[must_use]
pub fn tagged(title: &str, tag: &str) -> bool {
    let mut rest = title;
    loop {
        let bracket = rest.strip_prefix('[').and_then(|r| r.split_once(']'));
        let old = rest
            .strip_prefix('(')
            .and_then(|r| r.split_once(')'))
            .filter(|(inside, _)| super::moved::is_old_reference(inside));
        let Some((_, after)) = bracket.or(old) else {
            return false;
        };
        if !(after.is_empty() || after.starts_with(' ')) {
            return false;
        }
        if rest.strip_suffix(after) == Some(tag) {
            return true;
        }
        rest = after.trim_start_matches(' ');
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Catches a moved task losing its class: its old reference in either form, a standalone task's too, before its tags or after its file's
    // own fields. A parenthesis that is no reference, or a tag run into the next word, still ends the tags.
    // Asserts BUILDER_SCHEDULING_POLICY.rank_order.
    #[test]
    fn a_moved_task_s_old_reference_hides_no_tag_wherever_it_stands_among_them() {
        for title in [
            "(moved from 477 T632) [perf] [kind: mechanism/tooling] a budget",
            "(451 T509) [perf] x",
            "(451 T11a) [perf] x",
            "(moved from S12) [perf] x",
            "[touches: none] [moved-from: F493.T35] (moved from 477 T632) [perf] x",
            "(moved from 477 T632) [perf]",
        ] {
            assert!(tagged(title, "[perf]"), "{title}");
        }
        for title in [
            "",
            "(moved from 477 T632)",
            "(moved from 477 T632)[perf] x",
            "(moved from 477 T632) x [perf]",
            "(moved from here) [perf] x",
            "(see 477 T632) [perf] x",
            "(moved from 477 T632 [perf] x",
            "[perf]x",
            "[perf-ish] x",
        ] {
            assert!(!tagged(title, "[perf]"), "{title}");
        }
    }
}
