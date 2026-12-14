# `rust/gate/crates/owed/` - the `owed` crate

This crate's rows of the gate's module table, split out of `rust/gate/CLAUDE.md` (477 T110) so a session working in one
crate loads its own entries alone. The index - every crate, what each builds on, how the binary and its checks are put
together - stays `rust/gate/CLAUDE.md`; a path a row names bare is under this crate's `src/` unless it says otherwise.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `owed` | `record record-owed`, `modal-owed` (`--ids`, every modal's ids and fingerprints, T149), `translation-owed`, `modal-triage` (`record/owed.rs`, `owed/answers.rs`, `modals.rs`, `translation.rs`, `triage.rs`, T87; `modals.rs` enumerates the `registry` crate's kinds since T149, where it lexed the Python classes); | core, research, registry |
|  | `record entry-owed` (`entry.rs`, `scripts/record/entry_owed.py` ported by T149, the entry-drift family `record-owed` asks in process); the leaves (`leaves.rs`: `edit-route`, `moved-only`, `americanize`; `fragments_for` in process, its verb `record fragments` left with `scripts/record_door.py`, T149); |  |
|  | `reply.rs` (re-exported from `answers`): `reply_text`, a report or a transcript's last reply (`apply_edits.reply_of`, T145); |  |
|  | `modals/refs.rs`, a pop-up's Guesses as its reader meets them, each `{NNNN#id}` filled from its tag, which is what owes its checks, and a page's item tags out of its fingerprint (451 T192) |  |
|  | `record/owed/at_develop.rs` (477 T127): `record-owed --unanswered` (the record gate's mode) marks each unit answered only at `refs/heads/develop`'s content, which differs, and says so on its second line - `core`'s `record::units::AT_DEVELOP`, then the question pages that differ from develop - the line a refusal's row keeps, which the lane's `runner/run/unowned.rs` reads to end the batch |  |
|  | `record/translation/answered.rs` (454 T15): `translation-owed` also owes a pair the merge base holds where its unit's answers are all at other words than its note's now and the latest commit at answered words (found by fingerprint, one `git log` for every such unit) held no such pair in that notes file |  |
|  | `record/translation.rs`'s `new_in` (477 T533): a quotation is owed at each place (its question's stem, its note's key, its words) the merge base does not hold, a copy from another note included; a gloss is owed once across the record |  |
|  | `record/owed/ruled.rs` (477 T534): `record-owed --ruled-since <epoch>`, a page-session queue's end - each unit a round-arbiter ACCEPT noted since (a round's its unit, an ask's each round trigger it names in full) closed, answered as `make record-checked REASON=` does where it is owed, held an earlier answer and its question is unedited since the ruling; the rest said |  |
