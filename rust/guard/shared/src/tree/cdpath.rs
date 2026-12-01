//! Where a `cd` or `pushd` goes under a `CDPATH` (467 T10), as bash 5.3.9 takes it (measured 2026-12-01, `t10-bash` in the builders'
//! scratchpad, the cases pinned in `tests/cdpath.rs`): a directory word led by `/`, `./` or `../`, or that is `.` or `..`, reads no
//! `CDPATH`; any other tries each entry in order - an empty one or `.` where the shell stands, a relative one from there - and goes
//! to the first that is a directory, else where the shell stands. Before, the walk read no `CDPATH`, so from `/tmp/q`
//! `CDPATH=/diagram/.clones cd s && printf x > Makefile` - which writes the clone's `Makefile` - was placed at `/tmp/q/s/Makefile`.
//!
//! The walk reads the disk as the hook runs, before the command does: a directory there now is one bash finds (a command removing
//! it before its own `cd` is the one miss), but one missing now may be made by the command first. So the walk places the `cd` only
//! where the FIRST entry's directory is there, and leaves it unplaced otherwise - its writes then land where the shell was last
//! known (spec 204's D6), as after any `cd` the walk cannot read, never where the shell stands.

use std::path::Path;

use super::{join, normpath};

/// What a `CDPATH` makes of a `cd`'s directory word.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Via {
    /// No `CDPATH` is set, or the word reads none: the `cd` resolves as before.
    Unread,
    /// The directory the first entry gives, there on disk.
    To(String),
    /// A place the walk cannot know.
    Unplaced,
}

/// Where `word` - the directory word as written, the command's variables substituted - goes under `cdpath`, the shell standing in
/// `eff`.
pub(super) fn through(word: &str, cdpath: Option<&str>, eff: Option<&str>) -> Via {
    let Some(cdpath) = cdpath.filter(|c| !c.is_empty()) else {
        return Via::Unread;
    };
    let own = word.starts_with('/')
        || matches!(word, "." | "..")
        || word.starts_with("./")
        || word.starts_with("../");
    if own {
        return Via::Unread;
    }
    let unread = |t: &str| t.contains(['$', '`']);
    if unread(word) || unread(cdpath) {
        return Via::Unplaced;
    }
    let first = cdpath.split(':').next().unwrap_or_default();
    let entry = if first.is_empty() { "." } else { first };
    let base = if entry.starts_with('/') {
        Some(entry.to_owned())
    } else {
        eff.map(|e| join(e, entry))
    };
    match base.map(|b| normpath(&join(&b, word))) {
        Some(to) if Path::new(&to).is_dir() => Via::To(to),
        _ => Via::Unplaced,
    }
}

/// The directory word of a `cd`'s arguments, past its own options (`-L`, `-P`, `-e`, `-@`, together as `-Pe`) and a `--`; `Some("")`
/// where none follows, `-` the word itself. A `pushd`'s arguments are its word as they stand (467 T10: `cd -P /tmp/s` was a `cd`
/// into `-P`, read where the shell stood).
pub(super) fn word<'a>(toks: &[&'a str]) -> Option<&'a str> {
    let mut rest = toks.get(1..).unwrap_or_default();
    if toks.first() == Some(&"cd") {
        while let Some(t) = rest.first().and_then(|t| t.strip_prefix('-')) {
            if t.is_empty() || !t.chars().all(|c| matches!(c, 'L' | 'P' | 'e' | '@')) {
                break;
            }
            rest = &rest[1..];
        }
        if rest.first() == Some(&"--") {
            return Some(rest.get(1).copied().unwrap_or_default());
        }
    }
    rest.first().copied()
}

#[cfg(test)]
mod tests {
    use super::{through, word, Via};

    #[test]
    fn a_word_and_a_cdpath_read_as_bash_reads_them() {
        assert_eq!(through("s", None, Some("/tmp")), Via::Unread);
        assert_eq!(through("s", Some(""), Some("/tmp")), Via::Unread);
        assert_eq!(through("/s", Some("/x"), Some("/tmp")), Via::Unread);
        assert_eq!(through("..", Some("/x"), Some("/tmp")), Via::Unread);
        assert_eq!(through("s", Some("/"), None), Via::Unplaced);
        assert_eq!(through("tmp", Some("/"), None), Via::To("/tmp".to_owned()));
        assert_eq!(through("tmp", Some("."), None), Via::Unplaced);
        assert_eq!(
            through("tmp", Some(":/"), Some("/")),
            Via::To("/tmp".to_owned())
        );
        assert_eq!(word(&["cd"]), None);
        assert_eq!(word(&["cd", "-P", "--"]), Some(""));
        assert_eq!(word(&["cd", "-", "x"]), Some("-"));
        assert_eq!(word(&["cd", "-x"]), Some("-x"));
        assert_eq!(word(&["pushd", "-n", "x"]), Some("-n"));
    }
}
