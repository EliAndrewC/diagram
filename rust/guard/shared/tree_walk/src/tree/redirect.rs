// A segment's redirects as the walk reads them: each target a redirect writes, after `sanitize` has taken out what writes no file - a
// `>&` onto an fd (`2>&1`, `>& 2`, `3>&1-`), a closed fd (`>&-`) and a redirect to `/dev/null` by any spelling.
//
// The spellings are bash 5.3's: `>& FILE`, `>&FILE` and `1>&FILE` write FILE, as `&> FILE` does; `>&2.log` writes `2.log`, its word no
// fd; `echo z >& 2` makes no file; `echo a >&-x` closes stdout, `x` an argument. A `>&$NAME` is read as a file, since the walk cannot
// tell a variable's fd from a name.

use super::re;
use karo_text::regex::Lazy;

// A redirect's target, the capture. That no `<` or `>` stands before the match is read by `redirects`, not by a lookbehind, so the
// pattern runs in the regex crate's automaton and not on fancy-regex's backtracking machine, which takes measurably longer. A `>&` is
// read too: `sanitize` takes out each `>&` an fd follows first, so what one leaves is a file.
static REDIRECT: Lazy = Lazy::new(
    |t| t.contains('>'),
    || re(r"\d?(?:>{1,2}|>&)\|?\s*([^\s;&|()<>]+)"),
);

// Each redirect target of a segment: the leftmost match of `REDIRECT` from where the last ended whose start no `<` or `>` precedes. A
// match that one precedes is tried again a character on.
pub(super) fn redirects(seg: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let Some(r) = REDIRECT.on(seg) else {
        return found;
    };
    let mut at = 0;
    while let Some(c) = r.captures_from_pos(seg, at).ok().flatten() {
        let whole = c.get(0).map_or(seg.len()..seg.len(), |m| m.range());
        if seg[..whole.start].ends_with(['<', '>']) {
            at = whole.start + seg[whole.start..].chars().next().map_or(1, char::len_utf8);
            continue;
        }
        found.push(c.get(1).map_or("", |g| g.as_str()));
        at = whole.end;
    }
    found
}

// A `>&` an fd follows (`2>&1`, `>& 2`, `3>&1-`), or a `-` (`>&-`, which closes the fd whatever follows). An fd is a whole word:
// `no_file_out` keeps a match a word goes on after (`>&2.log`). That is read in code, not by a lookahead, so the pattern runs in the
// regex crate's automaton.
static DUP_FD: Lazy = Lazy::new(|t| t.contains(">&"), || re(r"\d*>&\s*(?:-|\d+-?)"));
// `/dev/null` by `>`, `>>`, `>&` or `&>`.
static DEV_NULL: Lazy = Lazy::new(
    |t| t.contains("/dev/null"),
    || re(r"(?:\d+|&)?>>?&?\s*/dev/null"),
);

// The text with each redirect that writes no file taken out: to `/dev/null`, then onto an fd or closing one. A `DUP_FD` match that ends
// in a digit and that a word goes on after is a file's name, and is kept.
pub(super) fn no_file_out(text: &str) -> String {
    let text = DEV_NULL.replace_all(text, " ");
    let Some(r) = DUP_FD.on(&text) else {
        return text.into_owned();
    };
    let (mut out, mut from) = (String::new(), 0);
    for m in r.find_iter(&text).map_while(Result::ok) {
        let goes_on = text[m.end()..]
            .chars()
            .next()
            .is_some_and(|c| !c.is_whitespace() && !";&|()<>".contains(c));
        if m.as_str().ends_with(|c: char| c.is_ascii_digit()) && goes_on {
            continue;
        }
        out.push_str(&text[from..m.start()]);
        out.push(' ');
        from = m.end();
    }
    out + &text[from..]
}
