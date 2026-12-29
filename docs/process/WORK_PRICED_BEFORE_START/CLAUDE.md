A feature's price in points of the week is told to the GM before it starts, and its spend is held to that price

A point is one percent of the week's usage. The price covers the feature and what comes of it: tasks added later, its successors, repairs
and follow-ups. The coordinating session gives the price; the lane's runner counts the spend every quarter of an hour, and `make work-price` prints it
(`rust/gate/crates/lane_dispatch/src/dispatch/run/priced.rs`).

- `price_told_first`: before a feature's first task is handed out, the session tells the GM its price, one figure or a range, and writes the
  same in the feature's `plan.md`: `**Price**: <points> points, told <UTC time>`, on staging. Of a range the upper end counts, and a day alone counts from its start. One already under way with
  no price is priced for what is left before more of it is handed out. The runner wakes the session once for a feature that a builder is at with no price.
- `spend_beside_share`: each time the session hands out more of the feature or reports on it, it sets the points spent beside the price and
  beside the share of the work done. The share is of all the work now known, added tasks included, not of the first plan. A task is counted as come of the feature
  where a builder of it filed it, or `OF=` names its parent: the session files with `OF=`.
- `told_on_course`: once the points spent, divided by the share done, come to more than the price, the session tells the GM in its next message:
  the price, the spend, the share, where it is heading and why. It does not wait until the price is passed. Work goes on. The runner wakes it once a price, from 2 points spent and 2 tasks
  done (a GUESS).
- `stop_past_price`: at one and a half times the price (a GUESS) nothing more of the feature is handed out until the GM has spoken. The session
  tells them so in the same turn. What is already with a builder is finished and landed, and other work goes on. The runner sets the hold, on the feature, its successors
  and what came of them, and it stands though the count falls.
- `new_price_is_told`: a price is raised only by telling the GM the new one and why, the old one left standing beside it. The stop is reckoned
  from the last price the GM has answered: a second `**Price**` line under the first, for the whole, the spend still counted from the first. The
  runner then takes its hold off.
- `no_daily_cap`: nothing here limits a day's or a week's usage. The soft cap is the GM's to set.

No price is owed for a standalone task that came of no feature. No call is refused, so there is no escape; the session lets a held task go with
`make pool-hold CLEAR=1 TASKS=`, and the runner does not hold it again at that price.
