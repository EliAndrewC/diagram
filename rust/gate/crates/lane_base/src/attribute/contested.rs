// The failing tests whose units the record places on more than one change. A test's own file is one unit and each path its message
// names another ([`super::reds`]), so one failing test may name one change by its file and another by a path, or two by two paths.
// Each unit then names one change, the verdict is `Placed`, and every change named would be ejected for a red that one of them made:
// on 2026-12-23 `check-3716` ejected 498 T07 for a test of `land_carry` that a comment of 509 T19 had turned red. The correctness
// tier asks which it was before it ejects (`rust/gate/crates/lane_tier/src/snapshot/red/contested.rs`).

use super::{touches, Change, Kind, Red};

// A failing test placed on several changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contested {
    // The changes its units name, by their index, in order.
    pub changes: Vec<usize>,
    // Its units, its file's and those of the paths its message names.
    pub units: Vec<String>,
    // The crate's own red `test` unit, and the crate's directory.
    pub crate_unit: String,
    pub dir: String,
}

// The contested tests among `reds` over `changes`, one an entry, in the order their files are read. A test in no crate whose `test`
// line is red is left out, since there is nothing to run again for it.
#[must_use]
pub fn contested(reds: &[Red], changes: &[Change]) -> Vec<Contested> {
    let mut files: Vec<&String> = Vec::new();
    for r in reds {
        if let Kind::Test(f) | Kind::Named { test: f, .. } = &r.kind {
            if !files.contains(&f) {
                files.push(f);
            }
        }
    }
    files
        .into_iter()
        .filter_map(|file| {
            let of: Vec<&Red> = reds
                .iter()
                .filter(
                    |r| matches!(&r.kind, Kind::Test(f) | Kind::Named { test: f, .. } if f == file),
                )
                .collect();
            let named: Vec<usize> = (0..changes.len())
                .filter(|&i| of.iter().any(|r| touches(r, &changes[i])))
                .collect();
            let (unit, dir) = reds.iter().find_map(|r| {
                let dir = r
                    .tested_crates()
                    .iter()
                    .find(|d| file.starts_with(&format!("{d}/")))?;
                Some((r.unit.clone(), dir.clone()))
            })?;
            (named.len() > 1).then(|| Contested {
                changes: named,
                units: of.iter().map(|r| r.unit.clone()).collect(),
                crate_unit: unit,
                dir,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn red(unit: &str, kind: Kind) -> Red {
        Red {
            unit: unit.to_owned(),
            kind,
        }
    }

    fn change(file: &str) -> Change {
        Change {
            files: vec![file.to_owned()],
            tasks: Vec::new(),
        }
    }

    // check-3716's shape: the test's crate red, its file one change's, a path in its message another's.
    #[test]
    fn a_test_placed_on_two_changes_is_contested_and_one_placed_on_one_is_not() {
        let test = "rust/a/src/t.rs".to_owned();
        let krate = red("rust/a test", Kind::Crates(vec!["rust/a".to_owned()]));
        let own = red("rust/a/src/t.rs test", Kind::Test(test.clone()));
        let named = red(
            "rust/b/x.rs named by rust/a/src/t.rs test",
            Kind::Named {
                file: "rust/b/x.rs".to_owned(),
                test,
            },
        );
        let reds = [krate, own.clone(), named.clone()];
        let changes = [
            change("docs/q.md"),
            change("rust/a/src/t.rs"),
            change("rust/b/x.rs"),
        ];
        assert_eq!(
            contested(&reds, &changes),
            [Contested {
                changes: vec![1, 2],
                units: vec![own.unit.clone(), named.unit.clone()],
                crate_unit: "rust/a test".to_owned(),
                dir: "rust/a".to_owned(),
            }]
        );
        assert!(contested(&reds, &changes[..2]).is_empty());
        // its crate's line not read: nothing to run again
        assert!(contested(&reds[1..], &changes).is_empty());
    }
}
