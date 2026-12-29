// What the gate crates' tests share to make a repository: git itself, a file put or committed, a scratch directory, and a
// repository with an `origin/main`.

use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;

pub mod kept;

use kept::Kept;

// # Panics
//
// Where the fixture cannot be made, which fails the test that asked for it.
#[expect(
    clippy::must_use_candidate,
    reason = "a fixture runs git for what it does; most callers drop what it printed"
)]
pub fn git(dir: &Path, args: &[&str]) -> String {
    // a start that failed for a passing reason (EFAULT under load) is made again
    let done = crate::spawn::output(Command::new("git").arg("-C").arg(dir).args(args)).unwrap();
    assert!(done.status.success(), "git {args:?}: {done:?}");
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

// `git -C dir <args>`, its author and committer fixed and both dates `when`: for a report that reads a commit's time.
//
// # Panics
//
// Where git fails, its arguments named.
#[expect(
    clippy::must_use_candidate,
    reason = "a fixture runs git for what it does; most callers drop what it printed"
)]
pub fn git_at(dir: &Path, when: &str, args: &[&str]) -> String {
    let mut run = Command::new("git");
    run.arg("-C")
        .arg(dir)
        .args(["-c", "user.name=a", "-c", "user.email=a@b"])
        .args(args)
        .env("GIT_AUTHOR_DATE", when)
        .env("GIT_COMMITTER_DATE", when);
    let done = crate::spawn::output(&mut run).unwrap();
    assert!(done.status.success(), "{args:?}");
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

// Writes the tasks of `list`, one box line a task, as the files of the feature directory `d`, in place of those it had
// (`karo_os::testkit::tasks`). An open feature has no `tasks.md`: one is written for a line that is no task's, as a closed feature may
// hold it, and for a list with no task, by which the directory is known for a feature's. A directory whose name has no number holds feature 1's. What the feature's plan said of each task stands after it where that task's section
// belongs ([`plan_files`]).
pub fn task_files(d: &Path, list: impl AsRef<str>) {
    let plan = d.join("plan.md").is_file().then(|| whole_plan(d));
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let numbered = name.starts_with(|c: char| c.is_ascii_digit());
    let _ = std::fs::remove_dir_all(d.join("tasks"));
    let _ = std::fs::remove_file(d.join("tasks.md"));
    for (rel, text) in
        karo_os::testkit::tasks::files(if numbered { &name } else { "1-x" }, list.as_ref())
    {
        put(d, &rel, &text);
    }
    let own = d.join("tasks.md");
    let text = std::fs::read_to_string(&own).unwrap_or_default();
    let bare = text.lines().all(|l| l.is_empty() || l.starts_with('#'));
    if !d.join("tasks").is_dir() && text.is_empty() {
        put(d, "tasks.md", "# Tasks\n");
    } else if d.join("tasks").is_dir() && bare {
        let _ = std::fs::remove_file(own);
    }
    if let Some(plan) = plan {
        plan_files(d, &plan);
    }
}

// The whole plan of the feature directory `d` as every reader has it: plan.md with its parts, and the text of each open task's file.
pub fn whole_plan(d: &Path) -> String {
    karo_records::features::archive::plan_parts::full(d)
}

// Writes `plan`, a whole plan's text, as the feature directory `d` keeps one: each open task's sections in that task's file, in place of
// those it had, and the rest in plan.md. The task files stand already ([`task_files`]).
//
// # Panics
//
// Where a file cannot be read or written, or is no task's: one in a directory whose name has no feature number is not.
pub fn plan_files(d: &Path, plan: impl AsRef<str>) {
    use karo_records::features::{task_file, task_view};
    let plan = plan.as_ref();
    let files = task_view::of_dir(d);
    let places = task_view::sections_of(plan, &files);
    for file in files.iter().filter(|f| f.open) {
        let at = task_view::on_disk(d, file);
        let whole = std::fs::read_to_string(&at).unwrap();
        let (fields, text) = task_file::split(&whole).unwrap();
        let (notes, text) = task_view::notes_of(text.trim_start_matches('\n'));
        // what stands before the task's first heading is its own still, and a reader's heading over it is no section
        let own = text
            .split("\n#")
            .next()
            .unwrap()
            .trim_matches('\n')
            .trim_end();
        let own = if own.starts_with('#') { "" } else { own };
        let over = format!(
            "### {} ({})\n\n{}",
            task_view::own_id(file),
            file.task.as_ref().unwrap().title,
            own.trim()
        );
        let mine = places
            .iter()
            .filter(|(id, _)| task_view::holding(&files, id).is_some_and(|f| f.path == file.path));
        let mine = mine.map(|(_, (a, b))| &plan[*a..*b]);
        let sections: String = mine
            .filter(|s| own.is_empty() || s.trim() != over)
            .collect();
        let gap = if own.is_empty() || sections.is_empty() {
            ""
        } else {
            "\n\n"
        };
        let turned = task_file::written(&fields, &format!("{own}{gap}{sections}"));
        std::fs::write(&at, task_view::with_notes(&turned, notes).unwrap()).unwrap();
    }
    let rest = task_view::apart(plan, &files);
    // a section moved leaves one line end, so the whole reads as it was given where the open tasks stand last and in order
    let rest = if places.is_empty() {
        rest
    } else {
        rest.trim_end().to_owned() + "\n"
    };
    put(d, "plan.md", &rest);
}

// # Panics
//
// Where the fixture cannot be made, which fails the test that asked for it.
pub fn put(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// The open tasks `tasks` of the feature whose directory is `home`, written under `dir` each as its own file, as a filing makes it: a
// task is `T01 [blocking] its title`, its tags the header's fields. It writes over no file. Where there is no task a `tasks.md` is
// written with its heading alone, by which the directory is known for a feature's.
//
// # Panics
//
// Where a file cannot be written, or stands already.
pub fn tasks(dir: &Path, home: &str, tasks: &[&str]) {
    if tasks.is_empty() {
        put(dir, &format!("{home}/tasks.md"), "# Tasks\n");
    }
    for task in tasks {
        let (id, title) = task.split_once(' ').unwrap();
        karo_records::features::task_view::open_new(&dir.join(home), id, title, "Lane").unwrap();
    }
}

// [`tasks`], each finished: its file in the folder `closed` of the feature's tasks.
//
// # Panics
//
// As [`tasks`] does.
pub fn tasks_done(dir: &Path, home: &str, done: &[&str]) {
    tasks(dir, home, done);
    let ids: Vec<&str> = done.iter().filter_map(|t| t.split(' ').next()).collect();
    tick(dir, home, &ids);
}

// The open tasks `ids` of the feature whose directory is `home` finished: each file moved to the folder `closed` beside it, nothing staged.
//
// # Panics
//
// Where one has no open file.
pub fn tick(dir: &Path, home: &str, ids: &[&str]) {
    for id in ids {
        let open = dir.join(task_file(home, id));
        let closed = open
            .with_file_name("closed")
            .join(open.file_name().unwrap());
        std::fs::create_dir_all(closed.parent().unwrap()).unwrap();
        std::fs::rename(open, closed).unwrap();
    }
}

// `text` put at the end of the file of the open task `id` of the feature whose directory is `home`: its section, or a box it holds.
//
// # Panics
//
// Where it has no open file, or it cannot be written.
pub fn task_text(dir: &Path, home: &str, id: &str, text: &str) {
    let rel = task_file(home, id);
    let held = std::fs::read_to_string(dir.join(&rel)).unwrap();
    put(dir, &rel, &format!("{held}\n{text}"));
}

// The path of the open task `id` of the feature whose directory is `home`.
#[must_use]
pub fn task_file(home: &str, id: &str) -> String {
    let name = home.rsplit('/').next().unwrap_or_default();
    format!("{home}/tasks/F{}.{id}.md", karo_text::names::key_of(name))
}

// The tasks of the feature directory `d` written again with `from` made `to` in their list, one box line a task, open and finished: the
// way a test ticks, rewords or withdraws one. A task's own section is not carried.
//
// # Panics
//
// Where the list does not hold `from`.
pub fn relist(d: &Path, from: &str, to: &str) {
    use karo_records::features::task_view::{lines, of_dir};
    let files = of_dir(d);
    let own = std::fs::read_to_string(d.join("tasks.md")).unwrap_or_default();
    let list = own + &lines(&files, true) + &lines(&files, false);
    let list = list.replace("[touches: none] ", "");
    assert!(list.contains(from), "{from}: {list}");
    task_files(d, list.replace(from, to));
}

// The settings folder put back under its old name, as a tree on a base from before the move has it, nothing committed.
//
// # Panics
//
// Where the folder cannot be moved.
pub fn settings_before(dir: &Path) {
    use karo_text::settings_dir::{NEW, OLD};
    std::fs::create_dir_all(dir.join("docs")).unwrap();
    std::fs::rename(dir.join(NEW), dir.join(OLD)).unwrap();
}

// The settings folder moved whole to its new name, a link left at the old one (F503 FR-027), nothing committed.
//
// # Panics
//
// Where the folder cannot be moved.
pub fn settings_moved(dir: &Path) {
    use karo_text::settings_dir::{NEW, OLD};
    std::fs::create_dir_all(dir.join(OLD)).unwrap();
    std::fs::create_dir_all(dir.join(NEW)).unwrap();
    for entry in std::fs::read_dir(dir.join(OLD)).unwrap().flatten() {
        std::fs::rename(entry.path(), dir.join(NEW).join(entry.file_name())).unwrap();
    }
    std::fs::remove_dir(dir.join(OLD)).unwrap();
    std::os::unix::fs::symlink(format!("../{NEW}"), dir.join(OLD)).unwrap();
}

pub fn commit(dir: &Path, rel: &str, text: &str) {
    put(dir, rel, text);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", "c"]);
}

// Every change in `dir` committed with the message `msg`, a commit with none too: the commit.
//
// # Panics
//
// Where git fails.
#[expect(
    clippy::must_use_candidate,
    reason = "a fixture commits for what it does; most callers drop the commit it names"
)]
pub fn commit_all(dir: &Path, msg: &str) -> String {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", msg, "--allow-empty"]);
    git(dir, &["rev-parse", "HEAD"])
}

