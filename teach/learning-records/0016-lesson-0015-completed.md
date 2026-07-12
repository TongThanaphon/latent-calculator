# Lesson 0015 completed — recursive-descent parser correct, one real bug caught and fixed

`cargo test` (33/33) and `cargo clippy` (clean) pass. Read `src/expr.rs`,
`src/transformer.rs`, `src/lib.rs`, `src/main.rs` directly.

**Core logic is entirely correct.** All four grammar methods
(`expr`/`term`/`unary`/`primary`) match the lesson's grammar exactly, the
self-gating lexer correctly rejects any unrecognized character, and the
`Calculator::parse` fast-path wiring is exactly right (`evaluate_labelled`
tried first, falls through unchanged otherwise). `test_precendence`
(typo'd, harmless) confirms both real bugs from the lesson's opening are
fixed: `"2 + 3 * 4"` → `"result is 14"`, `"(2 + 3) * 4"` → `"result is 20"`.

**One real bug found and fixed.** Line 19 of the first submission had
`b'n'` instead of `b'\n'` — a dropped backslash that made the lexer treat
a literal lowercase `n` character as whitespace instead of rejecting it,
silently breaking the self-gating property (`Calculator::parse("5 + 3n")`
returned `Ok("sum is 8")` instead of falling through). Not caught by the
existing test suite because every other letter-containing regression
input happens to hit a different disqualifying letter first. Reported to
the user; they fixed it themselves (not agent-authored) — confirmed via
direct probe: `evaluate_labelled("5 + 3n")` now returns `None`, and
`Calculator::parse("5 + 3n")` falls through cleanly to `"result is 5"`
via the pre-existing NL word-fallback (sane, unsurprising behavior, same
as `"Hello"`).

**Still open, not pursued further per the user's explicit choice to move
on:** no automated test for a malformed expression (mismatched parens,
trailing operator) being rejected by `evaluate_labelled`, and
`src/main.rs`'s demo list was never updated with a precedence example.
Both flagged once; the user chose to fix only the `b'n'` bug and proceed.
Not blocking — worth a light mention if either comes up naturally later,
not a dedicated detour.

**Process note, worth remembering across sessions:** mid-verification of
this lesson, the agent ran `git checkout -- src/transformer.rs` to remove
a temporary probe test and instead reverted the entire file to the last
commit, destroying the user's uncommitted Lesson 15 wiring, their
`test_precendence` test, and three tests the agent itself had added
earlier in the session (`percent_price_discount`,
`percent_price_without_percent_symbol`,
`tax_and_discount_words_not_captured_as_noun`). Fully recovered by
reconstructing from the agent's own tool-call output captured moments
before the mistake (not by guessing) — verified byte-for-byte via
`cargo test`/`cargo clippy` and a diff review, and now safely committed by
the user as `20c006b lesson 15`. No lasting damage, but the near-miss is
worth logging: temporary test scaffolding added to a file with other
uncommitted changes should be removed with a targeted `Edit`, never
`git checkout --`, regardless of how small the intended removal is.
