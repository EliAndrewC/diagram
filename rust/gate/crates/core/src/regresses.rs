//! THE REGRESSION TAG (471 T18; the GM 2026-12-02 asked for a regression rate, saying "like all metrics it can be misleading and
//! gamed in unhealthy ways if we're not careful"): `make task-add REGRESSES=<commit or task>` writes `[regresses: <ref>]` on the
//! filed line, after its leading tags, and `make task-time` and `make feature-report` count a regression by it (the measure crate's
//! `regressions`).
//!
//! WHY A TAG. No text rule tells a regression apart in a title: the hand count of 2026-12-01 19:00Z to 12-02 05:00Z (8 of 94 filings)
//! was a judgment, and a match on titles would count a line like "468 T63 filed from ... after its hand-in". A tag can be gamed by
//! leaving it off, so the readers also count, apart, the untagged `[bugfix]` lines that name a commit ([`shas`]).
//!
//! THE FORM: a commit's sha (7 to 40 hex digits, written lowercase), or a task - `T<n>` (the filing's own feature) or
//! `<feature number> T<n>` (also given `<n>:T<n>`), written `<n> T<n>`. Here and not in the shared crate beside the class tags: that
//! crate is a guard file, and this is no guard.

/// The tag's opening; it closes at the next `]`.
pub const OPEN: &str = "[regresses: ";

/// The form a refusal names.
pub const FORM: &str =
    "REGRESSES=<commit sha> or REGRESSES=\"<feature> T<n>\" (or T<n>, the filing's own feature)";

/// What a tag names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// A commit, its sha (or prefix) lowercase.
    Commit(String),
    /// A task: its feature's number, `None` for the filing's own, and its id `T<n>`.
    Task(Option<String>, String),
}

impl Target {
    /// The tag's written form.
    #[must_use]
    pub fn written(&self) -> String {
        match self {
            Self::Commit(sha) => sha.clone(),
            Self::Task(None, id) => id.clone(),
            Self::Task(Some(f), id) => format!("{f} {id}"),
        }
    }
}

/// Is `w` a sha's form: 7 to 40 hex digits?
fn hex(w: &str) -> bool {
    (7..=40).contains(&w.len()) && w.chars().all(|c| c.is_ascii_hexdigit())
}

/// `T<n>` from `w` (either case), else `None`.
fn task_id(w: &str) -> Option<String> {
    let n = w.strip_prefix(['T', 't'])?;
    (!n.is_empty() && n.chars().all(|c| c.is_ascii_digit())).then(|| format!("T{n}"))
}

/// `given` read as a target.
///
/// # Errors
///
/// A form that names no commit and no task, with [`FORM`].
pub fn parse(given: &str) -> Result<Target, String> {
    let given = given.trim();
    let words: Vec<&str> = given.split([' ', ':']).filter(|w| !w.is_empty()).collect();
    let number = |f: &str| f.chars().all(|c| c.is_ascii_digit());
    match words.as_slice() {
        [one] => match task_id(one) {
            Some(id) => Ok(Target::Task(None, id)),
            None if hex(one) => Ok(Target::Commit(one.to_ascii_lowercase())),
            None => Err(refused(given)),
        },
        [f, id] if number(f) => task_id(id)
            .map(|id| Target::Task(Some((*f).to_owned()), id))
            .ok_or_else(|| refused(given)),
        _ => Err(refused(given)),
    }
}

/// [`parse`]'s refusal of `given`.
fn refused(given: &str) -> String {
    format!("`{given}` names no commit and no task: give {FORM}")
}

/// The tag a line carries, read: `None` where it has none, `Some(Err)` where its inside is no [`parse`] form.
#[must_use]
pub fn of(line: &str) -> Option<Result<Target, String>> {
    let (_, rest) = line.split_once(OPEN)?;
    Some(match rest.split_once(']') {
        Some((inside, _)) => parse(inside),
        None => Err(format!("the tag {OPEN}...] has no closing `]`")),
    })
}

/// `title` with the tag of `target` written after its leading bracketed tags.
#[must_use]
pub fn tagged(title: &str, target: &Target) -> String {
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
    let tag = format!("{OPEN}{}]", target.written());
    [head, tag.as_str(), rest]
        .into_iter()
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The words of `line` in a sha's form, lowercase - 7 to 40 hex digits holding a digit and a letter, so a word like `defaced` or a
/// number like `1000000` is none (GUESS: a 10-digit sha lacks a letter about 1 time in 110, `(10/16)^10`, and is missed then).
#[must_use]
pub fn shas(line: &str) -> Vec<String> {
    line.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| {
            hex(w)
                && w.chars().any(|c| c.is_ascii_digit())
                && w.chars().any(|c| c.is_ascii_alphabetic())
        })
        .map(str::to_ascii_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{of, parse, shas, tagged, Target};

    fn task(f: Option<&str>, id: &str) -> Target {
        Target::Task(f.map(str::to_owned), id.to_owned())
    }

    #[test]
    fn the_forms_parse_and_others_are_refused() {
        assert_eq!(parse("T63"), Ok(task(None, "T63")));
        assert_eq!(parse(" 468 t63 "), Ok(task(Some("468"), "T63")));
        assert_eq!(parse("468:T63"), Ok(task(Some("468"), "T63")));
        assert_eq!(parse("C44D9A1"), Ok(Target::Commit("c44d9a1".to_owned())));
        for bad in ["", "c44d9a", "landing", "x T3", "468 T", "468 T6 T7"] {
            let why = parse(bad).unwrap_err();
            assert!(why.contains("names no commit and no task"), "{bad}");
        }
    }

    #[test]
    fn a_line_is_read_and_written() {
        assert_eq!(of("[bugfix] a slip"), None);
        assert_eq!(
            of("[bugfix] [regresses: 471 T15] x"),
            Some(Ok(task(Some("471"), "T15")))
        );
        assert!(of("[regresses: soon] x").unwrap().is_err());
        assert!(of("[regresses: T1 x")
            .unwrap()
            .unwrap_err()
            .contains("no closing"));
        let t = Target::Commit("abc1234".to_owned());
        assert_eq!(
            tagged("[blocking] [bugfix] a slip", &t),
            "[blocking] [bugfix] [regresses: abc1234] a slip"
        );
        assert_eq!(tagged("a slip", &t), "[regresses: abc1234] a slip");
        assert_eq!(tagged("[bugfix]", &t), "[bugfix] [regresses: abc1234]");
        assert_eq!(tagged("[x]y z", &t), "[regresses: abc1234] [x]y z");
    }

    #[test]
    fn each_target_is_written_in_its_form() {
        assert_eq!(Target::Commit("abc1234".to_owned()).written(), "abc1234");
        assert_eq!(task(None, "T15").written(), "T15");
        assert_eq!(task(Some("471"), "T15").written(), "471 T15");
        assert_eq!(
            tagged("x", &task(Some("471"), "T15")),
            "[regresses: 471 T15] x"
        );
    }

    #[test]
    fn a_sha_is_a_hex_word_with_a_digit_and_a_letter() {
        assert_eq!(
            shas("since c44d9a14dc (and 0B31311A8C), not defaced, not 1000000, not abc12"),
            ["c44d9a14dc", "0b31311a8c"]
        );
    }
}
