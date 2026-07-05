# Lesson 0001 completed — tokenizer basics land solidly

The user implemented `tokenize`/`classify` in `src/tokenizer.rs` correctly on
the first pass (`cargo test` green), using the same `match` + short-circuit
`return` + `.parse::<f64>().ok().map(Token::Number)` shape as the lesson's
Hint 2. More importantly, they wrote three tests beyond the lesson's spec
table on their own initiative:

- `no_white_space` — independently rediscovered the glued-operator gap
  (quiz Q1's `"5+3"` case) with their own example (`"3+4"`).
- `no_arithmetic_operator` — tested that a full noisy sentence
  (`"There are 2 dogs"`) correctly drops every non-numeric, non-operator
  word via `classify` returning `None`, keeping only `Number(2.0)`.
- `empty_input` — an edge case not in the spec at all.

This is evidence of real understanding of the "`None` = couldn't classify,
not a fake value" idea from the lesson (see [[MISSION.md]] on "reject, don't
guess"), not just pattern-following. `enum` + `match` + `Option` +
`split_whitespace` (Milestone A, step 1 in [[NOTES.md]]) can be treated as
solid going forward — no need to re-teach these mechanics from scratch.

Implication: Lesson 0002 (borrowing/lifetimes via `Word(&'a str)`) can move
at normal pace; no remedial pass needed on enums/match/Option first.
