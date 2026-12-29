// The GM's quoted words as plain words ([`flat`]): what `check process-coverage` and `make coverage-checked` both compare a
// concern and an anchor by, so a concern one takes the other takes too.
//
// And a POINTER to his words: the process reviewer notes keep no block of his words, each standing in its home - a feature's
// `request.md` or a dated rulings file (`F503/rulings-2026-11-30.md`) - with one line in the notes, read by both readers as the block
// it points to:
//
// ```text
// The GM's words: `<path from the root, or F498/request.md>`, "<a heading's text>", from "<the words' opening>".
// ```
//
// [`words`] finds the heading (any level) in that file, then within its section (to the next heading of its level or above) the
// first line holding the opening; his words are that line and the lines after it to the `<!-- END SOURCE -->` of the GM block
// it stands in (blank lines between his paragraphs kept), or, in no block, the blockquote lines after it (a line opening `>`),
// or, where it is no blockquote, its paragraph. A part of the record a pointer cannot find is said so, never guessed. A split
// `request.md` is read whole, its `request/` parts where its index lists them, so a pointer outlives `make request-split`.

// `text` as words: each line's blockquote marks dropped, every run of whitespace one space.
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

// A pointer line's opening, before the file's path.
// PROCESS: GM_ATTRIBUTION_NAMES_HIS_WORDS.note_pointer_followed
pub const POINTER: &str = "The GM's words: `";

// Where a pointer line says the GM's words stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pointer<'a> {
    // The file, from the root.
    pub path: &'a str,
    // The text of the heading his words stand under.
    pub heading: &'a str,
    // The words' opening, on their first line.
    pub opening: &'a str,
}

// The form a pointer line is written in, for a refusal's fix.
pub const FORM: &str = "The GM's words: `<path from the root, or F498/request.md>`, \"<the heading's text>\", from \"<the words' opening>\".";

// The pointer a line writes, where it is one.
#[must_use]
pub fn pointer(line: &str) -> Option<Pointer<'_>> {
    parse(line)?.ok()
}

// What is malformed in a line that opens as a pointer and is none; none for a pointer and for any other line.
#[must_use]
pub fn malformed(line: &str) -> Option<&'static str> {
    parse(line)?.err()
}

// A line opening `The GM's words:` read part by part: the pointer, or the first part that is not in its form.
fn parse(line: &str) -> Option<Result<Pointer<'_>, &'static str>> {
    let line = line.trim();
    line.starts_with(POINTER.trim_end_matches([' ', '`']))
        .then(|| parts(line))
}

fn parts(line: &str) -> Result<Pointer<'_>, &'static str> {
    let rest = line
        .strip_prefix(POINTER)
        .ok_or("no backtick opens the file's path one space after the colon")?;
    let (path, rest) = rest
        .split_once("`, \"")
        .ok_or("the file's path is not followed by a backtick, a comma, a space and the quote that opens the heading")?;
    if path.is_empty() {
        return Err("the file's path is empty");
    }
    let (heading, opening) = rest
        .rsplit_once("\", from \"")
        .ok_or("the heading is not followed by its closing quote, a comma and `from` with the quote that opens the words")?;
    let opening = opening.strip_suffix("\".").ok_or(
        "the words' opening does not end with a quote and a period, the line's last two characters",
    )?;
    if opening.is_empty() {
        return Err("the words' opening is empty");
    }
    Ok(Pointer {
        path,
        heading,
        opening,
    })
}

// A heading's level and text.
fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.len() - line.trim_start_matches('#').len();
    let text = line[level..].strip_prefix(' ')?;
    (level > 0).then_some((level, text.trim()))
}

