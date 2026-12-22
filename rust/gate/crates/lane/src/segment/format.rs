// THE LINE'S FORMAT (499 T44; the GM 2026-12-20: "make it so that kind of formatting can be tweaked by config without any rust
// changes needed, i.e. the data is interpolated into a formatting string with some checks for length for the conditional stuff"):
// the segment's words and order are a format string in `docs/settings/status-line.txt` ([`FILE`]), read from the switch home every
// tree of the clone reads (`l7r_lane::tiers::clone_of`, as `switches.json` is), the code filling its named fields alone - counts,
// times, repairs and the states the runners write, never a phrase's own words.
//
// - `{name}` is a field ([`NAMES`]), its value the code's, or nothing where the code has none; `{?name}` tests a field and prints
//   nothing - a flag field (`validation_held`, [`YES`]) is read so;
// - `[...]` is a conditional part: shown only where every field written or tested directly in it has a value of one character or
//   more (its own `[...]` parts decide for themselves), so `[ + {doc}doc]` says nothing with no light builder; a part with no field
//   of its own is refused, as it could never be hidden;
// - `[a|b|c]` are alternatives: the first whose own fields all have values is shown, the last shown where none is - so the last
//   alone may have no field (`[promotion: {promotion_queued} queued|promotion queue empty]`); a `|` outside any part is text;
// - every other character is the line's own, `#` lines and blank lines in the file are comments.
//
// A count a phrase would never say as `0` (the queued, the light builders, the marked builders) has no value at 0; the builders and
// the slots always have one. A FORMAT THAT DOES NOT READ (an unclosed `{` or `[`, a stray `}` or `]`, a part with no
// field, two format lines) falls back to [`DEFAULT`] and says so after the line ([`read`]); no file at all is the default unsaid, as
// a test's clone has none. A field this build does not name is no format fault there but a field with no value (501 T02: the file
// is read at `staging`, the build may be older), the tracked file held to [`NAMES`] by its test.

use std::collections::BTreeMap;
use std::path::Path;

// The file, under the switch home, that holds the format.
pub(super) const FILE: &str = "docs/settings/status-line.txt";

// The built-in format: the line as the GM's words have it (470 T127 to 499 T44), `docs/settings/status-line.txt` as first written.
pub(super) const DEFAULT: &str = "{builders}[ + {doc}doc][ + {fix}fix] / {max} builders[ (empty: {empty})][, {queued} queued] · \
     [{promoting} promoting[ since {promoting_since}] ({promoting_state}[ run #{promoting_run}][ - {promoting_causes}]\
     [{?promotion_rebuilding}; rebuilding tools[ since {promotion_rebuilding_since}]])[, {promotion_queued} queued]\
     |[promotion: {promotion_queued} queued|promotion queue empty]\
     [ (stuck - {promotion_stuck}[: [{promotion_stuck_repair} ]{promotion_stuck_state}])]\
     [{?promotion_rebuilding} (rebuilding tools[ since {promotion_rebuilding_since}])]]\
     [{?main_waits} · main change waiting on [{main_waits_repair} ({main_waits_state})|its conflict's repair]] · \
     [{validating} validating[ since {validating_since}] \
     ([{validating_state}[ run #{validating_run}][ + {validating_also}]|{validating_also}]\
     [; stuck - {validation_stuck}[: [{validation_stuck_repair} ]{validation_stuck_state}]]\
     [{?validation_rebuilding}; rebuilding tools[ since {validation_rebuilding_since}]])[, {validation_queued} queued]\
     |{?validation_off}validation off[, {validation_queued} queued]\
     |[{?validation_held}validation held[, {validation_queued} queued]|validation: {validation_queued} queued|validation queue empty]\
     [ (stuck - {validation_stuck}[: [{validation_stuck_repair} ]{validation_stuck_state}])]\
     [{?validation_rebuilding} (rebuilding tools[ since {validation_rebuilding_since}])]]";

// The value of a flag field, which a format tests (`{?name}`) and never prints.
pub(super) const YES: &str = "yes";

