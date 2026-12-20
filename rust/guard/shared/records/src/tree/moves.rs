// Which of an `mv`'s operands is where it puts what it moves (490 T82): the walk writes every operand alike, and a guard that keeps
// a directory from being moved away (`builder_pool_hooks`) must not read the directory a file is moved into as one.

use super::tool_paths;

// The place of the destination among the paths `tool_paths` finds in an `mv`'s words: the word after `-t` (alone or ending a
// cluster) or `--target-directory`, else the last; None for another program, and where an option holds it in its own word.
pub(super) fn into(toks: &[&str]) -> Option<usize> {
    if l7r_base::spelled::name_of(toks.first()?) != "mv" {
        return None;
    }
    let short = |t: &str| t.starts_with('-') && !t.starts_with("--");
    let last = |end: usize| tool_paths("mv", &toks[..end]).len().checked_sub(1);
    for (k, t) in toks.iter().enumerate().skip(1) {
        if *t == "--" {
            break;
        }
        if *t == "--target-directory" || (short(t) && t.ends_with('t')) {
            return last(toks.len().min(k + 2));
        }
        if t.starts_with("--target-directory=") || (short(t) && t.contains('t')) {
            return None;
        }
    }
    last(toks.len())
}

#[cfg(test)]
mod tests {
    use super::super::walk;

    // Each `mv` form's destination is marked and its sources are not; no other program's write is.
    #[test]
    fn an_mv_s_destination_is_told_from_its_sources() {
        for (cmd, dest) in [
            ("mv /a /b /d", Some("/d")),
            ("mv -f /a /d > /log", Some("/d")),
            ("mv -t /d /a /b", Some("/d")),
            ("sudo /usr/bin/mv -ft /d /a", Some("/d")),
            ("mv /a --target-directory /d /b", Some("/d")),
            ("mv -- /a /d-t", Some("/d-t")),
            ("mv --target-directory=/d /a /b", None),
            ("mv -t/d /a", None),
            ("mv", None),
            ("rm /a /d", None),
            ("cp /a /d", None),
        ] {
            let found = walk(cmd, Some("/w"), "/m", "/h").targets;
            let into: Vec<_> = found
                .iter()
                .filter(|t| t.into)
                .filter_map(|t| t.path.as_deref())
                .collect();
            assert_eq!(into, dest.into_iter().collect::<Vec<_>>(), "{cmd}");
        }
    }
}
