# Delta 002 — Print a row per sentence under `analyze --sentences`

**Target:** ../spec.md
**Status:** PROPOSED

## Why

The user, approving spec 001 on 2026-09-30: "a per-sentence evaluation output can be an addition, but is not the main goal" (BACKLOG item 12, "a row per sentence with its scores"). Delta 001 made the document's worst case the main output and kept the per-sentence values as library API; spec 001 says so twice: the Scope bullet "the command line shows a sentence's values only as the worst or 90th-percentile value of a sentence metric or in its diagnostic", and the Non-Goal "THE `analyze` command SHALL NOT print a table row per sentence (BACKLOG 12)".
The user chose BACKLOG item 12 as the next goal on 2026-12-09.

This delta adds one opt-in flag, `analyze --sentences`: after each file's table, one row per sentence with the values the library already computes for it (`analysis::SentenceAnalysis`), and in JSON a `sentences` array per file.
Without the flag the text and compact output stay byte for byte as they are; the JSON document gains one key per file, `sentences`, `null` unless asked for. `check`'s text and compact output, the file table, the run block and `--aggregate` are unchanged.

## Evidence

Measured on 2026-12-09 at commit 61504f7, on the repository's 81 tracked Markdown files (`git ls-files '*.md'`; 3375 sentences, 80 files with a sentence), without a model and with the default thresholds.
A scratch program linked the vernier library (`analysis::analyze`, `summary::summarize`, `diagnostic::diagnostics`, `diagnostic::flag_messages`), rendered the table proposed below with M6's layout rules, and dumped every sentence's counts, scores and flags; its rows for three fixtures were also produced with the tested model (M3b) and ONNX Runtime 1.24.4. The program was scratch (`.sdd/d002/`), not kept; every number below is reproducible from the library's public API.

- **The laws hold on today's library.** In all 81 files the number of rows equals the `sentences` count and the rows' words sum to the file's `words` count; in all 80 files with a sentence the largest row `words` value, at its first row, equals M6's worst sentence length and its position; the 795 rows that carry a flag are exactly the sentences `check` reports a diagnostic for, at the same positions. With the model, on `tests/fixtures/sample.md` and `tests/fixtures/long.md` the hardest row value of MDD, tree depth, subordinate clauses and center-embedding equals M6's worst at the same position.
- **Width.** Without a model the proposed table is 60 to 71 characters wide (median 70) on the 80 files, so it fits an 80-column terminal.
  Always printing the five syntactic columns would make it 155 to 166 characters wide without a model (median 165), every syntactic cell `absent (no parse)`, a fact the file table and M3b's stderr notice already state once; with `-` in those cells 109 to 120 (median 119). With the model the table is 108 to 145 characters wide on the fixtures (the widest row is `long.md`'s 30-word sentence with three flags), so it wraps on an 80-column terminal, as the run table of M7 already does with its paths.
- **Q1, a sentence's own FRE, FKGL and Fog.** On one sentence FKGL and Fog mostly restate its length, as delta 001 found, and FRE much less (Spearman ρ with the word count: FKGL 0.674, Fog 0.678, FRE −0.33, since on a short sentence its syllables per word weigh most); FRE falls outside 0–100 for 393 of 3375 sentences (252 above 100, 141 below 0) and FKGL is below 0 for 138.
  In 70 of the 80 files some row's FKGL is above the file's worst FKGL, which M6 takes over passages of about 100 words (median excess 5.51 grades; `long.md`: row 3:20 reads 13.02, the file's worst 6.12).
  Yet the scores are not only length: the row with the highest FKGL is not the file's longest sentence in 35 of the 80 files; in `tests/fixtures/passages.md` the 8-word sentence at 5:1 ("Organizational documentation necessitates comprehensive consideration of implementation responsibilities.") has FKGL 40.63, the file's highest, while 5 of the other 14 sentences are as long or longer (up to 30 words).
- **Q2, a text excerpt.** A sentence's source text, its whitespace runs read as one space, is a median 109 characters long (90th percentile 278, longest 1305); after a table row of 70 characters an 80-column terminal leaves about 8 for an excerpt, and an excerpt would need its own rules for markup (`[a link](https://example.org)`), line breaks, wide characters and truncation.
- **Absence in a row.** With a model, every sentence is either parsed or too long for it (M3b criterion 1), so a row's absent values read `absent (too long for the model)`, or for MDD `absent (no content dependency)`, the reasons M5 criterion 1 already lists. The second is common: 101 of the 3375 sentences are one word long (in 25 of the 80 files), and a sentence with fewer than 2 content tokens has no content dependency (M3a criterion 3), so in those files the MDD column is 30 characters wide.
- **JSON.** Delta 001 kept `schema_version` 2 for M7, which added the keys `aggregate` and `run` and kept every key of M6 criterion 7; this delta adds one key per file object, `sentences`, always present (`null` without `--sentences`, as `run` is `null` below two files) and keeps every other key. No test pins the file object's set of keys (the JSON tests pin the `metrics` object's keys, `src/json.rs`).

