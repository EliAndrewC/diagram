Code that talks to an outside service is tested on real responses, saved

- `real_responses_saved`: code at an outside boundary (an HTTP client, a browser session, an API call, files read from another's
  service) is tested on responses that service really gave, not on a mock of the transport.
- `kept_beside_tests`: they are kept in a `fixtures/` folder beside the tests that read them.

**Asked, not refused**, so there is no escape:

- `boundary_questioned`: question 2 of `docs/process/rust-code.md` asks it of new code at such a boundary.

A program of our own machine, git or `make`, is no outside service: `docs/process/TESTS_DECIDE_ON_VALUES/`.
