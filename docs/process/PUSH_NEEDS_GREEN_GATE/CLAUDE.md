A push to main carries only code that a green gate has seen

- `stamped_on_green`: a gate that goes green keeps a stamp of what it ran over, an area at a time. A red one keeps none,
  nor does a `make hooks-test` whose hook paths changed while it ran: run it again. A `make done` told to keep checks across a
  fix-up is green for its own attempt of the lane alone: any other run gates again.
- `too_fast_refused`: `make done` records no green, and stamps nothing it did not find verified, where it is a dry run (`make -n`) or
  ended too soon to have done its work: under 5 s, or, for a run that reuses no result, under 10% of its pinned baseline. No escape:
  run the gate for real.
- `floor_tried_on_record`: `make static` fails where that floor would pass either of the two dry runs once recorded green, or where
  any other green run on record that reused nothing took under 2% of its day's median. Look at the run it names.
- `unstamped_refused`: the push refuses each area whose files changed since `origin/main` with no stamp of their content. Run the gate
  it names, then push again: `make done` for engine code, `make hooks-test` for the guards and their tools, `make page-check` for
  the page's assets.
- `ungated_owes_nothing`: a change to docs, specs, research or `tests/` outside the hook suites owes no stamp. Markdown under
  `scripts/` is no doc here: it owes `make hooks-test`.
- `stamp_escape`: `GATE_STAMP_OK="<reason>"` on `scripts/sync-with-main.sh done` lets one push by unstamped, and is logged. It is for
  code whose green gate the stamp cannot show, and for an expedite the GM called.
- `comments_move_nothing`: Rust is stamped by its code, so an edit of a comment or of layout owes no new gate. Any other file is stamped
  by its bytes.
- `hooks_test_skipped`: `make done` and `make land` skip `make hooks-test` while no hook path has changed since a green one.
- `one_hooks_stamp`: a green `make hooks-test` in one tree counts in every tree of the same content.
- `green_keys_kept`: an area keeps the stamps of its last 6 green contents (a GUESS).
- `landing_runs_named`: `make land` runs each gate the refusal names, then asks again.
- `skip_key_never_owed`: a stamp kept only so that a gate can skip a step is never asked for at the push.
- `hash_tested_first`: the push tests the stamp's own hash before it trusts it.
