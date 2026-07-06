# User caught a redundant defensive check the lesson under-stated

Asked why `percent_value_token` needs `.filter(|r| !r.is_empty())` after
`strip_suffix("percent")`/`strip_suffix("pct")`, given the function falls
through to `Word` anyway. Verified empirically (removed both filters,
`cargo test` — all 9 tests still passed): the filter is genuinely inert
today, for two independent reasons — `classify`'s bare-marker check
intercepts exact `"percent"`/`"pct"`/`"%"` before `percent_value_token` is
ever called, *and* `parse_num("")` already returns `None` on its own.

Lesson 0005's Q2 explanation had gestured at this ("you'd likely reach the
same outcome by accident") but understated it — the user's question was
sharper than the quiz's own answer. Contrast drawn for them against
`parse_num`'s `is_finite` filter, which *is* load-bearing (verified
separately when building Lesson 0004).

Implication: this user checks whether defensive code is actually
necessary rather than accepting it at face value — a stronger instinct
than the lesson gave them credit for. Future lessons should be more
precise about which guards are load-bearing vs. purely stylistic/defensive,
rather than bundling both under one explanation. See
[[learning-records/0004-lesson-0003-completed-and-edge-case-exploration]]
and [[learning-records/0005-lesson-0004-completed]] for the same
edge-probing pattern recurring.
