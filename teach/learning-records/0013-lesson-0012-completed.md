# Lesson 0012 completed — full pipeline verified end-to-end

Independently re-verified before starting Lesson 0013: `cargo test` in the
real repo passes all 25 tests (12 tokenizer + 13 transformer, both binary
and lib targets), and `src/transformer.rs`/`src/main.rs` were read directly
rather than trusting the prior session's own claim. `decode`, `apply`,
`label_of`, `Answer` (+ `to_sentence`), `fmt_num`, `ParseError`,
`Calculator`, and `Calculator::parse` all match the Lesson 0012 spec
exactly. `main.rs` calls `Calculator::parse` over six real inputs and
prints real sentences — the pipeline genuinely runs end-to-end, not just in
tests.

Confirmed the two known typos are still present and unchanged: `attend` is
spelled `attent`, `Latent::Unknown` is spelled `Latent::Unknow` (and, newly
noticed while re-reading closely, `ParseError::Unknow` carries the same
missing-`n` typo). All three are the same mistake repeated, purely
cosmetic — everything still compiles and behaves correctly.

Milestone B is genuinely done, not just declared done. No gaps found worth
flagging beyond the pre-known typos.
