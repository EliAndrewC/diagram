# Feature 509: the comments in the Rust code, second part - 505's overflow at its task cap

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-23

**Status**: Open

**Affects**: tooling

**Approved**: overflow of 505 (the GM, 2026-12-18)

**Predecessors**: 505 (the comments in the Rust code), at its task cap.

**Input**: 505's request, whole; this feature's `request.md` cites it and does not copy it, and holds no words of the GM's. CHOICE: that 509
is 505's successor and that 505 stays open until its own tasks are done, nothing moved from it.

## Why

The GM asked that the comments of the Rust code be gone through, "literally all of it, just going file by file" (505's request,
2026-12-22), and to "just proceed with the rest of the rollout" after the trial. The rest is packed as 121 batches (505's plan, D8), and 505, which may
hold 99 tasks, takes 87 of them (observed 2026-12-23, method: the rows of the two batch lists). The other 34 are here.

## Scope

In: the batches 505 cannot file, each worked as a batch of 505 is.

Out: 505's own batches; anything 505's spec puts out of scope.

## User Scenarios & Testing

### User Story 1 - 505's work is finished here (Priority: P1)

Someone who opens any Rust file of ours, one of these batches' files included, reads comments that follow 505's standard.

**Independent Test**: any one batch, landed, is read against 505's standard, whether or not another is done.

**Acceptance Scenarios**:

1. **Given** a batch of this feature, **When** it lands, **Then** it meets every requirement 505's spec makes of a batch.
2. **Given** every other batch of 505 and 509 landed, **When** the last one here lands, **Then** every `.rs` file of 505's FR-001 is named as
   read in a record of one of the two.

### Edge Cases

- A batch that leaves files its builder could not hold: the last batch takes them up (505's plan, D8).
- 509 reaching the cap itself: it is left open as 505 is, and a successor takes the rest.

## Requirements

- **FR-001**: Each task here is a batch under 505's spec - its standard, S1 to S16, its marker table and its requirements - and 505's plan, D1 to
  D8; this spec adds none and loosens none. Its files are its row of this feature's `batch-files.tsv`, and its record is this feature's
  `batches/T<nn>.md`.
- **FR-002**: The last batch, T34, is held until every other batch of 505 and 509 has landed: by its box line for 509's own, and for 505's by a
  queue entry of 509 that names each one still open, as `505:T<n>`. The coordinating session writes that entry before any batch of 509 is
  handed out, since `make queue-add` runs in its tree alone. T34 reads its own files and every one no record of
  the two names as done, and so closes FR-001 and SC-006 of 505. What its builder cannot hold goes to further batches of 509, and the last
  of those closes the two in its place (505's plan, D8).
- **FR-003**: No task is moved from 505 to 509. Each closes when its own tasks are ticked or withdrawn.

## Success Criteria

- **SC-001** (FR-001): Each batch here meets 505's SC-002 to SC-005.
- **SC-002** (FR-002): A command that compares the records of 505 and 509 with `git ls-files` finds every `.rs` file of 505's FR-001 named as read, none only
  named as left.
- **SC-003** (FR-003): No row of `specs/task-map.tsv` moves a task from 505 to 509.

## Review history

- 2026-12-23, round 1: CHANGES REQUIRED, 1 item (T34's wait on 505), applied; round 2: FAITHFUL. The plan review then found T34 could close with files left; SC-002 and FR-002 mended; round 3: FAITHFUL.
