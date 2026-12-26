// PROCESS: DOCS_IN_ONE_TREE_BY_KIND.measurement_with_its_decision
// Where a saved measurement stands: in the `measurements/<date>/` folder of what it was made for. That is a process decision
// (`docs/process/<IDENT>/`), else a feature (`specs/{open,closed}/features/<NNN-x>/`), else the standalone tasks
// (`specs/open/standalone-tasks/`). A MEASUREMENT is a directory there (`<date>/<name>/`, every file in it one measurement) or a loose file
// (`<date>/<file>`). The tools that ask whether a path is one, or which it belongs to, ask here, so that they answer alike.

// The folder every measurement stood in before each went to what it was made for. Nothing is saved there now.
pub const OLD: &str = "docs/records/measurements/";

// The folders every measurement stands under, and the old one: a caller asks git of these and [`unit`] of what comes back. They are plain
// paths because `git ls-tree` and `untracked::under` read no `**`.
pub const ROOTS: [&str; 3] = ["docs/process", "specs", "docs/records/measurements"];

// Where a new one goes, in the words a tool tells a writer.
pub const PLACES: &str = "docs/process/<IDENT>/measurements/ or its feature's measurements/";

// The measurement a path belongs to.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Unit {
    // The folder it stands in, from the root.
    pub home: String,
    // Its directory (with the slash) or loose file from the home's `measurements/`: `<date>/<name>/` or `<date>/<file>`.
    pub dated: String,
}

impl Unit {
    // Its whole path, from the root.
    #[must_use]
    pub fn path(&self) -> String {
        format!("{}/measurements/{}", self.home, self.dated)
    }

    // Its path as a document writes it: a feature's by its number (`F451/measurements/...`), which holds when the feature closes and its
    // folder moves; any other whole.
    #[must_use]
    pub fn named(&self) -> String {
        match feature(&self.home) {
            Some(number) => format!("F{number}/measurements/{}", self.dated),
            None => self.path(),
        }
    }

    // The process decision it was made for, where it was made for one.
    #[must_use]
    pub fn decision(&self) -> Option<&str> {
        self.home.strip_prefix("docs/process/")
    }
}

// The number of the feature whose directory `home` is, open, closed or under `specs/` itself.
fn feature(home: &str) -> Option<&str> {
    let rest = home.strip_prefix("specs/")?;
    let name = ["open/features/", "closed/features/"]
        .iter()
        .find_map(|state| rest.strip_prefix(state))
        .unwrap_or(rest);
    let (number, slug) = name.split_once('-')?;
    let digits = !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit());
    (digits && !slug.contains('/')).then_some(number)
}

// Is `home` a folder a measurement is saved in?
fn is_home(home: &str) -> bool {
    let ident = |name: &str| {
        name.starts_with(|c: char| c.is_ascii_uppercase())
            && name
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
    };
    home.strip_prefix("docs/process/").is_some_and(ident)
        || home == "specs/open/standalone-tasks"
        || feature(home).is_some()
}

// Is `text` a day as a measurement's folder writes it, `2026-12-26`?
fn is_day(text: &str) -> bool {
    text.len() == 10
        && text.bytes().enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            _ => b.is_ascii_digit(),
        })
}

// The measurement the file at `path`, from the root, belongs to; none for a file that is no saved measurement's.
#[must_use]
pub fn unit(path: &str) -> Option<Unit> {
    let (home, below) = path.split_once("/measurements/")?;
    let (day, rest) = below.split_once('/')?;
    if !is_home(home) || !is_day(day) || rest.is_empty() {
        return None;
    }
    let dated = match rest.split_once('/') {
        Some((name, _)) => format!("{day}/{name}/"),
        None => below.to_owned(),
    };
    Some(Unit {
        home: home.to_owned(),
        dated,
    })
}

#[cfg(test)]
mod tests {
    use super::unit;

    // Would catch a tool passing over a measurement because of whose it is, or taking a file beside one for it.
    // Asserts DOCS_IN_ONE_TREE_BY_KIND.measurement_with_its_decision.
    #[test]
    fn a_measurement_is_known_in_each_of_its_homes_and_named_as_a_document_names_it() {
        let own = "docs/process/NO_POLLING_2/measurements/2026-12-01";
        let task = "specs/open/standalone-tasks/measurements/2026-12-01";
        for (path, named) in [
            (format!("{own}/levers/a/b.txt"), format!("{own}/levers/")),
            (format!("{own}/run.md"), format!("{own}/run.md")),
            (format!("{task}/s9/r.md"), format!("{task}/s9/")),
        ] {
            let found = unit(&path).unwrap();
            assert_eq!((found.path(), found.named()), (named.clone(), named));
        }
        for home in [
            "specs/open/features/451-x",
            "specs/closed/features/451-x",
            "specs/451-x",
        ] {
            let found = unit(&format!("{home}/measurements/2026-12-01/levers/r.md")).unwrap();
            assert_eq!(found.named(), "F451/measurements/2026-12-01/levers/");
            assert_eq!(
                found.path(),
                format!("{home}/measurements/2026-12-01/levers/")
            );
            assert_eq!(found.decision(), None);
        }
        let found = unit(&format!("{own}/run.md")).unwrap();
        assert_eq!(found.decision(), Some("NO_POLLING_2"));
    }

    // Asserts DOCS_IN_ONE_TREE_BY_KIND.measurement_with_its_decision.
    #[test]
    fn a_file_that_is_no_measurement_belongs_to_none() {
        for path in [
            "docs/x.md",
            "docs/process/NO_POLLING/measurements/top.md",
            "docs/process/NO_POLLING/measurements/2026-12-01/",
            "docs/process/NO_POLLING/measurements/results/a.md",
            "docs/process/NO_POLLING/measurements/2026x12-01/a.md",
            "docs/process/audits/measurements/2026-12-01/a.md",
            "docs/records/measurements/2026-12-01/a.md",
            "specs/open/features/451-x/tasks/measurements/2026-12-01/a.md",
            "specs/open/features/-x/measurements/2026-12-01/a.md",
            "specs/open/measurements/2026-12-01/a.md",
        ] {
            assert_eq!(unit(path), None, "{path}");
        }
    }
}
