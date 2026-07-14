# Notes — working scratchpad

## User preferences
- Codes it themselves. Lessons must give spec + skeleton + checklist + quiz —
  never a finished, paste-in solution.
- Learning Rust "as I go" — explain new syntax/idioms the moment they appear
  (don't assume fluency, don't front-load a Rust course either).
- Wants the *full* reference-repo scope eventually (including `expr.rs`'s
  recursive-descent evaluator and `latex.rs`'s preprocessor), but explicitly
  said: "you can plan new sequence as you think it will best for me to
  learn" — i.e. ignore the repo's own `.plans/00`-`08` chronological order
  and sequence for pedagogy instead.
- Local crate already scaffolded by the user: `Cargo.toml` (edition 2024,
  zero deps, package name `latent-calculator`), empty `src/lib.rs` (declares
  `pub mod tokenizer; pub mod transformer;`), empty `src/main.rs` (hello
  world), empty `src/tokenizer.rs`, empty `src/transformer.rs`. Note: no
  `expr.rs`/`latex.rs` stubbed yet and `lib.rs` doesn't declare them —
  matches the "core engine first" milestone ordering below. Add those
  modules only when we reach Milestone C.

## Planned lesson roadmap (living document — update as sessions progress)

### Milestone A — Tokenizing & Rust foundations
1. **[DONE — 0001]** What is a token? Build a minimal `Number`/`Op`
   tokenizer, no lifetimes yet (`enum`, `match`, `Vec`, `Option`, `parse`).
2. **[DONE — 0002]** Borrowing & lifetimes: add `Word(&'a str)` — why Rust
   forces `Token<'a>` the moment a variant borrows from the input.
3. **[DONE — 0003]** Splitting glued operators (`"5+3"` → 3 tokens):
   `split_ops`, the digit guard, `char_indices()`/`len_utf8()` slicing,
   fully-elided lifetimes. Resolves the gap flagged by lessons 1 & 2's own
   tests. Note: split into its own lesson rather than bundled with
   vocabulary (see below) — one thing per lesson.
4. **[DONE — 0004]** Currency tokens (`$20` / `20$`, either side) — new
   `Currency` (+ `impl` block) and `CurrencySide` (+ `#[default]`) enums,
   struct-like enum variant with named fields, the `?` operator, shared
   `parse_num` helper with an `is_finite` guard (verified real bug:
   `"$inf"` silently parsed to `Currency{value: inf, ...}` without it).
5. **[DONE — 0005]** Percent tokens (`20%`, `"20pct"`, `"20 percent"`) —
   `PercentValue(f64)` (glued) vs. `Percent` (bare marker) as two variants
   on purpose, since combining "20" + "percent" across two tokens needs
   `embed`'s cross-token view, not the tokenizer's. `strip_suffix` +
   `Option::filter` reused from lesson 4.
6. **[DONE — 0006]** Count-units & quantities (`3x` glued vs. `3 times`
   detached) — `Quantity`/`Times` variants, `matches!` macro, manual
   leading-digit-run scan (`split_num_rest`). Correction from original plan:
   there's no lookahead inside `tokenize` itself in the real repo —
   `"3 times 4"` stays three flat tokens; the multiply-vs-quantity call is
   entirely `embed`'s job (Milestone B). Third instance of the same
   "tokenizer defers the decision" gotcha (after `"-3"` and `"20 percent"`).
7. **[DONE — 0007]** Number words (`"three"` → `3.0`) — const `(&str, f64)`
   lookup table, `Iterator::find` (new — first time extracting data from a
   match, not just a bool), tuple-destructuring closure params.

(Steps 4-7 were bundled as one roadmap item before Lesson 0003 was built;
splitting them out matches the "one thing per lesson" rule better — they're
all small, similar-shaped exercises, good for a fast cadence.)

**Milestone A complete as of Lesson 0007.** Tokenizer handles: digit and
word numbers, all four ops (glued or spaced), currency (4 symbols, either
side), percent (3 spellings), count-units/quantities, honest `Word`
fallback. Every "tokenizer defers this decision" moment (`"-3"`,
`"20 percent"`, `"3 times 4"`) was deliberate — Milestone B is where those
deferred decisions get resolved.

1. **[DONE — 0008]** `embed()`: slot-filling a `State` struct from tokens —
   symbolic "embedding" (gather structured slots) vs. what an ML embedding
   is (learned dense vector) — same word, different concept, on purpose.
   Resolved lesson 6's `"3 times 4"` vs. `"3 times"` gotcha via a two-token
   lookahead (`tokens.get(i+1)`/`get(i+2)`, manual `while` index, `i += 2;
   continue;`), plus a second lookahead for `"3 copies"` (number + a
   count-unit `Word`, required making `is_count_unit` `pub`). New: struct
   -level `#[derive(Default)]`, `..Default::default()` struct update syntax,
   `slice::get` vs `[]` panics, child-module-sees-parent-private visibility.
   Scoped down from the real repo's `embed` (skipped NL vocab / root tokens
   / count-noun retention — not built yet, Milestone C territory). Note:
   originally planned to do the vectors/dot-product detour *before* embed
   (see prior message to user) but corrected to embed-first once it was
   clear embed needs zero new math — better to introduce vectors right
   before they're actually used (step 2 below), not two lessons early.
