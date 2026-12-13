# one row a coordinator wake: a user entry with no tool result, classified by its text
select(.tr==0 and .t>=$a and .t<$b)
| .c as $c
| (if ($c|startswith("<task-notification>")) then
     (if ($c|test("<summary>Agent ")) then
        (if ($c|test("l7r-reports/")) then
           (if ($c|test("nothing owed")) then "tn agent: builder report, nothing owed" else "tn agent: builder report, owes" end)
         else "tn agent: other agent" end)
      elif ($c|test("<summary>Background command")) then
        (if ($c|test("lane wake-up|lane-wait")) then "tn background: lane wait" else "tn background: other" end)
      else "tn other: " + ($c|capture("<summary>(?<s>[^<]{0,40})").s // "?") end)
   elif ($c|startswith("Stop hook feedback")) then "stop-hook feedback"
   elif ($c|startswith("This session is being continued")) then "compaction continuation"
   else "GM message" end)
