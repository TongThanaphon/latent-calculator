# Lesson 0005 completed — percent tokens correct, kept the filter deliberately

`src/tokenizer.rs` matches spec exactly: `PercentValue`/`Percent` variants,
`percent_value_token` with the `strip_suffix` + `filter` pattern, correct
`classify` ordering (bare marker → currency → percent-value → number →
word). They also closed Lesson 0004's `parse_num` loose end (line 117 now
calls `parse_num(piece)`, not raw `.parse().ok()`).

Notable: after questioning whether the empty-remainder `.filter` was
necessary (see [[learning-records/0006-probed-redundant-filter-in-lesson-0005]],
confirmed empirically inert for correctness today), they kept it rather
than removing it — a deliberate choice for intent-documentation /
consistency with the reference repo, not an oversight. All 13 tests green.

No new gaps. Pace and correctness both holding — see
[[MISSION.md]] Milestone A, moving to step 6 (count-units/quantities).
