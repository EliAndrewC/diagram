// The conditions the coordinator can wait on, as they are written: [`parse`] reads one, and `l7r_lane::wait_for` asks whether it holds.

use std::fmt;

// The forms a condition takes, as a refusal names them.
pub const FORMS: &str = "on-develop:<feature> T<n>[,T<n>...] (each task's line on develop), landed:<feature> T<n>[,T<n>...] (each task's hand-in on origin/main), ref:<ref> <commit> (the ref at or past the commit), batch:<lane batch> (the batch landed)";

// A condition the waiter reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cond {
    // Each task's line (its box, open or ticked) is on `develop`, in its feature's files, in either layout.
    OnDevelop { feature: String, tasks: Vec<String> },
    // Each task has a hand-in (a `done` line of the pool's log) that `origin/main` holds, or a `landed` line of the lane lists.
    Landed { feature: String, tasks: Vec<String> },
    // `name` is at or past `commit` (the commit is its ancestor, or it).
    Ref { name: String, commit: String },
    // The lane's batch landed (a `landed` line of the lane's log).
    Batch(String),
}

impl fmt::Display for Cond {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OnDevelop { feature, tasks } => {
                write!(f, "on-develop:{feature} {}", tasks.join(","))
            }
            Self::Landed { feature, tasks } => write!(f, "landed:{feature} {}", tasks.join(",")),
            Self::Ref { name, commit } => write!(f, "ref:{name} {commit}"),
            Self::Batch(id) => write!(f, "batch:{id}"),
        }
    }
}

// `text` read as a condition: None where it opens with none of the forms' words (a date, or a trigger in words, which
// `make owe`'s `WHEN=` also takes); `Some(Err)` naming the forms where it opens with one and does not follow it.
#[must_use]
pub fn parse(text: &str) -> Option<Result<Cond, String>> {
    let text = text.trim();
    let (kind, rest) = text.split_once(':')?;
    let words: Vec<&str> = rest
        .split(|c: char| c.is_whitespace() || c == ',' || c == '/')
        .filter(|w| !w.is_empty())
        .collect();
    let bad = || Err(format!("`{text}` is no condition: {FORMS}"));
    let tasks = |words: &[&str]| -> Option<(String, Vec<String>)> {
        let (feature, ids) = words.split_first()?;
        let digits = |w: &str| !w.is_empty() && w.bytes().all(|b| b.is_ascii_digit());
        let ok = l7r_base::names::is_key(feature)
            && !ids.is_empty()
            && ids
                .iter()
                .all(|t| t.strip_prefix(['T', 'S']).is_some_and(digits));
        ok.then(|| {
            (
                (*feature).to_owned(),
                ids.iter().map(|t| (*t).to_owned()).collect(),
            )
        })
    };
    Some(match kind.trim() {
        "on-develop" => tasks(&words).map_or_else(bad, |(feature, tasks)| {
            Ok(Cond::OnDevelop { feature, tasks })
        }),
        "landed" => {
            tasks(&words).map_or_else(bad, |(feature, tasks)| Ok(Cond::Landed { feature, tasks }))
        }
        // a ref holds slashes (`refs/heads/develop`, `origin/main`), so its words split at whitespace alone
        "ref" => match rest.split_whitespace().collect::<Vec<_>>()[..] {
            [name, commit]
                if commit.bytes().all(|b| b.is_ascii_hexdigit()) && commit.len() >= 7 =>
            {
                Ok(Cond::Ref {
                    name: name.to_owned(),
                    commit: commit.to_owned(),
                })
            }
            _ => bad(),
        },
        "batch" => match words[..] {
            [id] => Ok(Cond::Batch(id.to_owned())),
            _ => bad(),
        },
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
