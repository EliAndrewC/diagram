There are times when what reaches `main` matters little and the machine is better spent elsewhere, while work must still reach `develop`.
Such times recur, so validation is stopped and started by itself.

- `landing_tier_stopped`: the step of the lane's runner returns at once. It does not even write that it declines to form a batch, since
  that line would wake the session over a stop that was meant. The switch reaches the lane's runner alone: a `make land` run by hand
  does not ask it, and no source says whether that was meant.
- `batch_parked`: the batch keeps what it has already done. A gate attempt already running when the switch goes off is not cut: the
  runner reads the switch between its steps, and the gate and the push are one step. An attempt that passes therefore still lands its
  batch on `main`. One that fails leaves the batch parked, its fix-up not started until the switch is on. To stop an attempt at once:
  `make lane-stop NOW=1 TIER=lane`, then `make lane-start TIER=lane`, which leaves the batch parked and starts builders again.
- `rest_goes_on`: this is the purpose of the switch. It holds whichever runner starts the builders.
- `no_stall_said`: a stop someone chose is not a fault. A parked batch writes nothing, which the watch would else read as a runner that
  hangs. The silence covers an attempt still running at the switch too, so one that hangs then goes unsaid until the switch is on: a
  known gap, filed. The wait for a hand-in is the one that holds the session's turn: at `on` it lasts until `main` holds the hand-in, and
  at `off`, where `main` does not move, it would never end, so `develop` ends it.
- `switch_said`: a `main` that stands still looks the same whether validation is off or broken, so the line says which. The heartbeat's
  line and the Stop's line on a waiting hand-in name the switch too. The watchdog only passes over the parked batch, and names the switch
  where the status line or the tree of validation disagrees with it. No source says why the watchdog stops there.
- `on_by_default`: no source says why an unread record counts as `on`.
