// A document split to stay within the 20,000-byte bar and still read whole. The file keeps its path as a head - its opening, then a
// `## Parts` list - and its body goes to `<stem>/part-N.md` beside it. Each part opens with a four-line header (its title, a blank,
// one line naming the head, a blank), and its relative links gain the `../` its folder needs.
//
// WHY READ WHOLE: the building maps' procedure documents (`docs/guidance/maps/buildings.md`, `building-programs.md`) are units of
// the claims tools, keyed `<path>::<section>#<claim>` and fingerprinted by each section's text, and the programs page's tables are
// rendered into it between markers. Some of their sections are longer than the bar, so a part cannot always hold a whole section.
// Read whole, the document is the original byte for byte, and every key, line number and fingerprint stands.

use std::fmt::Write as _;
use std::sync::LazyLock;

use fancy_regex::Regex;

// The bar a `.md` file is held within.
// PROCESS: MARKDOWN_SIZE_CAPPED.bar_refused
pub const BAR: usize = 20_000;
// What a part is packed to: under the bar, with room for its header.
// PROCESS: GUESS
const BUDGET: usize = 18_500;
// The heading the head lists its parts under; the whole document is the head's text before it.
const PARTS: &str = "## Parts\n";

static LINK: LazyLock<Regex> = LazyLock::new(|| re(r"\]\(([^)\n]*)\)"));
static UP: LazyLock<Regex> = LazyLock::new(|| re(r"\]\(\.\./([^)\n]*)\)"));
static SCHEME: LazyLock<Regex> = LazyLock::new(|| re(r"\A[A-Za-z][A-Za-z0-9+.-]*:"));

fn re(p: &str) -> Regex {
    l7r_text::regex::build(p).unwrap_or_else(|e| unreachable!("{e}"))
}

// The `n`th part of the document at `rel` (1-based): `<dir>/<stem>/part-<n>.md`.
#[must_use]
pub fn part_path(rel: &str, n: usize) -> String {
    format!("{}/part-{n}.md", rel.strip_suffix(".md").unwrap_or(rel))
}

// The head a part path belongs to (`<dir>/<stem>/part-N.md` gives `<dir>/<stem>.md`), or None for any other path.
#[must_use]
pub fn head_of(rel: &str) -> Option<String> {
    let (dir, name) = rel.rsplit_once('/')?;
    let n = name.strip_prefix("part-")?.strip_suffix(".md")?;
    (!n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())).then(|| format!("{dir}.md"))
}

// The document at `rel` whole, from its `head` and the parts `read` gives (`Ok(None)` for a part that is not there, which ends them):
// the head itself where it has no part.
//
// # Errors
//
// What `read` returns.
pub fn whole<E>(
    head: String,
    rel: &str,
    mut read: impl FnMut(&str) -> Result<Option<String>, E>,
) -> Result<String, E> {
    let mut parts = Vec::new();
    while let Some(text) = read(&part_path(rel, parts.len() + 1))? {
        parts.push(text);
    }
    Ok(stitch(head, &parts))
}

// A head and its parts as the one document they were split from: the head up to its `## Parts`, then each part past its header,
// with the `../` taken off its links.
#[must_use]
pub fn stitch(head: String, parts: &[String]) -> String {
    if parts.is_empty() {
        return head;
    }
    let mut out = head[..opening(&head)].to_owned();
    for p in parts {
        out.push_str(&UP.replace_all(body(p), "]($1)"));
    }
    out
}

// Where each file's lines fall in the whole [`stitch`] gives, the head's first, then each part's: `(first, count, at)`, its lines
// `first..first + count` (1-based) being the whole's lines `at..at + count`. A file's other lines (the head's `## Parts` list, a
// part's four-line header) are not in the whole. The claims tools find a diff's lines in the whole by it.
#[must_use]
pub fn line_spans(head: &str, parts: &[String]) -> Vec<(usize, usize, usize)> {
    let count = |t: &str| t.split_inclusive('\n').count();
    let kept = if parts.is_empty() {
        head
    } else {
        &head[..opening(head)]
    };
    let mut out = vec![(1, count(kept), 1)];
    let mut at = 1 + count(kept);
    for p in parts {
        let n = count(body(p));
        out.push((5, n, at));
        at += n;
    }
    out
}

// The length of a split head's opening, the text before its `## Parts`.
fn opening(head: &str) -> usize {
    if head.starts_with(PARTS) {
        0
    } else {
        head.find(&format!("\n{PARTS}"))
            .map_or(head.len(), |i| i + 1)
    }
}

// A part's text past its four-line header.
fn body(part: &str) -> &str {
    part.splitn(5, '\n').nth(4).unwrap_or_default()
}

fn relative(target: &str) -> bool {
    !target.is_empty()
        && !target.starts_with(['#', '/', '<'])
        && !SCHEME.is_match(target).unwrap_or(false)
}

// Each line's heading level (2 or 3, 0 for none) where the document may be cut before it, or None where it may not, inside a code
// fence or an HTML comment.
fn marks(lines: &[&str]) -> Vec<Option<usize>> {
    let (mut fence, mut comment) = (false, false);
    let mut out = Vec::new();
    for l in lines {
        let free = !fence && !comment;
        let level = l.bytes().take_while(|&b| b == b'#').count();
        let heading = (2..=3).contains(&level) && l[level..].starts_with(' ');
        out.push(free.then_some(if heading { level } else { 0 }));
        if l.trim_start().starts_with("```") || l.trim_start().starts_with("~~~") {
            fence = !fence;
        } else if !fence {
            let mut rest = *l;
            loop {
                let (open, close) = (rest.find("<!--"), rest.find("-->"));
                match (comment, open, close) {
                    (false, Some(i), _) => (comment, rest) = (true, &rest[i + 4..]),
                    (true, _, Some(i)) => (comment, rest) = (false, &rest[i + 3..]),
                    _ => break,
                }
            }
        }
    }
    out
}