2. **[DONE — 0009]** Vectors, dot products, and argmax from first
   principles — no Rust, no code exercise (interactive numeric-input
   practice + argmax quiz instead, all arithmetic verified programmatically
   before shipping). Also addressed the "is this really attention"
   question head-on: real (trained, softmax-blended) vs. LatCal's
   (hand-set, argmax-hard-pick) — shared dot-product core, missing learning
   + soft blending. New reference doc:
   `reference/vectors-and-attention-math.html`.
3. **[DONE — 0010]** `features()`/`score()` in Rust — trimmed to 9 features
   / 5 classes (matching what `State` actually has; real repo has 18/10,
   the rest depend on NL vocab not built yet). New: fixed-size arrays
   `[f64; N]` vs. `Vec`, enum explicit discriminants + `as usize` indexing,
   dot product as `.zip().map().sum()`. Every WEIGHTS number and every
   spec-table score verified against real `rustc` output before publishing
   (float equality with `assert_eq!` is normally risky — confirmed safe for
   these specific values). Deliberately stopped short of argmax-selection
   code (`total_cmp`/`max_by`) — that's lesson 4 (`attend`) below. Built a
   cliffhanger ending: naive argmax over ALL classes unconditionally picks
   PercentOf for a totally empty input (bias 0.09 is simply the largest),
   motivating why `attend` needs an applicability gate, not just a ranking.
