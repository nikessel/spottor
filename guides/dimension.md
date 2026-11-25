# Dimension

## What it is

A dimension (`DIM-NNN`) is a condition the product runs under: a load (it changes how well the
product works) or a fault (a part of the system fails). It lists its degrees, mildest first. The spec
answers each core dimension, and each area says whether a dimension applies to it or why not.

## Rules for writing one

- Say what the condition means in the product's own terms, and give degrees a reader can tell
  apart, mildest first.
- Choose `load` or `fault` by what happens: the product slows or strains (load), or a part stops
  working (fault).
- Write one only when an area must meet it; an area that is outside it says why, once, with a shared
  reason where several share it.