// A split `request.md`'s `text` read whole as `make request-split` left it: the index to its end mark, each part its index
// lists (`` - `request/<nn>-<slug>.md` ``, beside `path`) in order, then what was appended after the end mark - so a pointer
// naming a heading that moved into a part still finds it, as the plan lint's GM-quote rules read the parts
// (`karo_records::features::archive::request::full_with`); none where `text` is no split request.
fn unsplit(
    path: &str,
    text: &str,
    read: &dyn Fn(&str) -> Option<String>,
) -> Result<Option<String>, String> {
    use karo_records::features::archive::request::{DIR, END, MARK, REQUEST};
    let Some(dir) = path.strip_suffix(REQUEST) else {
        return Ok(None);
    };
    let (Some(mark), Some(end)) = (text.find(MARK), text.find(END)) else {
        return Ok(None);
    };
    let end = text[end..].find('\n').map_or(text.len(), |n| end + n + 1);
    let mut whole = text[..end].to_owned();
    for line in text[mark..end].lines() {
        let Some(part) = line
            .trim()
            .strip_prefix("- `")
            .and_then(|r| r.split_once('`'))
            .map(|(p, _)| p)
            .filter(|p| p.starts_with(&format!("{DIR}/")))
        else {
            continue;
        };
        let part = format!("{dir}{part}");
        let Some(body) = read(&part) else {
            return Err(format!("{part} cannot be read"));
        };
        whole += &body;
        if !whole.ends_with('\n') {
            whole.push('\n');
        }
    }
    whole += &text[end..];
    Ok(Some(whole))
}

