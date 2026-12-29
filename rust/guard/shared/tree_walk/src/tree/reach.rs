// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused, README_WRITTEN_BY_GM.readme_refused
// What a file tool reaches through a directory and does not name: the files under one it removes or moves (`rm -r docs`), and the file
// it puts into one (`cp /tmp/a.md docs/`). The guards that keep a file by its name or its text read both here.

use std::path::Path;

use karo_text::shape::shlex;
use karo_text::spelled::name_of;

use super::{operands, Target};

// The reach of one write of the walk.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Reach {
    // The path an `rm` or an `mv` takes away, a glob as written, and whether the tool takes a directory whole.
    pub taken: Option<(String, bool)>,
    // Each source a copy or a move puts into a directory, as written, with the file it becomes there.
    pub put: Vec<(String, String)>,
}

// What `t` reaches through a directory. `made` says whether the command itself makes a directory, not on disk yet.
#[must_use]
pub fn reach(t: &Target, made: &dyn Fn(&str) -> bool) -> Reach {
    if t.redirect || t.how == "read" || t.program.is_some() {
        return Reach::default();
    }
    let words = shlex(&t.head).unwrap_or_default();
    let tools = ["rm", "mv", "cp", "install", "ln", "rsync"];
    // `git rm` and `git mv` are git's, which `Walk::gits` gives
    let own = words.iter().take_while(|w| name_of(w) != "git");
    let Some(k) = own.map(|w| name_of(w)).position(|w| tools.contains(&w)) else {
        return Reach::default();
    };
    let tool = name_of(&words[k]);
    let words: Vec<&str> = words[k + 1..].iter().map(String::as_str).collect();
    let recursive = |w: &&str| {
        *w == "--recursive"
            || (w.starts_with('-') && !w.starts_with("--") && w.contains(['r', 'R']))
    };
    let deep = tool == "mv" || words.iter().any(recursive);
    let path = t.path.as_deref();
    let takes = tool == "rm" || (tool == "mv" && !t.into);
    Reach {
        taken: path.filter(|_| takes).map(|p| (p.to_owned(), deep)),
        // an `mv`'s sources are written too, and none of them is where it goes
        put: path
            .filter(|_| !takes)
            .map(|to| put(tool, &words, to, made))
            .unwrap_or_default(),
    }
}

// Each source among `words`, a tool's own, that goes into the directory `to`, with the file it becomes; none where `to` is a file.
fn put(tool: &str, words: &[&str], to: &str, made: &dyn Fn(&str) -> bool) -> Vec<(String, String)> {
    let (into, mut ops) = operands(tool, words);
    // a directory by its own option, its `/`, its several sources, the disk, or the command's own `mkdir`
    let known = into.is_some() || ops.pop().is_some_and(|last| last.ends_with('/'));
    if !(known || ops.len() > 1 || Path::new(to).is_dir() || made(to)) {
        return Vec::new();
    }
    ops.iter()
        .filter_map(|o| Some(((*o).to_owned(), format!("{to}/{}", o.rsplit('/').next()?))))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::walk;
    use super::{reach, Reach};

    // Catches a directory taken whole read as a file alone, a source not put under its directory, and a move's source read as its place.
    // Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused, README_WRITTEN_BY_GM.readme_refused.
    #[test]
    fn a_tool_reaches_what_it_takes_and_what_it_puts_in_a_directory() {
        let read = |cmd: &str| -> Vec<Reach> {
            let targets = walk(cmd, Some("/w"), "/m", "/h").targets;
            let all = targets.iter().map(|t| reach(t, &|d| d == "/w/made"));
            all.filter(|r| *r != Reach::default()).collect()
        };
        let took = |path: &str, deep: bool| Reach {
            taken: Some((path.to_owned(), deep)),
            put: Vec::new(),
        };
        let put = |from: &str, to: &str| Reach {
            taken: None,
            put: vec![(from.to_owned(), to.to_owned())],
        };
        for (cmd, want) in [
            ("rm -rf d", vec![took("/w/d", true)]),
            ("rm --recursive d", vec![took("/w/d", true)]),
            ("rm d", vec![took("/w/d", false)]),
            ("mv d made", vec![took("/w/d", true), put("d", "/w/made/d")]),
            ("cp /x/a.md d/", vec![put("/x/a.md", "/w/d/a.md")]),
            ("cp -t d /x/a.md", vec![put("/x/a.md", "/w/d/a.md")]),
            ("cp /x/a.md b.md", vec![]),
            ("echo x > d", vec![]),
            ("touch d", vec![]),
            ("git -C d rm -r e", vec![]),
        ] {
            assert_eq!(read(cmd), want, "{cmd}");
        }
    }
}
