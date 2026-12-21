// THE KIND OF CHANGE A TASK MAKES (477 T343; the GM 2026-12-10, `specs/477-lane-builder-followups/request.md`: "we should judge the
// ratio of tasks closed to tasks opened not as a single number only, though the overall number does matter, but by category"):
// `make task-add KIND=<kind>/<domain>` writes `[kind: <kind>/<domain>]` on the filed line, after its leading tags, and `make
// pre-review-figures` counts the follow-ups each landed change shook out under the kind of its own tasks, beside the overall figure.
//
// THE KINDS are few on purpose, each with the follow-ups a landed change of it is expected to shake out ([`KINDS`]): a change to a
// rule many parts rely on is expected to leave work behind, a local fix next to none. THE DOMAINS split the tooling (the lane,
// builders, guards, reviews) from the map engine (the settlements, buildings, research and their pages), whose rates are read apart.
//
// A FOLLOW-UP ROLLS UP TO ITS PARENT: a box a change's own diff adds (filed by its builder) and a tier-review finding on it carried as
// a task are counted under the kind of the change that shook them out, never their own; the follow-up's own tag counts its own
// follow-ups when it lands in turn.
//
// EACH KIND'S FOLLOW LIMITS (477 T348; the GM 2026-12-10, split from 477 T344): under `make pool-run FOLLOW=1` a listed task's kind
// sets how many levels of its follow-ups join the run and how many may join counted under it ([`follow`]); a task with no kind, or
// a tag that does not read, takes the system-wide default it is handed (`make tiers`' `run-follow-depth`, `run-follow-cap`).
//
// ONE READER (477 T344's run list, the gate's `make task-add` and `make pre-review-figures` read it): [`of`], a task line's tag. Here,
// in the shared crate, so the pool's policy reads the kinds the gate writes (477 T348: the gate's core builds on this crate, never
// the other way); `l7r_gate_core::change_kind` re-exports it beside its readers of the tasks files.
// GUARD_EDIT_OK: feature 477 T348 - adding an operation, the kind tag's reader moved down from the gate's core for the run list's follow limits

// The tag's opening; it closes at the next `]`.
pub const OPEN: &str = "[kind: ";

// One kind of change: its written word, what it is, the words a filer may give for it, the follow-ups a landed change of it is
// expected to shake out, with how that rate moves, and its follow limits under a run list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kind {
    pub word: &'static str,
    pub what: &'static str,
    pub also: &'static [&'static str],
    // Follow-up tasks filed a landed change (builder-filed boxes and carried findings), expected.
    // PROCESS: BUILDER_PRE_REVIEW.follow_ups_by_kind
    pub expected: f64,
    pub trend: &'static str,
    // Levels of follow-ups a listed task of this kind takes into a `FOLLOW=1` run, counting down a level each (477 T348).
    // PROCESS: BUILDER_SCHEDULING_POLICY.follow_by_kind
    pub follow_depth: u64,
    // Follow-ups that may join a run counted under this kind (the kind of the task that shook them out); past it the next is held as
    // any filing and the run goes on, never stopped (490 T66).
    // PROCESS: BUILDER_SCHEDULING_POLICY.follow_by_kind
    pub follow_cap: u64,
}

// The kinds, in the order the figures print them. Each expected rate is a GUESS from 477 T343's task line on the GM's words of 2026-12-10
// (structural high but falling fast, local fix near zero) and 477 T289's baseline of 0.62 follow-ups a landed change over every kind together;
// the trial's check-ins (477 T304, T305) read each kind's measured rate against it and retune it. Each follow depth and cap is a GUESS
// read off that rate (477 T348): a kind expected to shake out more follows deeper and further, a local fix or docs one level and
// two tasks, a speed-up one level (its trend is the next cost found, which a run would chase without end); retuned on the same
// check-ins' measured rates.
// PROCESS: BUILDER_PRE_REVIEW.follow_ups_by_kind
// PROCESS: BUILDER_SCHEDULING_POLICY.follow_by_kind
pub const KINDS: [Kind; 5] = [
    Kind {
        word: "structural",
        what: "changes a rule many parts rely on",
        also: &["structure"],
        expected: 1.5,
        trend: "high, falling fast as the parts settle",
        follow_depth: 3,
        follow_cap: 12,
    },
    Kind {
        word: "mechanism",
        what: "a new mechanism: a tool, a check, a record",
        also: &["new", "new-mechanism"],
        expected: 0.8,
        trend: "falling as it is first used",
        follow_depth: 2,
        follow_cap: 8,
    },
    Kind {
        word: "local",
        what: "a local fix",
        also: &["fix", "local-fix", "bugfix"],
        expected: 0.1,
        trend: "near zero",
        follow_depth: 1,
        follow_cap: 2,
    },
    Kind {
        word: "speed",
        what: "the same outcome, faster or cheaper",
        also: &["perf", "performance"],
        expected: 0.4,
        trend: "the next cost found",
        follow_depth: 1,
        follow_cap: 4,
    },
    Kind {
        word: "docs",
        what: "a measurement, a record or docs",
        also: &["measurement", "doc", "record"],
        expected: 0.1,
        trend: "near zero",
        follow_depth: 1,
        follow_cap: 2,
    },
];

