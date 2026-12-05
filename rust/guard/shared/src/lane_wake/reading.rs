//! ONE READING OF THE LANE A STOP (feature 470 T141): the lane's log and the hand-ins waiting on it, each read at its first use and
//! kept for the rest of the Stop. WHY: the pool-idle Stop's lane and hold rules asked the owed dispatch ([`super::owed`]), the
//! heartbeat's stall ([`super::heartbeat`]), what the lane holds ([`super::holds`]) and the standing hold
//! ([`crate::lane_hold::standing`]) one after another, and each parsed the lane's log (9,677 lines on 2026-12-05) and the pool's log
//! again: 6 parses of the one and 3 of the other where a stall and a hold stood, 424M of a 1.08G-instruction Stop with neither
//! (callgrind, 2026-12-05). A reading is a Stop's alone: a long-lived process makes a new one, so nothing it keeps grows stale.

use std::cell::OnceCell;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{dir, FILE};
use crate::lane_log::{lines_of, HandIn};

/// The lane under one git common directory, read once: its log and its waiting hand-ins, each at its first use.
#[derive(Debug)]
pub struct Reading {
    common: PathBuf,
    lane: OnceCell<Vec<Value>>,
    waiting: OnceCell<Vec<HandIn>>,
}

impl Reading {
    /// The reading of the lane under the git common directory `common`; nothing is read until asked.
    #[must_use]
    pub fn new(common: PathBuf) -> Self {
        Self {
            common,
            lane: OnceCell::new(),
            waiting: OnceCell::new(),
        }
    }

    /// The git common directory read.
    #[must_use]
    pub fn common(&self) -> &Path {
        &self.common
    }

    /// The lane's log, parsed at the first ask.
    #[must_use]
    pub fn lane(&self) -> &[Value] {
        self.lane
            .get_or_init(|| lines_of(&dir(&self.common).join(FILE)))
    }

    /// The hand-ins waiting on the lane, `origin/main` not asked ([`super::waiting`]), assembled at the first ask.
    #[must_use]
    pub fn waiting(&self) -> &[HandIn] {
        self.waiting
            .get_or_init(|| super::waiting(&self.common, self.lane()))
    }
}
