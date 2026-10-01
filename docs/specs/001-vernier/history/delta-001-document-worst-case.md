# Delta 001 — Report each file's worst sentence as its document value

**Target:** ../spec.md
**Status:** PROPOSED

## Why

The user, approving spec 001 on 2026-09-30: vernier's main output is a diagnosis of the whole document, not per sentence; per-sentence output may come as an addition; and a document-level value should by default be the highest complexity found, not the average.
Spec 001's file metrics are whole-file values: scores from the file's total counts, MDD pooled over all content dependencies, the nominalization ratio over all words.
They average a hard sentence away: across this repository's 56 Markdown files, the median whole-file Flesch-Kincaid Grade is 8.7, while the median file's hardest sentence of at least 4 words reaches 19.4 ([measurements/document-worst-case.md](../measurements/document-worst-case.md)).

`check` already judges the worst case: it exits 1 exactly when some sentence breaks a rule, which is when the file's worst value of that rule's metric is above its maximum.
This delta therefore changes what `analyze` reports per file, and what the JSON document carries; it adds no rule.

Per-sentence output on the command line (a table row per sentence) stays out of this delta, as an addition for later (BACKLOG 12).

## Evidence

From [measurements/document-worst-case.md](../measurements/document-worst-case.md) (56 tracked Markdown files, 2102 sentences; parsed pass on 4 files, 38 sentences):

- 189 of 2102 sentences (9 %) have at most 3 words: labels, metadata lines (`**Severity:** low`), and path-like text.
  Over all sentences, the worst value lies on such a sentence in 12 of 56 files for FRE, 7 for FKGL, 9 for Fog and 13 for the nominalization ratio, and takes values no reader would recognise: FRE −132.6 and nominalization ratio 1.000, each on a one-word sentence.
  Over sentences of at least 4 words, that count is 0 for every metric, and the median worst value moves little beyond it (FKGL 19.4 at ≥ 4 words, 19.0 at ≥ 8; Fog 22.4, 22.0; FRE 16.8, 20.4).
- The longest sentence is never one of 3 words or fewer (a count, not a ratio), and in the parsed pass no MDD extreme lies on one.
- The 90th percentile lies close below the maximum (median gap 2.05 FKGL, 2.75 Fog, 6.5 words) and equals it in files of 10 sentences or fewer, so it adds a number without a second finding.

## MODIFIED

### Scope — the third bullet

- The command line reports each file's metrics (see *File metrics*): for each sentence metric, the file's worst sentence with its position and value, and the whole-file value beside it; and a diagnostic for every sentence that breaks a rule.
  The per-sentence values (surface scores, nominalization ratio, passive constructions with their positions, syntactic metrics) are library API (`analysis::analyze`, `analysis::analyze_parsed`); the command line shows a sentence's values only as the file's worst sentence of a metric or in its diagnostic.

### Definitions — *File metrics* (replaces the entry and its table)

