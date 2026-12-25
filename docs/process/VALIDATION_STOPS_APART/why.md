There are times when what reaches `main` matters little and the machine is better spent elsewhere, while work must still reach
`develop`. The GM met one, expected more, and asked that validation be stopped and started by itself. When this was built the lane's one
runner both validated and started the builders, so a hold, the stop there was, would have stopped the builders too.

- `landing_tier_stopped`: the step of the lane's runner returns at once. It does not even write that it declines to form a batch, since
  that line would wake the session over a stop that was meant. The switch reaches the lane's runner alone: a `make land` run by hand
  does not ask it, and no source says whether that was meant.
- `batch_parked`: the batch keeps what it has already done. A gate attempt already running when the switch goes off is not cut: the
  runner reads the switch between its steps.
- `rest_goes_on`: this is the purpose of the switch. It holds whichever runner starts the builders.
- `no_stall_said`: a stop someone chose is not a fault. A parked batch writes nothing, which the watch would else read as a runner that
  hangs. The silence covers an attempt still running at the switch too, so one that hangs then goes unsaid until the switch is on: a
  known gap, filed.
- `switch_said`: a `main` that stands still looks the same whether validation is off or broken, so the line says which.

A record that cannot be read counts as `on`; no source says why.