// The lines `from..to` cut before each line `cut` allows: `(start, end)` each, the end left out.
fn cut_at(from: usize, to: usize, cut: impl Fn(usize) -> bool) -> Vec<(usize, usize)> {
    let mut out = vec![(from, from)];
    for k in from..to {
        let last = out.last_mut().unwrap_or_else(|| unreachable!());
        if k > last.0 && cut(k) {
            out.push((k, k + 1));
        } else {
            last.1 = k + 1;
        }
    }
    out
}

// The lines `range` cut after each line `cut` allows, once the piece it ends is past 2,000 bytes, so that the pieces are not
// needlessly many.
fn chop(
    range: (usize, usize),
    size: &impl Fn((usize, usize)) -> usize,
    cut: impl Fn(usize) -> bool,
) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = range.0;
    for k in range.0..range.1 {
        if cut(k) && size((start, k + 1)) > 2000 {
            out.push((start, k + 1));
            start = k + 1;
        }
    }
    if start < range.1 {
        out.push((start, range.1));
    }
    out
}

// The document `text` at `rel` as the files to write, `(path, text)` each: itself alone within the bar, else its head and parts. It
// is cut at its level-2 headings, a section over the budget at its level-3 ones, then at blank lines outside fences and comments,
// and the pieces are packed to the budget. `tag` is the reference each file's note gives for the split. [`stitch`] gives `text`
// back.
#[must_use]
pub fn split(text: &str, rel: &str, tag: &str) -> Vec<(String, String)> {
    if text.len() <= BAR {
        return vec![(rel.to_owned(), text.to_owned())];
    }
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mark = marks(&lines);
    // the bytes before each line, so that a run's size is a subtraction: a run is measured at every line it grows by
    let mut before = vec![0];
    for line in &lines {
        before.push(before[before.len() - 1] + line.len());
    }
    let size = |(a, b): (usize, usize)| before[b] - before[a];
    // the opening runs to the first level-2 heading; with none, it is the title line alone
    let first = (0..lines.len())
        .find(|&k| mark[k] == Some(2))
        .unwrap_or_else(|| usize::from(lines[0].starts_with("# ")));
    let mut pieces = Vec::new();
    for sec in cut_at(first, lines.len(), |k| mark[k] == Some(2)) {
        if size(sec) <= BUDGET {
            pieces.push(sec);
            continue;
        }
        for sub in cut_at(sec.0, sec.1, |k| mark[k] == Some(3)) {
            if size(sub) <= BUDGET {
                pieces.push(sub);
                continue;
            }
            let blank = |k: usize| mark[k] == Some(0) && lines[k].trim().is_empty();
            for run in chop(sub, &size, blank) {
                if size(run) <= BUDGET {
                    pieces.push(run);
                } else {
                    // a run over the budget with no blank line, such as a program's claims at one comment a line, is cut between
                    // lines outside any fence or comment
                    pieces.extend(chop(run, &size, |k| {
                        mark.get(k + 1).is_some_and(Option::is_some)
                    }));
                }
            }
        }
    }
    let mut parts: Vec<(usize, usize)> = Vec::new();
    for p in pieces.into_iter().filter(|p| p.0 < p.1) {
        match parts.last_mut() {
            Some(last) if size((last.0, p.1)) <= BUDGET => last.1 = p.1,
            _ => parts.push(p),
        }
    }
    let stem = rel.rsplit('/').next().unwrap_or(rel);
    let title = lines
        .first()
        .and_then(|l| l.strip_prefix("# "))
        .map_or(stem, str::trim_end);
    let m = parts.len();
    let mut head = format!(
        "{}{PARTS}\nThis file is split into {m} parts, each within the {BAR}-byte bar, and read whole ({tag}); a section is read in the part that holds it:\n\n",
        lines[..first].concat()
    );
    let mut out = Vec::new();
    for (i, &(a, b)) in parts.iter().enumerate() {
        let n = i + 1;
        let heads = |k: usize| lines[k].trim_start_matches('#').trim();
        let open = (first..a).rev().find(|&k| mark[k].is_some_and(|l| l > 0));
        let opens_within = mark[a].is_some_and(|l| l > 0);
        let mut listed: Vec<String> = (a..b)
            .filter(|&k| mark[k].is_some_and(|l| l > 0))
            .map(|k| heads(k).to_owned())
            .collect();
        let mut note = String::new();
        if let (false, Some(k)) = (opens_within, open) {
            listed.insert(0, format!("{} (continued)", heads(k)));
            note = format!("; it opens partway through \"{}\"", heads(k));
        }
        let _ = writeln!(
            head,
            "- [part-{n}.md]({}): {}",
            part_path(stem, n),
            listed.join("; ")
        );
        let body = LINK
            .replace_all(&lines[a..b].concat(), |c: &fancy_regex::Captures| {
                if relative(&c[1]) {
                    format!("](../{})", &c[1])
                } else {
                    c[0].to_owned()
                }
            })
            .into_owned();
        out.push((
            part_path(rel, n),
            format!("# {title} - part {n} of {m}\n\nPart {n} of [{stem}](../{stem}), which lists every part ({tag}){note}.\n\n{body}"),
        ));
    }
    out.insert(0, (rel.to_owned(), head));
    out
}

#[cfg(test)]
mod tests;
