#!/usr/bin/env bash
# 484 T01 (plan D2): the pass's tokens spent so far - its transcript's assistant records folded by message id,
# each usage field's largest value taken (as fold_usage in rust/gate/crates/trials/src/measure/model_trial.rs),
# input + cache_creation_input + cache_read_input + output summed (spec US1 scenario 4's count).
# Usage: spent.sh <transcript.jsonl>
jq -s '
  [ .[] | select(.type=="assistant" and .message.usage != null)
        | {id: .message.id, u: .message.usage} ]
  | group_by(.id)
  | map({ i: (map(.u.input_tokens // 0) | max),
          cc: (map(.u.cache_creation_input_tokens // 0) | max),
          cr: (map(.u.cache_read_input_tokens // 0) | max),
          o: (map(.u.output_tokens // 0) | max) })
  | {calls: length, input: (map(.i)|add), cache_creation: (map(.cc)|add), cache_read: (map(.cr)|add), output: (map(.o)|add)}
  | . + {total: (.input + .cache_creation + .cache_read + .output)}' "$1"