// The domains, as written, and the words a filer may give for each.
pub const DOMAINS: [(&str, &[&str]); 2] = [
    ("tooling", &["tools", "process"]),
    ("map", &["engine", "map-engine"]),
];

// The form a refusal names.
pub const FORM: &str = "KIND=<kind>/<domain>, the kind one of structural (changes a rule many parts rely on), mechanism (a new tool, check or record), local (a local fix), speed (the same outcome, faster) or docs (a measurement, a record or docs), the domain tooling or map (the map engine) - e.g. KIND=local/tooling";

// A line's kind and domain, as written.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tag {
    pub kind: &'static Kind,
    pub domain: &'static str,
}

impl Tag {
    // The tag's written form, `<kind>/<domain>`.
    #[must_use]
    pub fn written(&self) -> String {
        format!("{}/{}", self.kind.word, self.domain)
    }
}

// `given` read as a kind and a domain (`local/tooling`, `local fix / map engine`, either case).
//
// # Errors
//
// A form naming no kind or no domain of the lists, with [`FORM`].
pub fn parse(given: &str) -> Result<Tag, String> {
    let refused = || format!("`{}` names no kind and domain: give {FORM}", given.trim());
    let (k, d) = given.split_once('/').ok_or_else(refused)?;
    let norm = |w: &str| {
        w.trim()
            .to_ascii_lowercase()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join("-")
    };
    let (k, d) = (norm(k), norm(d));
    let kind = KINDS
        .iter()
        .find(|x| x.word == k || x.also.contains(&k.as_str()))
        .ok_or_else(refused)?;
    let domain = DOMAINS
        .iter()
        .find(|(w, also)| *w == d || also.contains(&d.as_str()))
        .map(|(w, _)| *w)
        .ok_or_else(refused)?;
    Ok(Tag { kind, domain })
}

// The tag a line carries, read: `None` where it has none, `Some(Err)` where its inside is no [`parse`] form.
#[must_use]
pub fn of(line: &str) -> Option<Result<Tag, String>> {
    let (_, rest) = line.split_once(OPEN)?;
    Some(match rest.split_once(']') {
        Some((inside, _)) => parse(inside),
        None => Err(format!("the tag {OPEN}...] has no closing `]`")),
    })
}

// The follow depth and count cap of the task whose line is `line` (477 T348): its kind's ([`Kind::follow_depth`],
// [`Kind::follow_cap`]), else `default` - the system-wide pair - for a task with no line, no tag or a tag that does not read.
#[must_use]
pub fn follow(line: Option<&str>, default: (u64, u64)) -> (u64, u64) {
    line.and_then(of)
        .and_then(Result::ok)
        .map_or(default, |t| (t.kind.follow_depth, t.kind.follow_cap))
}

// `title` with `tag` written after its leading bracketed tags, as the regression tag is.
#[must_use]
pub fn tagged(title: &str, tag: &Tag) -> String {
    placed(title, &format!("{OPEN}{}]", tag.written()))
}

// GUARD_EDIT_OK: feature 485 T02 - the placing shared with the procedure tag (`l7r_records::procedure::tagged`)
// `title` with the written tag `tag` placed after its leading bracketed tags: the kind tag's place, and the procedure tag's (485 T02).
#[must_use]
pub fn placed(title: &str, tag: &str) -> String {
    let mut rest = title;
    while let Some(after) = rest
        .strip_prefix('[')
        .and_then(|r| r.split_once(']'))
        .map(|(_, a)| a)
    {
        if !(after.is_empty() || after.starts_with(' ')) {
            break;
        }
        rest = after.trim_start_matches(' ');
    }
    let head = title[..title.len() - rest.len()].trim_end();
    [head, tag, rest]
        .into_iter()
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests;
