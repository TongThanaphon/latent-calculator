# Lesson 0017 completed — functions and constants, correct including the highest-risk check

`cargo test` (36/36) and `cargo clippy` (clean) pass. Read `src/expr.rs`,
`src/transformer.rs`, `src/main.rs` directly, and separately probed the
regression set the lesson's Definition of Done specifically called out as
the highest-risk check for this lesson.

**Every piece is correct, first pass.** `FuncKind`/`Tok::Const`/`Tok::Func`
added (placed after `RParen` rather than grouped near `Num` like the
lesson's skeleton suggested — cosmetic ordering only, no functional
difference). The new `lex` identifier arm matches the whole scanned word,
not a prefix, and rejects the whole input on any unrecognized word —
self-gating preserved. `primary`'s `Const`/`Func` arms match exactly:
`Const` sets `has_const` and returns the value directly; `Func` requires
an immediate `LParen`, recurses through `self.expr()` for the argument,
requires the closing `RParen`, and calls `apply_func`. `apply_func`'s
domain guards (`sqrt` non-negative, `log`/`ln` positive) plus the
`is_finite` backstop match the reference exactly. `is_implicit_starter`
correctly extended to `Const(_) | Func(_) | LParen`. `label_of` gained
the `has_func` parameter and the `!has_func && bin_ops == 1` condition
correctly distinguishes a bare constant (still gets a specific label,
e.g. `"2 * pi"` → `"product"`) from a function call (always `"result"`,
even with exactly one binary op — `"sin(0) + 1"` → `"result is 1"`, not
`"sum"`). `evaluate_labelled`'s gate correctly updated to
`p.bin_ops == 0 && !p.has_func && !p.has_const`, so a lone `"pi"` or
`"sqrt(2)"` is treated as a real result, not a bare number.

**The highest-risk check for this lesson — verified independently, not
just trusted from green tests.** This is the first lesson where
`expr::lex` accepts letters at all, which risks silently stealing words
the NL pipeline used to own. Probed every Lesson 0013–0016 regression
input directly against the committed code:

```
"2 dogs - 1 dog"       -> Ok("difference is 1 dog")
"3 dogs + 4 dogs"       -> Ok("sum is 7 dogs")
"10 tax 7%"             -> Ok("result is 10.7")
"5 discount 10%"        -> Ok("result is 4.5")
"iphone 30211 vat 10%"  -> Ok("result is 33232.1")
"3 times 4"             -> Ok("product is 12")
"hello"                 -> Err(Unknown)
"2 + 3 * 4"             -> Ok("result is 14")
"0 ^ -1"                -> Ok("difference is -1")
"2(3)"                  -> Ok("product is 6")
```

All unchanged. No word got stolen.

**Two good additions beyond the lesson's required spec.** The user's own
`test_functions` includes `assert_eq!(Calculator::parse("sqrt(-1)"),
Err(ParseError::Unknown))` — the exact end-to-end domain-guard-fallthrough
check the lesson's section 8 called out, asserted directly rather than
left to a probe. `src/main.rs`'s demo list also got a `"sqrt(-1)"` entry
— closing an optional Definition-of-Done item that had been left open
since Lesson 0015.

**One honest nuance found, not a bug, not in the user's committed
tests — logged for continuity.** `Calculator::parse("sin 5")` (function
name with no parentheses, space instead) returns `Ok("result is 5")`,
not a rejection. Trace: `expr::evaluate_labelled("sin 5")` correctly
returns `None` (`Tok::Func`'s arm requires an immediate `LParen`; `Num(5)`
fails that check). But the *old* NL pipeline's `Token::Word("sin")` is
simply a no-op through `classify_word` (not a tax/discount keyword, and
`is_count_noun`'s number-must-precede-the-word lookahead doesn't apply
here since the word comes first) — so `"sin"` is silently dropped as
noise and the leftover bare `5` answers as `Single`. Same shape as the
already-logged `"0 ^ -1"`/`"(2 + 3"` fallthrough gaps; not something this
lesson introduced or was expected to fix, worth knowing about if the
user writes a test for it later and gets a result that looks like a
rejection but isn't.

**Process note:** verified the regression set by temporarily appending a
`#[cfg(test)]` probe module to `src/transformer.rs`, then removed it with
a targeted `Edit` (not `git checkout --`), confirmed via `git diff --stat`
that the file matches the committed state exactly afterward.
