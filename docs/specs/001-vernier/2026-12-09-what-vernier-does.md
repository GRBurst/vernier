# What vernier does — conceptual overview of spec 001 (M1–M7)

Written for the user's by-hand review before spec 001 is marked `DONE`. Plain language; the binding text is `spec.md`.

## The idea

vernier reads Markdown files and measures how hard their prose is to read. It answers two questions:

1. **How hard is this document, and where is the hardest part?** (`vernier analyze`)
2. **Does any sentence break a rule I set?** (`vernier check`, for CI, like a compiler warning)

It only measures and points. It does not rewrite text; each flag comes with one fixed piece of advice.

## The pipeline

```text
Markdown file
  → prose only (headings, paragraphs, list items; code, tables, HTML, link targets dropped)   M1
  → blocks → sentences → words → syllables                                                   M2
  → surface metrics per sentence and per ~100-word passage                                   M2, M6
  → optional: a dependency parse of each sentence (needs a model file)                       M3b
  → syntactic metrics from the parse                                                         M3a, M4
  → per file: worst (or p90) + where it is + the whole-file value                            M6, M7
  → per run of several files: the same over all files                                        M7
  → output: table, compact lines, or JSON; check: diagnostics + exit code                    M5, M7
```

Every position points back to the original file (line:column), even though markup was stripped.

## What it measures

| Metric | Unit of the "worst" | Needs a model? |
|---|---|---|
| Flesch Reading Ease, Flesch-Kincaid Grade, Gunning Fog | hardest ~100-word passage | no |
| Nominalization ratio (nouns made from verbs/adjectives, e.g. *implementation*) | hardest ~100-word passage | no (better with one) |
| Sentence length (words) | longest sentence | no |
| Mean dependency distance (how far apart related words are) | worst sentence | yes |
| Tree depth (how deeply phrases nest) | worst sentence | yes |
| Subordinate clauses | worst sentence | yes |
| Center-embedding (a clause wedged between subject and verb) | worst sentence | yes |
| Passive voice | count, "in N of M sentences" | yes |

Without a model, vernier prints one notice and shows the model-only metrics as `absent (no parse)`, never as 0. The model is a ~500 MB ONNX file you pass with `--model-path`; it is not an LLM, only a grammar parser. Its license makes it personal/non-commercial use only. Parsing is slow: about 0.5 s per sentence.

## Why "worst" and not the average

Your stated goal: diagnose the whole document. An average hides one terrible paragraph in a good file. So by default the table shows the **worst** value, where it starts, and the whole-file value beside it. `--aggregate p90` shows the 90th percentile instead (a robust "typical bad" value). There is no mean, because it matches the whole-file value almost exactly. Readability scores use ~100-word passages rather than single sentences, because the formulas are unreliable on one short sentence (research: `2026-12-08-vernier-open-questions-answered.md`).

## Per-sentence rows

Because the main output is the whole document, a row per sentence is an opt-in addition: `analyze --sentences` prints, after each file's table, one row per sentence with its position, word count, its own readability scores, nominalizations and the rules it breaks (with a model also the syntactic values). A sentence's own scores can read harder than the file's worst value, since that one is taken over passages of about 100 words. Without the flag nothing changes, and `check` does not take it.

## What it looks like

`vernier analyze tests/fixtures/long.md` (no model):

```text
tests/fixtures/long.md: 2 prose spans, 37 words
  metric                    worst              at    whole file
  sentences                 -                  -     3
  Flesch Reading Ease       73.13              3:1   73.13
  Flesch-Kincaid Grade      6.12               3:1   6.12
  sentence length           30                 3:20  12.33
  tree depth                absent (no parse)  -     -
  nominalization ratio      0.000              -     0.000 (0 of 37 words)
  passive voice             -                  -     absent (no parse)
  … (13 rows in full)
```

`vernier check tests/fixtures/long.md tests/fixtures/nominal.md` → exit 1:

```text
warning[CognitiveOverload]: Sentence exceeds human working-memory capacity
 --> tests/fixtures/long.md:3:20
  … (the sentence, underlined)
  = metrics:
    - words: 30 (LongSentence, max 25)
  = help: Split the sentence into shorter ones.

tests/fixtures/long.md: worst sentence length 30 at 3:20 (max 25)

run: worst sentence length 30 at tests/fixtures/long.md:3:20 (max 25)
```

## Rules and exit codes (`check`)

Five rules, each with a default you can change: sentence length > 25 words, mean dependency distance > 3.0, tree depth > 5, subordinate clauses > 2, and any center-embedding. The last four need a model.

- Exit **0**: nothing flagged.
- Exit **1**: at least one flagged sentence.
- Exit **2**: something could not be done (unreadable file, unusable model, a sentence the parser cannot handle, bad arguments). 2 wins over 1.

Formats: `text` (as above, colour on a terminal), `compact` (`path:line:col: …`, one line per flag), and `json` (`schema_version` 2, for tools).

## The milestones in one line each

- **M1**: CLI and prose extraction from Markdown, with exact positions.
- **M2**: sentences, words, syllables; Flesch, Flesch-Kincaid, Fog; the LongSentence rule.
- **M3a**: syntactic metrics computed from any dependency tree.
- **M3b**: the parser (ONNX model via `ort`; ADR 0001), and model loading errors.
- **M4**: nominalization ratio and passive voice.
- **M5**: compiler-style diagnostics, three output formats, `check` exit codes, CI example.
- **M6**: worst value + position + whole-file value per metric; ~100-word passages; JSON v2.
- **M7**: `--aggregate worst|p90`, the run summary over several files, `check`'s per-file and run lines.
- **M8**: `analyze --sentences`, a row per sentence after each file's table, and a `sentences` array in JSON.

## Known limits

- Parsing is slow (811 s for README + spec with the model); a speed budget is still open (BACKLOG 6).
- English only. No config file, no inline suppression, no model download (BACKLOG).
- The syllable counter is a heuristic: 93.8% exact on 500 common dictionary words.
- Colour output was not checked automatically (the sandbox has no terminal).

## How to try it

```sh
devenv shell
cargo run -q -- analyze README.md docs/specs/001-vernier/spec.md
cargo run -q -- analyze --aggregate p90 README.md
cargo run -q -- check README.md docs/specs/001-vernier/spec.md; echo "exit $?"
cargo run -q -- check --model-path .sdd/m3b-spike/models/rbeg-onnx tests/fixtures/sample.md   # slow
```
