// What each line of a `git diff`'s text is, for every reader of one.
//
// A HUNK'S OWN COUNTS SAY WHERE IT ENDS. The first character does not tell a header from a changed line: an added line whose text
// opens `++` stands in the diff as `+++`, and a removed one that opens `--` (a rule, a front matter's fence, a SQL comment) as `---`.
// A reader that goes by the opening skips such a line, numbers the ones after it short, or takes it for the next file's name.

#[cfg(test)]
mod tests;

// One line of a diff. A `File` holds what follows `diff --git `. An `Old` or a `New` holds its side's path without the `a/` or `b/`,
// None for `/dev/null`. A `Hunk` holds each side's first line and count. An `Added` or a `Removed` line has its number on its own side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Row<'a> {
    File(&'a str),
    Old(Option<&'a str>),
    New(Option<&'a str>),
    Hunk {
        old: (usize, usize),
        new: (usize, usize),
    },
    Added(usize, &'a str),
    Removed(usize, &'a str),
    Kept(&'a str),
    Other(&'a str),
}

// Reads a diff a line at a time, for a caller that streams one or splits its lines itself. A caller with the whole text takes [`rows`].
// Each side holds its next line's number and how many lines the open hunk still has of it.
#[derive(Debug, Default)]
pub struct Reader {
    old: (usize, usize),
    new: (usize, usize),
}

impl Reader {
    pub fn read<'a>(&mut self, line: &'a str) -> Row<'a> {
        if let Some(text) = line.strip_prefix('+').filter(|_| self.new.1 > 0) {
            return Row::Added(next(&mut self.new), text);
        }
        if let Some(text) = line.strip_prefix('-').filter(|_| self.old.1 > 0) {
            return Row::Removed(next(&mut self.old), text);
        }
        let both = self.old.1 > 0 && self.new.1 > 0;
        if let Some(text) = line.strip_prefix(' ').filter(|_| both) {
            next(&mut self.old);
            next(&mut self.new);
            return Row::Kept(text);
        }
        if let Some((old, new)) = hunk(line) {
            (self.old, self.new) = (old, new);
            return Row::Hunk { old, new };
        }
        if let Some(rest) = line.strip_prefix("diff --git ") {
            return Row::File(rest);
        }
        if let Some(rest) = line.strip_prefix("--- ") {
            return Row::Old(path(rest, "a/"));
        }
        if let Some(rest) = line.strip_prefix("+++ ") {
            return Row::New(path(rest, "b/"));
        }
        Row::Other(line)
    }
}

// Every line of `diff`, in order.
pub fn rows(diff: &str) -> impl Iterator<Item = Row<'_>> {
    let mut reader = Reader::default();
    diff.lines().map(move |line| reader.read(line))
}

// The number of the line a side stands at, the side moved past it.
fn next(side: &mut (usize, usize)) -> usize {
    let at = side.0;
    *side = (at + 1, side.1 - 1);
    at
}

type Side = (usize, usize);

// The two sides of `@@ -a[,b] +c[,d] @@`, a count left out being 1.
fn hunk(line: &str) -> Option<(Side, Side)> {
    let mut words = line.strip_prefix("@@ ")?.split(' ');
    let mut side = |sign: char| {
        let word = words.next()?.strip_prefix(sign)?;
        let (at, count) = word.split_once(',').unwrap_or((word, "1"));
        Some((at.parse().ok()?, count.parse().ok()?))
    };
    Some((side('-')?, side('+')?))
}

// A header's path: git ends one that holds a space with a tab.
fn path<'a>(rest: &'a str, side: &str) -> Option<&'a str> {
    let rest = rest.strip_suffix('\t').unwrap_or(rest);
    (rest != "/dev/null").then(|| rest.strip_prefix(side).unwrap_or(rest))
}
