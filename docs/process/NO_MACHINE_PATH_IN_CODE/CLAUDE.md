Code asks where it is, and writes out no path or value of one machine

- `root_asked_of_git`: the repository's root is asked of git, never written out.
- `no_machine_constant`: no other constant in shipped code holds only on one machine, and no bare string stands where a named constant
  should.

**Asked, not refused**, so there is no escape:

- `constant_questioned`: question 3 of `docs/process/rust-code.md` asks it of new code. The root is still written out in places, for one in
  `rust/guard/shared/text/src/layout.rs`; that is no model for new code.
