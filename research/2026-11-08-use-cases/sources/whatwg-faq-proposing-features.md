# WHATWG FAQ: How should I go about proposing new features to WHATWG standards?

Source: https://whatwg.org/faq#adding-new-features ; repository file https://github.com/whatwg/whatwg.org/blob/a88a6252682684a4898973e7b155c4deb1264332/whatwg.org/faq
Licence: Creative Commons Attribution 4.0 International, Copyright © WHATWG (Apple, Google, Mozilla, Microsoft) (stated on the page). Excerpt, text extracted from HTML, link targets dropped.

```text
How should I go about proposing new features to WHATWG standards? 
The process is rather informal, but basically boils down to this:
Forget about the particular solution you have in mind! Solution time is later!
Write down a description of the underlying problem you’re trying to solve. What are the
 use cases? A use case is an actual user wanting to do something. Then list requirements for each
 use case. For a good example of how to do this, see
 this email .
Get more people involved. Open a new issue in
 whatwg/html on GitHub that describes the use
 cases and their requirements. Ask fellow web developers about their opinions (but remind them of
 step 1 above). Adjust the list of use cases and requirements as appropriate. Say which use cases
 are important and which are just nice to have.
Optionally, your work is done at this point. If you have done a good job of the above
 steps and convinced other people that your use case is an important one to solve, they can do the
 remaining steps. (On the flip side, if nobody else cares about the use case, chances are
 solutions for it will not succeed despite being awesome.)
Research existing solutions. Come up with new solutions. Try to keep the solutions as
 simple as possible, maybe only addressing the important use cases and leaving the nice to have
 use cases for later (when there’s implementation experience). Send this list of solutions, old
 and new, as a comment on the feature’s issue. Ask browser vendors for feedback. Maybe some
 particular solutions don’t fit with the browser’s architecture, optimizations, etc., and just are
 not going to be implemented no matter how much you like them. Strike those solutions and don’t
 grieve about the loss!
Evaluate how well each of the remaining solutions address each use case and how well they
 meet the requirements. This step should show which solution is the technically best fit (might
 turn out to be someone else’s solution).
```
