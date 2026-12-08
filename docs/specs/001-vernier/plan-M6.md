# Plan — spec 001 M6 (delta 001): Document worst case

Tier: `spec-delta`. Spec: [history/delta-001-document-worst-case.md](history/delta-001-document-worst-case.md), section *M6 — Document worst case* (criteria 1–11), its Definitions *Passage*, *Unit and candidates of a metric*, *Worst unit and 90th percentile* (the worst half only; p90 is M7), *File metrics*, and M6's *Implementation Details* (README, superseded tests). M7 is out of scope.
Gate record: [gates.md](gates.md), *Delta 001 — Spec-Approval — 2026-12-08* (PASSED, with three conditions to confirm with the user), *Review pass 5* (FAILED, its repairs unreviewed).
Evidence: the delta's witness values were reproduced on 2026-12-08 with today's binary on scratch copies (`.sdd/m6-plan/`): `passages.md` whole file 15 sentences, 197 syllables, 18 complex words, FRE 67.01, FKGL 6.02, Fog 9.06, ASL 8.47, `0.079 (10 of 127 words)`; the 100-word passage from 3:82 alone FRE 56.33 (56.325727272727306), FKGL 7.66 (7.661454545454546), Fog 10.44 (10.436363636363637), `0.090 (9 of 100 words)`; the coverage passage alone `0.093 (10 of 107 words)`, FRE 57.84; `format!("{:.3}", 1.0/16.0) == "0.062"`.
No criterion is changed by this plan. A technical fact that contradicts the delta halts the task (PROCESS phase 4): audit, question to the coordinator, never a silent adaptation.
Plan review (fresh context, 2026-12-08, verdict REJECT until B1 and B2): repaired in this file before T1. B1 `testing::markdown_document` moves into T1 (P6 needs it); B2 `with_parse_takes_the_parse_metrics` is restated field by field in T5 and its T6/T7 changes are listed there; N1 P19 states the passage's own sentence indices; N2 P20/P22 run over a synthetic `FileSummary` generator, with `EXAMPLE_CONLLU` and `PASSIVE_*` witnesses and two swap plants (39, 40); N3 the `any_file_analysis` knobs are specified; N4 the model test runs at T11 and T12; N5 P22 compares the literal 2; N6 plant runs move the proptest seeds aside; N7 P1 tells the coverage passage apart; N8 c9/c10 run from the manifest directory; N9 P21's cells have no leading or trailing space; a cut point after T9 (D5).

## Motivation

`analyze` reports whole-file values, which average a hard part away. M6 makes each file's metrics show, per passage or sentence metric, the value and position of the file's worst unit — the worst passage of about 100 words for Flesch Reading Ease, Flesch-Kincaid Grade, Gunning Fog and the nominalization ratio, the worst sentence for sentence length and the syntactic metrics — beside the whole-file value, in a four-column table (`metric`, `worst`, `at`, `whole file`) and in JSON `schema_version` 2. Passive voice keeps the file's count and adds `in N of M sentences`. `check`'s text and compact output do not change.

## Approach

- **`src/passage.rs`** (new, pure): `passage_bounds(&[usize]) -> Vec<Range<usize>>` over the sentences' word counts (two pointers, then the coverage passage); `Passage { source_range, counts, nominalizations }` and `passages(&[SentenceAnalysis])`.
- **`src/worst.rs`** (new, pure):
  - the fold: `Harder { Higher, Lower }`, `Worst<T, U> { value, unit }`, `worse` (the monoid over `Option<Worst>`), `worst`;
  - per metric: `MetricWorst<T, L> { Absent(Absence), NoCandidate, Found { value, at: Option<L> } }`;
  - per file: `PassageWorsts<L>` (FRE, FKGL, Fog, nominalization ratio) from `passage_worsts(&FileAnalysis)`, `SentenceWorsts<L>` (sentence length, MDD, tree depth, subordinate clauses, center-embedding) from `sentence_worsts(&FileAnalysis)`, both with `L = Range<usize>`.
- **`src/analysis.rs`**: `Absence` gains `NoSentences` (`no sentences`) and `NoWords` (`no words`), so every `absent (…)` has one typed reason.
- **`src/summary.rs`**:
  - refactor first: `summarize(source, format, &FileAnalysis)` replaces `summarize(source, format)` + `with_parse` (every file metric now needs the sentences);
  - `FileSummary` gains `passive_voice: Option<PassiveVoice>`, `parsed_sentences`, and the worst values located (`L = Span { start, end }`), so `summarize` returns `Result<_, PositionError>`;
  - the table: `rows(&FileSummary)` (cells) and `layout(&[[String; 4]])` (alignment), `render` = M1's line + layout.
