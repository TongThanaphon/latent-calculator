# Lesson 0011 completed — attend() correct, resolved the cliffhanger

`src/transformer.rs` has `Latent` (matching spec exactly) and all four
`try_*` gate functions, plus `attend` (named `attent` — typo, consistently
applied so it still compiles) implementing
`into_iter().filter_map().max_by(total_cmp).map().unwrap_or()` correctly.
Tests explicitly cover the empty-input cliffhanger resolution
(`attent_empty_input`) and the two-candidate scoring competition
(`attent_two_candidate`), not just the straightforward single-candidate
case — same pattern of testing the interesting cases, not just the easy
ones, seen since [[learning-records/0004-lesson-0003-completed-and-edge-case-exploration]].
All 25 tests green.

Two cosmetic typos to flag next session if they haven't self-corrected:
`attend` → `attent`, and `Latent::Unknown` → `Latent::Unknow`. Purely
naming — nothing functionally wrong — but worth a heads-up since Lesson
0012 (`decode`) will need to `match` against `Latent`'s exact variant
names, and a typo'd name propagating into a new file is more annoying to
fix later than now.

Milestone B's core engine (embed → attend) is functionally complete.
Only `decode` remains before the pipeline can be wired end-to-end via
`Calculator::parse`.