## Decisions

Choices made in drafting, each with its alternative; Q1 and Q2 are open for the user (markers in M8 criterion 2 and in the last Non-Goal added).

| # | Question | Decision | Why | Alternative rejected |
|---|---|---|---|---|
| 1 | Flag | `analyze --sentences`, a switch | names the unit, as `--aggregate` names the value; `analyze` owns reporting | `--per-sentence` (longer, same meaning); a subcommand `vernier sentences` (a third copy of the shared options and of the run) |
| 2 | `check` | text and compact untouched, JSON gains `"sentences": null` (criterion 7); `check --sentences` is a usage error | `check` judges and its diagnostics already show every flagged sentence; as `check --aggregate` | rows in `check` (a second listing of what the diagnostics show) |
| 3 | Where rows go | after each file's table, before the next file and the run block; `text` and `compact` alike | a row belongs to its file; M6 prints `text` and `compact` alike | one table for the whole run (every row would need its file's path, `PATH:LINE:COL`) |
| 4 | Columns | `sentence` (`LINE:COL`), `words`, `FRE`, `FKGL`, `Fog`, `nominalizations`, then, with `--model-path`, `MDD`, `depth`, `clauses`, `center-embedding`, `passives`, and last `flags` | every per-sentence value the library has and that the Scope lists; the position heads the row, as in diagnostics | a nominalization ratio cell (the count beside `words` gives it; JSON carries the ratio) |
| 5 | Syntactic columns without a model | left out of the text table; JSON keeps the keys, `null` | 5 cells of `absent (no parse)` per row make a table of median 165 columns, repeating one fact (Evidence, *Width*) | always present with `absent (no parse)` (median 165 columns) or `-` (median 119 columns, and `-` would mean two things) |
| 6 | Absent cells | `absent (<reason>)` with M5 criterion 1's reasons; center-embedding `none` when parsed without one | the reasons the diagnostics and the file table use | `-` (shorter, but hides why) |
| 7 | Flags cell | the distinct flag names of the sentence, in its diagnostic's order, joined with `, `; `-` when none | the names `check` prints, from the same function (`diagnostic::flag_messages`) | each flag once per occurrence (a sentence with two center-embeddings would read `CenterEmbedding, CenterEmbedding`) |
| 8 | JSON | per file `sentences`: an array of one object per sentence, `null` without `--sentences`; `schema_version` stays 2 | additive, every existing key kept (Evidence, *JSON*); keys always present, as in M6 and M7 | a key only when asked for (breaks the always-present rule); `schema_version` 3 (no existing key changes) |
| 9 | Sorting, filtering, width | rows in source order, all of them, as wide as their cells | sorting and filtering are a shell's job (`sort`, `grep`); the existing tables ignore the terminal's width too | `--top N`, a threshold filter, wrapping to the terminal (each a criterion more, none asked for) |
| Q1 | A sentence's own FRE, FKGL and Fog | shown (recommended; the fallback) | asked for ("its scores"); they point at another sentence than length does in 35 of 80 files | left out of the text table, kept in JSON (they disagree with the file's worst in 70 of 80 files and leave 0–100 for 11.6 % of sentences) |
| Q2 | A text excerpt | none: the position names the sentence (recommended; the fallback) | no room in 80 columns (about 8 characters); excerpt rules for markup and wide characters | a truncated excerpt as the last column, or on a line of its own under each row |

