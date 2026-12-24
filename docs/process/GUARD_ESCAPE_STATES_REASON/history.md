## An escape is a use of the token, not a mention (169 T02 to T05, 2026-08-30)

- **Weighed**: each guard finding its token anywhere in the command, against one shared reader that knows a use. A search for
  `MEASURE_OK` was logged as an escape and cleared the guard's state, and all six escapes then on record for that guard were mentions
  (169 research R1).
- **Taken**: `used_not_mentioned`. `why.md` has the reasons.
- **Taken**: `prompt_excepted`, for the prompt of a paired review. The review of 169's spec accepted it as a true exception, with the
  false pass it allows stated.
- **Reopens**: a mention that opened a guard or cleared its state, once.

## An escape owes a reason, and its record (170 T02 to T05, 2026-08-30)

- **Weighed**: some escapes passing unrecorded and unexplained, against a reason and a record for every one. The GM asked for the
  second, so that it can be told later whether an escape is abused or used as meant: `specs/170-escapes-with-reasons/request.md`.
- **Taken**: `reason_floor` and `escape_recorded`, for command, edit, environment and `make` tokens alike, and for the prompt that
  `prompt_excepted` covers.
- **Rejected**: a floor of 15 characters, the first draft's. It would refuse `CI is down`, ten characters and a good reason, and it was
  justified by a rule already retired (170 FR-001).
- **Rejected**: checking the record token by token. `GUARD_EDIT_OK` was let through in two places and recorded in one, so such a check
  would have passed (170 FR-002).
- **Reopens**: reasons that meet the floor and say nothing, in more than 5 of the last 50 landed tasks (a GUESS), bounded from above,
  each such escape taken as a task of its own.
- **Measurements**:
  - `measurements/results/2026-12-24T08-36-46Z/`: 27,939 escapes from 2026-11-24 to 2026-12-24, and 1,271 tokens refused for want of a
    reason, 1,195 of them `APPROACH_WHY`, whose rows are a test's. The log holds other tests' rows too, so each count is a bound from
    above.

## The escape written before a search (490 T58, 2026-12-18)

- **Weighed**: a refusal printed `PLAN_READ_OK="<reason>"` as its escape, and the same command with it was refused again, since the
  reader dropped everything in a search. Either the reader keeps an assignment that stands before the search, or the refusal prints
  the trailing form.
- **Taken**: the reader, under `used_not_mentioned`: it is shared, so the printed form works before a search for every guard.
- **Rejected**: changing the refusal, which would have mended that one message.
- **Reopens**: an escape typed as a refusal prints it and refused again, once.

## The bypasses read at a feature's close (the GM, 2026-08-24; 496 T09, 2026-12-19)

- **Weighed**: when Spec Kit was retired, whether this rule of the GM's was still wanted. It stood in the constitution and in one
  unused template, both being deleted, and nothing asked for it (row VI-19 of 496's inventory).
- **Taken**: `record_read_at_close`, moved to this decision because it owns the record.
- **Reopens**: a diagram feature closed with an unjustified escape in its span that nobody remarked on, once.

## The code short of the decision (522 T58, 2026-12-24)

- **Weighed**: at the conversion, whether to write down what the code does or what was decided, where `why.md` found them to differ.
- **Taken**: the decision stands under `reason_floor`, `escape_recorded` and `used_not_mentioned`, and the differences are faults of the
  code. 522 T59 holds the token read inside a longer one, and 516 T47 holds `ESCALATION_OK`. The rest stand in 522 T58's report to be filed,
  since 522 had reached its cap of tasks.
- **Reopens**: a ruling that one of these escapes needs less than the others.
