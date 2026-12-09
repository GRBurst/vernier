# Per-sentence output — conceptual overview (delta 002, for approval)

Plain language, for the user's approval before the spec text is reviewed. The binding text is [history/delta-002-per-sentence-output.md](history/delta-002-per-sentence-output.md) (milestone M8). Your words, 2026-09-30: "a per-sentence evaluation output can be an addition, but is not the main goal" (BACKLOG 12).

## What you type

`vernier analyze --sentences FILE...` — one new switch on `analyze`; everything else stays as it is.

## What you see

Below each file's usual table, one row per sentence, in file order. Numbers from the library on 2026-12-09 (the switch does not exist yet):

```text
$ vernier analyze --sentences tests/fixtures/long.md
tests/fixtures/long.md: 2 prose spans, 37 words
  metric                    worst              at    whole file
  …  (today's 13 rows, unchanged: worst FKGL 6.12 at 3:1, sentence length 30 at 3:20, …)
  sentence  words  FRE    FKGL   Fog    nominalizations  flags
  3:1       3      62.79  5.25   14.53  0                -
  3:20      30     55.13  13.02  13.33  0                LongSentence
  5:1       4      97.03  0.72   1.60   0                -
```

- `sentence` is where the sentence starts (line:column, as in `check`'s diagnostics); `flags` names the rules it breaks, as `check` would with the same limits.
- With `--model-path`, five columns more: `MDD`, `depth`, `clauses`, `center-embedding`, `passives`. Example, `tests/fixtures/example.md`: `1:1  13  -21.11  19.43  23.66  1  2.67  4  1  8  0  CenterEmbedding`. Without a model these columns are left out, not filled with `absent (no parse)` (the file table above already says so once).
- `--format json`: each file gets `"sentences": [ {…one object per sentence…} ]`, and `"sentences": null` without the switch.

## What stays unchanged

- Without `--sentences`: the text and compact output, byte for byte. JSON only gains `"sentences": null` per file; `schema_version` stays 2.
- `check`'s text and compact output (`check --sentences` is refused; its JSON gains `"sentences": null` too), the file table, the worst values, `--aggregate`, the run block.

## Read a row with care

A row's FRE, FKGL and Fog are that one sentence's. The file's worst FKGL is over ~100-word passages, so a row can read harder: above, row 3:20 reads FKGL 13.02 while the file's worst is 6.12. On this repository's 80 files with prose, that happens in 70 files (median by 5.5 grades), and FRE leaves its 0–100 scale for 12 % of sentences. Still, the highest-FKGL row is not the longest sentence in 35 of 80 files: the scores also catch short, dense sentences.

## Decisions (one line of why each)

1. `analyze --sentences`, a switch — it names the unit, as `--aggregate` names the value; `analyze` is the reporting command.
2. `check`'s text and compact output untouched (its JSON gains `"sentences": null`) — its diagnostics already show every flagged sentence.
3. Rows under each file's table, in file order, all of them — sorting and filtering are a shell's job (`sort`, `grep`).
4. Columns: position, words, the three scores, nominalizations, the syntactic metrics with a model, flags — every per-sentence value the library already computes.
5. Syntactic columns only with a model — without one they would be 5 × `absent (no parse)` per row, 165 characters wide instead of 70.
6. Absent cells reuse today's reasons (`absent (too long for the model)`, `absent (no content dependency)`).
7. JSON array per file, `null` when not asked for, version 2 — the change only adds a key, as M7 did.
8. No fitting to the terminal width — like today's tables. Without a model the table is 60–71 characters wide (median 70) on this repository's files; with one it was 108–145 on the test fixtures.

## Questions for you

- **Q1. Keep a sentence's own FRE, FKGL and Fog in the rows?** Recommended: yes (you asked for "its scores"; they catch dense sentences that length misses). Alternative: leave them out of the table, keep them in JSON, so no row seems to contradict the file's worst.
- **Q2. Show a piece of the sentence's text in each row?** Recommended: no, the position only: an 80-column terminal has about 8 characters left after a row, sentences are a median 109 characters, and an excerpt needs rules for markup and line breaks. Alternative: a cut-off excerpt as the last column.
