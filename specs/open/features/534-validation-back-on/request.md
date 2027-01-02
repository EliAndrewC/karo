# 534: validation is on again, does no work it need not, and mends a failed batch whole

The GM's words, whole and in order. They asked for the feature in the fourth message, and took the plan they were shown in the fifth, with its changes.

## The GM, 2026-12-30, 5:13 PM ET (verbatim)

Also, let's talk about validation. We turned it off because it was basically horrifically broken, and I wonder whether our existing fixes will have made it less broken. But before we even try to unbreak it, I wonder if it's worth taking some of the lengthy checks that we know validation requires that we don't usually do because they take so long, and then doing the ones that are token cheap now, just to put develop into a state where, when we turn validation back on, then the low-hanging fruit that is straightforward but time-consuming to fix linting, for example, will already be addressed. Do you think it makes sense for us to do a linting pass when I think most of that stuff gets mechanically fixed anyway? So if we do a linting pass over the whole code base, that would be really time-consuming because of the number of compiles and builds and such, but also, I think wouldn't use that many tokens because we would mostly just be having to spend our time recompiling things rather than Spending its time reading and writing code. So does that make sense as a task that we might pull in now to knock out something that is time-consuming but not particularly token-consuming between now and when we do our you know, kind of usage reset thingamie?

And yes, I would like for you to pursue those two leads on tokens now. And is 3121 something that we are already working on? Because if it's a TTT reporting improvement, then I want that done now instead of later.

## The GM, 2026-12-30, 5:19 PM ET (verbatim)

How would the automatic fixer remove imports that tests needed? Like, is that a bug in the automatic fixer that is outstanding? Or are you saying that in the past, our automatic fixer has done things that it shouldn't, and then we fixed it, but we can't say for sure that there are no further bugs that we haven't found yet that will come up when we run it now?

To be clear, it's okay if we have builders doing some of this work, just as long as what we are doing are things that we do not believe in advance to be token-intensive activities. Does that make sense?  


So if splitting those 24 files seems like something that would be very token-intensive, then we shouldn't do it. On the other hand, if we feel like that is something that our existing checklist-based procedures for a low-effort Sonnet builder can take care of, then that sounds like something that we probably can do. Now, is that something that gets done by Sonnet or just by a general builder, or what? Should we have a special procedure with checklists and such just for that, do you think? I mean, that will be relevant for when we turn validation back on, I assume, where some of the things that need to be fixed in validation maybe are more complicated, and then some of them are more simple. And this seems like one of the simpler ones, but I don't know whether that means that it would get its own agent and model and whatever or not.


  What do you think?

## The GM, 2026-12-30, 5:20 PM ET (verbatim)

My preference is definitely that we should do those splits of the 24 files that are-- that have grown too large if they can be done reasonably cheaply. And I feel like that is a reasonably cheap task, because although it cannot be purely mechanical, it does seem like the kind of thing that, that a low-effort Sonnet agent or builder could do, which is why I'm asking.

## The GM, 2026-12-30, 5:24 PM ET (verbatim)

But then I do also want to know how you think it should happen when we turn validation back on, and that probably means that we should file some kind of feature for making a functional validation process, which we might already have some standalone tasks for. I'm not sure, but in general, this probably needs to be its own feature, I would think, because it's a cluster of related work with a single coherent goal of having validation both turned back on and made to be reasonably efficient.




I also do expect that some of what we have done to speed up builders and promotions will speed up validation, such as a build cache and reusing tools so that we don't have to do tool rebuilds and things of that nature. However, I'm sure there are other inefficiencies in validation that we will need to address, and I am also sure that there are probably going to be interactions that are intended to work for validation but that won't. So that, for example, we might end up doing unnecessary tool rebuilds in validation because we never really spent the time to make sure that those weren't happening there because we had turned off validation. And then I'm sure that there are probably things like use of the build cache that are supposed to work there, but maybe they won't for whatever reason, et cetera.



In general, what you are proposing looks good for kind of how this should generally work. So why don't you capture what I have said and what you have said into a plan for this new feature that we are talking about? And it sounds like that needs to include the cargo clippy workaround where I guess our wrapper needs a good solution to, I don't know, prevent that from happening or something, so that we don't constantly remove things and then have to put them back in in an automated way, which sounds incredibly inefficient and bad.

## The GM, 2026-12-30, 5:32 PM ET (verbatim)

Not sure what " If something fails, nobody searches for the bad change. Scripts make the automatic fixes first, with no model" means.  Like if there was some kind of automated fix then wouldn't we run it **before** the failure?  What am I missing?

Presumably purely mechanical fixes wouldn't even need to go through a builder, but a builder might come into play if the checklist has any kind of non-mechanical determination that needs to be made to decide which mechanical fixers to run, if those fixers are expensive enough to not just always run them.  When they are cheap enough for that to be the strategy, we should do that.

When steps are slow, I think our performance related checklists already mention looking into whether they would be fast with proper caching.  If that is not already part of our checklists then it should be made to be.

In addition to "Only checks that a fix could have affected run again" we should ensure that checks which **do** need to be run again are run only on the parts where they need to be run (at least, in cases where that comes with significant savings).

Other than what, what you said sounds good, with one additional concern: what kinds of reviews do we run at validation time?  If we do a trial run tonight, will that run some kind of adversarial subagent checks on thousands of commits and features, thus blowing through our remaining usage?  I don't want that!  If that is a possibility we need to discuss it before we do a real validation, i.e. our first real validation needs to be deliberate.

