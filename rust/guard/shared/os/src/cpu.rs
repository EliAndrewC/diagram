// The processor seconds a step took, beside its span by the clock: on a loaded machine the clock says how long a step waited for its turn
// as much as what it did. They are this process's own and those of each child it has waited for, so a step is told right where no
// other runs beside it in the process.

use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::SystemTime;

// The seconds spent at the start of each step that asked for them, by its start on the wall clock.
static STARTS: Mutex<Vec<(SystemTime, f64)>> = Mutex::new(Vec::new());

// The kernel's clock ticks a second, as `/proc` counts them on every Linux.
// PROCESS: NONE - the kernel's own unit, no process decision lies behind it.
const TICKS: f64 = 100.0;

// What `stat`, a `/proc/<pid>/stat`, has spent: user and system time, its own and its waited children's.
fn spent(stat: &Path) -> Option<f64> {
    let text = std::fs::read_to_string(stat).ok()?;
    // the name before the last `)` may hold spaces
    let fields = text.rsplit(')').next()?.split_whitespace();
    let ticks: Vec<f64> = fields.skip(11).take(4).flat_map(str::parse).collect();
    (ticks.len() == 4).then(|| ticks.iter().sum::<f64>() / TICKS)
}

// A step's start: `SystemTime::now()`, with what the process had spent read beside it.
#[must_use]
pub fn began() -> SystemTime {
    let wall = SystemTime::now();
    let spent = spent(Path::new("/proc/self/stat"));
    let mut starts = STARTS.lock().unwrap_or_else(PoisonError::into_inner);
    starts.extend(spent.map(|s| (wall, s)));
    wall
}

// The processor seconds spent since a start that [`began`] gave, to the hundredth; none for a start that is not one of its own.
#[must_use]
pub fn since(from: SystemTime) -> Option<f64> {
    let now = spent(Path::new("/proc/self/stat"))?;
    let starts = STARTS.lock().unwrap_or_else(PoisonError::into_inner);
    let (_, then) = starts.iter().rev().find(|(wall, _)| *wall == from)?;
    Some(((now - then) * TICKS).round() / TICKS)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Would catch a field read one off, a name holding a space or `)` shifting them, and a file that is no such line given a figure.
    #[test]
    fn the_four_times_are_summed_whatever_the_name() {
        let dir = crate::tempdir::TempDir::new("os-cpu");
        let at = dir.join("stat");
        let line = "7 (a b) c) S 1 2 3 4 5 6 7 8 9 10 150 50 200 100 20 0 1\n";
        std::fs::write(&at, line).unwrap();
        assert_eq!(spent(&at), Some(5.0));
        std::fs::write(&at, "7 (a) S 1 2 3\n").unwrap();
        assert_eq!(spent(&at), None);
        assert_eq!(spent(&dir.join("none")), None);
    }

    // Would catch a step's children left out, and a start nothing was read for given a figure.
    #[test]
    fn a_step_is_told_what_it_and_its_children_spent() {
        let from = began();
        let mut child = std::process::Command::new("sh");
        child.args(["-c", "i=0; while [ $i -lt 200000 ]; do i=$((i+1)); done"]);
        assert!(crate::spawn::output(&mut child).unwrap().status.success());
        let told = since(from).unwrap();
        assert!(told > 0.0, "{told}");
        assert_eq!(since(from - std::time::Duration::from_secs(1)), None);
    }
}
