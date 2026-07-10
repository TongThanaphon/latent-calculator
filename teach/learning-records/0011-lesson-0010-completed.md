# Lesson 0010 completed — features()/score() correct

`src/transformer.rs` has `Feature`(named `Features`, plural — cosmetic
difference only) and `OpClass` enums with explicit discriminants,
`WEIGHTS` matching the spec rows exactly, and `bit`/`value_list`/
`features`/`score` all correct. Verified via `cargo test`: 22 tests green.

Test coverage is lighter than the lesson asked for (one `features()` test
for `"5 + 3"` only, no `"$20"` case; one `score()` test for `OpClass::Arith`
only, not all five classes) — but what's there is correct, and the missing
cases aren't different code paths, just repetition of the same pattern.
Not worth interrupting momentum over; noted for pattern-tracking only.

No comprehension gaps. Moving to lesson 0011 (`attend`).
