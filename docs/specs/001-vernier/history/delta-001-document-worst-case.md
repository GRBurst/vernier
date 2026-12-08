# Delta 001 — Report each file's worst passage or sentence as its document value

**Target:** ../spec.md
**Status:** APPROVED

## Why

The user, approving spec 001 on 2026-09-30: vernier's main output is a diagnosis of the whole document, not per sentence; per-sentence output may come as an addition; and a document-level value should by default be the highest complexity found, not the average.
Spec 001's file metrics are whole-file values: scores from the file's total counts, MDD pooled over all content dependencies, the nominalization ratio over all words.
They average a hard part away: across this repository's 56 Markdown files (commit ecabef0), the median whole-file Flesch-Kincaid Grade is 8.66, while the median file's worst passage of about 100 words reaches 11.45 and its worst sentence of at least 8 words 19.02 ([measurements/document-aggregates.md](../measurements/document-aggregates.md), section 4).

`check` already judges the worst case: it exits 1 exactly when some sentence breaks a rule, that is, when the file's worst value of that rule's metric is above its maximum, or, for center-embedding, when one is present; but it names the document's verdict nowhere.
This delta changes what `analyze` reports per file, adds a run level and a choice of aggregate to it, makes `check`'s text name each broken rule's worst value, and changes the JSON document; it adds no rule.

The eight questions this delta left open were answered by the user on 2026-12-08, who delegated them to the evidence of [2026-12-08-vernier-open-questions-answered.md](../2026-12-08-vernier-open-questions-answered.md) (commit e44ddfc); the answers and their carriers are under *Decisions* below and in [gates.md](../gates.md), *Delta 001 — Clarification*.

## Evidence

From [measurements/document-aggregates.md](../measurements/document-aggregates.md) (CLEAR: 4724 excerpts with teachers' difficulty scores; OneStopEnglish: 189 articles at 3 levels, cut to equal length; the repository's 56 Markdown files of commit ecabef0), with the earlier [measurements/document-worst-case.md](../measurements/document-worst-case.md):

