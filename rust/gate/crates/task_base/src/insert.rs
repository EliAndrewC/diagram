// What one filing puts into one file, and a task's box line as `make task-add` writes it - the filing's own, and the tick's, which
// files a late note as a box of its own (477 T37; 497 T92: out of `task_add.rs`, so the tick does not build on the filing).

use std::sync::LazyLock;

use fancy_regex::Regex;

use crate::re;

// The research boxes a `research: physical` task is filed with.
pub const PHYSICAL: &str = "      - [ ] research pass  - [ ] source-reader confirmed  - [ ] quote-check confirmed  - [ ] source-applicability confirmed  - [ ] recorded and cited\n";
pub static GM_BOX: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^- \[[ x]\] GM review\b"));

// What one filing puts into one file: `text` at byte `at` of the text it read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Insert {
    pub at: usize,
    pub text: String,
}

impl Insert {
    // `to` with the text put in.
    #[must_use]
    pub fn applied(&self, to: &str) -> String {
        format!("{}{}{}", &to[..self.at], self.text, &to[self.at..])
    }

    // `now` with the text taken out - the copy nearest `at`, so the one put there when another writer's edit above it moved it - or
    // `None` when no copy is left.
    #[must_use]
    pub fn withdrawn(&self, now: &str) -> Option<String> {
        let at = now
            .match_indices(self.text.as_str())
            .map(|(i, _)| i)
            .min_by_key(|i| i.abs_diff(self.at))?;
        Some(format!("{}{}", &now[..at], &now[at + self.text.len()..]))
    }
}

pub fn add_box(tasks: &str, tid: &str, title: &str, physical: bool) -> Insert {
    let research = if physical { "physical" } else { "rendering" };
    let boxed = format!(
        "- [ ] {tid} {title}\n      research: {research}\n{}",
        if physical { PHYSICAL } else { "" }
    );
    match GM_BOX.find(tasks).ok().flatten() {
        Some(gm) => Insert {
            at: gm.start(),
            text: boxed,
        },
        None => Insert {
            at: tasks.len(),
            text: format!("{}{boxed}", if tasks.ends_with('\n') { "" } else { "\n" }),
        },
    }
}
