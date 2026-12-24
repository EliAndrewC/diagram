// A test's own clock, sleeps and processes, in force on its thread while its [`Host`] stands.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use l7r_base::tempdir::TempDir;

// The most sleeps a described host gives, so that a command whose line never comes fails and does not spin.
// PROCESS: NONE: a bound of the tests alone.
const SLEEPS: usize = 1000;

struct Described {
    proc: TempDir,
    slept: f64,
    sleeps: usize,
    // run at each sleep with its count
    step: Rc<dyn Fn(usize)>,
}

std::thread_local! {
    static IN_FORCE: RefCell<Option<Described>> = const { RefCell::new(None) };
}

// The described host; dropped, the real one is read again.
pub struct Host;

impl Drop for Host {
    fn drop(&mut self) {
        IN_FORCE.take();
    }
}

impl Host {
    // The described `/proc`.
    pub fn proc(&self) -> PathBuf {
        proc().unwrap()
    }
}

// A host with no process, `step` run at each sleep with its count.
pub fn host(step: impl Fn(usize) + 'static) -> Host {
    IN_FORCE.set(Some(Described {
        proc: TempDir::new("lane-watch-proc"),
        slept: 0.0,
        sleeps: 0,
        step: Rc::new(step),
    }));
    Host
}

pub(super) fn slept() -> f64 {
    IN_FORCE.with_borrow(|d| d.as_ref().map_or(0.0, |d| d.slept))
}

pub(super) fn proc() -> Option<PathBuf> {
    IN_FORCE.with_borrow(|d| d.as_ref().map(|d| d.proc.path().to_path_buf()))
}

// Sleeps `s` seconds of the described clock, where one is in force.
pub(super) fn sleeps(s: f64) -> bool {
    let next = IN_FORCE.with_borrow_mut(|d| {
        let d = d.as_mut()?;
        d.slept += s;
        d.sleeps += 1;
        Some((d.sleeps, Rc::clone(&d.step)))
    });
    let Some((n, step)) = next else {
        return false;
    };
    assert!(n <= SLEEPS, "{n} sleeps and no line came");
    step(n);
    true
}