- **Unit.** FRE, FKGL and Fog were built for samples of about 100 words (DuBay 2004, quoted in the answers, section 4); on one sentence they mostly measure its length (Spearman with its word count 0.74–0.79 for FKGL, 0.74–0.76 for Fog; the worst FKGL sentence is the file's longest in 35 of 56 repository files).
  The worst sliding passage of about 100 words beats or ties the worst sentence of at least 8 words on both human criteria (Spearman ρ with CLEAR difficulty / OneStop ordering accuracy; paired 95 % CIs of passage minus sentence):

  | metric | worst sentence (≥ 8 words) | worst passage | Δρ CLEAR | Δ accuracy OneStop |
  |---|---|---|---|---|
  | FKGL | 0.532 / 0.886 | 0.541 / 0.945 | [−0.003, +0.022] | [+0.029, +0.088] |
  | FRE | 0.528 / 0.750 | 0.565 / 0.919 | [+0.026, +0.048] | [+0.122, +0.227] |
  | Fog | 0.523 / 0.859 | 0.531 / 0.942 | [−0.003, +0.019] | [+0.054, +0.118] |
  | nominalization ratio | 0.376 / 0.519 | 0.453 / 0.681 | [+0.064, +0.090] | [+0.116, +0.215] |

  Worst paragraphs rank below the worst passages on all four metrics on both criteria (FKGL ρ 0.438 against 0.541, OneStop accuracy 0.848 against 0.945) and, for FKGL and Fog, below the worst sentences; they are not the weakest everywhere: for FRE and the nominalization ratio their OneStop accuracy (0.795, 0.565) is above the worst sentences' (0.750, 0.519). A passage spans a median 7 sentences and 108 words; 8 of the 56 files hold fewer than 100 words and are one passage.
  Sentence length, MDD, tree depth, subordinate clauses and center-embedding are defined per sentence and are `check`'s rules; they stay on sentences.
- **Floor.** A passage holds at least 100 words, so a one-word label (the worst sentence in up to 13 of 56 files without a floor) cannot be a worst value; the audits' `**Severity:** … **Tags:** …` paragraph is diluted, not removed: deleting it moves the worst passage's nominalization ratio by at most 0.028 (median 0.009) and its FKGL by at most 0.12. No floor is needed: sentence length needs none (a short sentence cannot be the longest), and a sentence of at most 3 content tokens has MDD ≤ 2.0 and depth ≤ 2, below the default limits.
- **Aggregate.** The whole-file value orders texts by human difficulty best for every metric (FKGL OneStop accuracy: whole file 0.981, worst passage 0.945, worst sentence 0.886), so it stays beside the worst; the worst is the one value that names a place to fix, and it is what `check` judges.
  The 90th percentile is free of file length (ρ with the number of sentences 0.03, the worst sentence's 0.43) but equals the worst in 25 (sentences of ≥ 8 words) to 30 (passages) of the 56 files, so it is a choice, not a fixed column.
  That evidence was measured on p90 over sentences of 8 words or more (its ρ with n, and its OneStop gain over the worst sentence); p90 over overlapping passages, which `--aggregate p90` takes for FRE, FKGL, Fog and the nominalization ratio, was measured only for how often it equals the worst, not for its length dependence or its validity.
  The sentence mean and the whole-file value are nearly one number (Spearman across texts 0.95–0.99 on CLEAR and OneStop), so there is no `mean`.
- **Passive voice** (300 parsed CLEAR excerpts, 2968 sentences): the worst sentence's passive count is 0, 1 or 2 in 283 of 300 excerpts; the share of sentences with a passive tracks difficulty best (ρ 0.374 [0.266, 0.478]), above the file count (Δρ +0.081 [+0.041, +0.124]) and the worst sentence's count (Δρ +0.118 [+0.062, +0.172]), and is free of length (ρ with words −0.020).
- **`check`'s verdict line.** On the repository, `check` flags 408 sentences in 47 of 56 files, a median of 3 per file and up to 79; 22 files have 5 or more. One line per file with the worst value of each broken rule states the verdict the exit code already carries.
- **Run level.** Over the 56 files the worst FKGL, Fog and sentence length are all one place, `docs/specs/001-vernier/spec.md:213:3` (142 words, FKGL 55.83), as a sentence and as a passage. M6's worst is a monoid over `Option<Worst>`, so the run's worst is the same fold one level up.
- **Coverage passage (a deviation from the measured definition).** The measured sliding passages (`sliding` in [document-aggregates/src/lib.rs](../measurements/document-aggregates/src/lib.rs)) stop at 100 words, so the sentences after the last passage's end lie in none: in 16 of the 56 files, 1 to 3 trailing sentences of at most 43 words (`tests/fixtures/tall.md`: its last sentence, 4 words).
  This delta adds one passage ending with the file's last sentence where none does (Definitions, *Passage*). Measured on the same corpus by [document-aggregates/scripts/coverage.py](../measurements/document-aggregates/scripts/coverage.py) (the measured passages plus that one; table in [results/coverage.md](../measurements/document-aggregates/results/coverage.md)), it changes the worst value in 2 files: FKGL of `docs/audits/008-nominalization-lemma-missed-possessives.md` 8.74 → 8.91, and FRE of `docs/audits/018-a-sentence-end-past-closing-markup.md` 68.52 → 65.40.

## Decisions

The user's answers of 2026-12-08, delegated to the evidence report, and the choices made in drafting, each with its carrier:

| # | Question | Answer | Carried by |
|---|---|---|---|
| 4 | Unit of FRE, FKGL, Fog and the nominalization ratio | The worst passage of about 100 words (sliding); sentence length and the syntactic metrics stay per sentence | Definitions *Passage*, *Unit and candidates of a metric*; M6 criteria 1, 4, 10; Non-Goal on sentences and paragraphs |
| F | Which sentences are candidates (a floor) | None: every passage, every sentence; the reason `no sentence of 8 words or more` goes | Definitions *Unit and candidates of a metric*; M6 criterion 5 |
| W | Whole-file values beside the worst | They stay, in their own column | Definitions *File metrics*; M6 criteria 7, 8 |
| P | Passive voice | The file's count stays, with `in N of M sentences` (the parsed sentences holding one), in text and JSON; not the worst sentence's count | Definitions *File metrics*; M6 criteria 7, 8; Non-Goal on a worst passive count |
| 1 | A selectable aggregate | `analyze --aggregate worst\|p90`, default `worst`; no `mean` | M7 criteria 1, 2, 9; Non-Goal on a mean |
| 3 | A fixed 90th-percentile column | No; p90 only through the flag | M7 criterion 2; Non-Goal on a fixed percentile column |
| 2 | `check` names each file's worst value per broken rule | Yes, in the `text` format only, after the file's diagnostics | M7 criteria 6, 8; Non-Goal on `compact` |
| 5 | A worst value over all files of a run | Yes: a run block in `analyze` (text, JSON) and a last run line in `check`'s text | Definitions *Run metrics*; M7 criteria 3, 4, 5, 7, 8, 10 |

Choices made in drafting, confirmed by the coordinator on 2026-12-08:

- **A coverage passage.** Where no passage ends with the file's last sentence, the shortest run ending with it that holds at least 100 words is a passage too: without it, a file's last sentences can lie in no passage and never count toward a worst value (Evidence, last bullet).
- **The run summary only for two or more files, JSON `run` `null` otherwise.** With one file the run's values are that file's own, so a run block would only repeat the table above it; `null` keeps the key present, as for every absent value.
- **The p90 value has a position,** the first candidate with that value: it is a real passage's or sentence's value, so naming it shows where the file's typical hard part is, at no cost.
- **`check --aggregate` is a usage error.** `check` judges each file by its worst value, as its exit code does; a p90 there would print a value that disagrees with the verdict.
- **Two milestones** (decided by the coordinator): M6, the file level (passages, worst values, the whole-file column, passive voice, JSON `schema_version` 2, the table), lands runnable on its own; M7 (`--aggregate`, the run level, `check`'s lines) builds on M6's worst values.
- **M7 keeps `schema_version` 2.** It only adds the keys `aggregate` and `run`; the default document keeps every key of M6 criterion 7, and the one changed shape, `p90` in place of `worst`, appears only when asked for and is named by `aggregate`.
- **A witness fixture away from rounding ties.** `tests/fixtures/tall.md`, the only fixture of more than 100 words, has a worst FKGL of 43.305 in exact arithmetic, a rounding tie; the new `tests/fixtures/passages.md` (M6 criterion 10) is written so that every value the witnesses render lies at least 0.04 of a unit in its last shown digit away from a tie (checked on the exact value and on the f64 result), and so that its worst nominalization ratio comes from the coverage passage.

## MODIFIED

### Scope — the third bullet (replaced in full)

- The command line reports each file's metrics (see *File metrics*): for each passage or sentence metric, the value and position of the file's worst passage or sentence (or, with `analyze --aggregate p90`, its 90th percentile), and the whole-file value beside it where the metric has one; the same over all files of a run of two or more (see *Run metrics*); and a diagnostic for every sentence that breaks a rule, after which `check`'s text names the worst value of each rule a file or the run breaks.
  The per-sentence values (surface scores, nominalization ratio, passive constructions with their positions, syntactic metrics) are library API (`analysis::analyze`, `analysis::analyze_parsed`); the command line shows a sentence's values only as the worst or 90th-percentile value of a sentence metric or in its diagnostic.

### Definitions — *File metrics* (the entry, its table and the paragraph after it, replaced in full by the six entries below)

- **Passage:** a run of consecutive sentences of one file; its words are the sum of its sentences' words (M2's count).
  From each sentence where the file's sentences from it to the end hold at least 100 words, the shortest run starting with that sentence that holds at least 100 words is a passage; a sentence where they hold fewer starts none.
  WHEN the file's sentences hold at least 100 words and no passage so made ends with the file's last sentence, the shortest run that ends with the last sentence and holds at least 100 words is a passage too (it starts where the last passage so made starts), so every sentence lies in a passage.
  A file whose sentences hold fewer than 100 words in total has one passage, all its sentences; a file without a sentence has none.
  Passages cross paragraph, list and heading boundaries, never files; they are ordered by their first sentence, then by their last.
  A passage's position is its first sentence's first character; its source range runs from there to just past its last sentence's last character.
  Its counts are its sentences' summed counts (M2's surface counts and M4's nominalizations and words).
- **Unit and candidates of a metric:** the *unit* of Flesch Reading Ease, Flesch-Kincaid Grade, Gunning Fog and the nominalization ratio is the passage, whose scores are M2's formulas over its counts and whose ratio is its nominalizations over its words; the unit of sentence length, mean dependency distance, tree depth, subordinate clauses and center-embedding is the sentence.
  The *candidates* of a metric are: every passage for the four passage metrics; every sentence for sentence length; the parsed sentences for tree depth and subordinate clauses (a sentence too long for the model is not parsed; M3b criterion 1's notice names it); for mean dependency distance, the parsed sentences that have one; for center-embedding, the parsed sentences that have one.
  A sentence's center-embedding value is the largest distance between subject and head among its center-embeddings, counted as in M3a criterion 6 (parser tokens with a letter or digit, not Words); a center-embedding of distance 0, possible when only punctuation lies between, has the value 0 and makes its sentence a candidate.
  Candidates are ordered as their units: sentences in source order, passages in passage order, and in a run the files in the order given.
- **Worst unit and 90th percentile of a metric:** the *worst unit* is the first candidate whose value is the hardest to read: the lowest Flesch Reading Ease, and the highest value of every other metric; its value is the metric's *worst value*.
  With n ≥ 1 candidates whose values are sorted ascending (equal values counted separately), the *90th percentile* (p90) is the value at rank ⌈9n/10⌉, and for Flesch Reading Ease, where lower is harder, the value at rank ⌈n/10⌉ (its 10th percentile, the same tail on the hard side); its unit is the first candidate with that value.
  The *aggregate* of a metric is its worst value, or its p90 under `analyze --aggregate p90` (M7); its position is its unit's.
  A worst or p90 value of 0 for subordinate clauses or the nominalization ratio names no unit, since nothing was found there: it has no position. When a file has parsed sentences but none with a center-embedding, center-embedding has no candidate; this is not an absence: it reads `none` (M6 criteria 7 and 8).
- **File metrics:** the metrics `analyze` reports per file, each with its label in the text table and its key in the JSON `metrics` object.
  A *count* has one value, the whole file's.
  A *passage metric* or *sentence metric* has an aggregate value with its unit's position, and some have a whole-file value too.
  An absent value reads `absent (<reason>)` in the table and is `null` in JSON.

  | Table label | JSON key | Kind | Whole-file value (absent when, table reason) | Worst or p90 value absent when (table reason) |
  |---|---|---|---|---|
  | prose spans (M1's summary line) | `prose_spans` | count | the count (never) | — |
  | words (M1's summary line) | `words` | count | the count (never) | — |
  | sentences | `sentences` | count | the count (never) | — |
  | syllables | `syllables` | count | the count (never) | — |
  | complex words | `complex_words` | count | the count (never) | — |
  | Flesch Reading Ease | `flesch_reading_ease` | passage metric | from the file's counts (M2) (the file has no sentence, `no sentences`) | the file has no sentence (`no sentences`) |
  | Flesch-Kincaid Grade | `flesch_kincaid_grade` | passage metric | as above | as above |
  | Gunning Fog | `gunning_fog` | passage metric | as above | as above |
  | sentence length | `sentence_length` | sentence metric | the average sentence length (the file has no sentence, `no sentences`) | the file has no sentence (`no sentences`) |
  | mean dependency distance | `mean_dependency_distance` | sentence metric | pooled over the file (M3a criterion 2) (no sentence was parsed, `no parse`; or the parsed sentences have no content dependency, `no content dependency`) | as for the whole-file value |
  | tree depth | `tree_depth` | sentence metric | none | no sentence was parsed (`no parse`) |
  | subordinate clauses | `subordinate_clauses` | sentence metric | none | no sentence was parsed (`no parse`) |
  | center-embedding | `center_embedding` | sentence metric, the distance of M3a criterion 6 | none | no sentence was parsed (`no parse`); when sentences were parsed but none has one, not absent but `none` |
  | nominalization ratio | `nominalization_ratio`, and the whole-file count `nominalizations`, a count beside it in `metrics` (never absent) | passage metric | over all words (M4) (the file has no word, `no words`) | the file has no word (`no words`) |
  | passive voice | `passives`, and beside it in `metrics` the counts `sentences_with_passive` (absent when `passives` is) and `parsed_sentences` (never absent) | count | the passive constructions in the file, with the parsed sentences that hold at least one among all parsed sentences (no sentence was parsed, `no parse`) | — |

  "No sentence was parsed": no `--model-path`, the file has no sentence, or every sentence too long for the model.
- **Run metrics:** the metrics of the *files a run reports*, in the order given: the files that were read and in which no sentence failed to be parsed or located (M5 Implementation Details), whatever the format and whether or not a file has a diagnostic; in `analyze` each has a table, and in the JSON `files` an object.
  A count that is never absent is the sum of the files' counts; a count that can be absent (`passives`, `sentences_with_passive`) is the sum over the files where it is present, and is absent (`no parse`) only when it is absent in every reported file, that is, when no sentence of the run was parsed.
  Each passage or sentence metric's worst or p90 value is taken over the candidates of all those files together (a passage never crosses files), and its position carries its unit's file path; each whole-run value is the whole-file formula over the files' summed counts (MDD: the summed distances over the summed content dependencies of all parsed sentences).
  Each run worst, p90 and whole-run value is absent with its reason, or `none`, under the conditions of *File metrics* taken over the run (for example `no sentences` when no file has a sentence, `none` for center-embedding when sentences were parsed but none has one).

### Intro example (before "**Scope:**") — the example and the sentence after it (replaced in full)

Example (M5, M7), with a model:

```text
$ vernier check --model-path models/roberta-base-english-ud-goeswith-onnx docs/architecture.md
warning[CognitiveOverload]: Sentence exceeds human working-memory capacity
  --> docs/architecture.md:42:1
   |
42 | The proposal, which the executive committee rejected after extensive deliberation, caused significant delays.
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = metrics:
     - words: 13 (max 25)
     - mean dependency distance: 2.67 (max 3.00)
     - tree depth: 4 edges (max 5)
     - subordinate clauses: 1 (max 2)
     - center-embedding: subject "proposal" separated from verb "caused" by 8 words (CenterEmbedding)
   = help: Move the clause between the subject and its verb after the verb, or make it a sentence of its own.

docs/architecture.md: worst center-embedding 8 at 42:1

$ echo $?
1
```

This is the output of this command, run on a file `docs/architecture.md` whose line 42 is the M3a example sentence, with the tested model (M3b) in `models/roberta-base-english-ud-goeswith-onnx`: the diagnostic is verbatim from 2026-09-30, the line after it is M7 criterion 6's; M7's commit re-runs the command and replaces this sentence by "This is the verbatim output of this command (<date of that run>), run on …".

### Provenance — one entry added, after the entry "Clarified and approved by the user on 2026-09-30"

- Changed by [delta 001](history/delta-001-document-worst-case.md) (its open questions answered by the user on 2026-12-08, who delegated them to the evidence of [2026-12-08-vernier-open-questions-answered.md](2026-12-08-vernier-open-questions-answered.md) and [measurements/document-aggregates.md](measurements/document-aggregates.md); approved by the user on <date>): each file's metrics report the worst passage of about 100 words (FRE, FKGL, Fog, nominalization ratio) or the worst sentence (sentence length, syntactic metrics) with its position, beside the whole-file value; `analyze --aggregate p90` shows the 90th percentile instead; passive voice adds the parsed sentences holding one; a run of two or more files gets a run block; `check`'s text names each broken rule's worst value per file and per run. It carries out BACKLOG item 11, named in the Provenance entry of 2026-09-30; that entry stays as written.

## REMOVED

### M5 — two criteria, replaced by M6 criteria 7 and 8

- [x] WHEN `--format json` is given and the run is not ended early by a usage error or by a model or ONNX Runtime that cannot be loaded (M5 criterion 2, M3b criterion 6), THE tool (`analyze` and `check` alike) SHALL print, after all files, one JSON document with `schema_version` 1 and `files`, …  (the whole criterion, M5 criterion 3 at the time of this delta).
- [x] THE `analyze` command SHALL print per file, in the `text` and `compact` formats, M1's summary line followed by a table with a `metric`/`value` header … (the whole criterion, M5 criterion 5 at the time of this delta).

At fold-back, criterion 3 is replaced by the plain bullet (no checkbox) "Superseded by M6 criterion 7." and criterion 5 by "Superseded by M6 criterion 8.", so that M5 stays fully ticked and its numbering is kept.

## MODIFIED — references only

At fold-back, two references move to the criteria that now carry the text; the criteria stay ticked, their behaviour is unchanged:

- M5 criterion 1: `(the source range of M5 criterion 3)` becomes `(the source range of M6 criterion 7)`.
- M3a criterion 3: `(see *File metrics* and M5)` becomes `(see *File metrics* and M6)`.

## ADDED

### Non-Goals — bullets added

- THE `analyze` command SHALL NOT print a table row per sentence (BACKLOG 12).
- THE `check` command SHALL NOT gain rules on surface scores; it keeps its five rules.
- THE tool SHALL NOT use the sentence or the paragraph as the unit of the worst or 90th-percentile FRE, FKGL, Fog or nominalization ratio; their unit is the passage (Definitions), which may be one sentence.
- THE tool SHALL NOT offer a mean aggregate; the whole-file value stands for a file's average, from which the sentence mean barely differs.
- THE tool SHALL NOT print a fixed percentile column; the 90th percentile is shown only through `analyze --aggregate p90`.
- THE tool SHALL NOT report the passive count of a file's worst sentence or passage; passive voice stays the file's count, with the parsed sentences that hold one.
- THE `check` command SHALL NOT print its worst-value lines (M7 criteria 6 and 7) in the `compact` format, whose every line is a diagnostic; its JSON carries the file and run metrics instead (M6 criterion 7, M7 criterion 4).

### Fold-back instructions (not folded back)

In the fold-back commit, besides the blocks above and M6 and M7 below:

- The README changes with the milestone that ships them (M6, M7 Implementation Details), not at fold-back.
- BACKLOG item 11 is marked resolved by this delta.
- This delta's `**Status:**` becomes `FOLDED`, and `<date>` in the Provenance entry the date of the user's approval.

### M6 and M7, appended after M5: everything from the heading of M6 to the end of this file

## M6 — Document worst case (Status: IMPLEMENTED)
<a id="M6"></a>

Report the value and position of each file's worst passage or sentence of every metric, beside the whole-file value, in the table and in JSON.

**Acceptance Criteria:**

- [x] THE engine SHALL split each file's sentences into passages (Definitions, *Passage*) such that: from every sentence where the file's sentences from it to the end hold at least 100 words, exactly one passage starts that holds at least 100 words and fewer without its last sentence, and no other sentence starts such a passage; WHEN the file's sentences hold at least 100 words and none of these ends with the file's last sentence, one more passage SHALL end with it, holding at least 100 words and fewer without its first sentence; every sentence SHALL lie in at least one passage; a file whose sentences hold fewer than 100 words SHALL have exactly one passage, all its sentences, and a file without a sentence none (property tests over generated word counts).
- [x] THE engine SHALL return, for a file's units and a metric (Definitions, *Unit and candidates of a metric*), the worst value over its candidates and the source range of its worst unit, or none when there is no candidate (for center-embedding too); and no source range when the worst value is 0 for subordinate clauses or the nominalization ratio.
- [x] THE worst value SHALL be at least as hard as every candidate's value and equal one of them; the worst of two concatenated candidate lists SHALL be the worse of their two worsts, the first list's on a tie, none being the identity (property tests).
- [x] THE worst FRE, FKGL and Fog of a file SHALL be M2's scores of the counts of their passage, and its worst nominalization ratio that passage's nominalizations over its words; WHEN a file's sentences hold fewer than 100 words, these SHALL equal the file's whole-file values, at the position of its first sentence (a ratio of 0 at none).
- [x] WHEN a file has no sentence, THE worst FRE, FKGL, Fog and sentence length SHALL be absent with the reason `no sentences`, and the worst nominalization ratio with `no words`; WHEN it has a sentence, THE worst FRE, FKGL, Fog, sentence length and nominalization ratio SHALL be present.
- [x] THE position of a worst value SHALL be the line and column of its unit's first character: for a sentence, the same that sentence's diagnostic shows when it is flagged; for a passage, its first sentence's; and a passage's end SHALL be the position just past its last sentence's last character, as a diagnostic's `end_line` and `end_column` are (criterion 7).
- [x] WHEN `--format json` is given and the run is not ended early by a usage error or by a model or ONNX Runtime that cannot be loaded (M5 criterion 2, M3b criterion 6), THE tool (`analyze` and `check` alike) SHALL print, after all files, one JSON document with `schema_version` 2 and `files`, one object per file that was read and reported, with `path`, `metrics` and `diagnostics`; a file that cannot be read, or has a sentence that cannot be parsed or located (M5 Implementation Details), SHALL have no object. `metrics` SHALL hold every file metric under its JSON key (see Definitions), the key always present; a count SHALL be a number, or `null` when absent, under its key; `nominalizations`, `sentences_with_passive` and `parsed_sentences` SHALL be the whole file's counts; a passage or sentence metric SHALL be an object with `worst` (a number, or `null` when absent), `line` and `column` (its worst unit's position, `null` when it has none), for a passage metric also `end_line` and `end_column` (the passage's end, criterion 6; `null` when it has no position), and, only for a metric with a whole-file value, `whole_file` (a number, or `null` when absent); center-embedding of a file with parsed sentences but no candidate SHALL be `worst` 0 with `line` and `column` `null`. The worst passage's nominalization count is shown in the table only. Each diagnostic SHALL have `code` (`CognitiveOverload`), `severity` (`warning`), `message` (`Sentence exceeds human working-memory capacity`), `line` and `column` (the sentence's first character, as in the text format), `end_line` and `end_column` (exclusive: the position just past the sentence's last character, which is never whitespace, so markup closing after that character lies outside; the text format's underline ends on the character before it) and `flags` (each with `name`, `message` and `help`, the flag's advice of M5 criterion 9).
- [x] THE `analyze` command SHALL print per file, in the `text` and `compact` formats, M1's summary line followed by a table with the header `metric`, `worst`, `at`, `whole file` and one row per file metric with a table label below M1's line (see Definitions), in that order, and SHALL exit 0 whatever the metrics are, unless M5 criterion 2 requires 2. Each column but the last SHALL be left-aligned and padded to the widest cell of that column in that table, two spaces between columns, every row (the header too) indented by two spaces and without trailing spaces. A count SHALL read `-` under `worst` and `at` and its value under `whole file`. A passage or sentence metric SHALL read its worst value under `worst`, `LINE:COL` of its worst unit (criterion 6) under `at` (`-` when it has none) and its whole-file value under `whole file` (`-` when the metric has none). Values SHALL be rounded from the f64 result of the formulas, half to even on the f64's exact value (as Rust's `{:.N}` formatting does: 1 of 16 reads `0.062`), and read: scores, sentence length's whole-file average and MDD with two decimals; sentence length's worst value, tree depth, subordinate clauses and center-embedding as integers; a nominalization ratio with three decimals followed by its count, `0.077 (1 of 13 words)` (for the worst value, its passage's nominalizations and words; a worst ratio of 0, which names no passage, without a count, `0.000`); passive voice's whole-file value as its count followed by the parsed sentences holding a passive among all parsed sentences, `7 (in 6 of 21 sentences)`; center-embedding of a file with parsed sentences but no candidate as `none` under `worst` and `-` under `at`; an absent value as `absent (<reason>)`.
- [x] WHEN `tests/fixtures/long.md` (37 words, so one passage, the whole file) is analyzed without a model, THE `analyze` command SHALL print exactly:

  ```text
  tests/fixtures/long.md: 2 prose spans, 37 words
    metric                    worst              at    whole file
    sentences                 -                  -     3
    syllables                 -                  -     53
    complex words             -                  -     2
    Flesch Reading Ease       73.13              3:1   73.13
    Flesch-Kincaid Grade      6.12               3:1   6.12
    Gunning Fog               7.10               3:1   7.10
    sentence length           30                 3:20  12.33
    mean dependency distance  absent (no parse)  -     absent (no parse)
    tree depth                absent (no parse)  -     -
    subordinate clauses       absent (no parse)  -     -
    center-embedding          absent (no parse)  -     -
    nominalization ratio      0.000              -     0.000 (0 of 37 words)
    passive voice             -                  -     absent (no parse)
  ```

  and, on stderr, M3b criterion 5's notice.
- [x] WHEN `tests/fixtures/passages.md` (added with M6; 127 words in 15 sentences; passages start at 3:1, 3:25, 3:44 and 3:82, and the coverage passage runs from 3:82 to the file's end) is analyzed without a model, THE `analyze` command SHALL print exactly:

  ```text
  tests/fixtures/passages.md: 5 prose spans, 127 words
    metric                    worst                    at    whole file
    sentences                 -                        -     15
    syllables                 -                        -     197
    complex words             -                        -     18
    Flesch Reading Ease       56.33                    3:82  67.01
    Flesch-Kincaid Grade      7.66                     3:82  6.02
    Gunning Fog               10.44                    3:82  9.06
    sentence length           30                       9:1   8.47
    mean dependency distance  absent (no parse)        -     absent (no parse)
    tree depth                absent (no parse)        -     -
    subordinate clauses       absent (no parse)        -     -
    center-embedding          absent (no parse)        -     -
    nominalization ratio      0.093 (10 of 107 words)  3:82  0.079 (10 of 127 words)
    passive voice             -                        -     absent (no parse)
  ```

  where the fixture holds exactly the text below, each line ending in a line feed:

  ```markdown
  # Passages

  The cat sat on the mat. It was a warm day. The sun was out and the sky was blue. The dog ran to us and we gave it a bone. We had tea in the yard.

  Organizational documentation necessitates comprehensive consideration of implementation responsibilities. Administrative accountability requires continuous evaluation of institutional performance. Operational sustainability depends upon systematic coordination.

  Then we went for a walk by the lake. The ducks swam near the shore. A boy threw them some bread. We sat and watched them eat.

  We walked to the end of the road and back and then we sat down on the old wood bench by the gate to rest our feet for a bit.

  Some days are long. The end came with a quiet celebration.
  ```

  The worst FRE, FKGL and Fog are the passage of 100 words from 3:82 to 11:20; the worst nominalization ratio is the coverage passage, whose last sentence lies in no other passage (without it the worst ratio would be 0.090, 9 of 100 words).
- [x] WHEN a file whose only line is the example sentence of M3a (`tests/fixtures/example.md`, added with M6) is analyzed with the tested model (M3b; in `tests/model.rs`, gated by `VERNIER_TEST_MODEL` as in M3b criterion 4), THE file's worst tree depth SHALL be 4, worst subordinate clauses 1 and worst center-embedding 8, each at `1:1`.

**Implementation Details:**

- A fold over a file's units into a per-metric `Worst { value, source_range }` with a total order per metric (FRE ascending, all others descending; a tie keeps the first): a monoid over `Option<Worst>` (none the identity), so the property test of criterion 3 states associativity, identity and the tie rule.
- Passages from the sentences' word counts with two pointers (each passage's end never moves back), their counts as sums of `SurfaceCounts` and `NominalizationCount`, which both implement `Add`.
- `summary.rs` gains the four-column table; `json.rs` the `schema_version` 2 shape (`average_sentence_length` becomes `sentence_length.whole_file`; `tree_depth`, `subordinate_clauses`, `center_embedding`, `sentences_with_passive` and `parsed_sentences` are new keys); `check`'s text and compact output are unchanged in M6.
- README, in this commit: `schema_version 1` becomes 2 and the comment of the `analyze` line names the columns `worst`, `at` and `whole file`.
- Illustration, `tests/fixtures/long.md` in JSON: `"flesch_kincaid_grade": {"worst": 6.122702702702707, "line": 3, "column": 1, "end_line": 5, "end_column": 22, "whole_file": 6.122702702702707}`.
- The tests that state the two superseded M5 criteria are rewritten to M6 criteria 7 and 8, as the delta's change, not to make code pass (A2): in `tests/cli.rs` `schema_version` 1 and the `metric`/`value` table rows; the `json.rs` and `summary.rs` unit tests of the old shapes.

## M7 — Aggregate choice, run level and `check` summaries (Status: IMPLEMENTED)
<a id="M7"></a>

Let `analyze` show the 90th percentile in place of the worst value, report the worst over all files of a run, and let `check`'s text name each broken rule's worst value per file and per run.

**Acceptance Criteria:**

- [x] THE engine SHALL return, for a metric's candidates, their 90th percentile (Definitions, *Worst unit and 90th percentile of a metric*) and the source range of the first candidate with that value, or none when there is no candidate, and no source range when the value is 0 for subordinate clauses or the nominalization ratio; the p90 SHALL equal one candidate's value, SHALL be no harder than the worst, SHALL equal the worst when there are at most 9 candidates (Flesch Reading Ease: at most 10), and with n candidates and its rank r (⌈9n/10⌉; Flesch Reading Ease ⌈n/10⌉) at least r candidates SHALL have a value no higher than it and fewer than r a value below it (property tests).
- [x] THE `analyze` command SHALL accept `--aggregate worst|p90` (default `worst`, which `vernier analyze --help` shows with the values); WHEN `--aggregate p90` is given, M6 criteria 4 to 8 and criteria 4 and 5 below SHALL hold for the p90 value and its unit in place of the worst value and the worst unit, with `p90` in place of `worst` as the table header and as the JSON key, while counts, whole-file and whole-run values stay as they are; and THE `check` command SHALL refuse `--aggregate` as a usage error (M5 criterion 2).
- [x] THE run's worst value of a metric SHALL equal the fold of the reported files' worst values in the order the files were given (the harder wins, the earlier file on a tie, none the identity) and the worst over the candidates of all those files together, its position that unit's file path with its line and column; THE run's p90 SHALL be the p90 over the candidates of all those files together; each whole-run value SHALL be the whole-file formula over the files' summed counts, and each run count the sum of the files' counts, a count that can be absent (`passives`, `sentences_with_passive`) the sum over the files where it is present, absent (`no parse`) only when absent in every file (property tests over generated runs, which include files without a sentence and, with a model, files whose every sentence is too long for it).
- [x] THE JSON document of M6 criterion 7 SHALL also hold `aggregate` (`worst`, or `p90` under `analyze --aggregate p90`) and `run`, with `schema_version` still 2: `run` SHALL be `null` when fewer than two files are reported, and otherwise an object with `files` (the number of files reported) and `metrics`, shaped as a file's `metrics` over the run metrics (Definitions, *Run metrics*), with `whole_run` in place of `whole_file` and with `path` (the file of the unit, `null` when there is no position) beside `line` and `column`.
- [x] WHEN the `analyze` command reports two or more files in the `text` or `compact` format, THE command SHALL print after the last file's table a run block: the line `run: <N> files, <P> prose spans, <W> words` (the files reported and the sums of their M1 counts), then a table in the form of M6 criterion 8 with the header `metric`, `worst`, `at`, `whole run` and the same rows: each count's sum under `whole run`, and for each passage or sentence metric its run value (Definitions, *Run metrics*), `PATH:LINE:COL` of its unit under `at` (`-` when it has none) and its whole-run value under `whole run`; WHEN it reports one file, it SHALL print no run block.
- [x] WHEN the `check` command prints at least one diagnostic for a file in the `text` format, THE command SHALL print after that file's last diagnostic one line: the file's path as its diagnostics show it, `: `, and one part per rule the file breaks (a rule is broken when at least one of its sentences carries the rule's flag), joined with `; `, in the order sentence length (`LongSentence`), mean dependency distance (`HighMdd`), tree depth (`DeepTree`), subordinate clauses (`ClauseOverload`), center-embedding (`CenterEmbedding`); a part SHALL read `worst <label> <value> at <LINE:COL> (max <maximum>)`, with the metric's table label, the file's worst value of that metric formatted as in M6 criterion 8, its worst sentence's position, and the rule's maximum formatted as in the diagnostic, and for center-embedding, which has no maximum, without the parenthesis: `tests/fixtures/long.md: worst sentence length 30 at 3:20 (max 25)`. The line SHALL be followed by an empty line, as each diagnostic is; a file without a diagnostic SHALL get no line; and each part's value and position SHALL equal `analyze`'s worst value and position of that metric for the same file (property test).
- [x] WHEN the `check` command reports two or more files (Definitions, *Run metrics*; files without a diagnostic count) in the `text` format and prints at least one file line (criterion 6), THE command SHALL end its output with one line `run: ` followed by one part per rule that some reported file breaks, in the order and form of criterion 6, with the run's worst value of the metric (Definitions, *Run metrics*) and its position as `PATH:LINE:COL`: `run: worst sentence length 30 at tests/fixtures/long.md:3:20 (max 25)`; this line SHALL be the output's last.
- [x] WHEN `tests/fixtures/long.md` and `tests/fixtures/passages.md` are analyzed in that order without a model, THE `analyze` command SHALL print exactly the lines of M6 criteria 9 and 10, followed by:

  ```text
  run: 2 files, 7 prose spans, 164 words
    metric                    worst                    at                               whole run
    sentences                 -                        -                                18
    syllables                 -                        -                                250
    complex words             -                        -                                20
    Flesch Reading Ease       56.33                    tests/fixtures/passages.md:3:82  68.62
    Flesch-Kincaid Grade      7.66                     tests/fixtures/passages.md:3:82  5.95
    Gunning Fog               10.44                    tests/fixtures/passages.md:3:82  8.52
    sentence length           30                       tests/fixtures/long.md:3:20      9.11
    mean dependency distance  absent (no parse)        -                                absent (no parse)
    tree depth                absent (no parse)        -                                -
    subordinate clauses       absent (no parse)        -                                -
    center-embedding          absent (no parse)        -                                -
    nominalization ratio      0.093 (10 of 107 words)  tests/fixtures/passages.md:3:82  0.061 (10 of 164 words)
    passive voice             -                        -                                absent (no parse)
  ```

  (the worst sentence length, 30 in both files, is long.md's, the earlier file's on a tie); and `check` on the same two files without a model SHALL print `tests/fixtures/long.md: worst sentence length 30 at 3:20 (max 25)` after long.md's diagnostic, `tests/fixtures/passages.md: worst sentence length 30 at 9:1 (max 25)` after passages.md's, and `run: worst sentence length 30 at tests/fixtures/long.md:3:20 (max 25)` as its last line.
- [x] WHEN `tests/fixtures/passages.md` is analyzed with `--aggregate p90` without a model, THE `analyze` command SHALL print exactly:

  ```text
  tests/fixtures/passages.md: 5 prose spans, 127 words
    metric                    p90                      at    whole file
    sentences                 -                        -     15
    syllables                 -                        -     197
    complex words             -                        -     18
    Flesch Reading Ease       56.33                    3:82  67.01
    Flesch-Kincaid Grade      7.66                     3:82  6.02
    Gunning Fog               10.44                    3:82  9.06
    sentence length           11                       3:82  8.47
    mean dependency distance  absent (no parse)        -     absent (no parse)
    tree depth                absent (no parse)        -     -
    subordinate clauses       absent (no parse)        -     -
    center-embedding          absent (no parse)        -     -
    nominalization ratio      0.093 (10 of 107 words)  3:82  0.079 (10 of 127 words)
    passive voice             -                        -     absent (no parse)
  ```

  (5 passages, so the p90 of the passage metrics is their worst; 15 sentences, so sentence length's p90 is the 14th smallest, 11 words, at its first sentence of 11 words).
- [x] WHEN `tests/fixtures/long.md` (flagged) and `tests/fixtures/nominal.md` (one sentence of 14 words, so without a diagnostic) are checked in that order without a model, THE `check` command SHALL exit 1 and print M5's diagnostic for long.md, then the lines below, and nothing for nominal.md, which is a reported file with no diagnostic and so counts toward the two files of criterion 7 (the run line is printed, after an empty line, and is the output's last line, with no empty line after it); stderr SHALL hold M3b criterion 5's notice:

  ```text
  tests/fixtures/long.md: worst sentence length 30 at 3:20 (max 25)

  run: worst sentence length 30 at tests/fixtures/long.md:3:20 (max 25)
  ```

**Implementation Details:**

- The p90 rank in integers, `(9 * n + 9) / 10` and for FRE `(n + 9) / 10`, over values sorted with `f64::total_cmp`; a run's p90 is not a fold of the files' p90s, so it keeps every candidate's value with its file and range.
- The run's worst is M6's fold over the files' worsts, with the file's path beside the range; the whole-run values from the files' summed counts.
- `summary.rs` gains the run block, `json.rs` the keys `aggregate` and `run`, `check`'s text the file and run lines after its unchanged diagnostics, `cli.rs` the option `--aggregate` on `analyze` only.
- README, in this commit: the `analyze` line gains `--aggregate worst|p90`, the run block and `check`'s file and run lines are named.
- The intro example of spec.md (MODIFIED above) is re-run with the tested model on a file whose line 42 is M3a's example sentence; its output must equal the example, and the date after "verbatim output" becomes that of the run.
- Tests that assert the whole output of an `analyze` run of several files, such as `analyze_prints_span_and_word_counts_per_file` in `tests/cli.rs`, are rewritten for the run block, as the delta's change, not to make code pass (A2).
