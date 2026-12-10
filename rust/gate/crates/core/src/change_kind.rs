//! THE KIND OF CHANGE A TASK MAKES (477 T343; the GM 2026-12-10, `specs/477-lane-builder-followups/request.md`: "we should judge the
//! ratio of tasks closed to tasks opened not as a single number only, though the overall number does matter, but by category"):
//! `make task-add KIND=<kind>/<domain>` writes `[kind: <kind>/<domain>]` on the filed line, after its leading tags, and `make
//! pre-review-figures` counts the follow-ups each landed change shook out under the kind of its own tasks, beside the overall figure.
//!
//! THE KINDS are few on purpose, each with the follow-ups a landed change of it is expected to shake out ([`KINDS`]): a change to a
//! rule many parts rely on is expected to leave work behind, a local fix next to none. THE DOMAINS split the tooling (the lane,
//! builders, guards, reviews) from the map engine (the settlements, buildings, research and their pages), whose rates are read apart.
//!
//! A FOLLOW-UP ROLLS UP TO ITS PARENT: a box a change's own diff adds (filed by its builder) and a tier-review finding on it carried as
//! a task are counted under the kind of the change that shook them out, never their own; the follow-up's own tag counts its own
//! follow-ups when it lands in turn. A CARRIED finding is filed tagged ([`carried`]), so it counts under its own kind once it lands.
//!
//! ONE READER (477 T344's follow-up limits by kind read it): [`of`], a task line's tag.
//!
//! Here, beside the regression tag, and not in the shared crate beside the class tags: that crate is a guard file, and this is no guard.

use std::collections::BTreeMap;
use std::path::Path;

use l7r_shared::speckit::tasks::id_key;

/// The tag's opening; it closes at the next `]`.
pub const OPEN: &str = "[kind: ";

/// One kind of change: its written word, what it is, the words a filer may give for it, and the follow-ups a landed change of it is
/// expected to shake out, with how that rate moves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kind {
    pub word: &'static str,
    pub what: &'static str,
    pub also: &'static [&'static str],
    /// Follow-up tasks filed a landed change (builder-filed boxes and carried findings), expected.
    /// PROCESS: `BUILDER_PRE_REVIEW`
    pub expected: f64,
    pub trend: &'static str,
}

/// The kinds, in the order the figures print them. Each expected rate is a GUESS from 477 T343's task line on the GM's words of 2026-12-10
/// (structural high but falling fast, local fix near zero) and 477 T289's baseline of 0.62 follow-ups a landed change over every kind together;
/// the trial's check-ins (477 T304, T305) read each kind's measured rate against it and retune it.
/// PROCESS: `BUILDER_PRE_REVIEW`
pub const KINDS: [Kind; 5] = [
    Kind {
        word: "structural",
        what: "changes a rule many parts rely on",
        also: &["structure"],
        expected: 1.5,
        trend: "high, falling fast as the parts settle",
    },
    Kind {
        word: "mechanism",
        what: "a new mechanism: a tool, a check, a record",
        also: &["new", "new-mechanism"],
        expected: 0.8,
        trend: "falling as it is first used",
    },
    Kind {
        word: "local",
        what: "a local fix",
        also: &["fix", "local-fix", "bugfix"],
        expected: 0.1,
        trend: "near zero",
    },
    Kind {
        word: "speed",
        what: "the same outcome, faster or cheaper",
        also: &["perf", "performance"],
        expected: 0.4,
        trend: "the next cost found",
    },
    Kind {
        word: "docs",
        what: "a measurement, a record or docs",
        also: &["measurement", "doc", "record"],
        expected: 0.1,
        trend: "near zero",
    },
];

/// The domains, as written, and the words a filer may give for each.
pub const DOMAINS: [(&str, &[&str]); 2] = [
    ("tooling", &["tools", "process"]),
    ("map", &["engine", "map-engine"]),
];

/// The form a refusal names.
pub const FORM: &str = "KIND=<kind>/<domain>, the kind one of structural (changes a rule many parts rely on), mechanism (a new tool, check or record), local (a local fix), speed (the same outcome, faster) or docs (a measurement, a record or docs), the domain tooling or map (the map engine) - e.g. KIND=local/tooling";

