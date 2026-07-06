# Lesson 0003 completed — plus unprompted edge-case exploration

`src/tokenizer.rs` matches the verified solution exactly: `OP_SPLIT_CHARS`,
`split_ops` with the digit guard, `char_indices()`/`len_utf8()` slicing, and
the empty-pieces fallback are all correct. Tests cover the glued-operator
case, the `"-3"` gotcha (`negative_number`), and the hyphenated-word guard
(`hyphenated_word`) — all passing.

Notably, the user went further than the lesson asked: they wrote a
`covid_19` test asserting `tokenize("covid-19") == [Word("covid-19")]`,
found it fails (the digit guard doesn't protect this case — `"covid-19"`
has a digit, so it *does* get split into `Word("covid")`, `Op(Sub)`,
`Number(19.0)`), and correctly left it commented out with the test still in
the file rather than deleting it or forcing a wrong assertion to pass. This
is exactly the digit-guard limitation flagged in the lesson's own Q1
explanation ("a word like 'covid-19' would still get split") — they
verified it empirically instead of taking the lesson's word for it.

Implication: this user probes stated limitations by writing falsifying
tests, and handles "yes, this really is a gap" honestly (comment + note,
not silently deleted). Future lessons can lean on this — flagging a known
edge case as "try it yourself" is likely to be taken up, not skipped. See
[[MISSION.md]] Milestone A, step 4 onward (currency/percent/etc.) for where
this pattern will keep applying.
