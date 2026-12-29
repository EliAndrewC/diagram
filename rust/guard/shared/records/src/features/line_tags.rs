// PROCESS: BUILDER_SCHEDULING_POLICY.rank_order
// THE TAGS A TASK'S LINE OPENS WITH, read here alone: by them the scheduling policy ranks the task.

// Does `title` (a task line after its id) carry `tag` (`[word]`) among the bracketed tags it opens with, never one its prose only quotes?
// Each tag is `[...]`, a space inside one too, followed by a space or the line's end. A moved task's old reference
// ([`super::moved::is_old_reference`]) is passed over wherever it stands among them: a task's own file is read with its fields first, so the
// reference its title opens with comes after their tags. Any other parenthesis ends the tags. The one reading of a line's tags, which
// the task's classes (`karo_lane::class_tags`) ask too: with a second one, a moved task kept its class by one and lost it by the other.
#[must_use]
pub fn tagged(title: &str, tag: &str) -> bool {
    found(title, |own| own == tag).is_some()
}

// What the tag `[<name>: <value>]` among them says, read as [`tagged`] reads.
#[must_use]
pub fn value<'t>(title: &'t str, name: &str) -> Option<&'t str> {
    let of = |own: &'t str| {
        let (key, value) = own.strip_prefix('[')?.strip_suffix(']')?.split_once(':')?;
        (key == name).then(|| value.trim())
    };
    of(found(title, |own| of(own).is_some())?)
}

// `title` without the tags it opens with, and a moved task's old reference among them: what the task says in words.
#[must_use]
pub fn words(title: &str) -> &str {
    let mut rest = title;
    found(title, |own| {
        rest = rest
            .strip_prefix(own)
            .unwrap_or(rest)
            .trim_start_matches(' ');
        false
    });
    rest
}

// The first of the tags `title` opens with that `is` takes.
fn found<'t>(title: &'t str, mut is: impl FnMut(&'t str) -> bool) -> Option<&'t str> {
    let mut rest = title;
    loop {
        let bracket = rest.strip_prefix('[').and_then(|r| r.split_once(']'));
        let old = rest
            .strip_prefix('(')
            .and_then(|r| r.split_once(')'))
            .filter(|(inside, _)| super::moved::is_old_reference(inside));
        let (_, after) = bracket.or(old)?;
        if !(after.is_empty() || after.starts_with(' ')) {
            return None;
        }
        let tag = rest.strip_suffix(after).filter(|tag| is(tag));
        if tag.is_some() {
            return tag;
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

    // Would catch a tag, a reference or a run of spaces left before the words, and words cut that only look like a tag.
    // Asserts BUILDER_SCHEDULING_POLICY.status_line_bug_next.
    #[test]
    fn a_title_s_words_are_what_follows_its_tags() {
        for (title, want) in [
            ("[bugfix] [severity: minor 2026-12-28]  a slip", "a slip"),
            ("(moved from 477 T632) [perf] a [slip]", "a [slip]"),
            ("[perf]x", "[perf]x"),
            ("[perf]", ""),
            ("a slip", "a slip"),
        ] {
            assert_eq!(words(title), want, "{title}");
        }
    }

    // Would catch a value read from the title's prose, or from a tag whose name only opens like the one asked.
    // Asserts TASK_IS_ITS_OWN_FILE.severity_said.
    #[test]
    fn a_tag_s_value_is_read_among_the_leading_tags_alone() {
        let of = |title| value(title, "severity");
        assert_eq!(
            of("[bugfix] [severity: major 2026-12-28] x"),
            Some("major 2026-12-28")
        );
        assert_eq!(of("(451 T509) [severity: minor] x"), Some("minor"));
        for title in [
            "x [severity: major]",
            "[severity] x",
            "[severity-x: major] x",
            "",
        ] {
            assert_eq!(of(title), None, "{title}");
        }
    }
}
