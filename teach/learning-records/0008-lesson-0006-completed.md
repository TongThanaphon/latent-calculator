# Lesson 0006 completed — count-units/quantities correct

`src/tokenizer.rs` has `Quantity`/`Times` variants, `is_count_unit`,
`is_times_word` (both via `matches!`), and `quantity_token` built on a
leading-digit-run scanner (named `split_num_res`, a minor spelling
difference from the lesson's `split_num_rest` — cosmetic only). `classify`
correctly tries `quantity_token` before the plain-number check and
`is_times_word` after it. Tests explicitly cover the three-token
`"3 times 4"` gotcha, not just the glued-quantity happy path — they're
consistently choosing to test the "tokenizer defers this" cases the
lessons call out, not just the straightforward ones. All 15 tests green.

Milestone A tokenizer vocabulary work (lessons 0001-0006) is essentially
done to a high standard. One lesson (0007, number words) remains before
Milestone B (`embed`/`attend`/`decode`, the actual neuro-symbolic core)
begins — see [[MISSION.md]] and [[NOTES.md]].