## MODIFIED

### Scope — the fourth bullet (replaced in full)

- The command line reports each file's metrics (see *File metrics*): for each passage or sentence metric, the value and position of the file's worst passage or sentence (or, with `analyze --aggregate p90`, its 90th percentile), and the whole-file value beside it where the metric has one; the same over all files of a run of two or more (see *Run metrics*); and a diagnostic for every sentence that breaks a rule, after which `check`'s text names the worst value of each rule a file or the run breaks.
  The per-sentence values (surface scores, nominalization ratio, passive constructions with their positions, syntactic metrics) are library API (`analysis::analyze`, `analysis::analyze_parsed`); `analyze --sentences` prints a row of them per sentence, with the passive constructions as a count whose positions stay library API (see *Sentence values*, M8), and otherwise the command line shows a sentence's values only as the worst or 90th-percentile value of a sentence metric or in its diagnostic.

### Non-Goals — the bullet on the passive count of a file's worst sentence (replaced in full)

- THE tool SHALL NOT report the passive count of a file's worst sentence or passage; passive voice stays the file's count, with the parsed sentences that hold one. The rows of `analyze --sentences` show every parsed sentence's own count (M8), not a worst.

## REMOVED

### Non-Goals — the bullet on a table row per sentence

- THE `analyze` command SHALL NOT print a table row per sentence (BACKLOG 12).

Replaced by M8 and by the Non-Goals added below.

## ADDED

### Definitions — one entry, after *Run metrics*

- **Sentence values:** the values `analyze --sentences` prints for one sentence (M8), each with its column header in the sentence table and its key in the JSON objects of a file's `sentences`; each is the sentence's own, computed from its counts and its parse alone, and its flags from the command's thresholds too.
  An absent value reads `absent (<reason>)` in the table and is `null` in JSON.

  | Column | JSON key | Value | Absent when (table reason) |
  |---|---|---|---|
  | `sentence` | `line`, `column`, and in JSON only `end_line`, `end_column` | the position of the sentence's first character, the one its diagnostic shows (M5 criterion 6), and the position just past its last character | never |
  | `words` | `words`, and in JSON only `syllables`, `complex_words` | M2's counts of the sentence | never |
  | `FRE`, `FKGL`, `Fog` | `flesch_reading_ease`, `flesch_kincaid_grade`, `gunning_fog` | M2's formulas over the sentence's counts, with sentences = 1 | never: a sentence has a word |
  | `nominalizations` | `nominalizations`, and in JSON only `nominalization_ratio` | M4's count of the sentence (with its parse when it has one), and that count over its words | never |
  | `MDD` | `mean_dependency_distance` | M3a's mean dependency distance of the sentence | not parsed (`no parse`, or `too long for the model`), or parsed without a content dependency (`no content dependency`) |
  | `depth` | `tree_depth` | M3a's tree depth in edges | not parsed (reasons as for `MDD`) |
  | `clauses` | `subordinate_clauses` | M3a's clause count | not parsed (reasons as for `MDD`) |
  | `center-embedding` | `center_embedding` | the sentence's center-embedding value (Definitions, *Unit and candidates of a metric*); a parsed sentence without a center-embedding reads `none` in the table and 0 in JSON, as M6 criterion 7 writes a file without one (its `flags` then lack `CenterEmbedding`, which a center-embedding of distance 0 carries) | not parsed (reasons as for `MDD`) |
  | `passives` | `passives` | M4's passive constructions in the sentence | not parsed (reasons as for `MDD`) |
  | `flags` | `flags` | the names of the distinct flags the sentence carries under the command's thresholds, in the order of its diagnostic's flags (M5); `-` in the table and `[]` in JSON when it carries none | never |

  A sentence's FRE, FKGL, Fog and nominalization ratio (JSON `nominalization_ratio`) are its own; the file's worst values of these metrics are over passages (M6), so a row can read harder than the file's worst.

