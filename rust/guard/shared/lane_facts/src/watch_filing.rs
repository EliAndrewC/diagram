// WHAT THE COORDINATOR'S WATCHDOG FOUND THAT ONLY HAS TO BE FILED, on its way to a task. The watchdog (the lane's watch crate) leaves each
// here, a file of its own in the lane's directory, and wakes nobody; promotion's runner files it beside the next batch's run (the tier crate's
// `snapshot/watched.rs`). The two crates know nothing of each other, as with a busy day ([`super::busy_day`]).
// PROCESS: COORDINATOR_KEPT_AWAKE.filing_wakes_nobody

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

// One filing. `key` names what was found and when it began, so that the same thing kept again replaces its older figures and two things
// never share a file. `mark` is what its task's header says of it, by which the open task is found. `hook` is the slow hook's step, by which
// a task filed by hand is found too; "" where it is no hook.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Filing {
    pub key: String,
    pub mark: String,
    pub hook: String,
    pub title: String,
    // The figures, as a note in an open task says them: one line.
    pub note: String,
    // What the task's text asks of its builder.
    pub asks: String,
    // What mending a hook saves, as a speed task says it (`2.5 min/day, <source>`); "" where it is no hook.
    pub benefit: String,
    // The process rule its task serves or changes, as `make task-add RULE=` takes it; "" where none is named.
    pub rule: String,
    // Whether its task is there so that a session or an agent spends fewer tokens: a step taken off the builders.
    pub saves_tokens: bool,
    // Whether its task is put first in the queue.
    pub first: bool,
}

fn dir(common: &Path) -> PathBuf {
    karo_text::names::lane_dir(common).join("to-file")
}

impl Filing {
    // Its file's name less the ending: the key, every character that a path or a shell could trip on made a dash.
    fn name(&self) -> String {
        let plain = |c: char| if c.is_ascii_alphanumeric() { c } else { '-' };
        self.key.chars().map(plain).collect()
    }

    fn file(&self, common: &Path) -> PathBuf {
        dir(common).join(self.name() + ".json")
    }

    // Where the text of its task is written for the filing program.
    #[must_use]
    pub fn section(&self, common: &Path) -> PathBuf {
        dir(common).join(self.name() + ".md")
    }

    #[must_use]
    pub fn json(&self) -> Value {
        json!({"key": self.key, "mark": self.mark, "hook": self.hook, "title": self.title, "note": self.note, "asks": self.asks, "benefit": self.benefit, "rule": self.rule, "saves_tokens": self.saves_tokens, "first": self.first})
    }

    // The filing that `v` holds; none where a field is missing.
    #[must_use]
    pub fn of(v: &Value) -> Option<Self> {
        let text = |k: &str| v[k].as_str().map(str::to_owned);
        Some(Self {
            key: text("key")?,
            mark: text("mark")?,
            hook: text("hook")?,
            title: text("title")?,
            note: text("note")?,
            asks: text("asks")?,
            benefit: text("benefit")?,
            // one kept before these were asked names none of them
            rule: text("rule").unwrap_or_default(),
            saves_tokens: v["saves_tokens"] == true,
            first: v["first"] == true,
        })
    }

    // The line of its task's header that says what it is of.
    #[must_use]
    pub fn header(&self) -> String {
        format!("watch: {}", self.mark)
    }

    // The text of a task of its own.
    #[must_use]
    pub fn text(&self) -> String {
        format!(
            "---\n{}\n---\n\n### {{T}} (found by the watchdog and filed by promotion's runner)\n\n{}.\n\n{}\n",
            self.header(),
            self.note,
            self.asks
        )
    }

    // The answers `make task-add` is given for a task of its own, as its recipe hands them on.
    #[must_use]
    pub fn answers(&self) -> Vec<(&'static str, String)> {
        // PROCESS: TASK_IS_ITS_OWN_FILE.tokens_asked
        let lane = if self.saves_tokens {
            "Lane, Token-efficiency"
        } else {
            "Lane"
        };
        let own = if self.hook.is_empty() {
            [
                ("TASK_KIND", "local/tooling"),
                ("TASK_TYPE", lane),
                ("TASK_SORT", "mended"),
                (
                    "TASK_LANDS_CODE",
                    "the launcher or the rule the build went past",
                ),
                ("TASK_FIGURE", ""),
            ]
        } else {
            [
                ("TASK_KIND", "speed/tooling"),
                ("TASK_TYPE", "Hook, Speed-up"),
                ("TASK_SORT", "changed"),
                ("TASK_LANDS_CODE", "the hook, or what it waits for"),
                (
                    "TASK_FIGURE",
                    "none: no figure of the look counts a hook's own time",
                ),
            ]
        };
        let all = [
            ("TASK_PRIORITY", self.place()),
            ("TASK_BLOCKING", "0"),
            ("TASK_RESEARCH", "rendering"),
            ("TASK_SPEEDUP", "no: the watchdog's own filing"),
            ("TASK_DOCS_MINUTES", "0"),
        ];
        let mut out = vec![("TASK_TITLE", self.title.clone())];
        let fixed = own.into_iter().chain(all);
        out.extend(fixed.map(|(k, v)| (k, v.to_owned())));
        if !self.benefit.is_empty() {
            out.push(("TASK_BENEFIT", self.benefit.clone()));
        }
        // the builder's start settles a rule that the finding does not name
        let rule = Some(self.rule.as_str()).filter(|r| !r.is_empty());
        out.push(("TASK_RULE", rule.unwrap_or("unsettled").to_owned()));
        out
    }

    // Its place in the queue, as `make task-add PRIORITY=` takes it.
    #[must_use]
    pub fn place(&self) -> &'static str {
        if self.first {
            "first"
        } else {
            "no"
        }
    }

    // When the finding that waits under its key was first kept, in seconds since 1970; none where none waits, or one kept before this was
    // written down.
    #[must_use]
    pub fn first_kept(&self, common: &Path) -> Option<u64> {
        let text = std::fs::read_to_string(self.file(common)).ok()?;
        serde_json::from_str::<Value>(&text).ok()?["kept"].as_u64()
    }

    // Keeps it to be filed. One written over an earlier keeps the time that one was first kept.
    //
    // # Errors
    // The file could not be written.
    pub fn keep(&self, common: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir(common))?;
        let file = self.file(common);
        let tmp = file.with_extension("tmp");
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let mut kept = self.json();
        kept["kept"] = self.first_kept(common).unwrap_or(now.as_secs()).into();
        std::fs::write(&tmp, kept.to_string())?;
        std::fs::rename(&tmp, &file)
    }

    // Forgets it, filed. One written over it meanwhile, with newer figures, stays.
    pub fn done(&self, common: &Path) {
        if read(&self.file(common)).as_ref() == Some(self) {
            let _ = std::fs::remove_file(self.file(common));
        }
        let _ = std::fs::remove_file(self.section(common));
    }
}

fn read(file: &Path) -> Option<Filing> {
    let text = std::fs::read_to_string(file).ok()?;
    Filing::of(&serde_json::from_str(&text).ok()?)
}

// The filings that wait, by the names of their files. A file that does not read is passed over.
#[must_use]
pub fn waiting(common: &Path) -> Vec<Filing> {
    let files = std::fs::read_dir(dir(common)).into_iter().flatten();
    let mut paths: Vec<PathBuf> = files.flatten().map(|e| e.path()).collect();
    paths.retain(|p| p.extension().is_some_and(|e| e == "json"));
    paths.sort();
    paths.iter().filter_map(|p| read(p)).collect()
}

#[cfg(test)]
mod tests;