// The fields a format may name, each filled by `segment.rs` - counts, times, repairs and their states, the states the runners
// write, and flags ([`YES`]):
// - `builders` the builders active the count bounds, `doc` the light builders, `fix` the builders outside the count (499 T81: the sum of `lr`, `fu`, `cr`, the lane repairs',
//   fix-ups' and correctness-tier repairs' builders, each still a field), `max` the builders the system allows, `empty` the held trees with no builder in them (501 T68), `queued` the run list's tasks queued for one;
// - `promoting` the open snapshot's hand-ins, `promoting_since` its H:MM, `promoting_state` its state (`checking`, `rechecking`,
//   `stuck`), `promoting_run` its run past the first, `promoting_causes` a stuck one's causes, a list joined by `; `, each its
//   cause and repair state (`develop red: r2 queued`) - these only while a snapshot is open - and `promotion_queued` the
//   hand-ins on `staging` alone after it, or all of them with none open (497 T89: `promoting` too counts hand-ins, `filings` where
//   the snapshot carries none);
// - `promotion_stuck`, `promotion_stuck_repair`, `promotion_stuck_state` what holds promotion with no snapshot open (494 T52): the
//   cause (`ejected change`), its repair and the repair's state (`running`), or `arbiter asked` with no repair;
// - `promotion_rebuilding` the flag of its runner rebuilding its tools (470 T134), `promotion_rebuilding_since` the rebuild's H:MM;
// - `main_waits` the flag of main's change waiting on a repair (494 T60), `main_waits_repair` and `main_waits_state` that repair
//   and its state where it is named;
// - `validating`, `validating_since`, `validating_state` the open batch's likewise - its gate's word (`gate`, `rechecking`) or end
//   stage's (`pushing`) - `validating_run` that word's run past the first, `validating_also` the steps running beside it, a list
//   joined by ` + ` (`review + fix-up check`); `validation_queued` the hand-ins queued; `validation_off` the flag of the switch off (489 T08), `validation_held` of `make lane-hold`;
//   `validation_stuck`, `validation_stuck_repair`, `validation_stuck_state` the main conflict validation stands for (497 T31);
//   `validation_rebuilding`, `validation_rebuilding_since` its runner's rebuild, or a hold of the lane's tree (470 T156).
pub(super) const NAMES: [&str; 36] = [
    "builders",
    "doc",
    "fix",
    "lr",
    "fu",
    "cr",
    "max",
    "empty",
    "queued",
    "promoting",
    "promoting_since",
    "promoting_state",
    "promoting_run",
    "promoting_causes",
    "promotion_queued",
    "promotion_stuck",
    "promotion_stuck_repair",
    "promotion_stuck_state",
    "promotion_rebuilding",
    "promotion_rebuilding_since",
    "main_waits",
    "main_waits_repair",
    "main_waits_state",
    "validating",
    "validating_since",
    "validating_state",
    "validating_run",
    "validating_also",
    "validation_queued",
    "validation_off",
    "validation_held",
    "validation_stuck",
    "validation_stuck_repair",
    "validation_stuck_state",
    "validation_rebuilding",
    "validation_rebuilding_since",
];

// The fields' values, a field with none absent.
#[derive(Debug, Default)]
pub(super) struct Fields(BTreeMap<&'static str, String>);

impl Fields {
    // `name` set to `value`.
    pub(super) fn set(&mut self, name: &'static str, value: &impl ToString) {
        self.0.insert(name, value.to_string());
    }

    // `name` set to count `n`, none at 0.
    pub(super) fn count(&mut self, name: &'static str, n: usize) {
        if n > 0 {
            self.set(name, &n);
        }
    }

    // `name` set to `value` where there is one.
    pub(super) fn maybe(&mut self, name: &'static str, value: Option<String>) {
        if let Some(v) = value {
            self.0.insert(name, v);
        }
    }

    fn get(&self, name: &str) -> &str {
        self.0.get(name).map_or("", String::as_str)
    }
}

// A format read: its text, a field, a field tested (`{?name}`), or a conditional part's alternatives, in order.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Node {
    Text(String),
    Field(String),
    Test(String),
    Part(Vec<Vec<Node>>),
}

// `format` read into its nodes, or why it does not read: every field one of [`NAMES`].
pub(super) fn parse(format: &str) -> Result<Vec<Node>, String> {
    parse_as(format, false)
}

// `format` read into its nodes, or why it does not read; a field this build does not name read, where `unknown_ok`, as one with no
// value ([`read`]).
fn parse_as(format: &str, unknown_ok: bool) -> Result<Vec<Node>, String> {
    // the open parts' alternatives, innermost last, under the line's own (one alternative, where `|` is text)
    let mut stack: Vec<Vec<Vec<Node>>> = vec![vec![Vec::new()]];
    let mut chars = format.chars();
    while let Some(c) = chars.next() {
        match c {
            '{' => {
                let mut name = String::new();
                let mut closed = false;
                for c in chars.by_ref() {
                    if c == '}' {
                        closed = true;
                        break;
                    }
                    name.push(c);
                }
                push(&mut stack, field(&name, closed, unknown_ok)?);
            }
            '}' => return Err("a `}` with no `{` before it".to_owned()),
            '[' => stack.push(vec![Vec::new()]),
            ']' => close(&mut stack)?,
            '|' if stack.len() > 1 => {
                own_field(&stack)?;
                if let Some(top) = stack.last_mut() {
                    top.push(Vec::new());
                }
            }
            c => text(&mut stack, c),
        }
    }
    match stack.pop() {
        Some(mut line) if stack.is_empty() => Ok(line.pop().unwrap_or_default()),
        _ => Err("a `[` with no `]` after it".to_owned()),
    }
}