### Non-Goals — bullets appended at the end of Non-Goals, in this order

- THE `check` command SHALL NOT print sentence rows; `--sentences` belongs to `analyze` (M8 criterion 1).
- THE sentence table SHALL NOT be sorted, filtered or cut short: every sentence gets a row, in source order, and no row is left out for its values.
- THE tool SHALL NOT print a row per passage, nor a sentence table for a run.
- THE sentence table SHALL NOT be fitted to the terminal's width; like the file and run tables, it is as wide as its cells.
- THE sentence table SHALL NOT show the sentence's text; a row names its sentence by position, as a diagnostic's `-->` line does. [NEEDS CLARIFICATION: Q2 — should a row show a truncated excerpt of the sentence's text? Without a model the table is 60 to 71 characters wide on the repository's files, leaving about 8 characters of an 80-column terminal, while sentences run a median 109 characters (Evidence, *Q2*). Recommended: no excerpt. Fallback: no excerpt, as written here; an answer of yes becomes a BACKLOG item with its own excerpt rules (length, markup, wide characters), not part of M8.]

### Provenance — one entry added, after the entry "Changed by delta 001"

- Changed by [delta 002](history/delta-002-per-sentence-output.md) (approved by the user on <date>): `analyze --sentences` prints after each file's table a row per sentence with its own values (Definitions, *Sentence values*), and the JSON document gains a `sentences` array per file. It carries out BACKLOG item 12, the per-sentence addition the user named in the Provenance entry of 2026-09-30; that entry stays as written.

### Fold-back instructions (not folded back)

In the fold-back commit, besides the blocks above and M8 below:

- The README changes with the milestone that ships it (M8, Implementation Details), not at fold-back.
- BACKLOG item 12 is marked resolved by this delta.
- This delta's `**Status:**` becomes `FOLDED`, and `<date>` in the Provenance entry the date of the user's approval.

### M8, appended after M7: everything from the heading of M8 to the end of this file

## M8 — Per-sentence rows (Status: PLANNED)
<a id="M8"></a>

Let `analyze --sentences` print a row per sentence with its own values after each file's table, and a `sentences` array per file in JSON.

**Acceptance Criteria:**