4. **[DONE — 0011]** `attend()`: `Latent` enum (carries operands +
   currency/side, since `decode` will only ever see the winning `Latent`,
   not the original `State`) + 4 `try_*` gate functions (`Option<Latent>`
   = "attention mask") + `into_iter().filter_map().max_by(total_cmp).map().unwrap_or()`.
   Resolved lesson 10's cliffhanger for real: empty input now correctly
   returns `Unknown` (every gate fails, only the always-present Unknown
   candidate survives `filter_map` — no bias-only false win). Also built a
   genuine two-candidate competition case (`"3x 20$"`: both `TotalCost` and
   `Single` pass their gates, `TotalCost` wins purely on score, 6.07 vs
   2.02, reusing Lesson 0010's verified numbers). New: slice pattern
   `[v]`, `into_iter()` vs `iter()`, `filter_map`, `max_by`, `total_cmp`,
   `unwrap_or`. All verified in a scratch crate (21 tests) before writing
   the lesson.
5. **[DONE — 0012]** `decode()` (+ `apply`/`fold`/`label_of`) + `Answer`
   (`pub struct`, first one authored) + `fmt_num` (float-noise snapping,
   `.fract()`) + `Calculator`/`Calculator::parse`/`ParseError` — the full
   pipeline wired end to end for the first time. `main.rs` updated to
   actually run it; every output line verified against real `cargo test`
   output before publishing. New: `split_first`, `fold` (the general
   primitive `.sum()` sits on top of), tuple-of-two match, `format!` +
   captured identifiers, unit struct. Framed decode as the "symbolic" half
   completing the "neuro" half (embed/attend) — literally why the mission
   is called neuro-symbolic.

**Milestone B declared complete as of Lesson 0012** — re-scoped: the
plausibility gate (formerly step 6 here) turned out not to be required for
"the core engine is built and understood" (MISSION.md's success criteria
don't mention it), so it's been moved below as an optional Milestone B
addendum rather than a blocker. This is a correction worth being explicit
about, same as the embed-vs-vectors-ordering and lookahead-in-tokenize
corrections earlier in this file.

### Optional Milestone B addendum (not required to call B "done")
- The plausibility gate — promoted to Milestone C item 14 below once
  Lesson 0017 gave it a concrete motivating example (the `"2 pi"`
  noun-echo bug). See item 14 for current details; not required for the
  mission's stated success criteria, but no longer just a "someday" note.

### Milestone C — Extending the calculator (repo-plan-order case studies, later)
10. Vocabulary growth as a read-and-extend exercise, split into two lessons
    — one plan doc each (course correction: originally listed as a single
    roadmap item bundling both plans; split once the two turned out to be
    meaningfully different in size — retain-noun is a variation on existing
    `embed`/`Answer` scaffolding, percent-on-bare-numbers needs a new
    "keyword vocabulary" concept — same "one thing per lesson" rule applied
    throughout Milestone A):
    1. **[DONE — 0013]** `.plans/02-retain-noun.md` — `State.units:
       Vec<String>` + `Answer.unit` + `pick_noun`. Trimmed: no keyword-vocab
       collision check yet (not built until item 2 below) — `is_count_noun`
       is just "alphabetic and not a count-unit." NOT trimmed: `pick_noun`'s
       real `find`-based search across collected nouns for one already in
       the right grammatical form (matches `src/transformer.rs` in the
       reference repo exactly). An early draft of this lesson wrongly
       simplified `pick_noun` to "always take the first noun collected" —
       caught by `advisor()` before publishing, since that silently breaks
       the plan doc's own headline claim ("word order does not decide
       singular vs. plural — value does"). Fixed to match the reference
       algorithm before shipping.

       User's first pass (verified via `cargo test`/reading the file) got
       the core logic right — `pick_noun` was retyped correctly, not
       copy-pasted — but section 0's typo cleanup partially regressed
       (`attent`→`attennd`, a new typo; `ParseError::Unknow` untouched) and
       test coverage had a real gap (no `to_sentence()` assertions, and the
       one `pick_noun` test put the matching candidate first, so it didn't
       exercise the search-past-a-mismatch path). Reported to the user;
       they explicitly asked the agent to fix it directly rather than
       redoing it themselves — see `learning-records/0014` for the
       full, honestly-attributed account (which parts are the user's
       actual output vs. the agent's corrective pass). Final state: 28/28
       tests, `cargo clippy` clean.
    2. **[PUBLISHED — 0014, not yet done]** `.plans/01-percent-on-bare-numbers.md`
       — new `Latent::PercentPrice`/`try_percent_price`/`OpClass::PercentPrice`/
       `Features::HasTaxOrDiscount` (the familiar add-an-operation shape from
       Lessons 0010–0012, reused, not new), plus the two genuinely new pieces:
       `embed` reading a `Word` token's actual identity for the first time
       (`classify_word`, dispatching on `"tax"`/`"vat"`/`"discount"`), and two
       resulting collisions — `is_count_noun` must exclude percent keywords
       *from inside the function* (ordering alone doesn't work here, unlike
       Lesson 0013's count-unit/noun collision, because the noun branch's
       `i += 2; continue` would skip the word's own turn at `classify_word`
       entirely), and `try_percent_of`'s gate needed `!has_tax && !has_discount`
       so it and `try_percent_price` stay mutually exclusive (Lesson 0011's
       gates-decide-legitimacy principle). Trimmed: `loose_number`/
       `is_known_suffix` (glued `"90tax"`, comma `"30,211"`) deferred — verified
       against the reference's own test file that these are a genuinely
       separable sub-feature (its own test, `thousands_separators_and_glued_keyword`,
       kept apart from the two tests this lesson's spec is drawn from).
       Vocabulary trimmed to `tax`/`vat`/`discount` (reference also has
       `tip`/`off`/`sale`/`save`). `Bias` kept last in the `Features` enum,
       matching the reference's own convention (checked
       `/tmp/ref_transformer.rs` rather than guessing). Verified in a scratch
       crate against the reference's own exact test values: 22/22 tests green,
       `cargo clippy` clean. Explicitly the largest lesson yet (~10 touch
       points vs. 3–5 for prior lessons) — framed in the lesson itself as
       "mostly a pattern you already know, twice, plus one new idea and its
       two collisions," per `advisor()` guidance, rather than split (a
       keyword-recognition-only half would set `has_tax` with nothing
       consuming it — no working end-to-end result, breaking the
       every-lesson-ends-in-a-runnable-result pattern).
11. **[DONE — 0015]** Recursive-descent parsing from
    scratch (new `expr.rs`): precedence climbing, parentheses, unary minus,
    self-gating lexer — reference `.plans/04-full-math-expression.md`
    (checked directly: functions/constants/power are explicitly out of
    scope in the reference's *own* original plan too, deferred to
    `.plans/07`, matching this lesson's trim exactly — not an arbitrary
    simplification). Motivated by three real, verified bugs in the
    existing NL pipeline (`"2 + 3 * 4"` → `"sum is 9"`, wrong;
    `"(2 + 3) * 4"` → `"result is 4"`, wrong, parens aren't tokenized at
    all; `"10 / 2 - 3"` → `"quotient is 1.666666667"`, wrong — `try_arith`
    folds every number through only the *first* op it sees). Grammar:
    `expr := term (('+'|'-') term)*`, `term := unary (('*'|'/') unary)*`,
    `unary := ('+'|'-') unary | primary`, `primary := number | '(' expr ')'`
    — four mutually-recursive `Parser` methods, the first mutual recursion
    and first method-bearing struct-with-mutation in the project. Wired
    into `Calculator::parse` as a fast path tried *before* `tokenize`,
    falling through unchanged when `expr::evaluate_labelled` returns
    `None` (self-gating lexer: any letter/`$`/`%` fails the whole lex).
    Verified in a scratch crate: 45/45 tests, `cargo clippy` clean,
    including that all Lesson 0013/0014 paths (noun sentences, tax
    sentences, `3x 20$`, `20% 5`) fall through completely untouched.
    Explicit, `advisor()`-verified honesty check before publishing: the
    lesson does **not** claim `expr.rs` makes `Calculator::parse` robust to
    malformed math — confirmed by direct probe that `"5 / 0"` still prints
    `"quotient is inf"` (the guard only stops `expr.rs` itself from ever
    emitting `inf`; the pre-existing, already-logged "reject, don't guess"
    gap in the NL fallback is untouched by this lesson) and that
    `"(2 + 3"` falls through to `"result is 3"` rather than any kind of
    rejection. Also flagged: `label_of` only special-cases exactly
    `bin_ops == 1`, so `"9 - 3 - 1"` gets `"result"` not `"difference"`
    even though every op matches — faithful to the reference, not a bug,
    documented so an exploratory test doesn't read as a regression.
    Biggest *conceptual* leap yet (first recursive grammar) but not split —
    the four grammar functions are one coupled idea, and splitting would
    strand the lexer (the easy, familiar half) away from the parser (where
    all the new weight actually is).

    User's first submission had the core grammar entirely correct
    (mutual recursion genuinely understood, both opening bugs fixed) but
    one real bug: `b'n'` instead of `b'\n'` in the lexer's whitespace
    match — a dropped backslash that silently let a literal `n` character
    through as if it were whitespace, breaking the self-gating property
    (`"5 + 3n"` wrongly evaluated instead of falling through). Not caught
    by the test suite; found by directly probing `Calculator::parse("5 + 3n")`
    rather than trusting `cargo test`'s green result alone. Reported; user
    fixed it themselves, confirmed via re-probe. Two Definition-of-Done
    items (a malformed-expression rejection test, a `main.rs` precedence
    demo) were flagged once and left open by the user's explicit choice to
    move on — not pursued further, not blocking. Full account in
    `learning-records/0016`, including a process note: mid-verification,
    the agent accidentally destroyed the user's uncommitted work with an
    overly-broad `git checkout --` (meant to remove a temp probe test,
    reverted the whole file instead) — fully recovered from the agent's
    own prior tool output, verified, and now safely committed. No lasting
    damage, but logged as a reminder to always remove scratch test code
    with a targeted edit, never a file-level checkout, when other
    uncommitted changes share the file.
12. **[DONE — 0016]** `.plans/07-more-operators.md`,
    split (course correction, same "one thing per lesson" rule as item 10):
    the reference plan bundles power, implicit multiplication, and
    functions/constants into one task list, but this lesson does only the
    first two. Real seam, not an arbitrary cut — the reference's own
    implicit-mult trigger list is `Num`/`Const`/`Func`/`LParen`; with no
    `Const`/`Func` token kind built yet, that list degrades cleanly to just
    `LParen`, with nothing half-built. New grammar rule `power` inserted
    between `unary` and `primary` (`power := primary ('^' unary)?`,
    right-associative — exponent side recurses into `unary`, not a loop,
    which is the whole mechanism); `unary`'s fallback arm now calls
    `power()` instead of `primary()` directly, everything else in the
    existing four methods untouched. `apply_pow` reapplies Lesson 0015's
    division-guard idea one level up (`0.0.powf(negative)` silently gives
    `inf`, same as `x / 0.0`; guarded explicitly + a general
    `is_finite()` backstop). Implicit multiplication is one new match arm
    in `term`'s existing loop, keyed on `is_implicit_starter` (a
    predicate, not a fixed token) — calls the same `note_binop(Tok::Star)`
    a real `*` would, so `"2(3)"` and `"2 * 3"` both label `"product"`
    (flagged explicitly in the lesson as a pre-empted surprise, not a
    bug). Deliberately excludes a bare `Tok::Num` as a starter — `"2 3"`
    stays rejected, matching Lesson 0015's reject-don't-guess principle
    rather than introducing a new confident-wrong-guess case.

    Verified in a scratch crate: 45/45 tests, `cargo clippy` clean,
    including new end-to-end `Calculator::parse` coverage (not just
    `evaluate_labelled`) added specifically after `advisor()` flagged that
    every drafted test asserted the tuple-returning helper, not the
    sentence-producing entry point actually shown in the lesson's spec
    table — same class of gap as Lesson 0015's `"5 / 0"` catch. That check
    surfaced a real, lesson-worthy case: `"0 ^ -1"` is correctly rejected
    by `apply_pow`, but `Calculator::parse("0 ^ -1")` still answers
    `"difference is -1"` — the *old* NL pipeline reading `^` as noise and
    the rest as plain subtraction, a plausible-looking wrong answer to a
    different, mis-parsed question (more insidious than Lesson 0015's
    `"quotient is inf"`, since `-1` doesn't look obviously broken). Framed
    directly in section 6 and quiz Q4, not hidden.

    User's submission was correct on every point, first pass — cleanest
    yet, no bugs found. `power`'s exponent side correctly calls
    `self.unary()` (right-associative, confirmed via `2 ^ 3 ^ 2 = 512`),
    `apply_pow` guards both named cases, `term`'s new arm is additive and
    correctly excludes bare numbers as implicit-mult starters. Their own
    test already asserts through `Calculator::parse(...).to_sentence()`
    (not just `evaluate_labelled`) for 5 of 10 spec rows; the other 5
    (`(2)(3)`, `2(-3)`, `0 ^ -1`, `2 - 3`, `2 3`) verified by direct probe
    instead of assuming the green suite implied full coverage — all
    matched the spec table exactly. `main.rs`'s demo list still not
    updated (same optional item left open after Lesson 0015 too); not
    blocking. Full account in `learning-records/0017`.
13. **[DONE — 0017]** Functions and constants — course
    correction on this roadmap item itself: it previously cited only
    `.plans/07-more-operators.md`'s function task, but reading that task
    closely (`"add abs/floor/ceil/asin/acos/atan"`) only makes sense
    against a base set that doesn't exist yet in this project. The base
    set — `pi`/`e` plus `sin`/`cos`/`tan`/`sqrt`/`log`/`ln`/`exp` — actually
    comes from a different, earlier plan this roadmap had never accounted
    for: `.plans/06-functions-and-honest-rejection.md`. This lesson is
    that plan's tasks 0–2 (constants, the first function batch, and the
    gate refinement so a lone `pi`/`sqrt(2)` isn't treated like a bare
    number) — the largest expr.rs change yet and, per `advisor()`, not
    purely additive like Lesson 0016: `label_of` gains a `has_func`
    parameter and `evaluate_labelled`'s rejection gate changes shape, so
    the lesson is framed accordingly rather than as "just slot two rules
    in." Plan 06's task 3 (noise-gate tightening / reject-don't-guess) is
    deliberately deferred — it's not an `expr.rs` change at all, it's the
    same plausibility-gate work already logged as the Optional Milestone B
    addendum, worth its own lesson. The six extra `.plans/07` functions
    (`abs`/`floor`/`ceil`/`asin`/`acos`/`atan`) add no new concept over the
    batch this lesson builds — folded into Lesson 0017's Definition of
    Done as an optional "extend the table yourself" line, not a separate
    lesson (same "would strand a half-feature" reasoning as 14/15/16).

    The critical risk this lesson's own plan doc names directly: this is
    the first time `expr::lex` accepts *letters* at all — every prior
    lesson's self-gating guarantee rested on "any letter kills the whole
    lex." Verified in a scratch crate (49 tests) that no existing NL input
    got silently stolen by the new identifier table: every Lesson
    0013–0016 regression input (`"2 dogs - 1 dog"`, `"10 tax 7%"`,
    `"5 discount 10%"`, `"iphone 30211 vat 10%"`, `"3 times 4"`,
    `"hello"`) still routes through `Calculator::parse` completely
    unchanged, run end-to-end (not just through `evaluate_labelled` —
    that gap bit Lesson 0015 and almost bit this one too, per
    `advisor()`). Also found and verified a genuine, concrete "before" bug
    for the lesson's opening (in the spirit of Lesson 0015's three real
    bugs, sharper than Lesson 0016's "can't do this at all" framing):
    `Calculator::parse("2 pi")` *currently* (pre-lesson) returns
    `"result is 2 pi"` — `pick_noun`'s Lesson 0013 machinery treats the
    bare word `"pi"` exactly like `"dogs"`, a noun to echo back, since
    it's alphabetic and matches none of the existing keyword checks. After
    this lesson: `"product is 6.283185307"`, the mathematical constant,
    not a misread noun.

    Domain guards (`sqrt(-1)`, `ln(0)`, `log(-5)` → `None` from
    `apply_func`) reprise Lesson 0016's `apply_pow` guard idea, and this
    time the fall-through is honest rather than surprising: confirmed
    `Calculator::parse("sqrt(-1)")` → `Err(Unknown)` (not a
    plausible-looking wrong answer like Lesson 0016's `"0 ^ -1"` case) —
    worth contrasting explicitly, not assuming it repeats the same shape.

    User's submission was correct on every point, first pass, including
    the highest-risk check the lesson called out (every Lesson 0013–0016
    NL input re-verified unchanged against the actual committed code, not
    just trusted from a green suite). Two nice additions beyond spec:
    `test_functions` asserts `Calculator::parse("sqrt(-1)") ==
    Err(ParseError::Unknown)` directly (the exact end-to-end fallthrough
    check section 8 called for), and `src/main.rs`'s demo list gained a
    `"sqrt(-1)"` entry, closing an optional item left open since Lesson
    0015. One honest nuance found and logged, not a bug: `"sin 5"`
    (missing parens) falls through to `"result is 5"` — `expr.rs`
    correctly rejects it, but the old NL pipeline silently drops the
    unrecognized word `"sin"` as noise and answers from the leftover bare
    `5`, same shape as the already-logged `"0 ^ -1"` gap. Full account in
    `learning-records/0018`.
14. **[DONE — 0018]** The plausibility gate
    (`.plans/06`'s task 3, "reject, don't guess") — promoted from the
    Optional Milestone B addendum above into the numbered roadmap, since
    Lesson 0017's own "what's next" pointed here directly. The `"2 pi"`
    bug itself was already fixed by Lesson 0017 (constants are real math
    now), so this lesson opens with a fresh instance of the same shape —
    `"5 banana"` → `"result is 5 banana"` — plus the `"sin 5"`/`"0 ^ -1"`
    nuances found verifying Lessons 0017/0016. New `ParseError::NotMath`
    variant, distinguishing "not math at all" from "tried and failed"
    (`Unknown`) — lives entirely in `transformer.rs`, not `expr.rs`.

    **Real deviation from the reference, verified before committing to
    it, not assumed:** the reference's own `looks_structured` treats
    `+`/`-`/`*`/`/` as automatic "this looks like broken math" signals —
    copying that literally broke this project's own existing
    `parse_noun_to_sentence` test (`"2 dogs - 1 dog"` → `Err(NotMath)`
    instead of the correct sentence), because unlike the reference at
    this point in *its* history, this project's NL vocabulary still uses
    raw operator characters directly (Lesson 0013's whole premise).
    Trimmed `STRUCT_SYMBOLS` to only `(`/`)`/`^` — characters the NL
    tokenizer has never claimed — plus a known-function-name word check.
    Re-verified 36/36 green after the trim, all target fixes still
    correct. `has_anchor` also trimmed to this project's actual `State`
    fields (7 of them: percent/tax/discount/ops/prices/quantities/percents)
    and deliberately excludes `numbers`/`units` — a bare number next to a
    captured noun is exactly the case meant to fail this check, not pass
    it. `is_math_keyword` trimmed to this project's actual vocabulary
    (tax/discount words only — the reference's much larger NL-verb
    vocabulary from `.plans/05` was never built here).

    Per `advisor()`: verified the honest gap this lesson does **not**
    close, rather than assuming "reject, don't guess" now means what its
    name suggests universally. `Calculator::parse("1 / 0")` still returns
    `Ok("quotient is inf")` — same already-logged gap from Lesson 0015's
    `"5 / 0"`, still open, because `/` can't be treated as a
    structural-only signal here (section 2's deviation) and a real `Op`
    token makes `has_anchor` true regardless. Framed explicitly in the
    lesson (section 5, quiz Q4), not glossed over.

    One deliberate, called-out test migration: Lesson 0017's own
    `test_functions` asserted `Calculator::parse("sqrt(-1)") ==
    Err(ParseError::Unknown)`; this lesson's Definition of Done requires
    updating it to `Err(ParseError::NotMath)` — a genuine refinement
    (more precise error, not a behavior revert), explicitly flagged in
    the lesson so it doesn't read as an unexplained broken test.

    User's submission was correct on every point, first pass — same
    trims, same wiring order, same exclusions (`numbers`/`units` out of
    `has_anchor`). Minor naming drift, harmless: renamed
    `ParseError::NotMath` → `NoMath`, `looks_structured` →
    `look_structured`, `is_math_keyword` → `is_match_keyword` — same
    logic throughout, just different spellings than the lesson used
    (consistent with earlier small retyping drifts this course has
    already seen and not corrected on the user's behalf, e.g. `attennd`,
    `sigular`). Rather than editing the old `sqrt(-1)` assertion in
    place, closed off the `sin(0) + 1` test where the DoD expected the
    edit and added a new dedicated `test_error_no_math` test covering
    `sqrt(-1)` plus two extra cases (`"5 banana"`, `"hello"`) beyond what
    was required — a reasonable structural call, not pushed back on.
    Full regression sweep (Lessons 0013–0017 inputs, plus the
    `"1 / 0"`/`"2 +"` honest gap) re-verified directly against the
    committed code, not just trusted from the green suite: everything
    matches the lesson's spec table exactly, including the two rows that
    are supposed to stay unfixed. Full account in `learning-records/0019`.
15. **[DONE — 0019]** LaTeX preprocessing (new
    `latex.rs`) — reference `.plans/00-latex-and-nl.md`, but deliberately
    only its LaTeX half; the plan's other half (a large NL vocabulary
    expansion — `"die"`/`"lost"`/`"gone"` triggering subtraction, full
    sentences like `"I have 2 dogs and one is die"`) is the same class of
    scope this course has stayed out of since Lesson 0013, not built
    here. Also trimmed *within* the LaTeX half: `\sqrt`/`\sqrt[k]{}`
    (roots) deferred, since the reference's own version needs a genuinely
    new `Token::Root`/`Latent::Root` — real pipeline machinery, not a
    rewrite into existing syntax, breaking this lesson's "zero new
    Token/Latent" shape. Verified the deferral is honest, not a silent
    gap: `Calculator::parse("\sqrt{9}")` still cleanly returns
    `Err(NoMath)`, because unexpanded `"sqrt"` is already one of Lesson
    0018's `SUPPORTED_FUNCS` — the plausibility gate catches it on its
    own, no new code needed.

    First lesson in the whole course needing **zero** new `Tok`/`Latent`/
    `ParseError` variants — every supported command (`\frac`, `\dfrac`,
    `\tfrac`, `\times`, `\cdot`, `\div`, `\pi`, `\left`/`\right`, spacing
    commands, single-char escapes) rewrites into syntax `expr.rs`/the NL
    tokenizer already fully understand. `expand(&str) -> String` runs
    once, at the very top of `Calculator::parse`, before anything else —
    the rest of the pipeline is completely untouched.

    Two real, verified deviations from the reference, not assumed:
    - `\times`/`\cdot` rewrite to ASCII `*` here, not the reference's
      Unicode `×` — this project's tokenizer/`expr.rs` never built
      Unicode-operator support (never needed it before), so rewriting to
      a character neither recognizes would just trade one unrecognized
      symbol for another.
    - `\pi` rewrites to the *identifier* `" pi "` (space-padded), not a
      literal decimal like the reference's `PI` constant string. Tried
      the literal-decimal approach first — it silently broke `"2\pi"`
      (expands to two bare numbers, which Lesson 0016's grammar
      deliberately never treats as multiplication). Reusing Lesson
      0017's `Tok::Const` + Lesson 0016's implicit-mult instead makes
      `"2\pi"` correctly resolve as a product, with zero new logic
      anywhere outside `latex.rs`.

    Per `advisor()`: verified an asymmetry before writing the honest-gap
    section rather than assuming it matches Lesson 0018's already-logged
    one. `Calculator::parse("1 / 0")` still returns `"quotient is inf"`
    (unchanged, still open) — but `Calculator::parse("\frac{1}{0}")`
    returns `Err(NoMath)`, because the parens `\frac`'s expansion
    introduces route it through `look_structured` before the old
    pipeline's unguarded division ever runs. Same math, different
    outcome, purely from which early-exit the input happens to hit —
    documented explicitly (section 7, quiz Q4), not silently fixed or
    silently ignored.

    User's submission was correct on every point, first pass — byte-for-
    byte match on both deviations (ASCII `*`/`/` for `\times`/`\cdot`/`\div`,
    identifier-based `\pi`), correct brace-depth tracking in `read_group`,
    correct recursive `expand` call inside `\frac`'s own arm. Their own
    `test_latex_preprocessor` already asserts the `\frac{1}{0}` →
    `Err(NoMath)` asymmetry directly, not left to be found later. Full
    regression sweep (Lessons 0013–0018 inputs, `\sqrt` deferral honesty)
    re-verified directly against the committed code: everything
    unchanged. One escape-sequence nuance noted, not a bug:
    `Calculator::parse("10\\$")` → `"result is 10$"` (the old currency
    parser correctly picks up the expanded `"10$"`), `Calculator::parse("20\\%")`
    → `Err(Unknown)` (a lone percent value was already meaningless before
    this lesson — pre-existing, not new). Full account in
    `learning-records/0020`.
16. **[PUBLISHED — 0020, not yet done]** Capstone: numeric limit by
    closed-form substitution — reference `.plans/08-numerical-limit.md`.
    Ties `expr.rs` and `transformer.rs` together; final lesson of the
    planned curriculum. Substitution, not symbolic limits: `expr::evaluate`
    (new, ungated — needed so `lim x->0 of 1` doesn't get wrongly treated
    as a bare-number NL fallback) + `expr::is_known_ident` (trimmed to
    this project's actual 9 identifiers, not the reference's 15) +
    `parse_limit_form`/`substitute_var`/`try_limit` in `transformer.rs`,
    wired as the very first check in `Calculator::parse`, before the
    `expr.rs` fast path. `substitute_var` wraps the point in parens —
    verified load-bearing, not cosmetic: `"lim x -> -1 of x^2"` needs
    `"(-1)^2" = 1`, since the unparenthesized splice `"-1^2"` evaluates
    to `-1` under Lesson 0016's own unary/power grammar.

    Real bug found and fixed, found only by this lesson's own
    verification, not present in any single prior lesson's tests:
    `"lim x -> 0"` (malformed, missing `"of ..."`) answered
    `"result is 0"` — not from any one broken piece, but from three
    separately-correct lessons composing unexpectedly: Lesson 0006's
    `"x"` = multiplication-marker vocabulary produces a real `Op` token,
    which Lesson 0018's `has_anchor` correctly reads as a genuine anchor,
    letting the plausibility gate pass while everything else drops as
    noise. Fixed by adding `CALCULUS_WORDS`
    (`lim`/`limit`/`derivative`/`differentiate`/`integral`/`integrate`/`dx`/`dy`)
    to `look_structured`'s word check — same mechanism as Lesson 0018's
    `SUPPORTED_FUNCS`, extended to calculus vocabulary this project will
    never support but should honestly reject.

    Per `advisor()`: the capstone's honest-gap section is its sharpest
    teaching moment, and the first draft of it would have overclaimed.
    Verified precisely rather than writing "singular limits are honestly
    rejected" and stopping: `Calculator::parse("lim x -> pi/2 of tan(x)")`
    returns `Ok("limit is 16331239353195370")` — a huge but finite
    number, not `NoMath`, because `π/2` has no exact `f64` representation,
    so the substituted `tan()` call is a division by a very small float,
    not an exact `0/0`. `is_finite()` has nothing to object to.
    Substitution only refuses *exact* failures; a pole floating-point
    arithmetic merely slides past reads as a real answer — the same
    "don't extrapolate from the last gap you found" trap Lesson 0019's
    own closing quiz tested, now applied to this lesson's own headline
    feature. Documented explicitly (section 8, quiz Q4), not glossed
    over or chase-fixed.

## Open threads for future sessions
- Consider building `teach/reference/glossary.html` once a handful of terms
  have actually been *used correctly* by the user (see learning-record
  rules) — don't front-load it.
- The "why neuro-symbolic" framing question (see RESOURCES.md Gaps) is
  worth a dedicated aside once Milestone B is complete and the label can be
  evaluated against real literature, not just the repo's README.
