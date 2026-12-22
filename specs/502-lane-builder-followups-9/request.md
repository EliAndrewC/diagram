# Request: lane and builder follow-ups, ninth feature - 500's and 501's overflow

500 and 501 each reached 99 task ids by 2026-12-22, the most the cap allows; this feature takes what either can no longer file. The
GM's earlier words are not copied here. They stand in `specs/500-task-procedures-by-kind-4/request.md` and
`specs/501-lane-builder-followups-8/request.md`, with the parts each lists under its `request/` directory; his words on a feature at
its task cap are in 501's part `request/01-2026-12-19-a-feature-at-its-task-cap-is.md`. The sections below, which the first tasks
here rest on, are copied whole from 501's `request.md`.

## 2026-12-22: a quiet researcher is the watchdog's to notice, not the status line's

(the GM, 2026-12-22, about 14:05Z)

> Also, uh, I think we can just eliminate the researcher quiet from the status line. Because if there is a problem, then I want the watchdog or whatever to detect it. And if there's not a problem, then I don't need to see that it's quiet.

## 2026-12-22: the status line's promotion says testing, not checking

(the GM, 2026-12-22, about 14:20Z)

> Also, on our status line, do you think we should say testing and test instead of checking and check for promotion? 'Cause that's what checking is, right? It's just like basically doing our tests and stuff.

(the GM, the same day, about 14:25Z, told it would be a small code change)

> Yeah, that's fine. I'm not worried about the internal names, just the status line. But I thought that we had made it so that that kind of thing could be changed without us needing a new task. It sounds like our configurability still leaves something to be desired. Um, can you not just hard code it, but like, uh, I don't know, just make it a little bit more flexible so that this kind of change is doable in the future? I mean, I think it would be nice if things like if statements and math could be done in the, like, kind of templating level so that we don't need new tasks in order to experiment with the status line, you know?  I do agree that, uh, this is a, uh, lower priority wording change. Although I would probably call it moderate priority rather than low priority. I mean, definitely, uh, behind empty trees fixes, but I would not put it at the back of the queue. I would like it done, um, I guess after our high priority, like, throughput fixes. But then kind of before other stuff, I guess.
