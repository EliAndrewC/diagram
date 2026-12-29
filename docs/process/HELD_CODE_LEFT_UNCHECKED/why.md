Every change of the tooling once paid to compile and test code that nobody was working on.

- `held_code_left_out` and `held_steps_skipped`: a crate that no other builds on can be left out and break no other build. The cost
  accepted: a change that breaks the part through a crate they share is found only when the switch goes back on, and mended then.
- `shared_code_kept`: the other work would stop without it.
- `text_still_checked`: other work goes on editing comments there, to cite its decisions, and these checks build nothing.
- `skip_named`: a green check would else be read as covering the part on hold.
- `no_record_is_on`: every check then runs whole; no source says why.
