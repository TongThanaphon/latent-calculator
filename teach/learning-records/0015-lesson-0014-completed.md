# Lesson 0014 completed — percent-on-bare-numbers correct, strongest pass yet

`cargo test` (29/29) and `cargo clippy` (clean) pass. Read
`src/transformer.rs` directly rather than trusting the test count.

**Every piece of the design is correct, including the two subtle parts.**
`Features`/`OpClass` ordering matches `WEIGHTS` row order exactly (0–5),
`Bias` correctly stays last (matching the reference's own convention, not
guessed). The two real collisions from the lesson are both genuinely
fixed, not just superficially: `try_percent_of` gained the
`!has_tax && !has_discount` guard (confirmed mutually exclusive with
`try_percent_price` — no regression on `"20% 5"`, still `"result is 1"`
via `cargo run`), and `is_count_noun` correctly excludes percent keywords
*from inside the function* rather than by reordering — verified directly:
`"10 tax"` → `"result is 10"`, not `"result is 10 tax"`, so `"tax"` is
genuinely not being captured as a noun. `is_tax_word`/`is_discount_word`
were implemented with `matches!` (Lesson 0006's pattern) rather than the
`.iter().any()` shape the lesson showed — a legitimate independent choice,
not a deviation that breaks anything, and a sign of real pattern transfer
rather than copying.

**Gaps found, all in test coverage — not in behavior (everything below was
manually verified correct via `cargo run` before this record was
written):**
- No automated test for the `PercentDir::Discount` path (`"5 discount 10%"`
  — verified by hand: `"result is 4.5"`, correct, but nothing locks it).
- No automated test for `try_precent_price`'s bare-number rate fallback,
  `"10 tax 7"` with no `%` at all — the more subtle of the two
  `try_precent_price` fallback chains, and the second of the two reference
  tests this lesson's spec was drawn from. Verified by hand: correct,
  unlocked.
- The Definition of Done explicitly asked for a test proving tax/vat/
  discount never end up in `State.units` (the core section-3b fix, not
  just its symptom). No such test exists. Verified by hand instead:
  `"10 tax"`/`"10 vat"`/`"10 discount"` all correctly omit a trailing unit.
- `src/main.rs` wasn't updated with any tax/discount demo inputs (unlike
  Lesson 0013, where several noun examples were added).
- Cosmetic: `try_percent_price` is spelled `try_precent_price` (transposed
  letters) — consistent at its one call site, compiles fine, purely
  internal naming.

Notably: this pass has no actual correctness regressions of the kind
Lesson 0013's first attempt had (no renamed-wrong, no naming collisions
introduced) — every gap here is "verified correct by hand, not yet
regression-locked by a test," which is a meaningfully smaller class of gap
than last time.

**Addendum, agent-authored at the user's explicit request:** the user
asked the agent to add the three missing tests directly (not the
`main.rs` demo inputs, not the `try_precent_price` typo — those remain
open). Added `percent_price_discount` (locks the `Discount` direction),
`percent_price_without_percent_symbol` (locks the bare-rate `rate_idx`
fallback), and `tax_and_discount_words_not_captured_as_noun` (locks the
section-3b fix directly via `State`, not just its symptom). All three
assert exactly the values already manually verified above — no new
behavior, only new coverage. `cargo test` 32/32, `cargo clippy` clean.
The gap analysis above remains an accurate record of the user's own
Lesson 0014 output; these three tests are not it.
