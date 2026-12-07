//! The GM's quoted words as plain words (479 T03's `flat`, moved here by 479 T26): what `check process-coverage` and
//! `make coverage-checked` both compare a concern and an anchor by, so a concern one takes the other takes too.

/// `text` as words: each line's blockquote marks dropped, every run of whitespace one space.
#[must_use]
pub fn flat(text: &str) -> String {
    text.lines()
        .map(|l| l.trim_start().trim_start_matches(['>', ' ', '\t']))
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::flat;

    #[test]
    fn each_lines_marks_go_and_the_whitespace_closes_up() {
        assert_eq!(
            flat("> one\n>\n>  > two\tthree\n  four  "),
            "one two three four"
        );
        assert_eq!(flat("one > two"), "one > two");
    }
}
