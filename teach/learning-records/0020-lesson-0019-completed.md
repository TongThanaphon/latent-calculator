# Lesson 0019 completed — latex.rs correct, byte-for-byte match on the deviations

`cargo test` (38/38) and `cargo clippy` (clean) pass. Read `src/latex.rs`,
`src/lib.rs`, `src/main.rs`, `src/transformer.rs` directly, and separately
probed every case not covered by the user's own test plus the full
Lesson 0013–0018 regression set.

**Every piece is correct, including both deliberate deviations from the
reference this lesson exists to teach.** `\times`/`\cdot` rewrite to
ASCII `*` (not the reference's Unicode `×`), `\pi` rewrites to the
space-padded identifier `" pi "` (not a literal decimal) — both exactly
as the lesson specified, and both verified end-to-end:
`Calculator::parse("2 \\pi")` → `"product is 6.283185307"`, reusing
Lesson 0017's `Tok::Const` and Lesson 0016's implicit-multiplication with
zero new logic. `read_group` correctly tracks brace depth for nesting,
`expand` recurses into each `\frac` group's own contents (confirmed via
probe: `"\frac{\pi}{2}"` → `"quotient is 1.570796327"`, the nested `\pi`
fully resolved). Unknown commands (`\alpha`) pass through verbatim,
backslash included, exactly as specified. `\sqrt` left unhandled on
purpose — probed directly, still cleanly `Err(NoMath)` via Lesson 0018's
`SUPPORTED_FUNCS` check, not a silent gap.

**User's own test (`test_latex_preprocessor`) already covers the
lesson's most important teaching beat directly** — it explicitly asserts
`Calculator::parse("\frac{1}{0}") == Err(ParseError::NoMath)`, the exact
asymmetry-with-`"1 / 0"` case section 7 was built around. Not left to be
discovered by chance; deliberately tested.

**Full regression sweep, verified directly, not just trusted from the
green suite:**

```
"2 dogs - 1 dog"        -> Ok("difference is 1 dog")
"10 tax 7%"              -> Ok("result is 10.7")
"iphone 30211 vat 10%"   -> Ok("result is 33232.1")
"0 ^ -1"                  -> Err(NoMath)
"sin 5"                   -> Err(NoMath)
"hello"                   -> Err(NoMath)
"pi" / "sqrt(2)" / "2 ^ 3 ^ 2" -> unchanged, all correct
```

All unchanged. No word or syntax got stolen or broken by the new
backslash-handling entry point.

**One escape-sequence nuance, not a bug, worth a note:** `Calculator::parse("10\\$")`
returns `Ok("result is 10$")` — expands to `"10$"`, which the old
tokenizer's currency parser picks up as a genuine `$10` value (a single
value, "result" label). `Calculator::parse("20\\%")` returns
`Err(Unknown)` — expands to `"20%"`, a lone percent value with no base,
which was already meaningless on its own before this lesson (same
pre-existing shape as a lone `"pi"` before Lesson 0017's gate fix, except
percent never got an equivalent fix since it's not `expr.rs`'s domain).
Neither is new; both are pre-existing tokenizer/gate behavior, just
reachable via a LaTeX escape for the first time.

**Process note:** verified the uncovered cases and regression set via a
temporary probe module appended to `src/transformer.rs`, removed with a
targeted `Edit` afterward (not `git checkout --`), confirmed via
`git diff --stat` that the file matches the committed state exactly.
