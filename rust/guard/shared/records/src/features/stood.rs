// Where a feature stood at the base a change is judged against. The change may have moved the feature to another folder of `specs/`
// (the move of 498, and each feature that closes or reopens after it), and a check that asks the base for the new path finds nothing
// there and takes everything the feature holds for new.
//
// It is asked by the feature's name and never left to git, which pairs an edited file with its old path only while the change adds and
// removes no more than `diff.renameLimit` files, and pairs a small file with a small one of another feature.

use std::path::Path;

use super::lookup::{self, At, Feature, Which};

// The features at a base, for a caller that asks after many files.
pub struct Stood(Vec<Feature>);

impl Stood {
    // None are read where git cannot list `base`: each path then answers as one that never moved.
    #[must_use]
    pub fn at(root: &Path, base: &str) -> Self {
        Stood(lookup::features(At::Rev(root, base), Which::All).unwrap_or_default())
    }

    // The directory at the base of the feature that stands at `rel` now, both from the root; `rel` itself where the base holds no
    // feature of its name.
    #[must_use]
    pub fn dir<'a>(&'a self, rel: &'a str) -> &'a str {
        let own = rel.trim_end_matches('/');
        let name = own.rsplit('/').next().unwrap_or(own);
        let was = self.0.iter().find(|f| f.name == name);
        was.map_or(own, |f| f.path.as_str())
    }

    // The path at the base of `path`, a file of a feature that stood in another folder there; None for any other file, one that did not
    // move among them. That the base holds a file there is for the caller to ask.
    #[must_use]
    pub fn path(&self, path: &str) -> Option<String> {
        let read = lookup::read(path)?;
        let name = read.unit.name();
        let was = self.0.iter().find(|f| f.name == name)?;
        (was.path != read.home).then(|| format!("{}/{}", was.path, read.file))
    }
}

#[cfg(test)]
mod tests;