/// A line's kind and domain, as written.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tag {
    pub kind: &'static Kind,
    pub domain: &'static str,
}

impl Tag {
    /// The tag's written form, `<kind>/<domain>`.
    #[must_use]
    pub fn written(&self) -> String {
        format!("{}/{}", self.kind.word, self.domain)
    }
}

/// `given` read as a kind and a domain (`local/tooling`, `local fix / map engine`, either case).
///
/// # Errors
///
/// A form naming no kind or no domain of the lists, with [`FORM`].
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

/// The tag a line carries, read: `None` where it has none, `Some(Err)` where its inside is no [`parse`] form.
#[must_use]
pub fn of(line: &str) -> Option<Result<Tag, String>> {
    let (_, rest) = line.split_once(OPEN)?;
    Some(match rest.split_once(']') {
        Some((inside, _)) => parse(inside),
        None => Err(format!("the tag {OPEN}...] has no closing `]`")),
    })
}

/// `title` with `tag` written after its leading bracketed tags, as the regression tag is.
#[must_use]
pub fn tagged(title: &str, tag: &Tag) -> String {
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
    let tag = format!("{OPEN}{}]", tag.written());
    [head, tag.as_str(), rest]
        .into_iter()
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Every column-0 task line of feature `feature`'s tasks files under `root` - `specs/<feature>-*/tasks.md`, its rolled-over `tasks/`
/// parts, `tasks-done.md` and the archive's `tasks-done/` parts - by its id's key (`T07` read as `T7`), a task on two lines read by
/// the one carrying a tag; read by `make pre-review-figures` and by [`carried`].
#[must_use]
pub fn lines(root: &Path, feature: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let dirs = std::fs::read_dir(root.join("specs"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(&format!("{feature}-")))
        });
    for d in dirs {
        let mut files = vec![d.join("tasks.md"), d.join("tasks-done.md")];
        for sub in ["tasks", "archive/tasks-done"] {
            files.extend(
                std::fs::read_dir(d.join(sub))
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|e| e.path()),
            );
        }
        for text in files.iter().filter_map(|f| std::fs::read_to_string(f).ok()) {
            for line in text.lines() {
                let Some(rest) = line.strip_prefix("- [").and_then(|r| r.get(3..)) else {
                    continue;
                };
                if let Some(id) = rest.split(' ').next().filter(|w| w.starts_with('T')) {
                    // a task on two lines (an archive's parts overlapping) read by the one that carries a tag
                    let kept = out.entry(id_key(id)).or_insert_with(|| line.to_owned());
                    if of(kept).is_none() {
                        line.clone_into(kept);
                    }
                }
            }
        }
    }
    out
}

/// The tag a tier review's CARRIED finding is filed with (the lane's carry, `lane`'s `review/carry.rs`): a local fix - a finding on
/// a landed change is mended where it stands - in the domain of the first task `title` names (`<feature> T<n>`) whose line under
/// `root` carries a tag, else the tooling's (the lane's batches are the tooling's work in the main). Its plan review (477 T343) ruled
/// a carried finding filed untagged out: once landed it would count as no kind.
#[must_use]
pub fn carried(root: &Path, title: &str) -> Tag {
    let words: Vec<&str> = title.split_whitespace().collect();
    let domain = words
        .windows(2)
        .filter_map(|w| {
            let feature = w[0].trim_start_matches('(');
            let id = w[1].trim_end_matches([';', ',', ')', ':', '.']);
            let named = feature.len() == 3
                && feature.chars().all(|c| c.is_ascii_digit())
                && id
                    .strip_prefix('T')
                    .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
            named.then(|| {
                lines(root, feature)
                    .get(&id_key(id))
                    .and_then(|l| of(l)?.ok())
            })
        })
        .flatten()
        .next()
        .map_or("tooling", |t| t.domain);
    Tag {
        kind: &KINDS[2],
        domain,
    }
}

#[cfg(test)]
mod tests;
