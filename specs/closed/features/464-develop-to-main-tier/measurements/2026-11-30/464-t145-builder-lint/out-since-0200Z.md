# window 2026-11-30T02:00:00Z .. the logs end: 1202 lint lines (one a crate a run)

## 1. lint runs and machine minutes, by where they ran
| where | runs | red | minutes | mean s/run |
|---|---:|---:|---:|---:|
| builder trees | 317 | 93 | 167.1 | 31.6 |
| check tier | 217 | 4 | 57.7 | 15.9 |
| land tier | 668 | 241 | 169.7 | 15.2 |

builder-tree minutes by make target: builder-checks 141.9, crate-checks 10.8, closing-checks 6.9, rust-lint 4.7, static 1.7, check-tier 1.2
builder reds: red-to-next-lint-line seconds 425.9 min booked (4 past the 3600s cap, 3 with no later line)

## 2. builder hand-ins (builder-pool.log `done` with a commit; repairs and fix-ups included)
- hand-ins: 106; linted in the builder: 65; not linted: 41
- red lint lines inside linted spans set aside as inherited base debt: 39 (in 7 hand-ins)
- of the linted, a red lint line of its OWN at some point (what the tier would have ejected): 23 (35%)
- of those, every lint machine-applicable (clippy --fix clears it at the tier): 5; left red after --fix (an ejection): 18
- of the not linted, touching rust/**/*.rs: 32; of the linted: 62
- of the not linted, ejected at the tier on lint: 3 (464 T104, 464 T122,T109, 461 T234,T200)
- of the linted, ejected at the tier on lint anyway: 0
- lint machine minutes inside hand-in spans: 155.1 over 287 runs

| hand-in | tree | kind | repair of | span min | lint runs | lint min | inherited reds | own red runs | lints its reds named | --fix clears | tier eject |
|---|---|---|---|---:|---:|---:|---:|---:|---|---|---|
| 461 T203,T191 | diagram-backlog-b2 | fix |  | 39.2 | 7 | 2.3 | 0 | 5 | too_many_lines - | no | lane-39 |
| 464 T103 | diagram-backlog-b1 | fix |  | 30.9 | 16 | 4.0 | 8 | 4 | allow_attributes_without_reason -, case_sensitive_file_extension_comparisons - | no |  |
| 464 T131 | diagram-backlog-t271 | fix |  | 45.1 | 13 | 8.0 | 0 | 4 | similar_names -, (no lint named) x2 | no |  |
| 461 T240,T193 | diagram-backlog-t270 | fix |  | 17.4 | 5 | 0.8 | 0 | 3 | items_after_statements -, too_many_lines -, type_complexity - | no |  |
| 461 T225 | diagram-backlog-t271 | fix |  | 23.0 | 4 | 1.8 | 0 | 2 | match_on_vec_items - | no |  |
| 461 T236 | diagram-backlog-b1 | build-half |  | 25.4 | 6 | 2.0 | 0 | 2 | assigning_clones - | no |  |
| 464 T124 | diagram-backlog-t270 | fix |  | 27.4 | 7 | 3.9 | 0 | 2 | too_many_lines - | no | check-266 |
| 464 T129 | diagram-backlog-b1 | fix |  | 38.6 | 10 | 7.0 | 0 | 2 | needless_pass_by_value - | no | lane-41 |
| 464 T97 | diagram-backlog-t270 | closing-half |  | 37.7 | 44 | 10.5 | 11 | 2 | assertions_on_constants -, cast_possible_truncation -, cast_sign_loss -, doc_lazy_continuation M, doc_markdown M, items_after_statements -, large_enum_variant -, match_same_arms -, similar_names -, too_many_lines -, zombie_processes - | no |  |
| 461 T192 | diagram-backlog-b1 | fix |  | 17.6 | 2 | 2.9 | 0 | 1 | similar_names - | no |  |
| 461 T203,T191 | diagram-backlog-b1 | fix | r73 | 32.7 | 5 | 4.8 | 0 | 1 | similar_names - | no |  |
| 461 T209,T196 | diagram-backlog-b2 | fix |  | 14.5 | 2 | 1.2 | 0 | 1 | doc_lazy_continuation M, float_cmp - | no |  |
| 461 T231,T230 | diagram-backlog-t270 | fix |  | 25.6 | 3 | 1.0 | 0 | 1 | cast_possible_truncation -, too_many_lines - | no |  |
| 461 T232 | diagram-backlog-t271 | fix |  | 28.7 | 3 | 2.0 | 0 | 1 | format_push_string - | no |  |
| 461 T244 | diagram-backlog-t270 | fix |  | 14.7 | 3 | 2.0 | 0 | 1 | allow_attributes_without_reason - | no |  |
| 461 T247,T246 | diagram-backlog-t269 | fix |  | 23.8 | 5 | 1.8 | 0 | 1 | needless_continue - | no |  |
| 464 T101 | diagram-backlog-t271 | fix |  | 30.5 | 16 | 6.6 | 13 | 1 | cast_possible_truncation -, cast_sign_loss -, doc_lazy_continuation M, doc_markdown M, match_same_arms - | no |  |
| 464 T117,T116 | diagram-backlog-b1 | fix |  | 13.4 | 2 | 4.3 | 0 | 1 | doc_markdown M | yes |  |
| 464 T118,T119 | diagram-backlog-b2 | fix |  | 17.7 | 2 | 4.1 | 0 | 1 | unnested_or_patterns M | yes |  |
| 464 T128 | diagram-backlog-t271 | fix |  | 15.8 | 2 | 3.2 | 0 | 1 | explicit_auto_deref M | yes |  |
| 464 T129 | diagram-backlog-b1 | fix | r77 | 22.5 | 9 | 1.9 | 0 | 1 | (no lint named) x1 | no |  |
| 464 T134 | diagram-backlog-t269 | fix |  | 16.4 | 2 | 3.0 | 0 | 1 | similar_names - | no |  |
| 464 T139 | diagram-backlog-t270 | fix |  | 11.6 | 3 | 0.5 | 0 | 1 | redundant_closure_for_method_calls M | yes |  |
| 464 T143 | diagram-backlog-b1 | fix |  | 8.3 | 2 | 0.4 | 0 | 1 | doc_markdown M | yes |  |
| 461 T234,T200 | diagram-backlog-t270 | fix |  | 36.1 | 0 | 0.0 | 0 | 0 |  |  | check-260 (lint) |
| 461 T234,T200 | diagram-backlog-t271 | fix | r69 | 9.7 | 4 | 2.6 | 2 | 0 |  |  |  |
| 461 T241,T201 | diagram-backlog-t271 | fix |  | 13.0 | 4 | 1.5 | 2 | 0 |  |  | lane-39 |
| 464 T104 | diagram-backlog-t271 | fix |  | 10.3 | 0 | 0.0 | 0 | 0 |  |  | check-235 (lint) |
| 464 T113 | diagram-backlog-t271 | fix |  | 9.6 | 3 | 1.0 | 2 | 0 |  |  |  |
| 464 T122,T109 | diagram-backlog-b2 | fix |  | 12.1 | 0 | 0.0 | 0 | 0 |  |  | check-254 (lint) |
| 464 T58 | diagram-backlog-b2 | fix |  | 17.0 | 1 | 1.8 | 1 | 0 |  |  |  |

