# Lesson 0004 completed — currency tokens correct, one loose end

`src/tokenizer.rs` has `Currency`/`CurrencySide` enums, the `Token::Currency
{ value, cur, side }` named-field variant, and `currency_token`/`currency_of`
all implemented exactly to spec, including the multi-byte-safe `€` case and
the `?`-operator usage. All 11 tests pass.

One checklist item not fully carried through: the lesson asked for
`parse_num` (with its `.filter(is_finite)` guard) to replace every direct
`.parse::<f64>().ok()` call, but `classify`'s plain-number fallback branch
still calls `piece.parse::<f64>().ok()` directly rather than `parse_num(piece)`.
Net effect: `tokenize("inf")` (bare, no currency symbol) still silently
produces `Number(f64::INFINITY)` today — the exact class of bug the lesson
demonstrated and fixed for the currency path only. Flagged directly to the
user as a one-line fix; not blocking, since it doesn't affect understanding
of new material, but worth checking it lands before it's forgotten.

Pattern holding from [[learning-records/0004-lesson-0003-completed-and-edge-case-exploration]]:
implementations are consistently correct on substance; the occasional gap
is a checklist item not fully swept through the whole file, not a
comprehension problem. Fine to keep moving at the current pace.
