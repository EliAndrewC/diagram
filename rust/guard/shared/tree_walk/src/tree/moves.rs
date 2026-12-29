// Which of an `mv`'s operands is where it puts what it moves: the walk writes every operand alike, and a guard that keeps a directory
// from being moved away (`builder_pool_hooks`) must not take the directory a file is moved into for one.

use super::tool_paths;

// The place of the destination among the paths `tool_paths` finds in an `mv`'s words, the last of them; None for another program.
pub(super) fn into(toks: &[&str]) -> Option<usize> {
    if karo_text::spelled::name_of(toks.first()?) != "mv" {
        return None;
    }
    tool_paths("mv", toks).len().checked_sub(1)
}

#[cfg(test)]
mod tests {
    use super::super::walk;

    // Each `mv` form's destination is marked and its sources are not; no other program's write is.
    // Asserts README_WRITTEN_BY_GM.destination_judged.
    #[test]
    fn an_mv_s_destination_is_told_from_its_sources() {
        for (cmd, dest) in [
            ("mv /a /b /d", Some("/d")),
            ("mv -f /a /d > /log", Some("/d")),
            ("mv -t /d /a /b", Some("/d")),
            ("sudo /usr/bin/mv -ft /d /a", Some("/d")),
            ("mv /a --target-directory /d /b", Some("/d")),
            ("mv -- /a /d-t", Some("/d-t")),
            ("mv --target-directory=/d /a /b", Some("/d")),
            ("mv -t/d /a", Some("/d")),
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