## The GM, 2026-12-30, after the feature was filed (verbatim)

Okay yeah, running through all of the mechanical stuff seems good.  And then it sounds like the "whole-batch review" is something we already moved to the builders and should simply eliminate.

Please explain the guard message review you mentioned.

I'mn curious whether you think validation is the correct place for those rule checks. Using 5% of our weekly usage for such a thing sounds questionable unless we think there are a **lot** of serious non-edge case issues. To meet our threshold, that would imply like over a thousand edge cases and literally hundreds of serious bugs.  Which... seems unlikely?  So should that even be done here?  Should that be part of our builders?  Our process reviews when they perform measurements?  Somewhere else?  An independent audit performed once every few months but not on an ongoing basis?  What do you think?

## The GM, 2026-12-30, 5:51 PM ET (verbatim)

Regardless, it sounds like "no model-based checks in validation" is indeed the correct approach.  Does that make it doable to make these changes to our validation process and do a single test validation between now and our 10pm reset?  It would be nice to have our stuff landed on main with the mechanical stuff and tests passing even if we leave validation turned off until 534 is worked in full.

## The GM, 2026-12-30, 5:53 PM ET (verbatim)

Please cancel the automatic 10:15pm switchover because I'm not 100% sure I'll be at my computer and don't want things to start up if I'm not here.  I'll let you know after 10pm when we should turn the scheduler back on to full and proceed with our queued tasks in the order we've discussed.

## The GM, 2026-12-30, 5:57 PM ET (verbatim)

Sounds good. I'm stepping away soon, but it sounds like we expect to:
-> finish feature 533
-> update our validation process to remove all model checks and attempt to run through all the remaining mechanical stuff in order to land something clean on main (including fix-up tasks if they don't look prohibitively expensive)
-> wait until I give the go-ahead for everything else later tonight

Does that sound right?

## The GM, 2026-12-30, 6:01 PM ET (verbatim)

Gotcha, so we will do everything that the new validation process **will** do once it has changed, but are not actually running through validation, which will remain switched off until 534 is worked, which won't happen automatically since I want to talk more about it.  Although: do you think what we've already discussed will be enough for a non-broken validation process?  I think it might be, or at least would be worth checking after the 10pm switchover, i.e. maybe we should do the spec review and start 534 after the 10pm go-ahead. What do you think?

## The GM, 2026-12-30, 6:02 PM ET (verbatim)

What you're saying sounds good.  Is that all captured in 534 as of now?

## The GM, 2026-12-31, about 2:15 PM ET (verbatim, dictated)

can you give me some breakdowns, like essentially TTT breakdowns? I mean, something that is kind of the equivalent to that for promotion and validation. I realize that what's weird about this ... is that, of course promotion starts off purely mechanical, and then there is no token spend if the checks all work. But I think it would be interesting to see the 10th percentile, median, 90th percentile, and longest promotion where there was a problem, and then also those numbers for when there was no problem over a time period. And then kind of seeing a similar breakdown where we kind of go step by step and see how long each step lasts with kind of similar figures to what we have in our TTT reports. So this would be a different report, but it would contain the same kind of information. And then I think the idea is that we probably want kind of like the same sort of division between the lots of information, like HTML report that I see, and then maybe the briefer one that you would look at ... this is the kind of thing that has allowed us to check whether there are things that can be parallelized or things that we don't need to be doing at all, or things that are taking 100 times longer than they should because there's no caching or indexing going on ... I'm guessing that these will be separate reports even though they will be pretty similar in terms of what they show. So maybe we start with the promotion one, but we also do the validation one, and the validation one can be part of feature 534, and the promotion one can just be standalone.

validation is currently turned off, so we can't really generate that report now per se. But maybe if we prepare the report, then we could try like a test validation and then look at that not for the kind of four different cases, but just as like a standalone case, and then look at the start to finish numbers, and then that helps us see where the low-hanging fruit is.

## The GM, 2027-01-01, about 9:55 AM ET (verbatim), following "I would hope that by the time I get back, we would have closed out 535, 536, 537, and 538."

> And I'm less sure about closing out 534, because validation really needs to be more efficient than it used to be in order to have us turn it on without it slowing down everything else while also failing to validate or achieve most of its purposes. But we could probably set things up so that we at least have done a trial validation to see how that goes, and then maybe you take a pass at looking at it and fixing any low-hanging fruit, and then we talk about it when I get home.

## The GM, 2027-01-02, about 1:10 AM ET (verbatim, dictated)

Following the session's "should we switch validation on after those four, or do the other speed-ups first?":

> Well, I'm going to sleep soon, so I think that you should, overnight, work on those four speed ups, and then probably just do other speed ups as well between now and when I wake up in the morning, because that will allow me to look at the current state of the validation process before I say whether or not it should be turned back on. And I mean, if you actually are able to get it down to what your first principles estimates say it should be, then under that circumstance, I would be okay with it being turned back on. But based on past experience, my expectation is that when I wake up in the morning, then you'll still be working and will have made very good progress, but that it won't be quite there yet, and therefore it will be a judgment call about what more is required before turning it back on.

The session's reading: this lifts the plan's STOP for the speed-ups. Only the coordinating session turns validation on, and only where a whole practice run has met the
times of `measurements/2027-01-02/expected-times.md` (13 min, 4 min, 30 s) as they stand, not scaled for a slow machine. No builder or helper runs lane-release or
lane-hold, or moves main.
