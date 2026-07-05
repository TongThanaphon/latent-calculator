# Lesson 0002 completed — lifetimes landed correctly, unprompted

The user completed Lesson 0002 without reporting any errors or asking for
help. Verified directly by reading `src/tokenizer.rs`: `Token<'a>` gained
`Word(&'a str)`, both `tokenize` and `classify` signatures correctly carry
the lifetime, and the catch-all in `classify` returns
`Some(Token::Word(piece))` as specified. Their `no_arithmetic_operator` test
was correctly updated to expect `Word` tokens instead of dropping them —
they resolved the "update the stale test" checklist item by editing the
assertion in place (rather than the alternative of deleting and rewriting),
which shows they understood *which* test encoded the outdated assumption.

Minor gap, not worth re-teaching: they removed the old `no_white_space` test
(`"3+4"` → `[]`) rather than updating its expectation to
`[Word("3+4")]`, and didn't add a dedicated single-word test (e.g.
`tokenize("buy")`) as the lesson's checklist suggested — though
`no_arithmetic_operator` already exercises `Word` classification via
`"There"`/`"are"`/`"dogs"`, so the behavior is in fact covered. This
suggests they're willing to prune a test whose premise changed rather than
patch it — a defensible choice, just different from the lesson's literal
instruction. No action needed; not a comprehension gap.

Implication: lifetime mechanics (naming `'a`, threading it through
signatures, `'_` elision) can be treated as understood going forward — see
[[MISSION.md]] Milestone A. Lesson 0003 (fully-elided lifetimes in
`split_ops`) is a good next-step reinforcement rather than a re-teach.
