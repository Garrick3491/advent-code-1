# Advent of Code – Day 1

## The puzzle

The Elves need to load six more types of item onto the train before it can leave. Every crate, tank, box and bin is labelled with an ID number for the type of thing inside. The puzzle input is the list of every container's ID.

Nobody remembers which ID means what, but one Elf remembers that they used to have lots of contraptions, gizmos and apparatuses.

### Part 1

**Goal:** multiply together the three IDs that appear **most** often.

### Part 2

The Elves still need three more things: thingamabobs, thingamajigs and screws. There were only ever a few containers of each.

**Goal:** multiply together the three IDs that appear **least** often.

## Approach

1. Read the input file and count how many times each ID appears.
2. Pair each ID with its count, so sorting doesn't lose which count belongs to which ID.
3. **Part 1:** sort by count, highest first, and multiply the IDs of the first three.
4. **Part 2:** drop IDs that never appear (count 0), sort by count, lowest first, and multiply the IDs of the first three.

## Running

Written in Rust. Put your puzzle input in `input.txt` at the project root, then:

```
cargo run --release
```

Run the tests with:

```
cargo test
```
