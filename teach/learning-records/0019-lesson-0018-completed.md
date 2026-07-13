# Lesson 0018 completed — plausibility gate correct, minor naming drift

`cargo test` (37/37) and `cargo clippy` (clean) pass. Read
`src/transformer.rs` directly, and separately probed the full spec table
plus the complete Lesson 0013–0017 regression set against the actual
committed code.

**Logic is entirely correct.** `STRUCT_SYMBOLS` trimmed to exactly
`['(', ')', '^']` (not `+`/`-`/`*`/`/` — the deviation from the reference
this lesson exists to teach), `SUPPORTED_FUNCS` matches Lesson 0017's
7 functions, `has_anchor` checks exactly the 7 correct `State` fields and
correctly excludes `numbers`/`units`, `has_noise`/keyword-check trimmed to
this project's actual vocabulary (tax/discount only). Both gates wired
into `Calculator::parse` in the right order (structured check on the raw
string before `tokenize`; anchor/noise check after `embed`, before
`attend`).

**Naming drift from the lesson's spec, functionally harmless.** The user
renamed three identifiers the lesson spelled out explicitly:
`ParseError::NotMath` → `NoMath`, `looks_structured` → `look_structured`,
`is_math_keyword` → `is_match_keyword`. None of these affect behavior —
same fields, same logic, same wiring — just different spellings than the
lesson used. Consistent with earlier small retyping drifts this course
has already seen (`attennd`, `sigular`, `test_precendence`) — noted, not
flagged as an error, not corrected on the user's behalf.

**Full verification, not just trusting the green suite.** Probed every
spec-table row and regression input directly:

```
"0 ^ -1"                 -> Err(NoMath)                    [fixed]
"sin 5"                  -> Err(NoMath)                    [fixed]
"why 2 dog and 1 cat"    -> Err(NoMath)                    [fixed]
"2 dogs - 1 dog"         -> Ok("difference is 1 dog")      [regression: clean]
"iphone 30211 vat 10%"   -> Ok("result is 33232.1")        [regression: clean]
"3 times 4"              -> Ok("product is 12")            [regression: clean]
"2 ^ 3 ^ 2"               -> Ok("result is 512")            [regression: clean]
"pi"                      -> Ok("result is 3.141592654")    [regression: clean]
"1 / 0"                   -> Ok("quotient is inf")          [honest gap: still open, as documented]
"2 +"                     -> Ok("result is 2")              [honest gap: still open, as documented]
```

Everything matches the lesson's spec table exactly, including the two
rows the lesson explicitly says should stay unfixed.

**Good test-structuring choice beyond the letter of the spec.** Rather
than editing Lesson 0017's `test_functions` in place (swapping
`Unknown` → `NoMath` inline, as the lesson's DoD literally asked), the
user closed `test_functions` after its last unaffected assertion and
added a new dedicated `test_error_no_math` test covering `sqrt(-1)`,
plus two more cases (`"5 banana"`, `"hello"`) not required by the DoD.
Same net effect, arguably better organized — a new error variant getting
its own test module is a reasonable call, not a deviation worth pushing
back on.

**Process note:** verified the regression set via a temporary probe
module appended to `src/transformer.rs`, removed with a targeted `Edit`
afterward (not `git checkout --`), confirmed via `git diff --stat` that
the file matches the committed state exactly.
