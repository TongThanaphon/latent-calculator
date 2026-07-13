# Lesson 0016 completed — power and implicit multiplication, correct on the first pass

`cargo test` (34/34) and `cargo clippy` (clean) pass. Read `src/expr.rs`,
`src/transformer.rs` directly, and separately probed every spec-table row
the user's own test didn't cover.

**No bugs found — cleanest submission of the sequence so far.** Every
piece from the lesson is exactly right:

- `Tok::Caret` added, `lex` recognizes `'^'`.
- `unary`'s fallback arm calls `self.power()` instead of `self.primary()`.
- `power`'s exponent side calls `self.unary()` (not `self.power()` or
  `self.primary()`), which is precisely what makes `^` right-associative
  — confirmed via `"2 ^ 3 ^ 2"` → `"result is 512"`, not the
  left-associative `64`.
- `apply_pow` guards both named cases from the lesson: `0.0` to a negative
  exponent, and a general `is_finite()` backstop for anything else that
  overflows.
- `term`'s loop gained exactly one new arm (`is_implicit_starter`),
  additive alongside the existing `Star`/`Slash` arms, calling
  `note_binop(Tok::Star)` — same op-counting as a real `*`, so `"2(3)"`
  correctly labels `"product"`, not something new.
- `is_implicit_starter` matches only `Tok::LParen`, correctly excluding a
  bare `Tok::Num` — `"2 3"` still rejects (`Err(Unknown)`), not guessed as
  multiplication.

**Test coverage note, not a defect.** The user's own test
(`test_power_and_implicit_multiplication`) already does the one thing
Lesson 0015's scratch verification initially got wrong before
`advisor()` caught it: every assertion goes through
`Calculator::parse(...).to_sentence()`, the real sentence-producing entry
point, not just `evaluate_labelled`. It covers 5 of the 10 spec-table
rows (`2 ^ 3`, `2(3)`, `2 ^ 3 ^ 2`, `2 ^ -1`, `2 ^ 2 * 3`). The remaining
five — `(2)(3)`, `2(-3)`, `0 ^ -1`, `2 - 3`, `2 3` — weren't in the test
file, so verified by direct probe instead of assuming green tests implied
full coverage:

```
"(2)(3)" -> Ok("product is 6")
"2(-3)"  -> Ok("product is -6")
"0 ^ -1" -> Ok("difference is -1")   -- see below
"2 - 3"  -> Ok("difference is -1")
"2 3"    -> Err(Unknown)
```

All five match the lesson's spec table exactly, including the
`"0 ^ -1"` gotcha from section 6: `apply_pow` correctly rejects it
(`evaluate_labelled` returns `None`), but `Calculator::parse` still
produces a real answer — `"difference is -1"` — via the old NL pipeline
reading `^` as noise and the rest as plain subtraction. Not a bug; the
lesson explicitly calls this out as the more insidious sibling of Lesson
0015's `"quotient is inf"` case, since `-1` doesn't look obviously wrong.

**Still open, not pursued this round:** `src/main.rs`'s demo list wasn't
updated with a power/implicit-mult example (same optional DoD item left
open after Lesson 0015 too — not blocking, not raised by the user this
time either).

**Process note:** probed the five missing spec rows by temporarily
appending a `#[cfg(test)]` module to the end of `src/transformer.rs`,
then removed it with a targeted `Edit` (not `git checkout --`), per the
lesson learned the hard way during Lesson 0015's verification. Confirmed
via `git diff --stat` afterward that the file matches exactly what the
user submitted, nothing more, nothing less.