- [ ] THE `analyze` command SHALL accept `--sentences`, a switch without a value, off by default, which `vernier analyze --help` lists; THE `check` command SHALL refuse `--sentences` as a usage error (M5 criterion 2).
- [ ] WHEN `--sentences` is given in the `text` or `compact` format, THE `analyze` command SHALL print, right after each reported file's table (M6 criterion 8) and before the next file's M1 line or the run block (M7 criterion 5), a sentence table: a header row and one row per sentence of the file, in source order, each holding that sentence's values (Definitions, *Sentence values*); the columns SHALL be laid out as M6 criterion 8 lays out the file table. The headers SHALL be `sentence`, `words`, `FRE`, `FKGL`, `Fog`, `nominalizations`, then `MDD`, `depth`, `clauses`, `center-embedding` and `passives` exactly when `--model-path` is given (for every file of the run, whatever its sentences), and last `flags`. A file without a sentence SHALL get the header row alone. [NEEDS CLARIFICATION: Q1 — should a row show the sentence's own FRE, FKGL and Fog? They disagree with the file's worst FKGL (over passages) in 70 of 80 repository files and leave 0–100 (FRE) for 11.6 % of sentences, but point at another sentence than its length does in 35 of 80 files (Evidence, *Q1*). Recommended: show them. Fallback: show them, as written here; the alternative leaves the three columns out of the table and keeps them in JSON, which changes this criterion's headers, criterion 3's formats, the expected outputs of criteria 8 and 9, the `FRE`, `FKGL`, `Fog` row and the closing paragraph of Definitions, *Sentence values*, criterion 6's sentence on FRE, FKGL and Fog, and the Scope bullet's "prints a row of them".]
- [ ] THE sentence table SHALL read: the position as `LINE:COL`; words, tree depth, subordinate clauses, center-embedding and passives as integers; FRE, FKGL, Fog and MDD with two decimals, rounded as M6 criterion 8 rounds; nominalizations as the count; center-embedding of a parsed sentence without one as `none`; an absent value as `absent (<reason>)`; flags as the names joined with `, `, or `-`.
- [ ] THE output of `analyze` with `--sentences`, its sentence tables taken out, SHALL equal byte for byte its output without `--sentences`, for every format but `json`, every `--aggregate` and every list of files; and the rows SHALL be the same under `--aggregate worst` and `--aggregate p90` (property test over generated documents).
- [ ] THE sentence rows of a file SHALL satisfy, without a model and with a test parser (property tests over generated documents): the number of rows equals the file's `sentences` count; the i-th row is at the i-th sentence's first character, which is the position that sentence's diagnostic shows when it is flagged; WHEN the file has a sentence, the mean of the rows' words equals the file's whole-file sentence length, and WHEN it has none, there is no row and that value is absent (`no sentences`); and the rows' flags are not `-` exactly for the sentences `check` reports a diagnostic for under the same thresholds and parser, naming the distinct `flags` of that diagnostic in their order.
- [ ] FOR sentence length, and for mean dependency distance, tree depth, subordinate clauses and center-embedding over the rows that have a value, THE hardest value over a file's rows SHALL equal the file's worst value of that metric (M6, the default aggregate), and WHEN that worst value has a position, the first row with that value SHALL be at it (for a center-embedding of distance 0: the first row whose `flags` hold `CenterEmbedding`, since a row reading `none` is 0 in JSON); WHEN no row has a value of such a metric, the file's worst value SHALL be absent with its reason of Definitions, *File metrics*, except that WHEN sentences were parsed but no row has a center-embedding, the file's worst center-embedding SHALL be `none` (property test with a test parser). FOR FRE, FKGL, Fog and the nominalization ratio no such equality SHALL be required: their worst value is over passages (M6), so a row may read harder than it; WHEN a file has exactly one sentence, that sentence's FRE, FKGL, Fog and nominalization ratio (JSON `nominalization_ratio`) SHALL equal the file's whole-file and worst values (property test); otherwise no equality is required.
- [ ] WHEN `--format json` is given, THE JSON document of M6 criterion 7 and M7 criterion 4 SHALL hold, in each file object, the key `sentences`, with `schema_version` still 2 and every other key unchanged: under `analyze --sentences` an array with one object per sentence, in source order, holding every JSON key of Definitions, *Sentence values* (a number, or `null` when absent; `flags` an array of names), and otherwise `null`, for `check` too. WHEN the file has a sentence, M2's formulas over the summed `words`, `syllables` and `complex_words` of a file's sentence objects, with sentences = their number, SHALL give the file's whole-file FRE, FKGL and Fog within 1e-9, and the summed `nominalizations` SHALL equal the file's `nominalizations` (property test).
- [ ] WHEN `tests/fixtures/sample.md` is analyzed with `--sentences` without a model, THE `analyze` command SHALL print exactly the lines below and, on stderr, M3b criterion 5's notice:

  ```text
  tests/fixtures/sample.md: 7 prose spans, 26 words
    metric                    worst                  at   whole file
    sentences                 -                      -    4
    syllables                 -                      -    52
    complex words             -                      -    7
    Flesch Reading Ease       31.04                  7:1  31.04
    Flesch-Kincaid Grade      10.55                  7:1  10.55
    Gunning Fog               13.37                  7:1  13.37
    sentence length           13                     7:1  6.50
    mean dependency distance  absent (no parse)      -    absent (no parse)
    tree depth                absent (no parse)      -    -
    subordinate clauses       absent (no parse)      -    -
    center-embedding          absent (no parse)      -    -
    nominalization ratio      0.038 (1 of 26 words)  7:1  0.038 (1 of 26 words)
    passive voice             -                      -    absent (no parse)
    sentence  words  FRE     FKGL   Fog    nominalizations  flags
    7:1       13     -21.11  19.43  23.66  1                -
    9:3       7      103.04  0.63   2.80   0                -
    10:3      3      34.59   9.18   14.53  0                -
    12:3      3      62.79   5.25   1.20   0                -
  ```

  The file table's FRE 31.0375 and FKGL 10.545 are exact decimal ties, which the binary prints today as `31.04` and `10.55` (f64 31.037500000000023 and 10.545000000000002, above the tie in every term order tried); this criterion pins them as M6 criterion 8 already does and the implementation SHALL NOT change that table (criterion 4). Every value the rows render lies at least 0.07 of a unit in its last shown digit away from a rounding tie (the closest: FRE 103.0443 and FKGL 0.6257 at 9:3); with `--max-sentence-len 10` the row 7:1 SHALL read `LongSentence` under `flags`, and the rest of the output SHALL stay as above.
