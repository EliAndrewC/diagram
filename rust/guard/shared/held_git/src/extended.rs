// The extended patterns of `grep -E`. This crate names none of ours, so it cannot build one through `l7r_base::regex` and lifts the
// engine's step limit itself.

use fancy_regex::{Regex, RegexBuilder};

pub(super) fn built(pattern: &str) -> Regex {
    let mut b = RegexBuilder::new(pattern);
    b.backtrack_limit(usize::MAX);
    b.build().unwrap()
}
