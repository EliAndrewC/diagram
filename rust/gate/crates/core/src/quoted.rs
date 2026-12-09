//! The GM's quoted words as plain words (479 T03's `flat`, moved here by 479 T26): what `check process-coverage` and
//! `make coverage-checked` both compare a concern and an anchor by, so a concern one takes the other takes too.
//!
//! And a POINTER to his words (484 T53, spec 484 FR-010): the process reviewer notes keep no block of his words, each moved to its
//! home - a feature's `request.md` or a `docs/gm-rulings` part - with one line left in its place, read by both readers as the block
//! it points to:
//!
//! ```text
//! The GM's words: `<path from the root>`, "<a heading's text>", from "<the words' opening>".
//! ```
//!
//! [`words`] finds the heading (any level) in that file, then within its section (to the next heading of its level or above) the
//! first line holding the opening; his words are that line and the lines after it to the `<!-- END SOURCE -->` of the GM block it
//! stands in (blank lines between his paragraphs kept), or, in no block, the blockquote lines after it (a line opening `>`), or,
//! where it is no blockquote, its paragraph. A part of the record a pointer cannot find is said so, never guessed.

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

/// A pointer line's opening, before the file's path.
pub const POINTER: &str = "The GM's words: `";

/// Where a pointer line says the GM's words stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pointer<'a> {
    /// The file, from the root.
    pub path: &'a str,
    /// The text of the heading his words stand under.
    pub heading: &'a str,
    /// The words' opening, on their first line.
    pub opening: &'a str,
}

/// The pointer a line writes, where it is one.
#[must_use]
pub fn pointer(line: &str) -> Option<Pointer<'_>> {
    let rest = line.trim().strip_prefix(POINTER)?;
    let (path, rest) = rest.split_once("`, \"")?;
    let (heading, opening) = rest.rsplit_once("\", from \"")?;
    let opening = opening.strip_suffix("\".")?;
    (!path.is_empty() && !opening.is_empty()).then_some(Pointer {
        path,
        heading,
        opening,
    })
}

/// A heading's level and text.
fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.len() - line.trim_start_matches('#').len();
    let text = line[level..].strip_prefix(' ')?;
    (level > 0).then_some((level, text.trim()))
}

/// The GM's words `at` points to, their lines as the file writes them, `read` a file's text by its path from the root; or why there
/// are none.
///
/// # Errors
///
/// Where the file cannot be read, holds no such heading, or no line of its section holds the opening.
pub fn words(at: &Pointer<'_>, read: &dyn Fn(&str) -> Option<String>) -> Result<String, String> {
    let Some(text) = read(at.path) else {
        return Err(format!("{} cannot be read", at.path));
    };
    let lines: Vec<&str> = text.lines().collect();
    let Some((top, level)) = lines.iter().enumerate().find_map(|(i, l)| {
        heading(l)
            .filter(|(_, t)| *t == at.heading)
            .map(|(lv, _)| (i, lv))
    }) else {
        return Err(format!("{} has no heading \"{}\"", at.path, at.heading));
    };
    let end = lines[top + 1..]
        .iter()
        .position(|l| heading(l).is_some_and(|(lv, _)| lv <= level))
        .map_or(lines.len(), |p| top + 1 + p);
    let Some(first) = (top + 1..end).find(|&i| lines[i].contains(at.opening)) else {
        return Err(format!(
            "{}, \"{}\", holds no line with \"{}\"",
            at.path, at.heading, at.opening
        ));
    };
    let marker = |l: &str, end: &str| {
        let t = l.trim();
        t.starts_with("<!--") && t.ends_with(end)
    };
    let in_block = lines[top + 1..first]
        .iter()
        .rev()
        .find(|l| marker(l, "SOURCE: GM NOTES -->") || marker(l, "END SOURCE -->"))
        .is_some_and(|l| marker(l, "SOURCE: GM NOTES -->"));
    let quoted = |l: &&str| l.trim_start().starts_with('>');
    let closing = |l: &&str| !marker(l, "END SOURCE -->");
    let goes_on: &dyn Fn(&&str) -> bool = if in_block {
        &closing
    } else if quoted(&lines[first]) {
        &quoted
    } else {
        &|l: &&str| {
            !l.trim().is_empty() && heading(l).is_none() && !l.trim_start().starts_with("<!--")
        }
    };
    let last = lines[first + 1..end]
        .iter()
        .position(|l| !goes_on(l))
        .map_or(end, |p| first + 1 + p);
    Ok(lines[first..last].join("\n"))
}

