# Delta 001 — Report each file's worst sentence as its document value

**Target:** ../spec.md
**Status:** PROPOSED

## Why

The user, approving spec 001 on 2026-09-30: vernier's main output is a diagnosis of the whole document, not per sentence; per-sentence output may come as an addition; and a document-level value should by default be the highest complexity found, not the average.
Spec 001's file metrics are whole-file values: scores from the file's total counts, MDD pooled over all content dependencies, the nominalization ratio over all words.
They average a hard sentence away: across this repository's Markdown files, the median whole-file Flesch-Kincaid Grade is 8.7, while the median file's hardest sentence of at least 8 words reaches 19.0 ([measurements/document-worst-case.md](../measurements/document-worst-case.md)).

`check` already judges the worst case: it exits 1 exactly when some sentence breaks a rule, that is, when the file's worst value of that rule's metric is above its maximum, or, for center-embedding, when one is present.
This delta changes what `analyze` reports per file and what the JSON document carries; it adds no rule.

## Evidence

From [measurements/document-worst-case.md](../measurements/document-worst-case.md) (56 tracked Markdown files, 2102 sentences, and its section *Candidate filters* on 58 files; parsed pass on 4 files, 38 sentences):

- 189 of 2102 sentences (9 %) have at most 3 words.
  Over all sentences, the worst value lies on such a sentence in 12 of 56 files for FRE, 7 for FKGL, 9 for Fog and 13 for the nominalization ratio, with values like FRE −132.6 and a ratio of 1.000, each on a one-word sentence.
- Short metadata paragraphs are a second source: each audit's `**Severity:** … **Tags:** …` paragraph is one sentence of 6–9 words (its lines read as spaces).
  With a 4-word floor it is still the worst nominalization ratio in all 25 audits and the worst FRE in 13; with an 8-word floor in 6 and 2.
- The median worst value over files, by floor: FKGL 20.2 (none), 19.4 (≥ 4 words), 19.0 (≥ 8); Fog 22.7, 22.4, 22.0; FRE 3.3, 16.8, 20.4; nominalization ratio 0.167, 0.167, 0.100.
  Requiring a terminator (`.`, `?`, `!`) instead removes every metadata worst case, but also drops 97 unterminated sentences of 8 words or more, among them list items and quoted license text of more than 25 words.
- The longest sentence is a count, never one of 3 words or fewer in the corpus; and a sentence of at most 3 content tokens has MDD ≤ 1.5 and tree depth ≤ 2, below the default limits, so no floor is needed for the syntactic metrics.
- The 90th percentile equals the maximum in files of at most 9 sentences (nearest rank) and lies close below it in most files (median gap 2.05 FKGL, 2.75 Fog, 6.5 words), but far below it in long files (FKGL: gates.md 19.3 against 50.2, spec.md 29.0 against 55.8).

## MODIFIED

### Scope — the third bullet (replaced in full)

- The command line reports each file's metrics (see *File metrics*): for each sentence metric, the value and position of the file's worst sentence, and the whole-file value beside it where the metric has one; and a diagnostic for every sentence that breaks a rule.
  The per-sentence values (surface scores, nominalization ratio, passive constructions with their positions, syntactic metrics) are library API (`analysis::analyze`, `analysis::analyze_parsed`); the command line shows a sentence's values only as a file's worst value of a metric or in its diagnostic.

### Definitions — *File metrics* (the entry, its table and the paragraph after it, replaced in full by the two entries below)