// The field `name` reads, or why not: one of [`NAMES`] (any name where `unknown_ok`), `closed` by its `}`; tested where it opens
// with `?`.
fn field(name: &str, closed: bool, unknown_ok: bool) -> Result<Node, String> {
    if name.contains('{') || !closed {
        return Err(format!("`{{{name}` is never closed by a `}}`"));
    }
    let tested = name.strip_prefix('?');
    let bare = tested.unwrap_or(name);
    if unknown_ok || NAMES.contains(&bare) {
        let bare = bare.to_owned();
        Ok(if tested.is_some() {
            Node::Test(bare)
        } else {
            Node::Field(bare)
        })
    } else {
        Err(format!(
            "no field `{{{name}}}` (the fields: {})",
            NAMES.join(", ")
        ))
    }
}

// The open alternative of the innermost part.
fn open(stack: &mut [Vec<Vec<Node>>]) -> Option<&mut Vec<Node>> {
    stack.last_mut().and_then(|alts| alts.last_mut())
}

fn push(stack: &mut [Vec<Vec<Node>>], node: Node) {
    if let Some(alt) = open(stack) {
        alt.push(node);
    }
}

// `c` added to the open alternative's text.
fn text(stack: &mut [Vec<Vec<Node>>], c: char) {
    match open(stack).and_then(|alt| alt.last_mut()) {
        Some(Node::Text(t)) => t.push(c),
        _ => push(stack, Node::Text(c.to_string())),
    }
}

// Why the open alternative cannot be ended by a `|`: it has no field of its own, so the ones after it could never be reached.
fn own_field(stack: &[Vec<Vec<Node>>]) -> Result<(), String> {
    let alt = stack.last().and_then(|alts| alts.last());
    if alt.is_some_and(|a| {
        a.iter()
            .any(|n| matches!(n, Node::Field(_) | Node::Test(_)))
    }) {
        Ok(())
    } else {
        Err("a `[...]` part or a `|` alternative before another with no field of its own, which could never be hidden".to_owned())
    }
}

// The innermost open part closed into the one around it, or why not: none open, or one that could never be hidden - its only
// alternative, or one before the last, with no field of its own.
fn close(stack: &mut Vec<Vec<Vec<Node>>>) -> Result<(), String> {
    if stack.len() < 2 {
        return Err("a `]` with no `[` before it".to_owned());
    }
    if stack.last().is_some_and(|alts| alts.len() == 1) {
        own_field(stack)?;
    }
    let part = stack.pop().unwrap_or_default();
    push(stack, Node::Part(part));
    Ok(())
}

// Whether every field written directly in `nodes` has a value in `fields`.
fn filled(nodes: &[Node], fields: &Fields) -> bool {
    nodes.iter().all(|n| match n {
        Node::Field(name) | Node::Test(name) => !fields.get(name).is_empty(),
        _ => true,
    })
}

// `nodes` with `fields` filled in, each part shown as its first alternative whose own fields all have values, else its last where
// it has more than one, else nothing.
pub(super) fn render(nodes: &[Node], fields: &Fields) -> String {
    let mut out = String::new();
    for n in nodes {
        match n {
            Node::Text(t) => out.push_str(t),
            Node::Field(name) => out.push_str(fields.get(name)),
            Node::Test(_) => {}
            Node::Part(alts) => {
                let shown = alts
                    .iter()
                    .find(|a| filled(a, fields))
                    .or_else(|| alts.last().filter(|_| alts.len() > 1));
                if let Some(a) = shown {
                    out.push_str(&render(a, fields));
                }
            }
        }
    }
    out
}

// The format's lines in `text`, the file's: the one line not blank and no `#` comment, or why it does not read.
fn format_line(text: &str) -> Result<&str, String> {
    let mut lines = text
        .lines()
        .map(str::trim_end)
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'));
    match (lines.next(), lines.next()) {
        (Some(l), None) => Ok(l),
        (None, _) => Err("no format line".to_owned()),
        (Some(_), Some(_)) => Err("two format lines".to_owned()),
    }
}

// The format under the switch home `home`: its nodes, and the note that says the built-in one stands in for a file that does not
// read; the built-in format unsaid where there is no file. A field this build does not name reads as one with no value (501 T02):
// the file is the switch home's, at `staging`, and the build may be older, so a field added with its code is hidden until the build
// has it, never the whole line set aside; a misspelt one is `the_tracked_format_reads`' red.
pub(super) fn read(home: &Path) -> (Vec<Node>, Option<String>) {
    let built_in = || parse(DEFAULT).unwrap_or_default();
    let Ok(text) = std::fs::read_to_string(home.join(FILE)) else {
        return (built_in(), None);
    };
    match format_line(&text).and_then(|l| parse_as(l, true)) {
        Ok(nodes) => (nodes, None),
        Err(why) => (
            built_in(),
            Some(format!(
                "{FILE} does not read ({why}): the built-in format used"
            )),
        ),
    }
}

#[cfg(test)]
mod tests;
