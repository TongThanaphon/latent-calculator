# Lesson 0013 completed — noun retention correct, verified end-to-end

`cargo test` (26/26, up from 25) and `cargo clippy` (clean) both pass.
Read `src/transformer.rs`/`src/main.rs` directly rather than trusting the
test count alone.

**Core understanding is solid.** `is_count_noun`, the new `embed` branch
(ordered correctly after the `is_count_unit` check — no regression on `"3
times 4"`/`"3 copies"`), and `pick_noun` all match Lesson 0013's spec,
including the `find`/`or_else` search-past-the-first-candidate logic —
retyped from scratch, not pasted, since it carries a new typo
(`sigular`) the lesson's own code block doesn't have. `main.rs` was
extended with four real noun inputs and `cargo run` confirms correct
output, including genuine word-order independence in practice:
`"1 dog + 2 dogs" -> "sum is 3 dogs"`.

**Gaps found, worth a light flag next time it comes up (not blocking):**
- Section 0's typo cleanup was incomplete: `attend` was renamed to
  `attennd` (three n's — a new typo introduced while trying to fix the old
  one), and `ParseError::Unknow` was never touched (still missing the
  `n`). `Latent::Unknow` → `Latent::Unknown` was done correctly.
- `Answer.unit` was named `Answer.units` instead (plural) — works fine,
  but now collides in name (not type) with `State.units`, and drifts from
  the lesson's spec.
- Test coverage has a real hole: the single `noun()` test checks `embed`'s
  `State` output and one direct `pick_noun` call, but never asserts a full
  `to_sentence()` string for any spec-table row, and the one direct
  `pick_noun` call (`pick_noun(&["dogs","dog"], 2.0)`) happens to have the
  correct answer already first in the list, so it doesn't actually exercise
  the search-past-the-first-candidate behavior the way `main.rs`'s
  `"1 dog + 2 dogs"` does. The word-order-independence property is
  demonstrated (via `cargo run`, by eye) but not regression-locked by an
  automated test.

Verified independently (not asked, not part of the lesson): confirmed
`"1 dog + 1 dog"` still prints `"sum is 2 dog"` (singular, not pluralized)
in the user's actual running code — the known upstream asymmetry discussed
with the user before this lesson was assigned, present and unchanged, as
expected.

**Correction pass, agent-authored at the user's explicit request (not the
user's own work — recorded here so this doesn't get misread as independent
output in a future session):** after the three gaps above were reported,
the user explicitly asked twice ("fix the rename and tighten the test
now," then "fix it for me") for the agent to make the fix directly, rather
than doing it themselves. Applied: `attennd`→`attend`,
`ParseError::Unknow`→`Unknown`, `Answer.units`→`Answer.unit` (surgical,
`State.units` correctly left plural), `sigular`→`singular`, plus two new
tests — `pick_noun_search_past_mismatch` (matching candidate deliberately
*not* first, closing the gap the user's own `pick_noun` test didn't
cover) and `parse_noun_to_sentence` (four `to_sentence()` string
assertions, closing the missing-sentence-coverage gap). `cargo test`
28/28, `cargo clippy` clean, `cargo run` output unchanged and correct.
The pre-fix gaps described above remain the accurate record of what the
user actually produced for Lesson 0013.
