# Feature 491 - request

The GM's words this feature comes from.

## 2026-12-16: test speed the primary focus, stopped by measurement

> Okay, good stuff. So going back to the tests and the question there, um, I guess I agree that we don't need to fully implement the most complete version of making our unit tests fast and getting, for example, every single unit test under one millisecond. Like, the diminishing returns on doing all of that now and putting other work on pause is probably disproportionate to the other things that we are also trying to accomplish. However, I do believe that making our tests faster is going to yield such enormous speed up on all of our ability to iterate on everything, that that should be our primary focus at the moment, because every single change that we make is essentially bottlenecked today on our tests being slow.  So with this in mind, your next steps do seem to be good and sensible, and measuring and refactoring the slowest modules first seems like a good idea. But I strongly suspect that we will get so much mileage out of doing the test refactor that we're talking about that we might need to spend a considerable amount of time on it, even at the expense of other priorities. But we'll see. And honestly, once we get the tests down to something that makes them less of a bottleneck, then that might be the point at which we can stop, which might mean that we only need to do 20% of the refactor in order to get 80% of the benefit, since that is often the case with these things. But we'll see, and that will be based on our measurements, presumably.

(the GM, 2026-12-16 ~18:3xZ)
## 2026-12-16: how fast a test should be

> Okay, so looking at those numbers, you mentioned that 100 milliseconds is the threshold for a fast test, but to be honest, if we're talking about compiled tests, then I think 100 milliseconds is pretty slow. That's only 10 tests per second. And so I would say that even 10 milliseconds should count as a slow test. Do you disagree with that? I mean, you're much closer to the implementation here, but like, I would hope actually that most of our tests would take under a millisecond. Does that seem like an unrealistic goal to you? I understand that our project is complicated and that not every test will be that quick, especially tests that are doing things like doing complicated map operations and such, but I don't know. I might even go so far as to say that like any test that takes above a millisecond should trigger some kind of like, even if it's just a one-time review when the test is first implemented, where we ask ourselves whether the test actually deserves to take that long or something. I'm not suggesting that you add in that kind of review right now, um, because I'm mostly just spitballing here, and this does seem like a good thing to pass along to our process reviewer notes so that this can be considered later in a more rigorous way. But can you just tell me in general what your thinking on this is? Because I strongly suspect that our tests could be made mostly 10 to 100 times faster while still accomplishing the same thing. But is that just magical thinking on my part? I'd really be curious to know what you think.

(the GM, 2026-12-16 ~17:5xZ, on 477 T624's spread)


## 2026-12-16: the lower-priority build suggestions kept for the reviewer; tests then compilation before other work

> Okay, so the other things which you're not filing as tasks, because they seem to be lower priority to you, I still would like to be captured somehow. Uh, maybe they just get captured for the process reviewer or something like that, because graph shape does seem important, and the dynamic trait at crate boundaries is the kind of thing that we probably want to keep an eye on or whatever. But I, I agree that these things are not all equally high priority, so. Um, yeah. And then I also agree that because tests are currently the bottleneck, we should focus on tests. But then as time goes on, compilation will be a larger percentage of the time that we spend, and then it makes more sense to focus on that. And I think that we want to get both tests and compilation under control before we move forward on other stuff, because that is the thing that is just slowing down our ability to iterate in general.

(the GM, 2026-12-16 ~18:2xZ)

## The measurement it starts from

477 T624 (docs/records/measurements/2026-12-16/test-speed/results.md): 9,507 Rust tests take 2,790 s serial; 541 at 1 s or more (1,814 s, 65%), 2,969 at 100 ms or more (2,665 s, 96%), 6,538 under 100 ms (125 s, about 19 ms each); the slow ones mostly git worlds - lane runner::run 325 tests at 1 s+ (1,048 s), land hand_in 113 (348 s), land file_staged 74 (371 s), lane snapshot 96 (343 s). 477 T622 already took the reviews crate from 482 s to 3.5 s.

## 2026-12-16: the stopping point is the GM's, and cheap wins come early

> To be clear, I will be checking in periodically to see how things are going, and we might stop before tests have stopped being the tier's bottleneck or the bottleneck of the process generally. Or we might wait until that has happened before we stop working on tests, 'cause it might make sense to work on other things first, because it's all about, like, trade-offs. And I would expect in particular that some of the other interventions that were suggested, some of which we are going to have to measure, might just be easier to update. Like, updating Rust and using a newer compiler might produce significant speed-ups and be really easy, because it might not require much in the way of code changes, such that that would be worth doing sooner, even earlier in the stage when that is not the bottleneck yet. But right now, the low-hanging fruit or the biggest intervention is clearly still the unit tests, because so many of those tests are so expensive.

(the GM, 2026-12-16 ~18:5xZ)