/// The GM's words as the block the notes once held them in.
#[must_use]
pub fn block(words: &str) -> String {
    format!("<!-- SOURCE: GM NOTES -->\n{words}\n<!-- END SOURCE -->")
}

#[cfg(test)]
mod tests {
    use super::{block, flat, pointer, words, Pointer};

    #[test]
    fn each_lines_marks_go_and_the_whitespace_closes_up() {
        assert_eq!(
            flat("> one\n>\n>  > two\tthree\n  four  "),
            "one two three four"
        );
        assert_eq!(flat("one > two"), "one > two");
    }

    const AT: &str = "The GM's words: `docs/r.md`, \"RN-001: \"First\" message\", from \"So the\".";

    #[test]
    fn a_pointer_line_names_its_file_heading_and_opening() {
        assert_eq!(
            pointer(&format!("  {AT}  ")),
            Some(Pointer {
                path: "docs/r.md",
                heading: "RN-001: \"First\" message",
                opening: "So the",
            })
        );
        for line in [
            "the GM's words: `a`, \"h\", from \"o\".",
            "The GM's words: `a`, \"h\", from \"o\"",
            "The GM's words: `a` \"h\", from \"o\".",
            "The GM's words: `a`, \"h\" from \"o\".",
            "The GM's words: ``, \"h\", from \"o\".",
            "The GM's words: `a`, \"h\", from \"\".",
        ] {
            assert_eq!(pointer(line), None, "{line}");
        }
    }

    #[test]
    fn a_pointer_reads_the_blockquote_or_paragraph_it_names() {
        let file = "# R\n\n## RN-001: \"First\" message\n\nMoved.\n\n<!-- SOURCE: GM NOTES -->\n> So the first\n>\n> and second.\n<!-- END SOURCE -->\n\n### Under it\nSo the plain\nparagraph goes on\n<!-- END SOURCE -->\n\n## Next\nSo the other\n";
        let read = |p: &str| (p == "docs/r.md").then(|| file.to_owned());
        let at = pointer(AT).unwrap();
        assert_eq!(
            words(&at, &read).unwrap(),
            "> So the first\n>\n> and second."
        );
        let plain = Pointer {
            opening: "So the plain",
            ..at
        };
        assert_eq!(
            words(&plain, &read).unwrap(),
            "So the plain\nparagraph goes on"
        );
        let under = Pointer {
            heading: "Under it",
            opening: "paragraph",
            ..at
        };
        assert_eq!(words(&under, &read).unwrap(), "paragraph goes on");
        // the section ends at a heading of its level: the next section's line is not his words here
        let beyond = Pointer {
            opening: "So the other",
            ..at
        };
        assert_eq!(
            words(&beyond, &read).unwrap_err(),
            "docs/r.md, \"RN-001: \"First\" message\", holds no line with \"So the other\""
        );
        assert_eq!(
            words(
                &Pointer {
                    heading: "Gone",
                    ..at
                },
                &read
            )
            .unwrap_err(),
            "docs/r.md has no heading \"Gone\""
        );
        assert_eq!(
            words(
                &Pointer {
                    path: "docs/x.md",
                    ..at
                },
                &read
            )
            .unwrap_err(),
            "docs/x.md cannot be read"
        );
        assert_eq!(
            block("> w"),
            "<!-- SOURCE: GM NOTES -->\n> w\n<!-- END SOURCE -->"
        );
        // in a GM block, his words run to its closing, a blank line between his paragraphs kept
        let held = "## RN-002: Held\n<!-- SOURCE: GM NOTES -->\n\n> One para.\n\n> Two para.\n<!-- END SOURCE -->\n> Not his.\n<!-- END SOURCE -->\n> So the stray\n";
        let read = |_: &str| Some(held.to_owned());
        let at = Pointer {
            heading: "RN-002: Held",
            opening: "One para",
            ..at
        };
        assert_eq!(words(&at, &read).unwrap(), "> One para.\n\n> Two para.");
        // a line past a block's closing is no block's: its blockquote alone
        assert_eq!(
            words(
                &Pointer {
                    opening: "So the stray",
                    ..at
                },
                &read
            )
            .unwrap(),
            "> So the stray"
        );
    }
}
