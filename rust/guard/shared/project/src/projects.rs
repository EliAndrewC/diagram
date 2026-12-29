// The projects one container holds, listed in `.settings/project/projects.toml` of the tools' own repository: each one's path, its folder
// under the shared one, and which is worked beside the tools themselves. Everything that asks which project a place belongs to, or whether
// two places are one, asks here.
//
// A PROJECT HAS TWO NAMES. One added to a running container has a link at its path, and git reports the folder the link leads to. After the
// container is remade the path is a mount, which no link leads through, and a work tree made earlier still names the folder. So a place is
// resolved first, links followed, and then either name is the project. The names are compared as the list writes them: a path whose link
// was turned to another folder leads out of the project, and is judged by where it leads.
// PROCESS: NO_MACHINE_PATH_IN_CODE.no_machine_constant, MISSING_SETTINGS_RECORD_SAID.never_read_as_unset

use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use serde_json::Value;

// How the link at a project's path is made. The path stands in the container's root, where only root writes.
pub const LINK: [&str; 3] = ["sudo", "-n", "ln"];

// PROCESS: NONE (the kernel's own bound)
// The links followed for a place that is not there, as many as the kernel follows for one that is.
const LINKS: u8 = 40;

// One project of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    pub name: String,
    pub path: PathBuf,
    // its folder in full, under the shared one
    pub folder: PathBuf,
}

// The list.
#[derive(Debug, PartialEq, Eq)]
pub struct Projects {
    // the laptop's folder, which holds each project's
    shared: PathBuf,
    all: Vec<Project>,
    // the places in `all` of the tools' own project and of the other one worked
    worked: Vec<usize>,
}

// `place` with every link followed, whether or not it is there: a file about to be written is judged by where it would be.
#[must_use]
pub fn resolve(place: &Path) -> PathBuf {
    let place = std::path::absolute(place).unwrap_or_else(|_| place.to_path_buf());
    follow(&place, LINKS)
}

fn follow(place: &Path, links: u8) -> PathBuf {
    let mut at = PathBuf::new();
    for part in place.components() {
        if part == Component::ParentDir {
            // `at` holds no link by now, so its parent is the one meant
            at.pop();
            continue;
        }
        let next = at.join(part);
        at = match (next.canonicalize(), next.read_link()) {
            (Ok(real), _) => real,
            // a link to what is not there
            (_, Ok(to)) if links > 0 => follow(&at.join(to), links - 1),
            _ => next,
        };
    }
    at
}

impl Projects {
    // The list that `text`, the file's, holds.
    //
    // # Errors
    // What is wrong with it: a value missing, or two projects that share a place.
    pub fn read(text: &str) -> Result<Self, String> {
        let file: Value = basic_toml::from_str(text).map_err(|e| e.to_string())?;
        let word = |table: &Value, key: &str| {
            let word = table.get(key).and_then(Value::as_str).map(str::to_owned);
            word.ok_or_else(|| format!("`{key}` is not given as a text"))
        };
        let shared = PathBuf::from(word(&file, "shared")?);
        let mut all: Vec<Project> = Vec::new();
        for (name, row) in file["projects"].as_object().into_iter().flatten() {
            let of = |why: String| format!("the project `{name}`: {why}");
            let path = PathBuf::from(word(row, "path").map_err(of)?);
            let under = word(row, "folder").map_err(of)?;
            let folder = shared.join(&under);
            let plain =
                |p: &Path| p.is_absolute() && !p.components().any(|c| c == Component::ParentDir);
            if !plain(&path) || !plain(&folder) || folder.parent() != Some(shared.as_path()) {
                return Err(of(format!(
                    "`{}` is no full path, or `{under}` no folder of {}",
                    path.display(),
                    shared.display()
                )));
            }
            let meets = |a: &Path, b: &Path| a.starts_with(b) || b.starts_with(a);
            let same = all.iter().find(|p| {
                [&p.path, &p.folder]
                    .iter()
                    .any(|a| meets(a, &path) || meets(a, &folder))
            });
            if let Some(other) = same {
                return Err(of(format!("shares a place with `{}`", other.name)));
            }
            all.push(Project {
                name: name.clone(),
                path,
                folder,
            });
        }
        let (factory, other) = (word(&file, "factory")?, word(&file, "other")?);
        let mut worked = Vec::new();
        for name in [&factory, &other].into_iter().filter(|n| *n != "") {
            let at = all.iter().position(|p| p.name == *name);
            worked.push(at.ok_or_else(|| format!("no project `{name}` is listed"))?);
        }
        if factory.is_empty() || factory == other {
            return Err("`factory` and `other` name one project each, not the same".to_owned());
        }
        Ok(Self {
            shared,
            all,
            worked,
        })
    }

