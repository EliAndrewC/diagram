// `stash push`, the stash read back by its reflog, and `tag -a`.

use super::read::id_of;
use super::state::{Repo, Words};
use super::write::valued;
use super::{fails, refused, said};
use crate::Said;

// The ref that names the stash's newest commit.
pub(super) const REF: &str = "refs/stash";

impl Repo {
    // `stash push -q -m <message>`: the tracked files as they stand kept in a commit on HEAD and on one of the index, and put back at HEAD.
    pub fn stash(&mut self, args: &[&str]) -> Said {
        let (message, rest) = valued(args, "-m");
        assert_eq!(rest, ["push", "-q"], "the test's git in memory");
        let (head, index, work) = (self.head_tree(), self.index.clone(), self.tracked());
        if index == head && work == head {
            return fails(0);
        }
        let on = self.commit_of("HEAD").unwrap().id.clone();
        let branch = self.head.strip_prefix("refs/heads/");
        let branch = branch.unwrap_or("(no branch)").to_owned();
        let staged = self.made(vec![on.clone()], index, format!("index on {branch}"));
        let message = format!("On {branch}: {}", message[0]);
        let kept = self.made(vec![on, staged], work, message);
        self.refs.insert(REF.to_owned(), kept.clone());
        self.stashed.insert(0, kept);
        self.reset_to("HEAD")
    }

    // The commit `stash@{<n>}` names.
    pub fn stash_at(&self, rev: &str) -> Option<&String> {
        let n = rev.strip_prefix("stash@{")?.strip_suffix('}')?;
        self.stashed.get(n.parse::<usize>().ok()?)
    }

    // `log -g --format=%H|%gd refs/stash`: each commit of the stash, the newest first.
    pub fn stash_listed(&self, w: &Words) -> Said {
        assert!(w.has("--format=%H|%gd"), "the test's git in memory");
        if self.stashed.is_empty() {
            return refused(128, "fatal: ambiguous argument 'refs/stash'");
        }
        let row = |(n, id): (usize, &String)| format!("{id}|stash@{{{n}}}");
        let rows: Vec<String> = self.stashed.iter().enumerate().map(row).collect();
        said(rows.join("\n"))
    }

    // `tag -a <name> -m <message>`: a tag of its own on HEAD; `tag <name>`: a name of HEAD's commit alone.
    pub fn tag(&mut self, args: &[&str]) -> Said {
        let named = valued(args, "-m").1;
        let known = matches!(named[..], ["-a", _]) || (named == args && args.len() == 1);
        assert!(known, "the test's git in memory");
        let tag = named[named.len() - 1];
        let name = format!("refs/tags/{tag}");
        if self.refs.contains_key(&name) {
            return refused(128, format!("fatal: tag '{tag}' already exists"));
        }
        let on = self.commit_of("HEAD").unwrap().id.clone();
        if named.len() == 1 {
            self.refs.insert(name, on);
            return fails(0);
        }
        let id = id_of(&("tag", &name, &on));
        self.tagged.insert(id.clone(), on);
        self.refs.insert(name, id);
        fails(0)
    }
}
