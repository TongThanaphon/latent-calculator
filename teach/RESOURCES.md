# Neuro-symbolic latent-space engine — Resources

## Knowledge

- [Repo: `lidm0707/latent-calculator`](https://github.com/lidm0707/latent-calculator)
  The target architecture itself. `README.md` is the spec/behavior table,
  `.plans/*.md` are incremental design-rationale docs written as the author
  built it, `src/*.rs` is ground truth for exact shapes. Use for: the exact
  spec every lesson's task is drawn from. Key files: [`src/tokenizer.rs`](https://github.com/lidm0707/latent-calculator/blob/main/src/tokenizer.rs),
  [`src/transformer.rs`](https://github.com/lidm0707/latent-calculator/blob/main/src/transformer.rs)
  (the "brain"), [`src/expr.rs`](https://github.com/lidm0707/latent-calculator/blob/main/src/expr.rs),
  [`src/latex.rs`](https://github.com/lidm0707/latent-calculator/blob/main/src/latex.rs).
- [Bob Nystrom, _Crafting Interpreters_ — "Scanning"](https://craftinginterpreters.com/scanning.html)
  The canonical, free, high-trust explanation of lexing/tokenizing: what a
  token is, why lexers exist as a separate pass from parsing. Use for: the
  tokenizer milestone (lessons on `tokenize`/`classify`).
- [The Rust Book](https://doc.rust-lang.org/book/) — official, primary-source
  Rust reference. Specific chapters used so far:
  - [Ch4 — Understanding Ownership](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html)
  - [Ch6 — Enums and Pattern Matching](https://doc.rust-lang.org/book/ch06-00-enums.html)
  - [Ch10.3 — Lifetime Syntax](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
  - [`std::option::Option`](https://doc.rust-lang.org/std/option/enum.Option.html)
  Use for: explaining Rust mechanics the moment they show up in a lesson.
- [3Blue1Brown — "Essence of Linear Algebra"](https://www.3blue1brown.com/topics/linear-algebra)
  Visual, intuition-first treatment of vectors and dot products. Use for:
  the from-scratch vectors/dot-product lesson that has to precede "attention."
- [Jay Alammar — "The Illustrated Transformer"](https://jalammar.github.io/illustrated-transformer/)
  Widely trusted, heavily-cited visual explainer of real trained attention
  (Q/K/V, softmax). Use for: contrasting real ML attention against LatCal's
  hand-set, untrained `score = w·φ; argmax` stand-in.
- [Vaswani et al., "Attention Is All You Need"](https://arxiv.org/abs/1706.03762)
  Primary source defining scaled dot-product attention. Use for: grounding
  the claim that LatCal's linear attention is a genuine (if untrained)
  instance of the same mathematical family, not just a metaphor.

## Wisdom (Communities)

- [r/rust](https://reddit.com/r/rust)
  High-traffic, well-moderated. Use for: idiomatic-Rust questions once past
  the guided lessons (error messages, style, crate ecosystem questions).
- [users.rust-lang.org](https://users.rust-lang.org)
  The official Rust user forum — notably beginner-friendly and patient. Use
  for: specific compiler-error, ownership, or lifetime questions that come
  up while coding a lesson's exercise.
- [r/ProgrammingLanguages](https://reddit.com/r/ProgrammingLanguages)
  Parser/lexer/language-design-focused community. Use for: once past the
  tokenizer and `expr.rs` recursive-descent-parser milestones, if the user
  wants outside critique of design choices.

## Gaps

- No single high-trust academic source on "neuro-symbolic AI" as a formal
  field has been pulled in yet — LatCal is a hand-rolled, non-academic
  instance of the idea, and the curriculum currently treats the label at
  face value. Worth a targeted search (e.g. IBM Research's neuro-symbolic AI
  publications) once the curriculum reaches the "why is this even called
  neuro-symbolic" lesson, so that framing rests on more than the repo's own
  README.