    // The list as the tools' own tree at `root` has it, or where that tree is older than the list, its checkout or coordinator.
    //
    // # Errors
    // The list is broken or in none of the three. A project's own tree holds none: it is asked of the tools' tree.
    pub fn of_tree(root: &Path) -> Result<Self, String> {
        let rel = super::listed::file("projects");
        let (top, text) = super::listed::text(root, &rel)?.ok_or_else(|| {
            format!(
                "no {rel} for {}: it is in the tools' own repository",
                root.display()
            )
        })?;
        Self::read(&text)
            .map_err(|why| format!("{} cannot be read: {why}", top.join(&rel).display()))
    }

    #[must_use]
    pub fn all(&self) -> &[Project] {
        &self.all
    }

    // The projects worked: the tools' own, then the other one where one is named.
    #[must_use]
    pub fn worked(&self) -> Vec<&Project> {
        self.worked.iter().map(|at| &self.all[*at]).collect()
    }

    // The project `place` is in, and the place as named by that project's path, whichever of its names it came by.
    #[must_use]
    pub fn find(&self, place: &Path) -> Option<(&Project, PathBuf)> {
        let real = resolve(place);
        self.all.iter().find_map(|p| {
            let rest = real
                .strip_prefix(&p.path)
                .or_else(|_| real.strip_prefix(&p.folder));
            // collected, since a join with nothing would end it in `/`
            Some((
                p,
                p.path.components().chain(rest.ok()?.components()).collect(),
            ))
        })
    }

    // Whether `a` and `b` are one place, each by any of its names.
    #[must_use]
    pub fn same(&self, a: &Path, b: &Path) -> bool {
        let named = |p: &Path| self.find(p).map_or_else(|| resolve(p), |(_, named)| named);
        named(a) == named(b)
    }
}

// Whether both are there and are one directory, through a link or a mount.
fn one_directory(a: &Path, b: &Path) -> bool {
    let id = |p: &Path| p.metadata().ok().map(|m| (m.dev(), m.ino()));
    id(a).is_some_and(|a| Some(a) == id(b))
}

// Adds the project `name` to the container and to the list in the tree at `root`: its folder where there is none, the link at `path` made
// by the command `link`, then the row. One listed already has its link made again, as after a remake that did not mount it. A path or folder
// left empty is the listed row's, or for a new project `/<name>` and `<name>`. What was done.
//
// # Errors
// Why not: the list would be broken, `path` is something else already, or a step failed. The list is then as it was.
pub fn add(root: &Path, [name, path, folder]: [&str; 3], link: &[&str]) -> Result<String, String> {
    let list = root.join(super::listed::file("projects"));
    let said = |at: &Path, e: std::io::Error| format!("{}: {e}", at.display());
    let mut text = std::fs::read_to_string(&list).map_err(|e| said(&list, e))?;
    let before = Projects::read(&text)?;
    let row = before.all.iter().find(|p| p.name == name);
    let listed = row.is_some();
    // the row as the list has it, or as a new project's would be
    let (its_path, its_folder) = row.map_or_else(
        || (format!("/{name}"), name.to_owned()),
        |p| {
            let folder = p.folder.strip_prefix(&before.shared).unwrap_or(&p.folder);
            (p.path.display().to_string(), folder.display().to_string())
        },
    );
    let path = if path.is_empty() { &its_path } else { path };
    let folder = if folder.is_empty() {
        &its_folder
    } else {
        folder
    };
    // the characters of a TOML key and text that need no escape
    let fits = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c))
    };
    if name.contains(['.', '/']) || ![name, path, folder].into_iter().all(fits) {
        return Err(format!("`{name}`, `{path}` and `{folder}` are to be letters, digits, `-` and `_`, the last two with `.` and `/`"));
    }
    if !listed {
        text.push_str(&format!(
            "\n[projects.{name}]\npath = \"{path}\"\nfolder = \"{folder}\"\n"
        ));
    }
    let after = Projects::read(&text)?;
    let project = after.all.iter().find(|p| p.name == name);
    let project =
        project.filter(|p| p.path == Path::new(path) && p.folder == after.shared.join(folder));
    let project = project.ok_or_else(|| {
        format!(
            "`{name}` is listed with another path or folder in {}",
            list.display()
        )
    })?;
    std::fs::create_dir_all(&project.folder).map_err(|e| said(&project.folder, e))?;
    let (at, to) = (project.path.display(), project.folder.display());
    if !one_directory(&project.path, &project.folder) {
        if project.path.symlink_metadata().is_ok() {
            return Err(format!("{at} is there already and does not lead to {to}"));
        }
        let made = Command::new(link[0])
            .args(&link[1..])
            .args(["-sT", "--"])
            .arg(&project.folder)
            .arg(&project.path)
            .output();
        let made = made.map_err(|e| said(Path::new(link[0]), e))?;
        if !made.status.success() {
            return Err(format!(
                "no link at {at}: {}",
                String::from_utf8_lossy(&made.stderr).trim()
            ));
        }
    }
    if !listed {
        std::fs::write(&list, text).map_err(|e| said(&list, e))?;
    }
    Ok(format!(
        "{name}: {at} leads to {to}; its row is in {}, to be landed with your work\n",
        list.display()
    ))
}

#[cfg(test)]
mod tests;
