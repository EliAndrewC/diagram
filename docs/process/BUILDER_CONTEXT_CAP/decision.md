# BUILDER_CONTEXT_CAP: a builder's context is capped, with a wrap-up band to a ceiling past it

## The decision

A builder whose context passes the cap has its next tool call refused, so its work goes to a fresh builder rather than run on in a long context: the 2026-11-25 decision measured time a wash from 300k to 800k and tokens favoring the handoff, and 472 T01 (e) found per-call speed flat by context. Past the cap a wrap-up band to its ceiling lets the builder run its stop point's own steps and write its handoff, never new code (451 T417). The cap's value is shared with the idle check, which tells a capped builder's wake from a stalled one's (451 T193).

## Its knobs

| knob (where) | value | label | the data that retunes it |
|---|---|---|---|
| `CONTEXT_CAP_TOKENS` (guard `guards/context_cap_hooks.rs`, shared `context.rs` `CAP_TOKENS`) | 300,000 tokens | MEASURED (472 T01, T18) | builders' per-call speed and handoff cost by context: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-01/472-t01-close/results.md` (e), `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-11-25/ctxcap/` |
| `WRAP_UP_CEILING_TOKENS` (guard `guards/context_cap_hooks/band.rs` `CEILING_TOKENS`) | 340,000 tokens | GUESS (451 T417) | the context builders reach in the band before their stop point's steps end; the falsifier of `docs/process/audits/builders-context-cap.md` |