- **Worst sentence of a metric:** among a file's candidate sentences for a metric, the first in the source whose value is the hardest to read: the lowest Flesch Reading Ease, and the highest value of every other sentence metric.
  A sentence's center-embedding value is the largest number of words between subject and head among its center-embeddings (M3a criterion 6), and 0 when it has none.
  The candidates for Flesch Reading Ease, Flesch-Kincaid Grade, Gunning Fog and the nominalization ratio are the sentences of at least 8 words (M2's word count).
  [NEEDS CLARIFICATION: which sentences are candidates for the four ratio scores? Options measured: none excluded (a one-word label is the hardest sentence in up to 13 of 56 files); at least 4 words (the audits' metadata paragraph stays the worst nominalization ratio in all 25 audits); at least 8 words (in 6); only sentences ending in `.`, `?` or `!` (no metadata worst case left, but 97 long list items and quotes dropped). Fallback: at least 8 words, fixed, no flag.]
  The candidates for sentence length are all sentences; for mean dependency distance, tree depth, subordinate clauses and center-embedding, the parsed sentences (a sentence too long for the model is not a candidate; M3b criterion 1's notice names it), and for mean dependency distance only those that have one.
  A worst value of 0 for subordinate clauses, center-embedding or the nominalization ratio has no worst sentence: nothing was found, so no position is named.
- **File metrics:** the metrics `analyze` reports per file, each with its label in the text table and its key in the JSON `metrics` object.
  A *count* has one value, the whole file's.
  A *sentence metric* has a worst value, the value of its worst sentence, with that sentence's position (the line and column of its first character, as in diagnostics); and some have a whole-file value too.
  An absent value reads `absent (<reason>)` in the table and is `null` in JSON.

  | Table label | JSON key | Kind | Whole-file value (absent when, table reason) | Worst value absent when (table reason) |
  |---|---|---|---|---|
  | prose spans (M1's summary line) | `prose_spans` | count | the count (never) | — |
  | words (M1's summary line) | `words` | count | the count (never) | — |
  | sentences | `sentences` | count | the count (never) | — |
  | syllables | `syllables` | count | the count (never) | — |
  | complex words | `complex_words` | count | the count (never) | — |
  | Flesch Reading Ease | `flesch_reading_ease` | sentence metric | from the file's counts (M2) (the file has no sentence, `no sentences`) | the file has no sentence (`no sentences`), or no candidate (`no sentence of 8 words or more`) |
  | Flesch-Kincaid Grade | `flesch_kincaid_grade` | sentence metric | as above | as above |
  | Gunning Fog | `gunning_fog` | sentence metric | as above | as above |
  | sentence length | `sentence_length` | sentence metric | the average sentence length (the file has no sentence, `no sentences`) | the file has no sentence (`no sentences`) |
  | mean dependency distance | `mean_dependency_distance` | sentence metric | pooled over the file (M3a criterion 2) (no sentence was parsed, `no parse`; or the parsed sentences have no content dependency, `no content dependency`) | as for the whole-file value |
  | tree depth | `tree_depth` | sentence metric | none | no sentence was parsed (`no parse`) |
  | subordinate clauses | `subordinate_clauses` | sentence metric | none | no sentence was parsed (`no parse`) |
  | center-embedding | `center_embedding` | sentence metric, in words between subject and head | none | no sentence was parsed (`no parse`) |
  | nominalization ratio | `nominalization_ratio`, and the whole-file count `nominalizations` (never absent) | sentence metric | over all words (M4) (the file has no word, `no words`) | the file has no word (`no words`), or no candidate (`no sentence of 8 words or more`) |
  | passive voice | `passives` | count | the passive constructions in the file (no sentence was parsed, `no parse`) | — |

  "No sentence was parsed" has the meaning of spec 001: no `--model-path`, the file has no sentence, or every sentence too long for the model.
  [NEEDS CLARIFICATION: should the whole-file values stay visible beside the worst values, or go? Fallback: they stay, in their own column.]
  [NEEDS CLARIFICATION: passive voice stays a count of the file's passive constructions, since a sentence has mostly 0 or 1 and its maximum says little. Fallback: a count.]

### Provenance — one entry added

- Changed by [delta 001](history/delta-001-document-worst-case.md) (approved by the user on <date>): each file's metrics report the worst sentence of each sentence metric with its position, beside the whole-file value; this replaces the sentence "The file metrics of this spec are whole-file values (see *File metrics*); the change to worst-case document values is BACKLOG item 11, to be specified as a delta." of the Provenance entry of 2026-09-30.

## REMOVED

### M5 — two criteria, replaced by M6 criteria 6 and 7

- [x] WHEN `--format json` is given and the run is not ended early by a usage error or by a model or ONNX Runtime that cannot be loaded (M5 criterion 2, M3b criterion 6), THE tool (`analyze` and `check` alike) SHALL print, after all files, one JSON document with `schema_version` 1 and `files`, …  (the whole criterion, M5 criterion 4 at the time of this delta).
- [x] THE `analyze` command SHALL print per file, in the `text` and `compact` formats, M1's summary line followed by a table with a `metric`/`value` header … (the whole criterion, M5 criterion 6 at the time of this delta).

At fold-back, each is replaced by the sentence "Superseded by M6 criterion 6." or "… 7." as a plain bullet without a checkbox, so that M5 stays fully ticked and its numbering is kept.

## ADDED

## M6 — Document worst case (Status: PLANNED)
<a id="M6"></a>

Report the value and position of each file's worst sentence of every sentence metric, beside the whole-file value.

**Acceptance Criteria:**

- [ ] THE engine SHALL return, for a list of analyzed sentences and a sentence metric, the worst value over its candidate sentences (Definitions, *Worst sentence of a metric*) and the source range of the first sentence that has it, or none when there is no candidate, and no source range when the worst value is 0 for subordinate clauses, center-embedding or the nominalization ratio.
- [ ] THE worst value SHALL be at least as hard as every candidate's value and equal one of them; the worst of two concatenated sentence lists SHALL be the worse of their two worsts, the first list's on a tie (property tests).
- [ ] THE worst FRE, FKGL and Fog of a file SHALL be the M2 scores of its worst sentence's own counts, not of the file's counts.
- [ ] WHEN a file has no sentence, THE worst values of the surface sentence metrics SHALL be absent with the reason `no sentences`; WHEN it has sentences but none of 8 words or more, the worst FRE, FKGL, Fog and nominalization ratio SHALL be absent with the reason `no sentence of 8 words or more`, while the worst sentence length and the whole-file values SHALL be reported.
- [ ] THE position of a worst value SHALL be the line and column of its worst sentence's first character, the same that sentence's diagnostic shows when it is flagged.
- [ ] WHEN `--format json` is given and the run is not ended early by a usage error or by a model or ONNX Runtime that cannot be loaded (M5 criterion 2, M3b criterion 6), THE tool (`analyze` and `check` alike) SHALL print, after all files, one JSON document with `schema_version` 2 and `files`, one object per file that was read and reported, with `path`, `metrics` and `diagnostics`; a file that cannot be read, or has a sentence that cannot be parsed or located (M5 Implementation Details), SHALL have no object. In `metrics`, a count SHALL be a number, or `null` when absent, under its key; a sentence metric SHALL be an object with `worst` (a number, or `null` when absent), `line` and `column` (its worst sentence's position, `null` when it has none) and, only for a metric with a whole-file value, `whole_file` (a number, or `null` when absent). Each diagnostic SHALL have `code` (`CognitiveOverload`), `severity` (`warning`), `message` (`Sentence exceeds human working-memory capacity`), `line` and `column` (the sentence's first character, as in the text format), `end_line` and `end_column` (exclusive: the position just past the sentence's last character, which is never whitespace, so markup closing after that character lies outside; the text format's underline ends on the character before it) and `flags` (each with `name`, `message` and `help`, the flag's advice of M5 criterion 9).
- [ ] THE `analyze` command SHALL print per file, in the `text` and `compact` formats, M1's summary line followed by a table with the header `metric`, `worst`, `at`, `whole file` and one row per file metric with a table label below M1's line (see Definitions), in that order, and SHALL exit 0 whatever the metrics are, unless M5 criterion 2 requires 2. Each column but the last SHALL be left-aligned and padded to its widest cell, two spaces between columns, every row (the header too) indented by two spaces and without trailing spaces. A count SHALL read `-` under `worst` and `at` and its value under `whole file`. A sentence metric SHALL read its worst value under `worst`, `LINE:COL` of its worst sentence under `at` (`-` when it has none) and its whole-file value under `whole file` (`-` when the metric has none). Values SHALL read: scores, sentence length's whole-file average and MDD with two decimals; sentence length's worst value, tree depth, subordinate clauses and center-embedding as integers; a nominalization ratio with three decimals followed by its count, `0.077 (1 of 13 words)` (for the worst value, the worst sentence's nominalizations and words); an absent value as `absent (<reason>)`.
- [ ] WHEN `tests/fixtures/long.md` is analyzed without a model, THE `analyze` command SHALL print exactly:

  ```text
  tests/fixtures/long.md: 2 prose spans, 37 words
    metric                    worst                  at    whole file
    sentences                 -                      -     3
    syllables                 -                      -     53
    complex words             -                      -     2
    Flesch Reading Ease       55.13                  3:20  73.13
    Flesch-Kincaid Grade      13.02                  3:20  6.12
    Gunning Fog               13.33                  3:20  7.10
    sentence length           30                     3:20  12.33
    mean dependency distance  absent (no parse)      -     absent (no parse)
    tree depth                absent (no parse)      -     -
    subordinate clauses       absent (no parse)      -     -
    center-embedding          absent (no parse)      -     -
    nominalization ratio      0.000 (0 of 30 words)  -     0.000 (0 of 37 words)
    passive voice             -                      -     absent (no parse)
  ```

  and, on stderr, M3b criterion 5's notice.
- [ ] WHEN the example of M3a is analyzed with the tested model (M3b), THE file's worst tree depth SHALL be 4, worst subordinate clauses 1 and worst center-embedding 8, each at `1:1`.

**Implementation Details:**

- A fold over `FileAnalysis::sentences` into a per-metric `Worst { value, source_range }` with a total order per metric (FRE ascending, all others descending; a tie keeps the first): a semigroup, so the property test of criterion 2 states associativity and the tie rule.
- `summary.rs` gains the four-column table; `json.rs` the `schema_version` 2 shape (`average_sentence_length` becomes `sentence_length.whole_file`; `tree_depth`, `subordinate_clauses` and `center_embedding` are new keys); `check`'s diagnostics are unchanged.
- At fold-back: README's `schema_version 1` and `analyze` example, BACKLOG 11 (resolved), and the Provenance entry above.

## Open questions for the user

1. [NEEDS CLARIFICATION: the user said the highest complexity should be the document value "by default". Does that mean the aggregate should be selectable (e.g. `--aggregate worst|mean|p90`), or only that the worst case is the main value? Fallback: no flag; worst value and whole-file value both shown.]
2. [NEEDS CLARIFICATION: `check` judges the document by its worst case already (exit code), but prints only a diagnostic per sentence. Should it also end each file with one line naming the worst value and position of each broken rule's metric, as the document's diagnosis (e.g. `long.md: worst sentence length 30 at 3:20 (max 25)`)? Fallback: no; `analyze` carries the document diagnosis, `check` stays as it is.]
3. [NEEDS CLARIFICATION: percentiles: the 90th percentile adds little in short files (equal to the maximum up to 9 sentences) and a second finding in long ones (gates.md FKGL p90 19.3, worst 50.2). Report it as a further column? Fallback: no.]

## Out of scope

- Per-sentence rows on the command line (BACKLOG 12).
- New rules on surface scores (e.g. a maximum grade); `check` keeps its five rules.
