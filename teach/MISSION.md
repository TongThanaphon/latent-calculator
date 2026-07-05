# Mission: Building a neuro-symbolic latent-space engine from scratch (Rust, zero deps, no ML)

## Why
The user wants to deeply understand — by writing every line themselves — how a
"neuro-symbolic latent-space" system works, using
[`lidm0707/latent-calculator`](https://github.com/lidm0707/latent-calculator)
(LatCal, a modelless NL calculator: no ML weights, no training, zero deps) as
the concrete target. The outcome isn't "learn Rust" — it's being able to
explain and independently reproduce *why* a hand-set feature vector +
dot-product scoring earns the name "attention," without hiding behind a
training loop.

## Success looks like
- Can explain, unprompted, symbolic `embed` (slot-filling a struct) vs. a real
  ML embedding, and hand-set linear attention (`score = w·φ`, argmax) vs.
  trained transformer attention (Q/K/V, softmax).
- Has hand-written — guided by lessons, not copy-pasted — a tokenizer and an
  `embed → attend → decode` pipeline, and can extend it unaided.
- Can open any `.plans/*.md` file in the reference repo and explain *why*
  that step was taken.
- Own `cargo test` suite passing for the core NL-arithmetic cases end to end.
- Eventually also builds the recursive-descent evaluator (`expr.rs`) and the
  LaTeX preprocessor (`latex.rs`) alongside the core engine.

## Constraints
- Learning Rust **as they go** — do not assume fluency. Explain unfamiliar
  syntax/idioms (pattern matching, lifetimes, `Option`/`Result` chaining)
  the moment they first appear, not before.
- No prior experience writing a tokenizer/lexer or a hand-rolled parser —
  start from true first principles ("what is a token" before "here is the
  token enum").
- No prior background in vectors, dot products, or ML attention — the
  "attention" lessons need a from-scratch math on-ramp, not a refresher.
- The user codes it themselves. Lessons must guide via spec + skeleton +
  checklist + quiz, not hand over finished implementations.
- Full reference-repo scope is the eventual goal, but the user has
  explicitly delegated lesson **ordering** to the teacher rather than
  following the repo's own `.plans/00`–`08` sequence literally — optimize
  for pedagogical progression, not chronological build history.

## Out of scope
- Actual ML training or learned weights of any kind — the reference project
  is explicitly "modelless," and so is this curriculum.
- Symbolic calculus (derivatives/integrals/equation solving) — the reference
  repo itself rejects these as out of scope; no reason to chase them here.
- Building the Dioxus web frontend shown in the reference README — that's a
  downstream consumer of the crate, not part of the core engine being taught.