// The GM's words `at` points to, their lines as the file writes them, `read` a file's text by its path from the root; or why there
// are none.
//
// # Errors
//
// Where the file (or a part its split request's index lists) cannot be read, holds no such heading, or no line of its section holds the opening.
pub fn words(at: &Pointer<'_>, read: &dyn Fn(&str) -> Option<String>) -> Result<String, String> {
    let Some(text) = read(at.path) else {
        return Err(format!("{} cannot be read", at.path));
    };
    let (text, split) = match unsplit(at.path, &text, read)? {
        Some(whole) => (whole, true),
        None => (text, false),
    };
    let lines: Vec<&str> = text.lines().collect();
    let Some((top, level)) = lines.iter().enumerate().find_map(|(i, l)| {
        heading(l)
            .filter(|(_, t)| *t == at.heading)
            .map(|(lv, _)| (i, lv))
    }) else {
        let parts = if split {
            " (its request/ parts read too)"
        } else {
            ""
        };
        return Err(format!(
            "{} has no heading \"{}\"{parts}",
            at.path, at.heading
        ));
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

// The GM's words as a block of the notes holds them.
#[must_use]
pub fn block(words: &str) -> String {
    format!("<!-- SOURCE: GM NOTES -->\n{words}\n<!-- END SOURCE -->")
}

#[cfg(test)]
mod tests {
    use super::{block, flat, malformed, pointer, words, Pointer};

    #[test]
    fn each_lines_marks_go_and_the_whitespace_closes_up() {
        assert_eq!(
            flat("> one\n>\n>  > two\tthree\n  four  "),
            "one two three four"
        );
        assert_eq!(flat("one > two"), "one > two");
    }

    const AT: &str = "The GM's words: `docs/r.md`, \"RN-001: \"First\" message\", from \"So the\".";

    // Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.note_pointer_followed.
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
        assert_eq!(malformed(AT), None);
        assert_eq!(
            pointer(super::FORM).map(|p| p.heading),
            Some("<the heading's text>")
        );
        let lower = "the GM's words: `a`, \"h\", from \"o\".";
        assert_eq!((pointer(lower), malformed(lower)), (None, None));
    }

    // Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.note_pointer_followed.
    #[test]
    fn a_malformed_pointer_says_which_part() {
        for (line, why) in [
            ("The GM's words: a, \"h\", from \"o\".", "no backtick opens"),
            (
                "The GM's words: `a` \"h\", from \"o\".",
                "path is not followed by",
            ),
            ("The GM's words: ``, \"h\", from \"o\".", "path is empty"),
            (
                "The GM's words: `a`, \"h\" from \"o\".",
                "heading is not followed by",
            ),
            (
                "The GM's words: `a`, \"h\", from \"o\"",
                "does not end with a quote and a period",
            ),
            ("The GM's words: `a`, \"h\", from \"\".", "opening is empty"),
        ] {
            assert_eq!(pointer(line), None, "{line}");
            assert!(malformed(line).unwrap().contains(why), "{line}");
        }
    }

    // Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.note_pointer_followed.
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

    // Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.note_pointer_followed.
    #[test]
    fn a_pointer_into_a_split_request_reads_its_parts() {
        let index = "# 477\n\n<!-- request split into request/ (477 T294): the GM's words, whole dated sections, in the parts listed below -->\n\nLoad this file when: ...\n\n- `request/01-a.md` (9 bytes)\n  - A (2026-12-01)\n- `request/02-b.md` (9 bytes)\n  - B (2026-12-12)\n\n<!-- the index ends here: a section below it was added since the last split and follows every part -->\n\n## C (2026-12-13)\n\n> So the tail.\n";
        let one = "<!-- part 1 of specs/open/features/477-x/request.md -->\n\n## A (2026-12-01)\n\n> So the first part.";
        let two = "<!-- part 2 of specs/open/features/477-x/request.md -->\n\n## B (2026-12-12)\n\n> So the second part\n> goes on.\n\n## B2 (2026-12-12)\n\n> So the next.\n";
        let read = |p: &str| match p {
            "specs/open/features/477-x/request.md" => Some(index.to_owned()),
            "specs/open/features/477-x/request/01-a.md" => Some(one.to_owned()),
            "specs/open/features/477-x/request/02-b.md" => Some(two.to_owned()),
            _ => None,
        };
        let at = |heading, opening| Pointer {
            path: "specs/open/features/477-x/request.md",
            heading,
            opening,
        };
        assert_eq!(
            words(&at("B (2026-12-12)", "So the second"), &read).unwrap(),
            "> So the second part\n> goes on."
        );
        assert_eq!(
            words(&at("A (2026-12-01)", "So the first"), &read).unwrap(),
            "> So the first part."
        );
        // a section appended after the index's end is read where it stands
        assert_eq!(
            words(&at("C (2026-12-13)", "So the tail"), &read).unwrap(),
            "> So the tail."
        );
        // a part's section ends at the next part's or section's heading
        assert_eq!(
            words(&at("A (2026-12-01)", "So the second"), &read).unwrap_err(),
            "specs/open/features/477-x/request.md, \"A (2026-12-01)\", holds no line with \"So the second\""
        );
        assert_eq!(
            words(&at("Gone", "So"), &read).unwrap_err(),
            "specs/open/features/477-x/request.md has no heading \"Gone\" (its request/ parts read too)"
        );
        // a part the index lists but that cannot be read is said so
        let lost = |p: &str| {
            (p != "specs/open/features/477-x/request/02-b.md")
                .then(|| read(p))
                .flatten()
        };
        assert_eq!(
            words(&at("B (2026-12-12)", "So the second"), &lost).unwrap_err(),
            "specs/open/features/477-x/request/02-b.md cannot be read"
        );
        // a request.md never split is read as it stands, a heading in no part said plainly
        let whole = "# 478\n\n## D (2026-12-02)\n\n> So the unsplit.\n";
        let plain =
            |p: &str| (p == "specs/open/features/478-y/request.md").then(|| whole.to_owned());
        let unsplit_at = |heading, opening| Pointer {
            path: "specs/open/features/478-y/request.md",
            heading,
            opening,
        };
        assert_eq!(
            words(&unsplit_at("D (2026-12-02)", "So the unsplit"), &plain).unwrap(),
            "> So the unsplit."
        );
        assert_eq!(
            words(&unsplit_at("Gone", "So"), &plain).unwrap_err(),
            "specs/open/features/478-y/request.md has no heading \"Gone\""
        );
        // a request the reader holds no file for cannot be read
        assert_eq!(
            words(
                &Pointer {
                    path: "specs/open/features/479-z/request.md",
                    ..at("A", "So")
                },
                &read
            )
            .unwrap_err(),
            "specs/open/features/479-z/request.md cannot be read"
        );
    }
}