// A scratch directory of the test, removed when it is dropped.
pub fn scratch(tag: &str) -> karo_os::tempdir::TempDir {
    karo_os::tempdir::TempDir::new(&format!("gate-ci-{tag}"))
}

// `dir` made a repository of `main` with an identity, by git. `maintenance.auto` is off because each commit would start a process
// for it.
fn init(dir: &Path) {
    git(dir, &["init", "-q", "-b", "main"]);
    git(dir, &["config", "user.email", "t@t"]);
    git(dir, &["config", "user.name", "t"]);
    git(dir, &["config", "maintenance.auto", "false"]);
}

// A repository, with `origin/main` at its first commit, and one engine file. Git makes it once in a process; each call writes that one
// again and starts no git.
pub fn repo(tag: &str) -> karo_os::tempdir::TempDir {
    static REPO: LazyLock<Kept> = LazyLock::new(|| {
        Kept::of("kept-repo", |dir| {
            init(dir);
            commit(dir, "map-data/m.py", "x = 1\n");
            git(dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        })
    });
    let dir = scratch(tag);
    REPO.write(&dir);
    dir
}

// `dir` made a repository held in memory by `git init -q <more>`, its files on disk: from here on each `git` this thread starts through
// [`crate::spawn`] is answered from values, with no process, a repository made after it too.
//
// # Panics
//
// Where the repository cannot be made.
pub fn held(dir: &Path, more: &[&str]) {
    let words = [&["init", "-q"], more].concat();
    karo_os::testkit::git::run(&dir.to_string_lossy(), &words);
}

// A scratch directory in no repository, for a test whose code asks git about one: each question is answered from values, as [`held`]'s are,
// that there is none here.
pub fn no_repo(tag: &str) -> karo_os::tempdir::TempDir {
    let dir = scratch(tag);
    held(&dir.join(".held"), &[]);
    dir
}

// [`repo`], held in memory ([`karo_os::testkit::git`]): no process is started for it, nor for what is asked of it through
// [`crate::spawn`].
pub fn held_repo(tag: &str) -> karo_os::tempdir::TempDir {
    let dir = scratch(tag);
    held(&dir, &["-b", "main"]);
    based(&dir);
    dir
}

fn based(dir: &Path) {
    git(dir, &["config", "user.email", "t@t"]);
    git(dir, &["config", "user.name", "t"]);
    commit(dir, "map-data/m.py", "x = 1\n");
    git(dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
}

#[cfg(test)]
mod tests {
    use super::{relist, scratch, task_file, task_files, tasks, tasks_done};

    // Catches a fixture's task the readers would not take for one: each is listed under its id, open or finished, with its tags.
    #[test]
    fn a_fixture_s_tasks_are_read_as_filed_ones() {
        const HOME: &str = "specs/open/features/77-x";
        let dir = scratch("fixture-tasks");
        tasks(&dir, HOME, &["T01 [blocking] the lane is broken", "T02 b"]);
        tasks_done(&dir, HOME, &["T03 c"]);
        let listed = karo_records::features::task_view::of_dir(&dir.join(HOME));
        let lines = |open| karo_records::features::task_view::lines(&listed, open);
        let open = lines(true);
        assert!(open.contains("- [ ] T01 [blocking] "), "{open}");
        assert!(open.contains(" b\n") && !open.contains("T03"), "{open}");
        assert!(lines(false).contains("- [x] T03 "));
        assert!(dir.join(task_file(HOME, "T02")).is_file());
    }

    // Catches a list left standing beside the files made of it, a feature with no sign that it is one, and a rewording that leaves the task's old
    // file, open or finished.
    #[test]
    fn a_list_s_tasks_are_files_alone() {
        let dir = scratch("fixture-list");
        let list = dir.join("77-x/tasks.md");
        let d = dir.join("77-x");
        task_files(&d, "- [ ] T1 a\n- [x] T2 b\n");
        let (open, closed) = (d.join("tasks/F77.T1.md"), d.join("tasks/closed/F77.T1.md"));
        assert!(open.is_file() && d.join("tasks/closed/F77.T2.md").is_file());
        assert!(!list.is_file());
        task_files(&d, "# Tasks\n");
        assert!(list.is_file() && !d.join("tasks").exists());
        task_files(&d, "- [ ] T1 a\n- [x] T2 b\n");
        relist(&d, "- [ ] T1 a", "- [x] T1 a");
        assert!(closed.is_file() && !open.exists());
        assert!(d.join("tasks/closed/F77.T2.md").is_file());
        // a directory with no number holds feature 1's
        task_files(&dir.join("own"), "# Tasks\n\n- [ ] T3 c\n- [ ] GM review\n");
        assert!(dir.join("own/tasks/F1.T3.md").is_file());
        assert_eq!(
            std::fs::read_to_string(dir.join("own/tasks.md")).unwrap(),
            "# Tasks\n\n- [ ] GM review\n"
        );
    }

    #[test]
    #[should_panic(expected = "- [ ] T9: ")]
    fn a_rewording_of_a_task_the_list_has_not_is_a_failure() {
        let dir = scratch("fixture-relist");
        task_files(&dir.join("77-x"), "- [ ] T1 a\n");
        relist(&dir.join("77-x"), "- [ ] T9", "- [x] T9");
    }
}