- **`src/json.rs`**: `schema_version` 2; `metrics` per *File metrics*: counts as numbers, passage/sentence metrics as objects of three shapes.
- **`src/main.rs`**: `examine` builds the summary from its analysis; `Locate` errors as today. No other shell change; `check`'s text and compact are untouched.
- **Fixtures**: `tests/fixtures/passages.md` (the delta's text), `tests/fixtures/example.md` (the M3a example sentence, one line).

## Decisions made

| Choice | Rationale | Rejected |
| :--- | :--- | :--- |
| `Worst<T, U> { value: T, unit: U }`: the fold carries the unit (a `&Passage`, a `&SentenceAnalysis`, an id in tests), not only its source range | the worst nominalization ratio must show its passage's count (`10 of 107 words`); M7's run fold needs the file beside the unit; the fold's laws are tested on plain ids | `Worst { value, source_range }` as sketched in the delta's Implementation Details — the passage's count would be looked up again by range; `value: f64` for every metric — JSON would print sentence length `30.0` |
| `Harder` + `T: PartialOrd`; a candidate replaces the current worst only when strictly harder | the delta's order (FRE ascending, all others descending, the first on a tie) in one place; values are finite (scores need ≥ 1 word and ≥ 1 sentence, `ratio()` ≥ 1 word) | a comparator closure per call site — the direction would be repeated nine times |
| `passage_bounds` is a pure function of the word counts | criterion 1's property tests draw word counts directly, so sums of exactly 100 and trailing short sentences are reachable (audit 011) | passages from text — generators could not aim at the 100-word boundary |
| Coverage passage appended after the sliding ones; it starts where the last sliding passage starts | *Passage*: "(it starts where the last passage so made starts)"; order by first then last sentence holds by construction | a second search from the end — same start, more code |
| `MetricWorst<T, L>`: `Absent(Absence)`, `NoCandidate` (center-embedding's `none`), `Found { value, at: Option<L> }` (`at` `None` for a worst 0 of clauses or the ratio) | ENGINEERING §7: three outcomes that render differently are three variants; `L` generic, so one type serves the core (`Range<usize>`) and the summary (`Span`) | `Option<Worst>` + `Option<Absence>` — two dependent options |
| `Absence::{NoSentences, NoWords}` | one reason type and one `Display` for every `absent (…)`; today's summary repeats the strings as literals | literals in `summary.rs` and `json.rs` |
| Ratio candidates are `(ratio, passage)` from `filter_map(|p| Some(Worst { value: p.nominalizations.ratio()?, unit: p }))`; its `Found` value is the passage's `NominalizationCount` | total without a fallback value (§7); a passage always has a word, so no passage is dropped in practice | `ratio().unwrap_or(0.0)` — an arbitrary default |
| A sentence's center-embedding value = `max(words_between)` over its embeddings; the sentence is a candidate iff it has ≥ 1 embedding (distance 0 included) | *Unit and candidates* | `filter(value > 0)` — makes a distance-0 embedding read `none` |
| Refactor `summarize(source, format, &FileAnalysis)` before any feature (T5) | `with_parse` overrode four fields of a surface summary; every row now needs the sentences, so one builder from one analysis; behaviour preserved (`file.totals == surface_counts`, `file.nominalizations == file_nominalizations`, `analyze` gives `NoParse` and `passives: None` — existing properties) | keep `summarize(source)` and add `with_worst` — a summary with placeholder worst fields until a second call (§7) |
| `Span { start: Position, end: Position }` and the range → position step live in `summary.rs` | positions need the source; `summary` is where the file metrics are put together; keeps T7 at 5 files | positions in `worst.rs` — a 6th file in T7 |
| `passive_voice: Option<PassiveVoice { passives, sentences_with_passive }>`, `parsed_sentences: usize` | the two counts are absent together (`no parse`), so one `Option`; `parsed_sentences` is never absent (0 without a parse) | `passives` and `sentences_with_passive` as two `Option`s |
| Table = `rows()` (cells, pure) then `layout()` (widths) | cells and alignment are two laws with two tests; M7's run block reuses `layout` (A6 seam) | one `render` doing both — the alignment law would need full summaries |
| JSON: three serde shapes — passage metric `{worst, line, column, end_line, end_column, whole_file}`, sentence metric with a whole-file value `{worst, line, column, whole_file}`, parse-only metric `{worst, line, column}`; every field an `Option` serialized as `null` | key presence follows the metric's kind by type; no `skip_serializing_if`, which would drop a `null` key | one struct with `skip_serializing_if` |
| `passages.md` is created in T3 (unit witness through `include_str!`), its CLI table in T10 | the coverage passage is witnessed where it is computed | creating it only for the CLI test |

## Gate (CONSTITUTION + ENGINEERING)

| Principle | Result |
| :--- | :--- |
| A2 specs are contracts | PASS — no criterion changed; tests that state the superseded M5 criteria 3 and 5 are rewritten in T9 and T11 *as the delta's change* (listed there); T5–T7 change test call shapes only, assertions unchanged (listed), except `summarize_takes_the_parse_metrics`, which gains the new parse-dependent fields in T6 and T7 as the delta's change (listed there) |
| A3 ≤ 5 files per task | PASS — max 5 (T5, T7, T13) |
| A4 properties over constants | PASS — P1–P23; literals only where the literal is the criterion: the c9 and c10 tables, `schema_version` 2, the `0.062` rounding rule, the c11 values, the JSON key names |
| A6 seams | PASS — `Worst<T, U>`'s unit and `layout()` are the seams M7 needs; no M7 code (no p90, no run) |
| B4 hermetic | PASS with friction — no new dependency; `devenv shell` is denied in the agent sandbox, so gates run with the devenv-provided toolchain already on `PATH` (see Commands; HANDOVER known) |
| D9 complexity ≤ 10, no `unsafe` | PASS — `passage_bounds` split into `sliding` + `with_coverage`; one helper per metric kind; `rows` is a straight array of helper calls |
| D10 §5 newtypes / value objects | PASS — `Passage`, `Worst`, `Span`, `PassiveVoice` derive `PartialEq` structurally |
| D10 §6 pure core | PASS — `passage`, `worst`, `summary` pure; positions from the source passed in |
| D10 §7 outcomes | PASS — `MetricWorst` variants; `Absence` reasons; `Result<FileSummary, PositionError>` propagated to `ExamineError::Locate`; exhaustive `match` on `MetricWorst` and `Harder` |
| D10 §8 banned constructs | PASS — no `unwrap`/`expect`/`panic!` outside tests; test helpers that unwrap carry `#[allow(clippy::unwrap_used)]` + `// why:` (audit 003) |
| Engineering §2 new dependency | N/A — none |
| Licenses | N/A — no new data or dependency |
| Phase 2 human gates | VIOLATION — delta 001: review pass 5 FAILED and its repairs are unreviewed; Comprehension is not recorded; Spec-Approval PASSED with three conditions to confirm with the user (passage unit, passive count, p90 position). The user directed implementation ("approve with my answers and implement", 2026-12-08) |

Complexity tracking: the gate VIOLATION is the only one; need: the user's direction to implement; simpler alternative rejected: wait for a sixth review and Comprehension — the user chose to proceed. If the user overrules a condition, it is a later delta.

## Files to read first

`docs/ENGINEERING.md`; audits 003, 005, 010, 011, 013, 015, 018 (`docs/audits/`); the delta (M6, Definitions); `src/analysis.rs` (`Absence`, `SentenceAnalysis`, `FileAnalysis`, `Syntax`), `src/readability.rs`, `src/nominalization.rs` (`NominalizationCount`), `src/syntax.rs` (`SyntacticMetrics`, `CenterEmbedding`), `src/position.rs`, `src/summary.rs`, `src/json.rs`, `src/diagnostic.rs` (`diagnostics`), `src/main.rs` (`examine`, `print_report`), `src/testing.rs`, `tests/cli.rs`, `tests/positions.rs`, `tests/model.rs`, this plan.

## Commands

```sh
export CARGO_HOME=$DEVENV_STATE/cargo        # audit 002
just verify                                  # spec-check, fmt, clippy -D warnings, cargo test
cargo test --lib worst                       # one module while red
VERNIER_TEST_MODEL=$PWD/.sdd/m3b-spike/models/rbeg-onnx cargo test --release --test model   # c11, ORT_DYLIB_PATH is set
```

`devenv shell` (and `devenv shell -- just verify`) is denied in the agent sandbox; the sandbox already runs inside devenv's environment (`DEVENV_STATE`, `ORT_DYLIB_PATH` set; `just` and `cargo` on `PATH` are the pinned nix ones). Use them directly; never a global cargo config (B4). Scratch goes to `.sdd/m6/` (audit 001). Commits: `git -c commit.gpgsign=false commit` (D13); the pre-commit hook runs `just verify`.

## Type checking strategy

`rustc` + `clippy -D warnings` (`just lint`) after every GREEN. Expected rejections:
- a `match` on `MetricWorst` or `Harder` missing a variant;
- reading `FileSummary.passives` after T6 (renamed into `passive_voice`), `with_parse` after T5, `METRICS` with 10 entries after T9;
- a `FileSummary` literal in a test without the new fields — such tests get the fields and nothing else, as stated per task;
- `summarize(..)` used as a `FileSummary` without handling its `Result` after T7.

## Testing strategy

| Layer | Covers | Needs |
| :--- | :--- | :--- |
| Unit `passage` | c1: P1–P6, witnesses W1 | `proptest`; `testing::markdown_document` (P6, created in T1) |
| Unit `worst` (fold) | c3: P7–P9 | `proptest`, values from a small set so ties occur |
| Unit `worst` (file) | c2, c4, c5: P10–P17, passage and sentence witnesses | `testing::markdown_document` (real documents through `analyze`); `testing::any_file_analysis` (synthetic `FileAnalysis` with every parse outcome); `testing::{ProjectedRoots, EveryTooLong, FixtureParser}` |
| Unit `summary` | passive voice P18; c6 P19; cells P20; layout P21; render witnesses | `markdown_document`, `diagnostics`; `testing::any_file_summary` (T8) |
| Unit `json` | c7 P22, witnesses | `serde_json::Value` (`float_roundtrip`, audit 010); `testing::any_file_summary` |
| Integration `tests/cli.rs` | c7 (`schema_version` 2 through the binary, the long.md FKGL object), c8 exit 0 and compact = text, c9, c10 exact tables; rewritten M5 table/JSON tests | fixtures `long.md`, `sample.md`, `plain.txt`, `nominal.md`, new `passages.md` |
| Integration `tests/positions.rs` | unchanged law (M5 c6); call shape only | — |
| Integration `tests/model.rs` | c11 with the real model; the rewritten M3b c3 JSON check | `VERNIER_TEST_MODEL`, `ORT_DYLIB_PATH`; new `example.md` |
| By hand | the table on real prose (`analyze README.md docs/specs/001-vernier/spec.md`); the model run of c11 in the sandbox | the model under `.sdd/m3b-spike/models/rbeg-onnx` |

## Properties

Notation: `w` a list of sentence word counts, `n = |w|`, `Σ w[r]` the sum over a range, `W = Σ w`. `B = passage_bounds(w)`. *Sliding* passages are those of the second sentence of *Passage*; the *coverage* passage the one of its third.
Generators: word counts from `prop_oneof![1..=60, Just(25), Just(50), Just(100)]`, `n ∈ 0..=30` (sums of exactly 100, `W < 100`, and trailing short sentences all occur; check 3/3 under each plant, audit 011). `markdown_document()`: 0..=8 paragraphs (some `- ` list items, some hard-wrapped), 1..=4 sentences of 1..=30 words each, from a word pool with `Café`, `漢字`, `**bold**`, `implementation`, `deliberation`; half the documents draw from a pool without any nominalization. `any_file_analysis()`: 0..=12 sentences with increasing disjoint source ranges, 1..=40 words, nominalizations ≤ words (often 0), and a file-level parse mode ∈ {none, all too long, mixed, all parsed}, with file-level knobs "every clause count 0", "every tree depth 0", "no content dependency anywhere", "no center-embedding anywhere", "every center-embedding of the file has 0 words between" each on in ≥ ¼ of files; a parsed sentence's `passives` are 0..=2 constructions (several in one sentence occur); the file is consistent with its sentences: `totals` is the sum of their counts, `readability` that sum's, `nominalizations` the sum of theirs, `dependency_distance` the sum over parsed sentences (`Some` iff a mode other than none), `passives` the sum of the parsed sentences' constructions (`None` iff no sentence is parsed).
`any_file_summary()` (T8): a `FileSummary` with independent random fields: counts, `readability` `None` or arbitrary finite scores, `nominalizations`, `mean_dependency_distance` `Ok` or each `Absence`, `passive_voice` `None` or two different counts, `parsed_sentences`, and every worst value drawn from all its variants (`Absent` with each reason, `NoCandidate`, `Found` with distinct values per metric and `at` `None` or a `Span` built through `LineIndex` over a generated source), so that swapping two metrics' fields changes the output.

**Passages (c1, T1)**
- **P1 sliding:** W ≥ 100 ⇒ the starts of the sliding passages are exactly `{ i | Σ w[i..n] ≥ 100 }`, each once, and each sliding `r` has `Σ w[r] ≥ 100 ∧ Σ w[r.start..r.end−1] < 100`. The sliding passages are `B` without its coverage passage, which is `B`'s last element exactly when `|B| ≥ 2` and its start equals the previous element's start (sliding starts are distinct).
- **P2 coverage:** W ≥ 100 ∧ no sliding passage ends at `n` ⇔ `B` holds exactly one more passage; it ends at `n`, `Σ w[r] ≥ 100 ∧ Σ w[r.start+1..n] < 100`. Otherwise `B` holds only sliding passages.
- **P3 cover:** ∀ i < n ∃ r ∈ B: i ∈ r.
- **P4 small:** n = 0 ⇒ B = []; n ≥ 1 ∧ W < 100 ⇒ B = [0..n].
- **P5 order:** `B` is strictly increasing in `(start, end)`.
- **P6 counts:** ∀ document d, `file = analyze(d)`: `passages(&file.sentences)` has one `Passage` per range of `passage_bounds(words of file.sentences)`, whose `counts`/`nominalizations` are the sums over its sentences and whose `source_range` runs from its first sentence's start to its last sentence's end.

**Fold (c3, T2)** over lists of `Worst { value, unit: id }`, values from `{0, 1, 2, 3}` (or `{0.0, 0.5, 1.0}`), both `Harder`s:
- **P7 monoid:** `worst(a ++ b) == worse(worst(a), worst(b))`; `worse(x, None) == x == worse(None, x)`; `worse` is associative.
- **P8 worst:** `worst(a) == None ⇔ a = []`; otherwise its value is in `a`, no element of `a` is strictly harder, and its unit is the first element with that value.
- **P9 tie:** `worse(Some(x), Some(y)) == Some(x)` when `x.value == y.value`.

**File worst values (c2, c4, c5, T3–T4)**; "harder" by the metric's `Harder`; `P` = `passages(&file.sentences)`, `C` = the metric's candidates (Definitions):
- **P10 passage metrics (c4):** ∀ d: FRE, FKGL, Fog `Found { v, at: Some(r) }` ⇔ `file` has a sentence; then `r` is the `source_range` of some `p ∈ P`, `v` is `readability(p.counts)`'s score, no passage of `P` has a strictly harder score, and none before `p` an equal one. The ratio likewise with `v = p.nominalizations` compared by `ratio()`.
- **P11 short file (c4):** W < 100 ∧ n ≥ 1 ⇒ FRE, FKGL, Fog values `==` `file.readability`'s (exact), `at == first.start..last.end`; ratio value `== file.nominalizations`.
- **P12 absence (c5):** no sentence ⇒ FRE, FKGL, Fog, sentence length `Absent(NoSentences)`, ratio `Absent(NoWords)`; a sentence ⇒ these five `Found`.
- **P13 no unit for 0 (c2):** ratio and subordinate clauses: `at == None ⇔ value is 0` (ratio: `value.nominalizations == 0`); every other metric's `Found` has `at: Some` (tree depth 0 and center-embedding 0 included).
- **P14 sentence metrics (c2):** ∀ `any_file_analysis`: for sentence length, MDD, tree depth, clauses, center-embedding: `Found` ⇔ `C ≠ ∅`; its value is some `c ∈ C`'s value, no `c ∈ C` is strictly greater, and its `at` (when `Some`) is the range of the first `c` with that value.
- **P15 sentence absences:** sentence length `Absent(NoSentences)` ⇔ no sentence; tree depth, clauses `Absent(NoParse)` ⇔ no parsed sentence; MDD `Absent(NoParse)` ⇔ no parsed sentence, `Absent(NoContentDependency)` ⇔ parsed sentences, none with `mdd()`; center-embedding `Absent(NoParse)` ⇔ no parsed sentence, `NoCandidate` ⇔ parsed sentences, none with an embedding.
- **P16 candidates are parsed sentences:** every syntactic `at` is the range of a sentence whose `syntax` is `Parsed` (never `TooLong`, never `Unparsed`).
- **P17 whole and worst agree on MDD's absence:** `file.mean_dependency_distance() == Err(a)` ⇔ worst MDD is `Absent(a)`.

**Summary (T6, T7)**
- **P18 passive voice:** ∀ `any_file_analysis`: `passive_voice.is_some() ⇔ parsed_sentences > 0`; then `passives == file.passives`, `sentences_with_passive ≤ min(parsed_sentences, passives)`, `sentences_with_passive == 0 ⇔ passives == 0`; `parsed_sentences == #{s | s.syntax is Parsed}`.
- **P19 positions (c6):** ∀ d, `t` with `max_sentence_len = 0` (every sentence flagged, so `D[i]` is sentence i's diagnostic), `D = diagnostics(d, file, t)`, `S = summarize(d, md, &file)?`: sentence length's `at` equals `(D[i].start, D[i].end)` for the index i of the core's worst sentence (`sentence_worsts(&file)`'s range is `file.sentences[i].source_range`); each passage metric's `at`, with `k` the index in `passages(&file.sentences)` of the core's worst passage (`passage_worsts(&file)`'s range) and `r = passage_bounds(words)[k]` its sentence indices, equals `(D[r.start].start, D[r.end−1].end)`; the source character at `at.start` is that first sentence's first character.

**Table (c8, T8–T9)**
- **P20 cells:** ∀ summaries (`any_file_summary()`, and from `markdown_document` through `analyze`): `rows(s)` has 13 rows labelled as *File metrics*, in order; a count row is `[label, "-", "-", n]`; a passage/sentence row's `worst` is the kind's format of the `Found` value (scores and MDD `{:.2}`; length, depth, clauses, center-embedding `{}`; ratio `{:.3} ({n} of {w} words)`, or `0.000` when its `at` is `None`), `none` for `NoCandidate`, `absent ({reason})` for `Absent`; `at` is `L:C` of `at.start` or `-`; `whole file` is the whole-file value in its format (`-` for depth, clauses, center-embedding; passive voice `{p} (in {k} of {m} sentences)`).
- **P21 layout:** ∀ grids of 1..=14 rows × 4 non-empty cells without `"  "` and without a leading or trailing space: every line starts with two spaces and has no trailing space; column k starts at `2 + Σ_{j<k} (width_j + 2)` with `width_j` the widest cell of column j (header included); cutting each line there gives back the cells; the last column is not padded.

**JSON (c7, T11)**
- **P22 document:** ∀ summaries (`any_file_summary()`, and from `markdown_document` through `analyze` with their diagnostics): `schema_version` is the literal `2`; `metrics`' key set is the 18 keys of *File metrics* (`prose_spans`, `words`, `sentences`, `syllables`, `complex_words`, `flesch_reading_ease`, `flesch_kincaid_grade`, `gunning_fog`, `sentence_length`, `mean_dependency_distance`, `tree_depth`, `subordinate_clauses`, `center_embedding`, `nominalization_ratio`, `nominalizations`, `passives`, `sentences_with_passive`, `parsed_sentences`); a passage metric's keys are `{worst, line, column, end_line, end_column, whole_file}`, `sentence_length`'s and `mean_dependency_distance`'s `{worst, line, column, whole_file}`, the other three's `{worst, line, column}`; `worst` is the `Found` value (ratio: `nominalizations / words`), `0` for `NoCandidate`, `null` for `Absent`; `(line, column)` is `at.start` or `null`s; `(end_line, end_column)` is `at.end` or `null`s; `whole_file` is the summary's whole-file value or `null`; counts equal the summary's, `null` exactly when absent. The diagnostics part of the existing property stays as it is.
- **P23 keys never vanish:** for the empty document every key above is present with `null` (or `0` for counts).

## Witnesses

- **W1 bounds:** `passages.md`'s counts `[6,5,9,11,6,8,8,6,9,6,6,6,30,4,7]` → `[0..13, 1..13, 2..13, 3..14, 3..15]`; `[100,1]` → `[0..1, 0..2]`; `[100,100,1]` → `[0..1, 1..2, 1..3]`; `[50,50,1]` → `[0..2, 0..3]`; `[50,50]` → `[0..2]`; `[99]` → `[0..1]`; `[]` → `[]`.
- **W2 passages.md (T3, `include_str!`):** FRE, FKGL, Fog `Found` at the range whose text starts `The dog ran` and ends `Some days are long.`, rendering `56.33`, `7.66`, `10.44`; ratio `Found { 10 of 107, at }` whose text ends `quiet celebration.`; without the coverage passage it would be `9 of 100` (plant 1).
- **W3 long.md (T3):** FRE, FKGL, Fog equal `file.readability` at the whole file's sentence range (3:1 to 5:22); ratio `Found { 0 of 37, at: None }`; sentence length `Found { 30, at }` with `at` the 30-word sentence (3:20).
- **W4 parses (T4):** `ProjectedRoots` on `Go.\n\nStop!\n`: tree depth `Found { 0, Some }`, clauses `Found { 0, None }`, center-embedding `NoCandidate`, MDD `Absent(NoContentDependency)`. `EveryTooLong` on `PASSIVE_TEXT`: all four syntactic `Absent(NoParse)`. `FixtureParser` with `EXAMPLE_CONLLU` on `EXAMPLE_TEXT`: depth 4, clauses 1, center-embedding 8, each at the sentence. A hand-built parse of `X & runs.` (`X` `nsubj`→3, `&` `SYM` `acl`→1, `runs` root, `.` `PUNCT`): center-embedding `Found { 0, Some }`. Two sentences of equal length: sentence length at the first.
- **W5 passive voice (T6):** `PASSIVE_TEXT` parsed from `PASSIVE_CONLLU`: `PassiveVoice { passives: 2, sentences_with_passive: 1 }`, `parsed_sentences 1`; `EveryTooLong`: `None`, 0; no parser: `None`, 0.
- **W6 cells (T8):** whole-file ratio `1 of 16` → `0.062 (1 of 16 words)` (half to even on the exact f64); long.md's rows as in c9; `PASSIVE` whole file `2 (in 1 of 1 sentences)`; W4's `Go.` file: `tree depth | 0 | 1:1 | -`, `subordinate clauses | 0 | - | -`, `center-embedding | none | - | -`, `mean dependency distance | absent (no content dependency) | - | absent (no content dependency)`; `EXAMPLE_TEXT` parsed by `FixtureParser` from `EXAMPLE_CONLLU` (summary and rows): `mean dependency distance | 2.67 | 1:1 | 2.67` (32/12), `tree depth | 4 | 1:1 | -`, `subordinate clauses | 1 | 1:1 | -`, `center-embedding | 8 | 1:1 | -`.
- **W7 JSON (T11):** long.md `"flesch_kincaid_grade": {"worst": 6.122702702702707, "line": 3, "column": 1, "end_line": 5, "end_column": 22, "whole_file": 6.122702702702707}` (the delta's illustration; the test derives the number from `readability` and also checks the literal); passages.md `nominalization_ratio` `{worst: 10/107, line 3, column 82, end_line 11, end_column 59, whole_file: 10/127}` and `flesch_kincaid_grade` `end_line 11, end_column 20`; `Go.` file `center_embedding` `{"worst": 0, "line": null, "column": null}`, `tree_depth` `{"worst": 0, "line": 1, "column": 1}`; `EXAMPLE_TEXT` with `EXAMPLE_CONLLU`: `tree_depth` 4, `subordinate_clauses` 1, `center_embedding` 8, `mean_dependency_distance` `worst` and `whole_file` 32/12, each `line 1, column 1`; `PASSIVE_TEXT` with `PASSIVE_CONLLU`: `passives 2`, `sentences_with_passive 1`, `parsed_sentences 1`.
- **c9, c10:** the delta's two tables, byte for byte, plus M3b criterion 5's notice on stderr (c9).
- **c11:** `example.md` with the model: `tree_depth` 4, `subordinate_clauses` 1, `center_embedding` 8, each `line 1, column 1`; the text table rows `tree depth  4  1:1  -` (cells, not spacing).

## Scenario coverage

| Delta M6 criterion | Check |
| :--- | :--- |
| 1 passages, coverage, every sentence covered, small and empty files | P1–P5, W1 (T1); P6 (T1) |
| 2 worst value and source range per metric; none without a candidate; no range for 0 clauses/ratio | P13–P16, W4 (T4); P10, W3 ratio (T3) |
| 3 worst ≥ every candidate, is one; concatenation law, tie, identity | P7–P9 (T2) |
| 4 passage scores of the worst passage's counts; short file = whole file at the first sentence | P10, P11, W2, W3 (T3) |
| 5 `no sentences` / `no words`; present with a sentence | P12 (T3), P15 sentence length (T4) |
| 6 positions: sentence = its diagnostic's, passage = first sentence's, end past the last | P19, W3 positions (T7); JSON end positions P22, W7 (T11) |
| 7 JSON `schema_version` 2, keys, shapes, center-embedding `worst` 0 with `null` position, diagnostics as before | P22, P23, W7 (T11); `json_is_one_document_for_all_files`, `analyze_json_prints_the_long_fixtures_fkgl_object` (T11); `tests/model.rs` rewritten check (T11) |
| 8 four-column table, alignment, formats, exit 0 | P20, W6 (T8); P21 (T9); rewritten `analyze_prints_*` CLI tests, `analyze_prints_the_table_in_compact_too` (T9) |
| 9 long.md table exactly + notice | `analyze_prints_the_long_fixtures_table_exactly` (T9) |
| 10 passages.md table exactly | `analyze_prints_the_passages_fixtures_table_exactly` (T10) |
| 11 example.md with the model: depth 4, clauses 1, center-embedding 8 at 1:1 | `the_examples_worst_syntax_is_at_its_first_character` in `tests/model.rs` (T12) |
| Impl. details: README `schema_version` 2 and the `analyze` comment | T11, T9 (diff review) |
| Impl. details: superseded M5 c3/c5 tests rewritten as the delta's change | T9, T11 (listed there) |
| `check` text and compact unchanged | existing `check_*` tests in `tests/cli.rs` stay green unchanged (every task) |

## Planted violations (tick when the red was seen)

Each names an input where the mutant differs (audit 005) and must fail in 3 of 3 runs when the check is a property (audit 011); else the named witness is the check.
For a plant run, move `proptest-regressions/` aside first (a failing run writes a seed that the next run replays, so the three runs would not be independent) and restore it before the commit; a seed is committed only when it records a real find, never a plant's.

| # | Task | Plant | Must fail (input) | Seen |
| :--- | :--- | :--- | :--- | :--- |
| 1 | T1 | no coverage passage | P3 on `[100,1]` (sentence 1 in none); W1 passages.md (4 ≠ 5 bounds) | [x] 3/3: P2, P3, W1 |
| 2 | T1 | coverage passage added even when a sliding one ends at `n` | P2, P5 on `[50,50]` (`[0..2, 0..2]`) | [x] 3/3: P2, P5, W1 |
| 3 | T1 | coverage passage starts at 0 | P2 on `[100,100,1]` (`0..3`: 101 words without its first sentence) | [x] 3/3: P1, P5, W1 (P2 not: the mutant's passage is not read as coverage) |
| 4 | T1 | sliding passages need more than 100 (`held <= 100` keeps extending) | P1 on `[50,50,1]` (`0..3` holds 100 without its last); generator's `Just(50)` reaches it | [x] 3/3: P1, W1 |
| 5 | T1 | a file under 100 words gets no passage | P4 on `[99]` | [x] 3/3: P3, P4, W1 |
| 6 | T1 | a start whose suffix holds < 100 still yields `start..n` | P1 on `[100,1]` (extra `1..2` of 1 word) | [x] 3/3: P1, W1 |
| 7 | T1 | `passages` sums `sentences[r.start..r.end−1]` | P6 on any document ≥ 100 words | [x] 3/3: P6 |
| 8 | T2 | `worse` keeps the second on a tie | P8, P9 on `[(1,a),(1,b)]` | [x] 3/3: P8, P9 |
| 9 | T2 | `Harder::Lower` compares as `Higher` | P8 with `Lower` on `[(1.0,a),(0.5,b)]` | [x] 3/3: P8 |
| 10 | T2 | `worse(None, Some(y))` returns `None` | P7 identity | [x] 3/3: P7 (identity on a list's first candidate; on the fold alone it passed), P8 |
| 11 | T3 | FRE uses `Harder::Higher` | P10 on any document with two passages of different FRE; W2 (FRE would be the easiest passage) | [x] 3/3: P10, W2 |
| 12 | T3 | worst FRE/FKGL/Fog from `file.readability` whenever a sentence exists | W2 (FRE 67.01 ≠ 56.33); P10 on documents ≥ 100 words whose whole-file FRE is not the hardest passage's (most of them) | [x] 3/3: P10, W2 |
| 13 | T3 | ratio worst 0 keeps its position | P13 on documents without nominalizations (half the generator's documents); W3 | [x] 3/3: P10/P13, P11, W3 |
| 14 | T3 | ratio absent with `NoSentences` | P12 on the empty document | [x] 3/3: P12 (`a_file_without_sentences_has_absent_passage_worsts`) |
| 15 | T4 | MDD absent always `NoParse` | P15, P17 with "no content dependency anywhere"; W4 `Go.` | [x] 3/3: P15/P17, W4 Go. |
| 16 | T4 | center-embedding candidates need a value > 0 | W4 `X & runs.` (`NoCandidate` ≠ `Found { 0 }`); P14, P15 with the "every center-embedding has 0 words between" knob | [x] 3/3: P14, P15, W4 X & runs. |
| 17 | T4 | `NoCandidate` reported as `Absent(NoParse)` | P15 with "no center-embedding anywhere" and parsed sentences; W4 `Go.` | [x] 3/3: P15, W4 Go. |
| 18 | T4 | every worst 0 names no unit | P13 with the "every tree depth 0" knob; W4 `Go.` tree depth | [x] 3/3: P13/P14, W4 Go., W4 X & runs. |
| 19 | T4 | tree depth over all sentences, unparsed ones counted as 0 | P15/P16 with mode "all too long" (`Found { 0 }` ≠ `Absent(NoParse)`); W4 `EveryTooLong` | [x] 3/3: P14, P15, P16, W4 EveryTooLong |
| 20 | T4 | sentence length keeps the later sentence on a tie | P14 (lengths often tie in `any_file_analysis`); W4 equal-length pair | [x] 3/3: P14, W4 Go./Stop! |
| 21 | T6 | `sentences_with_passive` counts constructions | W5 (2 ≠ 1); P18 `≤ parsed_sentences` on files whose parsed sentences hold 2 constructions each | [x] 3/3: P18, W5 |
| 22 | T6 | `parsed_sentences` counts every sentence | W5 `EveryTooLong` (1 ≠ 0); P18 with mode "all too long" | [x] 3/3: P18, W5 |
| 23 | T7 | a passage's end at its first sentence's end | P19 on any document whose worst passage has ≥ 2 sentences (`D[r.end−1].end ≠ D[r.start].end`); W3 (5:22 ≠ 3:19) | [x] 3/3: P19, W3 (and summarize_takes_the_parse_metrics) |
| 24 | T7 | a sentence metric's `at.start` is the sentence's end | P19 on any document | [x] 3/3: P19, W3 |
| 25 | T8 | ratios rounded half up (`(x·1000).round()/1000`) | W6 `1 of 16` → `0.063` | [x] 3/3: W6 1 of 16 (P20 any_file_summary 2/3: exact .xxx5 ties are rare in random f64s) |
| 26 | T8 | worst ratio 0 printed with its count | P20 on documents without nominalizations; long.md row | [x] 3/3: P20 (both generators), long.md cells |
| 27 | T8 | `NoCandidate` printed as `0` | W6 `Go.` center-embedding; P20 over `any_file_summary` | [x] 3/3: P20, W6 Go. |
| 28 | T8 | passive voice whole file without `(in k of m sentences)` | W6 `PASSIVE`; P20 over `any_file_summary` | [x] 3/3: P20, W6 PASSIVE |
| 29 | T8 | sentence length worst with two decimals | long.md row (`30.00`); P20 on any document | [x] 3/3: P20 (both generators), long.md cells |
| 30 | T9 | the last column padded (trailing spaces) | P21; c9 exact | [x] 3/3: P21, c9 exact, renders_counts_and_scores |
| 31 | T9 | column widths fixed at today's `NAME_WIDTH` style (not from the cells) | P21 on grids with a cell wider than its header; c10 exact (worst column 23 wide, long.md's 17) | [x] 3/3: P21, renders_counts_and_scores; c10 exact 3/3 at T10 (c9 exact passes: long.md's widths are the fixed ones) |
| 39 | T8 | the tree depth row shows the subordinate clauses' worst value (a swap) | P20 over `any_file_summary`; W6 `EXAMPLE` (`1` ≠ `4`) | [x] 3/3: P20, W6 EXAMPLE, W6 Go. |
| 32 | T9 | one space between columns | P21; c9 | [x] 3/3: P21, c9 exact, the rewritten summary row tests |
| 1′ | T10 | plant 1 again | c10 exact (`0.090 (9 of 100 words)`) | [x] 3/3: c10 exact (worst ratio 0.090 (9 of 100 words) in place of 0.093 (10 of 107 words)) |
| 33 | T11 | `skip_serializing_if = "Option::is_none"` on `whole_file` | P23 on the empty document | [x] 3/3: P23 the_empty_files_keys_are_all_there, P22 (both generators) |
| 34 | T11 | `end_line`/`end_column` also on sentence metrics | P22 key sets | [x] 3/3: P22 key sets, P23, W7 EXAMPLE |
| 35 | T11 | `schema_version` stays 1 | P22 (literal 2); `json_is_one_document_for_all_files` (literal 2) | [x] 3/3: P22 (literal 2), documents_the_fixtures, json_is_one_document_for_all_files |
| 36 | T11 | center-embedding `NoCandidate` → `worst: null` | W7 `Go.` file | [x] 3/3: W7 Go. file, P22 over any_file_summary |
| 37 | T11 | `average_sentence_length` kept beside `sentence_length` | P22 key set | [x] 3/3: P22 key set (both generators), P23 |
| 40 | T11 | `sentences_with_passive` written from `passives` (a swap) | P22 over `any_file_summary`; W7 `PASSIVE` (`2` ≠ `1`) | [x] 3/3: P22 over any_file_summary, W7 PASSIVE |
| 38 | T12 | sentence metrics never see a parse (`Absent(NoParse)` always) | c11 with `VERNIER_TEST_MODEL` (`null` ≠ 4) | [x] red 3/3 with VERNIER_TEST_MODEL: tree_depth {worst, line, column} all null ≠ 4 |

## Coverage gap (run by hand)

- c11 needs the real model and ONNX Runtime: skipped in `just verify` without `VERNIER_TEST_MODEL`. Run the `--test model` command above once in the session; record the run in HANDOVER.
- Whether the worst passage points at prose a reader finds hard: by hand, `analyze README.md docs/specs/001-vernier/spec.md` and read the `at` positions (spec.md's worst FKGL should sit at its 142-word sentence, the delta's run-level evidence `spec.md:213:3`, if that line has not moved).
- Rounding of rendered values other than W6/c9/c10: the property compares with Rust's `{:.N}` itself, so it cannot see a wrong rounding rule inside `format!`; the delta's rule *is* `{:.N}`, so that is the criterion, not a gap.
- JSON consumers (editors, CI) are not exercised; only the document's shape is.

## Snippets

```rust
// src/passage.rs
pub const PASSAGE_WORDS: usize = 100;

/// The passages of sentences with these word counts, as ranges of sentence indices, in passage order.
pub fn passage_bounds(words: &[usize]) -> Vec<Range<usize>> {
    let n = words.len();
    if words.iter().sum::<usize>() < PASSAGE_WORDS {
        return if n == 0 { Vec::new() } else { vec![0..n] };
    }
    with_coverage(sliding(words), n)
}
/// From each start whose suffix holds ≥ 100 words, the shortest run holding ≥ 100; the end never moves back.
fn sliding(words: &[usize]) -> Vec<Range<usize>> {
    //   (end, held, found) = (0, 0, []); for start in 0..n {
    //       while held < PASSAGE_WORDS && end < n { held += words[end]; end += 1 }
    //       if held < PASSAGE_WORDS { break }      // no later start reaches 100 either
    //       found.push(start..end); held -= words[start] }
}
/// `found` and, when its last passage stops before the last sentence, the run from that passage's start to the end.
fn with_coverage(found: Vec<Range<usize>>, n: usize) -> Vec<Range<usize>>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passage { pub source_range: Range<usize>, pub counts: SurfaceCounts, pub nominalizations: NominalizationCount }
pub fn passages(sentences: &[SentenceAnalysis]) -> Vec<Passage>;
//   bounds over sentences.map(|s| s.counts.words); each: Σ counts, Σ nominalizations, first.start..last.end

// src/worst.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Harder { Higher, Lower }          // FRE: Lower; every other metric: Higher

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Worst<T, U> { pub value: T, pub unit: U }

/// The worse of two, the first on a tie; `None` is the identity.
pub fn worse<T: PartialOrd, U>(harder: Harder, first: Option<Worst<T, U>>, second: Option<Worst<T, U>>) -> Option<Worst<T, U>>;
//   (Some(a), Some(b)) => if is_strictly_harder(harder, &b.value, &a.value) { Some(b) } else { Some(a) }; (a, None) => a; (None, b) => b
pub fn worst<T: PartialOrd, U>(harder: Harder, candidates: impl IntoIterator<Item = Worst<T, U>>) -> Option<Worst<T, U>>;
//   candidates.into_iter().fold(None, |acc, c| worse(harder, acc, Some(c)))

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MetricWorst<T, L> {
    Absent(Absence),                              // no candidate, with the reason (File metrics table)
    NoCandidate,                                  // center-embedding: parsed sentences, none with one → `none`
    Found { value: T, at: Option<L> },            // at None: a worst 0 of subordinate clauses or the ratio
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PassageWorsts<L> {
    pub flesch_reading_ease: MetricWorst<f64, L>, pub flesch_kincaid_grade: MetricWorst<f64, L>,
    pub gunning_fog: MetricWorst<f64, L>, pub nominalization_ratio: MetricWorst<NominalizationCount, L>,
}
pub fn passage_worsts(file: &FileAnalysis) -> PassageWorsts<Range<usize>>;
//   P = passages(&file.sentences); score(pick, harder) = worst(harder, P.iter().filter_map(|p| Some(Worst { value: pick(&readability(p.counts)?), unit: p })))
//     .map_or(Absent(NoSentences), |w| Found { value: w.value, at: Some(w.unit.source_range.clone()) })
//   ratio: Worst { value: p.nominalizations.ratio()?, unit: p } → Found { value: unit.nominalizations, at: (value.nominalizations > 0).then(range) }, else Absent(NoWords)

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SentenceWorsts<L> {
    pub sentence_length: MetricWorst<usize, L>, pub mean_dependency_distance: MetricWorst<f64, L>,
    pub tree_depth: MetricWorst<usize, L>, pub subordinate_clauses: MetricWorst<usize, L>,
    pub center_embedding: MetricWorst<usize, L>,
}
pub fn sentence_worsts(file: &FileAnalysis) -> SentenceWorsts<Range<usize>>;
//   parsed = file.sentences.filter_map(|s| Some((s, s.syntax.parsed()?)))
//   length: all sentences, counts.words, else Absent(NoSentences)
//   mdd: parsed with metrics.mdd(); none parsed → Absent(NoParse); parsed, none with one → Absent(NoContentDependency)
//   depth: parsed, metrics.depth, else Absent(NoParse)
//   clauses: parsed, metrics.clauses, at None when 0, else Absent(NoParse)
//   center-embedding: parsed with ≥ 1 embedding, max(words_between); none parsed → Absent(NoParse); else NoCandidate

// src/analysis.rs — Absence gains (Display):
//   NoSentences => "no sentences", NoWords => "no words"

// src/summary.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span { pub start: Position, pub end: Position }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassiveVoice { pub passives: usize, pub sentences_with_passive: usize }

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FileSummary {
    pub spans: usize, pub words: usize,                        // M1
    pub counts: SurfaceCounts, pub readability: Option<Readability>,
    pub nominalizations: NominalizationCount,
    pub mean_dependency_distance: Result<f64, Absence>,
    pub passive_voice: Option<PassiveVoice>, pub parsed_sentences: usize,   // T6 (replaces `passives`)
    pub worst_passages: PassageWorsts<Span>, pub worst_sentences: SentenceWorsts<Span>,   // T7
}
/// `file` is the analysis of `source` read as `format` (with or without a parse).
pub fn summarize(source: &str, format: SourceFormat, file: &FileAnalysis) -> Result<FileSummary, PositionError>;   // T5: -> FileSummary
pub fn passive_voice(file: &FileAnalysis) -> (Option<PassiveVoice>, usize);   // T6
fn locate<T>(worst: MetricWorst<T, Range<usize>>, index: &LineIndex<'_>) -> Result<MetricWorst<T, Span>, PositionError>;   // T7

pub const HEADER: [&str; 4] = ["metric", "worst", "at", "whole file"];
pub const METRICS: [&str; 13] = ["sentences", "syllables", "complex words", "Flesch Reading Ease", "Flesch-Kincaid Grade",
    "Gunning Fog", "sentence length", "mean dependency distance", "tree depth", "subordinate clauses",
    "center-embedding", "nominalization ratio", "passive voice"];             // T8 as `LABELS`, renamed in T9
pub fn rows(summary: &FileSummary) -> [[String; 4]; 13];                  // T8
pub fn layout(rows: &[[String; 4]]) -> Vec<String>;                         // T9: widths over all rows given (header first)
pub fn render(path: &Path, summary: &FileSummary) -> String;                // T9: M1 line + layout([HEADER] ++ rows)

// src/json.rs (T11)
pub const SCHEMA_VERSION: u32 = 2;
#[derive(Serialize)] struct PassageMetricJson { worst: Option<f64>, line: Option<usize>, column: Option<usize>, end_line: Option<usize>, end_column: Option<usize>, whole_file: Option<f64> }
#[derive(Serialize)] struct SentenceMetricJson<W> { worst: Option<W>, line: Option<usize>, column: Option<usize>, whole_file: Option<f64> }
#[derive(Serialize)] struct ParseOnlyMetricJson { worst: Option<usize>, line: Option<usize>, column: Option<usize> }
#[derive(Serialize)] struct MetricsJson {
    prose_spans: usize, words: usize, sentences: usize, syllables: usize, complex_words: usize,
    flesch_reading_ease: PassageMetricJson, flesch_kincaid_grade: PassageMetricJson, gunning_fog: PassageMetricJson,
    sentence_length: SentenceMetricJson<usize>, mean_dependency_distance: SentenceMetricJson<f64>,
    tree_depth: ParseOnlyMetricJson, subordinate_clauses: ParseOnlyMetricJson, center_embedding: ParseOnlyMetricJson,
    nominalization_ratio: PassageMetricJson, nominalizations: usize,
    passives: Option<usize>, sentences_with_passive: Option<usize>, parsed_sentences: usize,
}
//   NoCandidate → worst Some(0), positions None; Absent → all None but whole_file

// src/main.rs (T5, T7): examine → let summary = summarize(source, format, &analysis).map_err(ExamineError::Locate)?;
```

## Tasks

One task = one scenario = one commit (`git -c commit.gpgsign=false commit`, D13; the message states the problem and ends `— Delta 001 M6 Tn (spec-delta)`); `just verify` passes at every commit (the pre-commit hook runs it). Plan ticks go in the task's commit when it stays ≤ 5 files, else in T13. Every task starts `todo`.

| ID | Scenario | Files | RED (must fail first) | GREEN | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| T0 | plan | this plan | — (docs) | plan committed alone | done |
| T1 | passages (c1) | `src/passage.rs`, `src/lib.rs`, `src/testing.rs` | P1–P5 and W1 against `passage_bounds → vec![]`; then P6 against `passages → vec![]`; plants 1–7 | `passage_bounds` (`sliding`, `with_coverage`), `Passage`, `passages`; `testing::markdown_document` (B1: P6 needs it) | done |
| T2 | the worst fold (c3) | `src/worst.rs`, `src/lib.rs` | P7–P9 against `worst → None`; plants 8–10 | `Harder`, `Worst`, `worse`, `worst` | done |
| T3 | passage worst values (c4, c5, c2 for the ratio) | `src/worst.rs`, `src/analysis.rs`, `tests/fixtures/passages.md` | P10–P13 (passage half), W2, W3 against `passage_worsts` returning every metric `Absent(NoSentences)`; plants 11–14. `absences_display_their_labels` gains the two new reasons (added assertions only) | `Absence::{NoSentences, NoWords}`, `MetricWorst`, `PassageWorsts`, `passage_worsts`; the fixture, the delta's text byte for byte, each line ending in `\n` | done |
| T4 | sentence worst values (c2, c5) | `src/worst.rs`, `src/testing.rs` | P13 (clauses), P14–P17, W4 against `sentence_worsts` returning every metric `Absent(NoParse)`; plants 15–20 | `SentenceWorsts`, `sentence_worsts`; `testing::{any_file_analysis, FixtureParser}` (`FixtureParser` = a table of `(text, tokens)`, as in analysis's tests) | done |
| T5 | refactor: the summary from the analysis | `src/summary.rs`, `src/main.rs`, `src/json.rs`, `tests/cli.rs`, `tests/positions.rs` | — (refactor). Evidence: the full suite green before and after with assertions unchanged. **Changed tests (call shape only):** every `summarize(src, fmt)` becomes `summarize(src, fmt, &analyze(src, fmt, &THRESHOLDS))` (`tests/cli.rs` `expected_line`, `library_summary`; `tests/positions.rs`; `json.rs` `measured` and `passives_are_null_when_every_sentence_is_too_long`; summary's tests); `with_parse(summarize(s), &file)` becomes `summarize(s, fmt, &file)` in `with_parse_takes_the_parse_metrics` (renamed `summarize_takes_the_parse_metrics`; same equality, restated field by field: `spans`, `words`, `counts`, `readability` equal the unparsed summary's (`summarize(s, fmt, &analyze(s, fmt, &THRESHOLDS))`), and every parse-dependent field comes from `file`: `nominalizations: file.nominalizations`, `mean_dependency_distance: file.mean_dependency_distance()`, `passives: file.passives`), `with_parse_counts_the_parsed_nominalizations`, `passive_voice_is_absent_when_every_sentence_is_too_long`, `a_parsed_file_without_content_dependency_names_that_reason` | `summarize(source, format, &FileAnalysis)` reads totals, readability, nominalizations, MDD and passives from `file`; `with_parse` removed; `examine` calls it once | done |
| T6 | passive voice counts | `src/summary.rs`, `src/json.rs` | P18, W5 against `passive_voice → (None, 0)`; plants 21, 22. **Changed tests (rename only):** `FileSummary` literals and reads of `.passives` become `passive_voice`/`parsed_sentences` (`Some(0)` → `Some(PassiveVoice { passives: 0, sentences_with_passive: 0 })`); `json.rs` maps `passive_voice` to `passives` (output unchanged). **Changed test, the delta's change (B2):** in `summarize_takes_the_parse_metrics` the field `passives: file.passives` becomes `passive_voice` and `parsed_sentences` from `passive_voice(&file)` (passive voice gains the parsed sentences holding one, *File metrics*); the other fields unchanged | `PassiveVoice`, `passive_voice()`, the two fields | done |
| T7 | worst values located (c6) | `src/summary.rs`, `src/main.rs`, `src/json.rs`, `tests/cli.rs`, `tests/positions.rs` | P19 and W3's positions (3:1–5:22, 3:20) against `locate` giving every `Found` `at: None`; plants 23, 24. **Changed tests (call shape only):** `summarize(..)` gains `.unwrap()` in test helpers (with `// why:` allow, audit 003) and `?` in `examine`; `FileSummary` literals gain the two worst fields. **Changed test, the delta's change (B2):** `summarize_takes_the_parse_metrics` gains `worst_passages` and `worst_sentences` from `file` (`passage_worsts(&file)`, `sentence_worsts(&file)` located in the source; the worst values of criteria 2–6); the other fields unchanged | `Span`, `locate`, `worst_passages`/`worst_sentences`; `summarize → Result<_, PositionError>`; render and JSON output unchanged | done |
| T8 | table cells (c8 values) | `src/summary.rs`, `src/testing.rs` | P20, W6 against `rows` returning `"-"` everywhere; plants 25–29, 39 | `LABELS` (13), `rows()`, one cell helper per kind; `render` untouched; `testing::any_file_summary` (N2) | done |
| T9 | four-column table (c8 layout, c9) | `src/summary.rs`, `tests/cli.rs`, `README.md` | P21 against `layout` joining cells with one space; then `analyze_prints_the_long_fixtures_table_exactly` (c9, stdout byte for byte, stderr the notice; run with `current_dir` = `CARGO_MANIFEST_DIR` and the relative path `tests/fixtures/long.md`, the delta's first line, N8) against today's two-column render; plants 30–32. **Changed tests, M5 criterion 5 superseded by M6 criterion 8 (the delta's change, A2):** summary's `renders_counts_and_scores` (exact four-column text; the old values now in `whole file`, `average sentence length` → `sentence length`), `renders_absent_metrics`, `empty_file_has_no_nominalization_ratio`, `renders_the_nominalization_ratio`, `the_table_has_one_row_per_metric`, `passive_voice_is_absent_when_every_sentence_is_too_long`, `a_parsed_file_without_content_dependency_names_that_reason` (their `row()` helper becomes a `cells()` helper splitting at two spaces; values unchanged); `tests/cli.rs` `row()` → `cells()`, `assert_rows_follow_the_library` (reads `whole file`), `analyze_prints_surface_metrics` (`2 + 13` lines per file), `analyze_prints_the_nominalization_ratio` (`(4 of 14 words)` in `worst` and `whole file`), `analyze_prints_a_metrics_table_and_exits_0_on_a_flagged_file` (header cells `metric`, `worst`, `at`, `whole file`) | `layout`, `render` = M1 line + `layout`; `METRICS` = the 13 labels (`LABELS` renamed), `values()`/`NAME_WIDTH` removed; README line 7: `# per file: M1 line + a table (metric, worst, at, whole file); exit 0` | done |
| — | **cut point (D5)** | — | after T9 the tool is runnable with the four-column table and every worst value (JSON still `schema_version` 1 with the old shape); if the session cannot finish T10–T13, it stops here with a handover and the split recorded | — | — |
| T10 | passages witness (c10) | `tests/cli.rs` | `analyze_prints_the_passages_fixtures_table_exactly` (the delta's table byte for byte; `current_dir` = `CARGO_MANIFEST_DIR`, relative path `tests/fixtures/passages.md`, N8). It adds no production code, so its RED is plant 1′ seen red, then reverted | — (witness only) | done |
| T11 | JSON `schema_version` 2 (c7) | `src/json.rs`, `tests/cli.rs`, `tests/model.rs`, `README.md` | P22, P23, W7 against today's `MetricsJson`; then `analyze_json_prints_the_long_fixtures_fkgl_object` (binary, W7 long.md); plants 33–37, 40. The rewritten `tests/model.rs` test is model-gated, so this task also runs `VERNIER_TEST_MODEL=$PWD/.sdd/m3b-spike/models/rbeg-onnx cargo test --release --test model` and records it (N4). **Changed tests, M5 criterion 3 superseded by M6 criterion 7 (the delta's change, A2):** `json.rs` `documents_the_fixtures` (`schema_version` 2; `mean_dependency_distance` `null` → its object with `worst`/`whole_file` `null`), `passives_are_null_when_every_sentence_is_too_long` (+ `sentences_with_passive` `null`, `parsed_sentences` 0), the metrics half of `the_document_carries_the_summaries_and_positions` (now P22; its diagnostics half unchanged); `tests/cli.rs` `json_is_one_document_for_all_files` (`schema_version` 1 → 2); `tests/model.rs` `analyze_json_fills_the_parse_metrics` (M3b criterion 3's check, written in the superseded M5 criterion 3 shape: `mean_dependency_distance` is a number → its `whole_file` and `worst` are numbers; `passives` unchanged) — the delta's Implementation Details do not name this file; the commit message names it | schema 2 output types; `SCHEMA_VERSION = 2`; README line 10: `schema_version 2` | done (model run: `VERNIER_TEST_MODEL=… cargo test --release --test model` 3 passed) |
| T12 | example with the model (c11) | `tests/model.rs`, `tests/fixtures/example.md` | `the_examples_worst_syntax_is_at_its_first_character` with `VERNIER_TEST_MODEL` (JSON `tree_depth`/`subordinate_clauses`/`center_embedding` `worst` 4/1/8 at `line 1, column 1`; the text rows' cells `4 | 1:1`, `1 | 1:1`, `8 | 1:1`); skipped with a printed reason without the model. Its RED is plant 38 seen red with the model, then reverted; the whole `--test model` runs with the model at this task (N4) | `example.md`: `EXAMPLE_TEXT` + `\n` | done — model run `VERNIER_TEST_MODEL=$PWD/.sdd/m3b-spike/models/rbeg-onnx cargo test --release --test model`: 4 passed (RED before example.md: files []) |
| T13 | close-out | the delta (M6 criteria ticked after re-reading each against the code, audit 013; `## M6 — … (Status: IMPLEMENTED)`), `README.md` (status line: M6 implemented), `docs/HANDOVER.md`, `docs/BACKLOG.md` (item 11: M6 implemented, M7 next, fold-back after M7), this plan (plants ticked) | `just verify`; every plant seen red; the model run (T12); the by-hand runs of the coverage gap | — | done — criteria 1–11 re-read against the code and ticked (audit 013); README, HANDOVER, BACKLOG 11 updated; cleanup e40e503 and audits 027 (2637b6c), 028 (cf7444a) from the M6 review |
