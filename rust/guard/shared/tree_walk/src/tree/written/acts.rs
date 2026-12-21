// PROCESS: CONFLICT_MARKERS_NEVER_STAGED.conflict_refused
//
// What a command changes and adds, in its own order, so a guard tells a file resolved before its add from one changed after it.

use super::{git_args, in_order, Way};

// One step of a command as [`acts`] reads it.
#[derive(Debug, PartialEq, Eq)]
pub enum Act {
    // The standing text of this file is changed, or put back to a committed one; an append does neither.
    Changes(String),
    // A `git add` of these words, run in this directory.
    Adds { dir: String, args: Vec<String> },
}

// What `command`, run where `cwd` stands, changes and adds, in its order (495 T19): a file changed after its add is staged as it was.
#[must_use]
pub fn acts(command: &str, cwd: &str, home: &str) -> Vec<Act> {
    let mut out = Vec::new();
    for (t, files) in in_order(command, cwd, home) {
        let changed = files.into_iter().filter(|(_, way)| *way != Way::Append);
        out.extend(changed.map(|(path, _)| Act::Changes(path)));
        let git = git_args(&t.head).filter(|(sub, _)| !t.redirect && sub == "add");
        if let Some((dir, (_, args))) = t.path.zip(git) {
            out.push(Act::Adds { dir, args });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{acts, Act};
    use l7r_base::tempdir::TempDir;

    // 495 T19: the changes and the adds in the command's order, an append left out.
    // Asserts CONFLICT_MARKERS_NEVER_STAGED.conflict_refused.
    #[test]
    fn changes_and_adds_come_in_the_commands_order() {
        let dir = TempDir::new("written-acts");
        let d = dir.path().to_string_lossy().into_owned();
        let changed = || Act::Changes(format!("{d}/a.md"));
        let adds = |words: &str| Act::Adds {
            dir: d.clone(),
            args: words.split(' ').map(str::to_owned).collect(),
        };
        let cmd = "git add a.md > /dev/null; echo x >> a.md; sed -i d a.md; git add -- a.md; git checkout -- a.md";
        let got: Vec<Act> = acts(cmd, &d, "")
            .into_iter()
            .filter(|a| *a != Act::Changes("/dev/null".to_owned()))
            .collect();
        assert_eq!(got, [adds("a.md"), changed(), adds("-- a.md"), changed()]);
    }
}
