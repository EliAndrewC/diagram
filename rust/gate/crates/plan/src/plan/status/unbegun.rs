// A plan with no review recorded: held, but for a tick or a push whose every task owes none.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::super::sections::task_sections;
use super::{only_opened, Held, Scope, HOW};

pub(super) struct Unbegun {
    reason: &'static str,
    // the tasks whose own section owes no review ([`super::super::checklist::unreviewed`])
    exempt: BTreeSet<String>,
}

impl Unbegun {
    // Of a plan and its archive `done`, `review` its record; None where the record holds a review.
    pub(super) fn of(review: Option<&Value>, plan: &str, done: &str) -> Option<Self> {
        let reason = match review {
            None => "no plan review recorded",
            Some(r) if only_opened(r) => "the plan review's record holds no review yet",
            Some(_) => return None,
        };
        // a tick may archive the section it lands; where both hold one, the plan's is the task's
        let mut sections: BTreeMap<String, String> = task_sections(done);
        sections.extend(task_sections(plan));
        sections.retain(|_, section| super::super::checklist::unreviewed(section));
        Some(Self {
            reason,
            exempt: sections.into_keys().collect(),
        })
    }

    pub(super) fn held(&self) -> Held {
        let why = format!("{} - {HOW}", self.reason);
        ("plan-review-missing", why, Vec::new())
    }

    // Does each task `scope` decides owe no review? One withdrawn decides nothing; a scope that decides none, or every one, is held.
    pub(super) fn asks_none(&self, scope: &Scope) -> bool {
        scope.deciding.as_ref().is_some_and(|tasks| {
            let mut decided = tasks.difference(&scope.withdrawn).peekable();
            decided.peek().is_some() && decided.all(|t| self.exempt.contains(t))
        })
    }
}

#[cfg(test)]
mod tests;