(hand-ins with no red and no lint ejection not listed)

## 3. the lints builder trees' OWN reds named (inherited debt set aside) (red lines naming it), with clippy 1.87's declared Applicability
| lint | red lines | applicability |
|---|---:|---|
| too_many_lines | 11 | Unspecified |
| similar_names | 8 | Unspecified |
| doc_markdown | 7 | MachineApplicable |
| doc_lazy_continuation | 5 | MachineApplicable |
| cast_possible_truncation | 4 | Unspecified |
| match_same_arms | 4 | MaybeIncorrect |
| allow_attributes_without_reason | 4 | Unspecified |
| needless_pass_by_value | 4 | MaybeIncorrect |
| cast_sign_loss | 3 | Unspecified |
| (no lint named) | 3 | - |
| items_after_statements | 2 | Unspecified |
| large_enum_variant | 2 | MaybeIncorrect |
| format_push_string | 2 | Unspecified |
| match_on_vec_items | 2 | MaybeIncorrect |
| assigning_clones | 2 | Unspecified |
| type_complexity | 2 | Unspecified |
| assertions_on_constants | 1 | Unspecified |
| zombie_processes | 1 | MaybeIncorrect |
| case_sensitive_file_extension_comparisons | 1 | MaybeIncorrect |
| unnested_or_patterns | 1 | MachineApplicable |
| float_cmp | 1 | HasPlaceholders |
| explicit_auto_deref | 1 | MachineApplicable |
| redundant_closure_for_method_calls | 1 | MachineApplicable |
| needless_continue | 1 | Unspecified |

machine-applicable share of the lint names on builder reds: 15/73

## 4. lint ejections at the tiers and what each cost (repairs.jsonl, builder-pool.log)
| repair | tasks | kind | units | repair builder min | eject to re-hand min |
|---|---|---|---|---:|---:|
| r61 | 464:T81 461:T219 | fixup | rust/gate/crates/measure lint, rust/gate/crates/task lint | 11.1 | 19.7 |
| r65 | T104 | fix | rust/guard lint | 2.2 | 8.8 |
| r67 | T122 T109 | fix | rust/gate/crates/task lint | 3.1 | 12.3 |
| r69 | T234 T200 | fix | rust/gate/crates/task lint, rust/guard/shared lint | 9.7 | 14.4 |

repair builder minutes: sum 26.1, median 6.4
check-tier runs: 142, mean 3.1 min, median 1.5 min

## 5. the two sides over this window (machine minutes)
- ON (today): builder lint minutes in hand-in spans 155.1 (2.39 a linted hand-in)
- OFF, the task line's rule (each ejection costs a repair builder 6.4 + one tier run 3.1; each --fix-cleared red a fix pass ~0.5): 18 x 9.5 + 5 x 0.5 = 174.4
- OFF, crediting the fix the original builder no longer makes (its red-to-next minutes, 18.5 a red hand-in): 59.3
- OFF adds to each ejected change's landing the eject-to-re-hand wall (section 4), 18 times
check-tier lint: median 8.0 s a crate line, mean 15.9 s