- **Worst sentence of a metric:** the file's sentence whose value of that metric is the hardest to read: the lowest Flesch Reading Ease, and the highest value of every other metric; among sentences with equal values, the first in the source.
  For Flesch Reading Ease, Flesch-Kincaid Grade, Gunning Fog and the nominalization ratio, only sentences of at least 4 words (M2's word count) are candidates; a file with no such sentence has no worst sentence of these metrics.
  [NEEDS CLARIFICATION: the 4-word floor comes from the measurement above: without it a one-word label line is a file's "hardest" sentence in up to 13 of 56 files. Fallback: a fixed floor of 4 words, no flag.]
  For words, mean dependency distance, tree depth, subordinate clauses and center-embedding (its words between subject and head), every sentence that has the value is a candidate.
- **File metrics:** the metrics `analyze` reports per file, each with its label in the text table and its key in the JSON `metrics` object.
  A *count* has one value, the whole file's. A *sentence metric* has a worst value, taken from its worst sentence, with that sentence's position (line and column of its first character, as in diagnostics), and, where the table lists one, a whole-file value.
  [NEEDS CLARIFICATION: should the whole-file values stay visible beside the worst value, or go? Fallback: they stay, in their own column, as today's numbers.]
  An absent value reads `absent (<reason>)` in the table and is `null` in JSON (the key is always present).

  | Table label | JSON key | Kind | Whole-file value | Worst absent when (table reason) |
  |---|---|---|---|---|
  | prose spans (M1's summary line) | `prose_spans` | count | the count | — |
  | words (M1's summary line) | `words` | count | the count | — |
  | sentences | `sentences` | count | the count | — |
  | syllables | `syllables` | count | the count | — |
  | complex words | `complex_words` | count | the count | — |
  | sentence length | `sentence_length` | sentence metric (words) | the average sentence length, absent when the file has no sentence (`no sentences`) | the file has no sentence (`no sentences`) |
  | Flesch Reading Ease | `flesch_reading_ease` | sentence metric | from the file's counts (M2), absent when the file has no sentence (`no sentences`) | no sentence of at least 4 words (`no sentence of 4 words`) |
  | Flesch-Kincaid Grade | `flesch_kincaid_grade` | sentence metric | as above | as above |
  | Gunning Fog | `gunning_fog` | sentence metric | as above | as above |
  | nominalization ratio, the whole-file value shown with its count as `0.077 (1 of 13 words)` | `nominalization_ratio`, and the count `nominalizations` (never absent) | sentence metric | over all words (M4), absent when the file has no word (`no words`) | no sentence of at least 4 words (`no sentence of 4 words`) |
  | mean dependency distance | `mean_dependency_distance` | sentence metric | pooled over the file (M3a criterion 2) | no sentence was parsed (`no parse`), or no parsed sentence has a content dependency (`no content dependency`) |
  | tree depth | `tree_depth` | sentence metric | none | no sentence was parsed (`no parse`) |
  | subordinate clauses | `subordinate_clauses` | sentence metric | none | no sentence was parsed (`no parse`) |
  | center-embedding | `center_embedding` | sentence metric (words between subject and head; 0 for a sentence with none) | none | no sentence was parsed (`no parse`) |
  | passive voice | `passives` | count | the number of passive constructions in the file, absent when no sentence was parsed (`no parse`) | — |

  [NEEDS CLARIFICATION: passive voice stays a count of the file's passive constructions, since a sentence's count is mostly 0 or 1 and its maximum says little. Fallback: a count.]
  "No sentence was parsed" has the meaning of spec 001: no `--model-path`, the file has no sentence, or every sentence too long for the model.

### M5 — criterion "THE `analyze` command SHALL print per file …" (replaced)

- [ ] THE `analyze` command SHALL print per file, in the `text` and `compact` formats, M1's summary line followed by a table with the header `metric`, `worst`, `at`, `whole file` and one row per file metric with a table label below M1's line (see Definitions), in that order: a count fills only `whole file`; a sentence metric fills `worst` with its worst value, `at` with `LINE:COL` of its worst sentence, and `whole file` with its whole-file value where it has one; an absent value reads `absent (<reason>)`; and SHALL exit 0 whatever the metrics are, unless M5 criterion 2 requires 2.

### M5 — criterion "WHEN `--format json` is given …" (the `metrics` sentence replaced)

- [ ] … one JSON document with `schema_version` 2 and `files`, one object per file that was read and reported, with `path`, `metrics` and `diagnostics`; in `metrics`, a count is a number (or `null` when absent) under its key, and a sentence metric is an object `{ "worst": <number or null>, "line": <number or null>, "column": <number or null>, "whole_file": <number or null> }` under its key, `whole_file` being `null` for a metric without a whole-file value; the rest of the criterion is unchanged.

## ADDED

### M6 — Document worst case (Status: PLANNED)

Report each file's worst sentence of every sentence metric, with its position, as the file's value.

**Acceptance Criteria:**

- [ ] THE engine SHALL return, for a file and a sentence metric, the worst value over its candidate sentences (Definitions, *Worst sentence of a metric*) and the source range of the first sentence that has it, or none when there is no candidate.
- [ ] THE worst value SHALL be at least as hard as every candidate sentence's value and SHALL equal one of them; and appending a sentence to a file SHALL never make the worst value easier (property tests).
- [ ] THE worst FRE, FKGL and Fog of a file SHALL equal the scores of its worst sentence's own counts (M2 formulas), not of the file's counts.
- [ ] WHEN every candidate sentence of a file has fewer than 4 words, THE worst FRE, FKGL, Fog and nominalization ratio SHALL be absent with the reason `no sentence of 4 words`, and the whole-file values SHALL be reported as before.
- [ ] THE `at` position of a worst value SHALL equal the line and column of that sentence's diagnostic, were it flagged.
- [ ] WHEN the example of M3a is analyzed with the tested model, THE file's worst tree depth SHALL be 4, worst subordinate clauses 1, and worst center-embedding 8, at `1:1`.

**Implementation Details:**

- A fold over `FileAnalysis::sentences` into a per-metric `Worst { value, source_range }` with a total order per metric (FRE ascending, all others descending; ties keep the first), a semigroup so the property tests can state associativity.
- `summary` gains the four-column table; `report` (JSON) the `schema_version` 2 shape; `check`'s diagnostics are unchanged.

## Open questions for the user

1. [NEEDS CLARIFICATION: `check` — keep its output as it is (one diagnostic per sentence that breaks a rule, the exit already the worst case), or also end each file with one line naming its worst sentence per broken rule? Fallback: as it is.]

## Out of scope

- Per-sentence rows on the command line (BACKLOG 12).
- New rules on surface scores (e.g. a maximum grade); `check` keeps its five rules.
- Percentiles: measured, not reported (Evidence).
