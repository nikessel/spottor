# spottor

Say it like "spotter".

spottor is the rewrite of toulmin. Nothing is built yet: the spec comes first, in
[`docs/spec/spottor`](docs/spec/spottor), and it is written and checked with toulmin 0.6.0.

## The name

A spotter has two jobs, and spottor does both.

**At the bench.** A spotter doesn't lift the weight for you. You do the lift, and the spotter
watches and steps in only when it starts to go wrong. spottor is for developers who have used AI
well but have started to lose oversight of their own code, accepting the recommended option
without thinking it through. It keeps the thinking with the developer: every decision is theirs
to make and to defend, the agent says when something looks wrong, and check-ins test whether they
still know what was built and why. The code stays theirs.

**On the voyage.** A spotter also spots trouble early. A course that is off by a few degrees ends
far from where it was meant to go, and the error grows with every mile. Code works the same way:
it locks decisions in, and other code comes to depend on them. Code is a liability. spottor
catches the error while it is still a few degrees: before the code is written, when a reason a
claim rests on stops holding, and when the code and the spec drift apart.

### Why not toulmin

The old name came from Stephen Toulmin's model of argument, in which a claim rests on grounds.
That still fits: each item in a spottor spec carries its reasons. But toulmin is hard to say,
spell and dictate ("tool min", "Tolman"), and it speaks of argument, not of course correction.
spottor was chosen on 2026-11-23 after two rounds of name research.

The spelling is spottor, with an o, as in navigator. Several tools for coding agents already use
"spotter", so give the spelling when you say the name aloud.
