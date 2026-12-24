// The names git can write no ref by.

use std::path::Path;

use super::state::Repo;

impl Repo {
    // Why git can write no ref `name`, by those of its rules a fixture breaks: a ref above or below it, told in git's own words past the
    // ref it could not lock; `..` in it, or a file in the git directory where a directory of its path goes, told in none. None: it can.
    pub fn barred(&self, name: &str) -> Option<String> {
        let within = |a: &str, b: &str| a.strip_prefix(b).is_some_and(|r| r.starts_with('/'));
        let meets = |r: &&String| within(r, name) || within(name, r);
        if let Some(met) = self.refs.keys().find(meets) {
            return Some(format!(": '{met}' exists; cannot create '{name}'"));
        }
        let mut dirs = Path::new(name).ancestors().skip(1);
        let filed = dirs.any(|d| self.common.join(d).is_file());
        (filed || name.contains("..")).then(String::new)
    }
}