- [ ] WHEN `tests/fixtures/example.md` is analyzed with `--sentences` and the tested model (M3b; in `tests/model.rs`, gated by `VERNIER_TEST_MODEL` as in M3b criterion 4), THE sentence table SHALL read exactly:

  ```text
    sentence  words  FRE     FKGL   Fog    nominalizations  MDD   depth  clauses  center-embedding  passives  flags
    1:1       13     -21.11  19.43  23.66  1                2.67  4      1        8                 0         CenterEmbedding
  ```

**Implementation Details:**

- `cli.rs`: `AnalyzeArgs` gains `#[arg(long)] sentences: bool`; `check` has no such field, so clap refuses it, as it refuses `check --aggregate`.
- A per-sentence row type built from `SentenceAnalysis`, its located span (`LocatedUnits.sentences` of M7) and its flag names from `diagnostic::flag_messages`, the function `check`'s diagnostics use, so the flags cell and the diagnostic cannot drift apart; whether the syntactic columns are shown is decided once per run, from whether a parser was loaded, not per file.
- `summary.rs`: the table layout of M6 (`layout`, four columns) generalised to any number of columns, the M6 and M7 tables rendering unchanged; `render_sentences`.
- `json.rs`: `FileReport` and `FileJson` gain `sentences: Option<…>`, serialised as `null` when `None`; the key set of `metrics` is unchanged.
- `main.rs`: `Mode::Analyze` carries the switch; the sentence table is written after `render` in `print_report`.
- Illustration, the first sentence of `tests/fixtures/sample.md` in JSON without a model: `{"line": 7, "column": 1, "end_line": 7, "end_column": 110, "words": 13, "syllables": 33, "complex_words": 6, "flesch_reading_ease": -21.11384615384611, "flesch_kincaid_grade": 19.43384615384615, "gunning_fog": 23.661538461538463, "nominalizations": 1, "nominalization_ratio": 0.07692307692307693, "mean_dependency_distance": null, "tree_depth": null, "subordinate_clauses": null, "center_embedding": null, "passives": null, "flags": []}`.
- README, in this milestone's commit: the `analyze` line names `--sentences` and the `sentences` key.
- No assertion of M1–M7 is expected to change: the default text and compact output is unchanged (criterion 4), and no test pins a file object's keys. The 9 `FileReport { … }` literals in tests (8 in `src/json.rs`, 1 in `tests/positions.rs`) gain `sentences: None`, a construction change, not a weakened assertion; a test that turns red anyway is rewritten as the delta's change and named in the plan (A2).
- The milestone touches more than 5 files (`cli.rs`, `summary.rs`, `json.rs`, `main.rs`, `tests/cli.rs`, `tests/model.rs`, `tests/positions.rs`, README); its plan splits it into tasks of at most 5 files.
