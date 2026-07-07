# Lesson 0008 completed — embed() correct, first Milestone B lesson clean

`src/transformer.rs` (previously empty) now has `State` and `embed` exactly
to spec: both lookaheads (Number+Times for the multiply-vs-quantity
resolution, Number+Word for count-unit words like "copies"), the
currency first-mention-wins guard, and `is_count_unit` correctly made
`pub` in `tokenizer.rs`. Tests cover every spec row including the
two-price `"$20 15$"` case. All 20 tests green on the first submission —
no back-and-forth needed despite this being the first lesson introducing
a manual `while`-loop-with-lookahead pattern and struct-level `Default`.

Milestone B is off to a clean start (see [[NOTES.md]]). Next per roadmap:
the vectors/dot-product/argmax detour before `attend`/`features()` — this
user has zero prior background there (confirmed in
[[learning-records/0001-starting-baseline-and-curriculum-scope]]), so it
should be a genuine ground-up introduction despite the strong Rust
performance so far.
