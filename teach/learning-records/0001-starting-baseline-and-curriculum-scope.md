# Starting knowledge baseline and curriculum-scope decision

At mission kickoff, the user confirmed three baseline facts and one scoping
decision that should steer every future session:

- **Rust**: learning "as I go" — comfortable-enough to follow along, but
  syntax/idioms (pattern matching, ownership, lifetimes) should be explained
  the moment they first appear, not assumed.
- **Lexing/tokenizing**: no prior experience at all. Lesson 1 had to start
  from "what is a token," not from LatCal's actual tokenizer shape.
- **Vectors / dot products / ML attention**: no prior background in either
  the math or the ML concept. The "attention" milestone (Milestone B in
  [[NOTES.md]]) needs a from-scratch vectors/dot-product lesson *before* any
  attempt to explain LatCal's `score = w·φ` mechanism.
- **Scope decision**: the user wants full reference-repo coverage
  eventually (including `expr.rs` and `latex.rs`), but explicitly delegated
  lesson **ordering** to the teacher rather than the repo's own
  `.plans/00`–`08` chronological sequence — see [[MISSION.md]]. This freed
  the curriculum to front-load the core `embed → attend → decode` engine
  (Milestone B) before the arithmetic-precedence parser and LaTeX
  preprocessor (Milestone C), which are more conventional CS topics and
  less central to the "neuro-symbolic" framing that motivates the mission.

Implication: do not assume any of the above has changed without fresh
evidence in a later session — check subsequent learning records first.
