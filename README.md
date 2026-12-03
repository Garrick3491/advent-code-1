# Advent of Code – Day 1

## The puzzle

The Elves need to load six more types of item onto the train before it can leave. Every crate, tank, box and bin is labelled with an ID number for the type of thing inside. The puzzle input is the list of every container's ID.

Nobody remembers which ID means what, but one Elf remembers that they used to have lots of contraptions, gizmos and apparatuses.

**Goal:** find the three most common IDs in the list.

## Approach

1. Read the IDs from the input file.
2. Count how many times each ID appears.
3. Sort by count, highest first, and take the top three.

## Running

Written in Rust. Put your puzzle input in `input.txt` at the project root, then:

```
cargo run --release
```

Run the tests with:

```
cargo test
```
