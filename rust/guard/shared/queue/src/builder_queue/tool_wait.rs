// PROCESS: WORK_COMPARED_WITH_DEVELOP.light_waits_for_build
// A LIGHT TASK WAITS FOR THE BUILD OF THE COMMAND IT WAITED ON (S1630). Every tree runs the tools from develop's one shared build, and a
// box is ticked by its hand-in, on `staging`. So a wait on a task that gives a command is met before any tree can run that command. A
// Rust builder's tree, started at `staging`'s tip, builds it; a light builder's compiles nothing, and has the source of a command alone.
// The ranking (`policy::unpromoted`) and `make builder-brief` pass such a task over until the build holds the hand-in it waited for.
//
// WHAT IT WAITS ON is what its header, its line's `(waits: ...)` or its brief's `WAITS=` says, and a make target its
// line names that `staging` alone holds. A task merely named in its title is no wait, and a hand-in that changed no tool holds nothing.
//
// NEVER HELD: `[blocking]` work, which mends what `staging` holds, and a lane repair (its callers ask for none): the promotion that ends
// this wait may itself wait on them.

use std::cell::OnceCell;
use std::path::{Path, PathBuf};

use karo_records::features::task_view;

use super::facts::git_ok;
use super::light::Lights;
use super::policy::unpromoted::Staged;
use super::staging_start::{named_tasks, now, subject_tasks, DEVELOP, STAGING};

// What the tools are built from or run by.
const TOOLS: [&str; 4] = ["rust/gate", "rust/guard", "scripts", "Makefile"];

// The file that names the commit of the build of the tools that runs (`karo_os::kept_build`;`scripts/hooks/lib/tool-source.sh`, THE LAYOUT).
#[must_use]
pub fn build_file() -> PathBuf {
    let set = |k: &str| karo_text::env::opt(k).filter(|v| !v.is_empty());
    let tools = set("KARO_TOOLS_DIR").map_or_else(
        || PathBuf::from(set("HOME").unwrap_or_default()).join(".cache/l7r-tools"),
        PathBuf::from,
    );
    karo_os::kept_build::link(&tools).join("commit")
}

// The commit the tools are built from: the last good build's, else develop's tip where that file cannot be read or names no commit
// of `clone`.
fn built(clone: &Path) -> String {
    std::fs::read_to_string(build_file())
        .ok()
        .map(|t| t.trim().to_owned())
        .filter(|sha| !sha.is_empty())
        .and_then(|sha| {
            let at = format!("{sha}^{{commit}}");
            git_ok(clone, &["rev-parse", "-q", "--verify", &at])
        })
        .map_or_else(|| DEVELOP.to_owned(), |sha| sha.trim().to_owned())
}

// Whether the build of the tools lacks commit `sha`, which `clone` holds; not where git finds no such commit.
#[must_use]
pub fn lacks(clone: &Path, sha: &str) -> bool {
    let at = format!("{sha}^{{commit}}");
    git_ok(clone, &["rev-parse", "-q", "--verify", &at]).is_some()
        && git_ok(clone, &["merge-base", "--is-ancestor", &at, &built(clone)]).is_none()
}

// A task whose hand-in changed the tools and is not yet in their build: its feature and id as they stand now, and the hand-in's commit.
struct Handed {
    feature: String,
    task: String,
    sha: String,
}

// The reader of one ranking or one brief: what is handed in is read once, and only where a light task is asked of.
pub struct ToolWaits {
    clone: PathBuf,
    lights: Lights,
    handed: OnceCell<Vec<Handed>>,
}

impl ToolWaits {
    // The reader of the coordinator's tree `clone`, its git common directory `common`.
    #[must_use]
    pub fn new(clone: &Path, common: &Path) -> Self {
        Self {
            clone: clone.to_path_buf(),
            lights: Lights::new(clone, common),
            handed: OnceCell::new(),
        }
    }

    // The first of `tasks` (feature `key`; another's as `<feature>:<task>`) that waits for a command no light tree can run yet, and why;
    // none where they are a Rust builder's. `staged` holds the targets `staging` alone has, `said` the brief's `WAITS=`.
    #[must_use]
    pub fn first(
        &self,
        staged: &Staged,
        key: &str,
        tasks: &[String],
        said: &str,
    ) -> Option<(String, String)> {
        if !self.lights.takes(key, tasks) {
            return None;
        }
        tasks.iter().find_map(|t| {
            let (f, id) = karo_text::names::own(key, t);
            let line = self.lights.line_of(f, id)?;
            if line.contains("[blocking]") {
                return None;
            }
            let why = staged
                .named(&self.clone, &line)
                .or_else(|| self.unbuilt(f, id, &line, said))?;
            Some((t.clone(), why))
        })
    }

    // The wait of task `id` of feature `key` on a hand-in the tools' build lacks.
    fn unbuilt(&self, key: &str, id: &str, line: &str, said: &str) -> Option<String> {
        // `F491.T09` is read as `491 T09`
        let mut words = task_view::waits_outside(line)
            .iter()
            .map(|w| w.trim_start_matches('F').replace('.', " "))
            .collect::<Vec<_>>();
        words.push(said.to_owned());
        let on: Vec<(String, String)> = named_tasks(key, id, &words.join(", "))
            .iter()
            .map(|(f, t)| now(&self.clone, f, t))
            .collect();
        // the clause stands among the tags right after the id
        let title = line
            .split_once(id)
            .map_or("", |(_, title)| title.trim_start());
        let clause = karo_records::features::waits::landing(title);
        let h = self.handed().iter().find(|h| {
            on.iter().any(|(f, t)| *f == h.feature && *t == h.task)
                || h.feature == key && clause.as_ref().is_some_and(|(_, named)| named(&h.task))
        })?;
        let name = if h.feature == karo_text::names::STANDALONE {
            h.task.clone()
        } else {
            format!("{} {}", h.feature, h.task)
        };
        Some(format!(
            "it waits on {name}, whose hand-in {} changed the tools and is not in their shared build yet, the only one a light tree runs; it waits for the promotion of staging and the build of it, and where `make running-build` names an older build, for that to be moved (S1630)",
            h.sha.get(..10).unwrap_or(&h.sha)
        ))
    }

    fn handed(&self) -> &[Handed] {
        self.handed.get_or_init(|| {
            let lacks = format!("^{}", built(&self.clone));
            let mut args = vec!["log", "--format=%H%x09%s", STAGING, DEVELOP, &lacks, "--"];
            args.extend(TOOLS);
            git_ok(&self.clone, &args)
                .unwrap_or_default()
                .lines()
                .filter_map(|l| l.split_once('\t'))
                .flat_map(|(sha, subject)| {
                    subject_tasks(subject).into_iter().map(|(f, t)| {
                        let (feature, task) = now(&self.clone, &f, &t);
                        Handed {
                            feature,
                            task,
                            sha: sha.to_owned(),
                        }
                    })
                })
                .collect()
        })
    }
}

#[cfg(test)]
mod tests;
