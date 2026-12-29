// Whether the program an argv runs writes the file one of its elements names. A Python program hands its subprocess a list of words, and
// those words are data only where what they run leaves the named file as it is: `['scripts/hooks/a-hooks.sh', 'pretool']` runs a hook,
// `['sed', '-i', 's/a/b/', 'Makefile']` writes the Makefile. The words are judged as the walk judges the same command in a shell, by its
// lists of the tools that write files and by `options::written`; a `git` is left alone here as there.
// PROCESS: GUARD_EDIT_STATES_REASON.shell_route

use super::parse::{closing, split};
use crate::tree::options::written;
use crate::tree::{writes_files, NOT_TEXT};
use karo_text::spelled::{command_at, name_of};

// The elements of the display or the call whose bracket opens at `open`, read on the mask; none where it never closes.
pub(super) fn elements(mask: &str, open: usize) -> Vec<(usize, usize)> {
    closing(mask, open).map_or_else(Vec::new, |close| split(mask, (open + 1, close), b","))
}

// Whether the argv of the elements `items` of `body` writes the file that the literal quoted at `from`, in one of them, names. An
// element that is no literal is a word this cannot read (`_`). One unpacked into the list (`*more`) can be any words, so beside it every
// literal of a tool that writes files is counted as written.
pub(super) fn writes(body: &str, items: &[(usize, usize)], from: usize) -> bool {
    let own = text(&body[from..]);
    let words: Vec<&str> = items
        .iter()
        .filter(|&&(s, e)| !body[s..e].trim().is_empty())
        .map(|&(s, e)| {
            if (s..e).contains(&from) {
                own
            } else {
                text(body[s..e].trim())
            }
        })
        .collect();
    // past the wrappers with their own words (`timeout -k 5 10`, `env -u X`), as the walk's `words` reads a segment
    let Some((head, args)) = words[command_at(&words)..].split_first() else {
        return false;
    };
    let (tool, unpacked) = (name_of(head), args.contains(&"*"));
    if tool == "dd" {
        return own.starts_with("of=");
    }
    // what is unpacked may hold the `-i` of an editor
    let writes = writes_files(tool, args) || (unpacked && ["sed", "perl"].contains(&tool));
    let places = if unpacked {
        args.to_vec()
    } else {
        written(tool, args)
    };
    writes && !NOT_TEXT.contains(&tool) && places.contains(&own)
}

// The word an element gives the command: a literal's text, `*` for an unpacked one, `_` for any other. An element that builds its word
// around a literal (`str('Makefile')`) gives that literal, its first; the one asked about is read from its own quote.
fn text(said: &str) -> &str {
    if said.starts_with('*') {
        return "*";
    }
    let Some(open) = said.find(['\'', '"']) else {
        return "_";
    };
    let inner = &said[open + 1..];
    inner
        .find(&said[open..=open])
        .map_or("_", |close| &inner[..close])
}
