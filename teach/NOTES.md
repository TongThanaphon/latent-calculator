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
- The plausibility gate (`has_anchor` / `has_noise`) — "reject, don't
  guess" as an explicit design principle: today, `Calculator::parse` on
  pure noise (no math signal at all) still tries to compute *something*
  via `Latent::Unknown` → `Err(ParseError::Unknown)`, which is honest but
  undifferentiated from "this looked like math but couldn't be solved."
  The real gate distinguishes "not math at all" (`NotMath`) from "tried
  and failed" (`Unknown`) *before* the tokenizer/embed path fully commits.
  Worth building if/when the user wants that distinction; not required for
  the mission's stated success criteria.

### Milestone C — Extending the calculator (repo-plan-order case studies, later)
10. Vocabulary growth as a read-and-extend exercise, split into two lessons
    — one plan doc each (course correction: originally listed as a single
    roadmap item bundling both plans; split once the two turned out to be
    meaningfully different in size — retain-noun is a variation on existing
    `embed`/`Answer` scaffolding, percent-on-bare-numbers needs a new
    "keyword vocabulary" concept — same "one thing per lesson" rule applied
    throughout Milestone A):
    1. **[PUBLISHED — 0013, not yet done]** `.plans/02-retain-noun.md` —
       `State.units: Vec<String>` + `Answer.unit` + `pick_noun`. Trimmed:
       no keyword-vocab collision check yet (not built until item 2 below)
       — `is_count_noun` is just "alphabetic and not a count-unit." NOT
       trimmed: `pick_noun`'s real `find`-based search across collected
       nouns for one already in the right grammatical form (matches
       `src/transformer.rs` in the reference repo exactly). An early draft
       of this lesson wrongly simplified `pick_noun` to "always take the
       first noun collected" — caught by `advisor()` before publishing,
       since that silently breaks the plan doc's own headline claim
       ("word order does not decide singular vs. plural — value does,"
       e.g. `"1 dog + 4 dogs"` → `"sum is 5 dogs"`, which a first-noun-only
       rule gets wrong). Fixed to match the reference algorithm and added a
       word-order-independence test + spec row before shipping. Folded in
       a gentle rename of the two known typos (`attent`→`attend`,
       `Latent::Unknow`/`ParseError::Unknow`→`Unknown`) as a zero-content
       warm-up, per the standing note in `learning-records/0012`. Verified
       in a scratch crate: 37/37 tests green, `cargo clippy` clean.
    2. `.plans/01-percent-on-bare-numbers.md` — tax/vat/discount as a small
       keyword vocabulary, loose-number recovery from glued/comma-separated
       words. Bigger lesson (new "keyword" concept, not a variation on
       existing scaffolding) — build after 0013 is done.
11. Recursive-descent parsing from scratch (new `expr.rs`): precedence
    climbing, parentheses, unary minus, self-gating lexer.
12. Extending the grammar: power (`^`, right-assoc), implicit
    multiplication, more functions — reference `.plans/07-more-operators.md`.
13. LaTeX preprocessing (new `latex.rs`): the string-rewriting-preprocessor
    pattern, and why it's a *preprocessor* rather than baked into the
    tokenizer.
14. Capstone: numeric limit by closed-form substitution — reference
    `.plans/08-numerical-limit.md`. Ties `expr.rs` and `transformer.rs`
    together; good "final exam" for the whole mission.

## Open threads for future sessions
- Consider building `teach/reference/glossary.html` once a handful of terms
  have actually been *used correctly* by the user (see learning-record
  rules) — don't front-load it.
- The "why neuro-symbolic" framing question (see RESOURCES.md Gaps) is
  worth a dedicated aside once Milestone B is complete and the label can be
  evaluated against real literature, not just the repo's README.
