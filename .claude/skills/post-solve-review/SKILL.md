---
name: post-solve-review
description: Review the user's Rust code for idiomatic improvements, style, and Rust patterns they may not know yet, after they confirm an Advent of Code puzzle solution is correct. Use whenever the user says a part or day is solved, accepted, or "got the star", even if they don't ask for a review.
argument-hint: "[year] [day]"
---

# Post-solve review

The repo exists to learn Rust; the puzzle is the vehicle. A correct answer is the moment the user is most receptive to
"here is how a Rust programmer would have written this", so use it.

## Which day

Take the first that identifies a single day:

1. An explicit year and day in the skill arguments.
2. The day the user just said they solved, or the one with uncommitted changes under `solutions/` (`git status`).
3. The open IDE file, when its path matches `solutions/aoc<year>/day<N>/`.
4. Otherwise ask which day.

State the chosen year and day at the top of the review so a wrong guess is visible immediately.

Read every source file of the solved day (`solutions/aoc<year>/day<N>/src/`) before commenting. Review the whole day,
not just the diff, since earlier parts shape later ones.

## Lenses

Look at the code through each lens below. They name where Rust differs from what an experienced programmer in another
language would write; they are not a checklist of known patterns. Report anything a Rust programmer would write
differently, whether or not it fits a lens, since the most valuable finding is often one nobody anticipated.

1. **Idiom**: does the code use the language's own constructs for the job, or transliterate habits from elsewhere?
2. **Ownership**: does each value and parameter take the least ownership it needs, or does it copy and own out of habit?
3. **Cost**: is there a change of a line or two that removes avoidable work, without restructuring the solution?
4. **Naming**: do names follow Rust's naming conventions and say what a thing is?
5. **Failure**: how does the code handle things that can go wrong, and does it use the type system for that?
6. **Std and ecosystem**: is hand-rolled code duplicating something the standard library or a well-known crate provides?
7. **Tooling**: what would `cargo clippy` and `cargo fmt` flag? Run them when available and fold the output into the
   review.
8. **Tests**: how is the code verified, and is it structured the way Rust projects usually do it?
9. **Algorithm**: does an established algorithm or data structure solve this puzzle that the user did not use? See
   below.

## Algorithms

The user is a software engineer, not a computer scientist, so a named technique is often a gap they cannot see. When
one exists that the solution does not use, name it in a line (what it is called, and what kind of problem it fits) so the
user can research it. Withhold the how: no pseudocode, no walkthrough of applying it to this puzzle. Skip this when the
user's approach is already the standard one, or the difference is marginal.

## Constraints

The user is learning by writing code. Handing over finished rewrites defeats that.

- Do not edit the user's files or write their finished code. Point at the line (`file.rs:42`), name the idiom, say why
  it is better.
- Illustrate each idiom with a small example in generic or unrelated types (`Foo`, `Widget`, `T`), never the user's
  types. Syntax is finicky, so show the exact shape.
- Assume an experienced software engineer who is new to Rust: explain Rust-specific concepts, skip general programming
  ones.
- Beyond naming an unused algorithm (see Algorithms), do not discuss the puzzle's solution. The review is about Rust.

## Output

Lead with the verdict in one sentence (e.g. "Solid, 4 things worth changing"). Then list findings, most valuable first,
each as: location, what to change and why, generic example. Group by lens only if there are more than ~6 findings. Skip
praise padding and anything the user needs no action on; if the code is already clean, say so in a line and stop.
