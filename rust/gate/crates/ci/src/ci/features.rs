// The gated route needs a named, complete feature. Which open box holds a landing is asked of `l7r_records::features::holding`, and a
// spec's fidelity verdict of the arbiter's `spec_verdict`, so that each has the answer the guards and the review gate have. The standalone
// tasks are no feature and have no spec, so each one the push ticks answers for its own plan section, by the plan gate's judgment.

use std::path::Path;

use l7r_base::py_text::is_task;

// What was reviewed before the work began: a feature's spec, or the plan sections of the standalone tasks the push ticks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Reviewed {
    #[default]
    SpecOwed,
    Spec,
    // why a ticked task's section is not reviewed
    SectionsOwed(String),
    Sections,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FeatureStatus {
    pub name: Option<String>,
    pub exists: bool,
    pub reviewed: Reviewed,
    pub open_tasks: Vec<String>,
}

impl FeatureStatus {
    // PROCESS: PAID_CI_RUN_CONDITIONS.feature_complete
    #[must_use]
    pub fn complete(&self) -> bool {
        self.exists
            && matches!(self.reviewed, Reviewed::Spec | Reviewed::Sections)
            && self.open_tasks.is_empty()
    }

    #[must_use]
    pub fn why(&self) -> String {
        let Some(name) = &self.name else {
            return "no spec-kit feature is named (export SPECIFY_FEATURE=NNN-slug, or .tooling/feature.json) - diagram engine work always has one".to_owned();
        };
        if !self.exists {
            return format!("feature '{name}' has no directory with a tasks.md - if it is only filed, name the feature this work belongs to: SPECIFY_FEATURE=<NNN-slug> scripts/sync-with-main.sh done");
        }
        let mut problems = Vec::new();
        let reviewed = match &self.reviewed {
            Reviewed::SpecOwed => {
                problems.push(
                    "spec.md carries no FAITHFUL verdict (docs/process/feature-work/part-1.md)"
                        .to_owned(),
                );
                ""
            }
            Reviewed::SectionsOwed(why) => {
                problems.push(format!(
                    "a standalone task this push ticks has no reviewed plan section: {why}"
                ));
                ""
            }
            Reviewed::Spec => "spec FAITHFUL",
            Reviewed::Sections => "no plan section owes a review",
        };
        if !self.open_tasks.is_empty() {
            let shown = self
                .open_tasks
                .iter()
                .take(3)
                .cloned()
                .collect::<Vec<_>>()
                .join("; ");
            let more = if self.open_tasks.len() > 3 {
                format!("; +{} more", self.open_tasks.len() - 3)
            } else {
                String::new()
            };
            problems.push(format!(
                "{} open task(s) in tasks.md: {shown}{more}",
                self.open_tasks.len()
            ));
        }
        if problems.is_empty() {
            return format!("feature {name}: no task holds this landing (an open task nobody started holds none), {reviewed}");
        }
        format!("feature {name}: {}", problems.join(" | "))
    }
}

// `SPECIFY_FEATURE`, or the last part of `.tooling/feature.json`'s `feature_directory`.
pub fn active_feature(root: &Path, from_env: Option<&str>) -> Option<String> {
    let named = from_env.map(str::trim).filter(|v| !v.is_empty());
    if let Some(name) = named {
        return Some(name.to_owned());
    }
    let text = std::fs::read_to_string(l7r_base::tooling_home::pointer(root)).ok()?;
    let data: serde_json::Value = serde_json::from_str(&text).ok()?;
    let dir = data["feature_directory"]
        .as_str()
        .unwrap_or_default()
        .trim_end_matches('/');
    dir.rsplit('/')
        .next()
        .filter(|n| !n.is_empty())
        .map(str::to_owned)
}

// The named feature's directory, verdict and the open tasks that hold the landing; an unreadable `tasks.md` reads as a feature that
// is not there.
#[must_use]
pub fn feature_status(root: &Path, name: Option<&str>) -> FeatureStatus {
    let Some(name) = name else {
        return FeatureStatus::default();
    };
    let dir = l7r_gate_core::spec_dir::dir(root, name);
    let owned = Some(name.to_owned());
    // read whole, the parts of a rolled-over tasks.md too
    let tasks = l7r_records::features::spec_dir::has_tasks(&dir)
        .then(|| l7r_records::features::tasks::open_text(&dir).ok())
        .flatten();
    let Some(tasks) = tasks else {
        return FeatureStatus {
            name: owned,
            ..FeatureStatus::default()
        };
    };
    // PROCESS: LANDING_TAKES_FINISHED_WORK.active_task_holds
    let held = l7r_records::features::holding(&dir).unwrap_or_default();
    let open_tasks = tasks
        .lines()
        .filter_map(|l| {
            l.trim_start()
                .strip_prefix("- [ ] ")
                .filter(|t| t.split_whitespace().next().is_some_and(is_task))
        })
        .map(str::trim)
        .filter(|t| held.iter().any(|h| h.starts_with(t)))
        .map(|t| t.chars().take(80).collect())
        .collect();
    // PROCESS: PAID_CI_RUN_CONDITIONS.feature_complete
    // PROCESS: SPEC_VERDICT_READ_ONCE.one_reader
    let reviewed = if l7r_records::features::lookup::is_home_dir(&dir) {
        l7r_gate_plan::plan::standalone_held(root, "origin/main...HEAD", "HEAD")
            .map_or(Reviewed::Sections, Reviewed::SectionsOwed)
    } else if crate::arbiter::spec_verdict(&dir).is_empty() {
        Reviewed::SpecOwed
    } else {
        Reviewed::Spec
    };
    FeatureStatus {
        name: owned,
        exists: true,
        reviewed,
        open_tasks,
    }
}

#[cfg(test)]
mod tests;
