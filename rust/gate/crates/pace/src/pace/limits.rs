// THE LIMITS, `docs/settings/pace.json`: a row a figure, with what it counts, how much of it a change needs, the limit and why it is that. A
// limit comes from what the work should take and never from what it takes today, so that a slow week cannot carry its own limit upward. One
// that grows with the change says by how much a file.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at

use std::path::Path;

use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct Limit {
    pub name: String,
    pub says: String,
    pub needs: String,
    limit: f64,
    a_file: f64,
    pub reason: String,
}

impl Limit {
    fn of(v: &Value) -> Option<Self> {
        let text = |k: &str| v[k].as_str().map(str::to_owned);
        Some(Self {
            name: text("name")?,
            says: text("says")?,
            needs: text("needs")?,
            limit: v["limit"].as_f64()?,
            a_file: v["a_file"].as_f64().unwrap_or_default(),
            reason: text("reason")?,
        })
    }

    // The limit for a change of `files` files.
    #[must_use]
    pub fn at(&self, files: usize) -> f64 {
        self.a_file.mul_add(
            f64::from(u32::try_from(files).unwrap_or(u32::MAX)),
            self.limit,
        )
    }

    // The limit in words.
    #[must_use]
    pub fn words(&self) -> String {
        let more = if self.a_file > 0.0 {
            format!(" and {} a file changed", self.a_file)
        } else {
            String::new()
        };
        format!(
            "a change needs {}, its limit is {}{more}",
            self.needs, self.limit
        )
    }
}

// The limits as `tree` has them.
//
// # Errors
// The file could not be read, or a row lacks a field.
pub fn read(tree: &Path) -> Result<Vec<Limit>, String> {
    let at = tree.join("docs/settings/pace.json");
    let said = |e: String| format!("{}: {e}", at.display());
    let text = std::fs::read_to_string(&at).map_err(|e| said(e.to_string()))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| said(e.to_string()))?;
    let rows = v
        .as_array()
        .ok_or_else(|| said("no list of rows".to_owned()))?;
    let one = |r: &Value| Limit::of(r).ok_or_else(|| said(format!("a row lacks a field: {r}")));
    rows.iter().map(one).collect()
}
