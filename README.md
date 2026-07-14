# latent-calculator

A natural-language calculator, written from scratch in Rust with **zero
dependencies** and **no machine learning**. It reads plain English (or a
useful subset of LaTeX) and answers with a full sentence:

```
5 + 3          -> sum is 8
4 times 2      -> product is 8
$20            -> result is $20
3x of $20      -> total is $60
2 dogs - 1 dog -> difference is 1 dog
2 + 3 * 4      -> result is 14
2 ^ 3 ^ 2      -> result is 512
sqrt(2)        -> result is 1.414213562
2 * pi         -> product is 6.283185307
10 tax 7%      -> result is 10.7
\frac{6}{2}    -> quotient is 3
Hello          -> sorry, I could not understand that
```

## Why "neuro-symbolic"?

The core pipeline (`tokenize` → `embed` → `attend` → `decode`) is a small,
hand-built imitation of a neural pipeline, using entirely symbolic,
hand-set weights instead of anything learned:

- **`embed`** turns tokens into a structured `State` (numbers, operators,
  prices, percents, quantities, count nouns) — the "embedding" here means
  slot-filling, not a learned dense vector.
- **`attend`** scores every candidate interpretation of the input against
  a small, hand-picked weight matrix and a real dot product, then
  `argmax`-picks the winner — the same math a trained attention layer
  uses, just with weights a human set instead of ones learned from data.
- **`decode`** turns the winning candidate into an actual number and a
  label (`sum`, `product`, `difference`, `quotient`, `result`, `total`).

Alongside that sits a completely separate, deterministic
recursive-descent arithmetic parser (`expr.rs`) for anything that's pure
math — precedence, parentheses, exponents, implicit multiplication,
functions, and constants — tried first on every input, falling back to
the neuro-symbolic pipeline only when it doesn't apply.

## What it understands

**Arithmetic** — the four basic operators (glued or spaced: `3+4`,
`3 + 4`), number words (`three times two`), and a full recursive-descent
expression grammar with correct precedence, parentheses, unary minus,
right-associative exponents (`2 ^ 3 ^ 2` = `512`, not `64`), and implicit
multiplication (`2(3)`, `2 pi`).

**Money** — currency on either side (`$20`, `20$`, `€15`), and
quantity-times-price (`3x $20` → `total is $60`).

**Percent** — bare percent values (`20%`), spelled out (`20 percent`,
`20pct`), and percent-of-a-price in either direction: tax/VAT
(`10 tax 7%` → `10.7`) and discount (`5 discount 10%` → `4.5`).

**Functions and constants** — `sin`, `cos`, `tan`, `sqrt`, `log`, `ln`,
`exp`, plus the constants `pi` and `e`, all composing correctly with the
rest of the grammar (`sin(0) + 1`, `3 sqrt(4)`, `2 * pi`).

**Nouns** — retains and correctly pluralizes/singularizes the subject of
a sentence (`2 dogs - 1 dog` → `difference is 1 dog`; `1 dog + 2 dogs` →
`sum is 3 dogs`), independent of word order.

**A LaTeX subset** — `\frac{a}{b}`, `\times`/`\cdot`/`\div`, `\pi`,
`\left(`/`\right)`, spacing commands, and character escapes, all
rewritten into plain syntax the rest of the pipeline already understands
before anything else runs.

## What it deliberately refuses to guess at

This project follows a "reject, don't guess" principle: when an input
looks like it was attempting real math (operators, parentheses, a known
function name) but can't actually be solved, the answer is an honest
error rather than a plausible-looking wrong number. Two distinct error
cases:

- `ParseError::NotMath` — the input either wasn't math at all
  (`"Hello"`, `"why 2 dog and 1 cat"`), or it looked like math but was
  malformed or unsolvable (`sqrt(-1)`, `0 ^ -1`, an unmatched paren).
- `ParseError::Unknown` — the input had some real math signal but no
  candidate interpretation could actually produce an answer.

This project is honest about what it *doesn't* catch, too: a handful of
verified, still-open edge cases (typed `1 / 0`, a trailing operator like
`2 +`) still return a plausible-looking floating-point result rather than
an error, because the specific characters involved (`+ - * /`) are
already legitimate vocabulary elsewhere in the pipeline and can't safely
be treated as "this must be broken math." No symbolic math is attempted
anywhere — no algebra, no calculus, no equation solving.

## Getting started

```
cargo run           # runs the demo inputs in src/main.rs
cargo test           # runs the full test suite
cargo clippy          # zero warnings, always
```

There are no external dependencies — `Cargo.toml` declares none, and
none are needed.

## Project layout

```
src/
  tokenizer.rs    number/operator/currency/percent/quantity tokenizing
  transformer.rs  embed / attend / decode, the plausibility gate, Calculator::parse
  expr.rs         recursive-descent arithmetic: precedence, power, functions, constants
  latex.rs        LaTeX-subset preprocessor
  main.rs         a handful of demo inputs
```

## How this was built

Every piece of this project was built incrementally, lesson by lesson,
each one starting from a real, verified gap or bug in the code as it
stood at the time. The full lesson series, including the exact inputs
that motivated each change and the honest limitations found along the
way, lives in [`teach/`](teach/) — see `teach/NOTES.md` for the roadmap
and `teach/lessons/` for the lessons themselves.

## Reference

This project is a from-scratch reimplementation, built as a guided
learning exercise against
[lidm0707/latent-calculator](https://github.com/lidm0707/latent-calculator)
as the reference design — its `.plans/*.md` documents shaped the lesson
sequence above, and its source was consulted (and, in a few
documented, deliberate places, diverged from) while verifying each
lesson. This repository's own scope is trimmed relative to the
reference in several places — see `teach/NOTES.md` for exactly which
features were built here versus deferred, and why.
