# spottor

Say it like "spotter".

spottor is the rewrite of toulmin. The spec came first, in
[`docs/spec/spottor`](docs/spec/spottor), written with toulmin 0.6.0 and converted once to
spottor's own format by [`tools/convert`](tools/convert). spottor now checks its own spec, with
every requirement anchored to the code and tests that implement and enforce it:

```sh
cargo remote build
./target/host/debug/spottor check --deny-warnings
```

To read the spec as markdown, render its views locally; they land in `docs/spec/spottor/views`,
which git ignores:

```sh
./target/host/debug/spottor render
```

## Run it through an agent

spottor is meant to be run by a coding agent, which writes the spec with you and records, on each
write, what you saw and how you answered. You are not meant to type its commands yourself: a write
by hand can leave a wrong record. A decision you made with no `--mode` is recorded as
`autonomous`, as if the agent had chosen and no human had seen it; a command the agent proposed
and you ran is recorded as yours alone. If you do run it by hand, name the mode of every write with
`--mode`, as `--mode facts_only` for an idea that was yours alone. `spottor guide` gives the rest,
in "Who runs spottor".

## Read it your way

A spec is JSON, one file per item, so that any program can read it without spottor. You are not
bound to the views spottor renders: ask your agent for a way to see the spec that suits you, such
as a page per area, a graph of what rests on what, or the open questions first, and it can write
that viewer for you on the spot.
<!-- Link the spec viewer here once it is published. -->

## The name

A spotter has two jobs, and spottor does both.

**At the bench.** A spotter doesn't lift the weight for you. You do the lift, and the spotter
watches and steps in only when it starts to go wrong. spottor is for developers who have used AI
well but have started to lose oversight of their own code, accepting the recommended option
without thinking it through. It keeps the thinking with the developer: every decision is theirs
to make and to defend, the agent says when something looks wrong, and check-ins test whether they
still know what was built and why. The code stays theirs.

**On the voyage.** A spotter also spots trouble early. A heading a few degrees off stays a few
degrees off, but the distance from where you meant to be grows with every mile, and so does the
work of getting back. Code works the same way: it locks decisions in, and other code comes to
depend on them. Code is a liability. spottor helps you correct course early, before decisions
lock in. When you do commit to one, you do it on a solid basis, or you accept, on the record, that
no more solid basis can be had, or that you are taking the risk of going on without one.

spottor is also a token saver: the cheapest code is the code you decided not to write.

### Why not toulmin

The old name came from Stephen Toulmin's model of argument, in which a claim rests on grounds.
That still fits: each item in a spottor spec carries its reasons. But toulmin is hard to say,
spell and dictate ("tool min", "Tolman"), and it speaks of argument, not of course correction.
spottor was chosen on 2026-11-23 after two rounds of name research.

The spelling is spottor, with an o, as in navigator. Several tools for coding agents already use
"spotter", so give the spelling when you say the name aloud.

## When spottor pays off

spottor is a bet: that you will need to explain what your code does, why, and why you decided as
you did, and that the software will be used and maintained. On software like that, the bet pays
off. It does not pay off for a demo you need working fast, or for exploring while you don't yet
know what you want. Build those quickly; once you know what you want, write the spec, with the
first code as a reference. On a small project, spottor is mainly a way to understand your own
code.
