# Plan — spec 001 M8 (delta 002): Per-sentence rows

Review findings B1, B2, N1–N7 of the fresh plan review were applied (2026-12-09).

Tier: `spec-delta`. Spec: [history/delta-002-per-sentence-output.md](history/delta-002-per-sentence-output.md), section *M8 — Per-sentence rows* (criteria 1–9), its Definitions *Sentence values*, the Non-Goals it adds and M8's *Implementation Details*. M6 and M7 are implemented ([plan-M6.md](plan-M6.md), [plan-M7.md](plan-M7.md)); M8 reuses `analysis::{SentenceAnalysis, Syntax, SentenceSyntax, Absence, Thresholds}`, `diagnostic::{flag_messages, diagnostics}`, `summary::{Span, LocatedUnits, locate_units, layout, render, line_column, two_decimals, integer, absent, NOTHING}`, `worst::deepest_embedding`, `json` (`schema_version` 2), `testing::{markdown_document, any_file_analysis, source_for, FixtureParser, EXAMPLE_*, PASSIVE_*, ProjectedRoots, EveryTooLong}`.
Gate record: [gates.md](gates.md), *Delta 002 — Review pass 3* (PASSED). Clarification (Q1, Q2), Spec-Approval and Comprehension are **not yet recorded**; T1 starts only after all three are (PROCESS phase 2). This plan assumes the fallbacks: Q1 — a row shows the sentence's own FRE, FKGL and Fog; Q2 — no excerpt. Section *If Q1 = "JSON only"* names what changes otherwise.
Evidence, reproduced on 2026-12-09 with `target/debug/vernier` (sources unchanged since 61504f7; HEAD 2e99ab7 changes docs only):
- `analyze tests/fixtures/sample.md` prints criterion 8's M1 line and file table byte for byte, and the no-model notice on stderr.
- `check --format compact --max-sentence-len 0 sample.md example.md` places the four sentences of `sample.md` at 7:1, 9:3, 10:3, 12:3 with 13, 7, 3, 3 words (criterion 8's rows) and `example.md`'s at 1:1 with 13; with `--max-sentence-len 10` only 7:1 is flagged (criterion 8's `LongSentence` row).
- With the model (`.sdd/m3b-spike/models/rbeg-onnx`), `analyze example.md` reads MDD 2.67, depth 4, clauses 1, center-embedding 8, nominalization ratio 1 of 13 at 1:1, passive voice 0 (criterion 9's values); `check --format compact --max-mdd 2.5 --max-tree-depth 3 --max-clauses 0 example.md` names `HighMdd`, `DeepTree`, `ClauseOverload`, `CenterEmbedding`, in that order (the flags of T7's threshold test).

No criterion is changed by this plan. A technical fact that contradicts the delta halts the task (PROCESS phase 4): audit, question to the coordinator, never a silent adaptation.
Audit rules applied: 005 and 011 (every plant names an input on which the mutant differs and that its check reaches, 3/3 for properties, else a witness), 026 (preconditions in the strategy, not `prop_assume!`), 027 (section *Audit 027 checks*: every helper a task uses exists by that task; the tests each task turns red), 028 (≤ 5 staged files per commit; ticks only in T9), 029 (every format and command a criterion names has a red CLI test; integration tests use only what is visible outside `cfg(test)`; snippets pass clippy and the dead-code check), 030 (each plant is writable against the function's actual signature), 031 (per option `main` passes through, a CLI test with a non-default value on a fixture where default and given print differently, and a plant per call site).

## Motivation

Delta 001 made a file's worst case the main output and kept each sentence's own values as library API. The user chose BACKLOG item 12 next: `vernier analyze --sentences` prints, right after each file's table, a sentence table — a header and one row per sentence in source order with its position, words, FRE, FKGL, Fog, nominalizations, (with `--model-path`) MDD, tree depth, clauses, center-embedding and passives, and its distinct flag names. In JSON every file object gains `sentences`: an array of one object per sentence under `analyze --sentences`, `null` otherwise (and for `check`); `schema_version` stays 2. Without the switch the text and compact output is byte for byte unchanged; `check --sentences` is a usage error.

## Approach

- **`src/summary.rs`**: `layout` generalised from four columns to any number (`R: AsRef<[String]>`), M6/M7 tables unchanged. New `SentenceRow` + `RowSyntax` (a sentence's own values, Definitions *Sentence values*), `sentence_rows(file, located, thresholds)` (flags from `diagnostic::flag_messages`, distinct names), `SentenceColumns { Surface, WithSyntax }`, `sentence_headers`, `render_sentences(rows, columns)`.
- **`src/worst.rs`**: `deepest_embedding` becomes `pub(crate)`, so a row's center-embedding and the file's worst are one function.
- **`src/testing.rs`** ← `src/verdict.rs` tests: `any_thresholds`, `with_flags` move to the shared test support (rows and JSON laws need them).
- **`src/json.rs`**: `FileReport.sentences: Option<&[SentenceRow]>`; `FileJson.sentences: Option<Vec<SentenceJson>>`, serialised `null` when `None`; `SentenceJson` with the 18 keys of *Sentence values*.
- **`src/cli.rs`**: `AnalyzeArgs` gains `#[arg(long = "sentences")] shows_sentences: bool`; `check` keeps `Args`, so clap refuses it.
- **`src/main.rs`**: `args_and_mode(Command) -> (Args, Mode)` (shared by `main` and the bin tests); `Mode::Analyze(Aggregate, SentenceRows)`, `SentenceRows { Hidden, Shown }`; `Report.rows` built in `examine`; the columns decided once in `write_all` from whether a parser is loaded; `print_report` writes `render_sentences` after `render`; `print_document` passes the rows under `analyze --sentences`.
- **Tests**: `tests/cli.rs` (criteria 1, 2, 4, 7, 8), `tests/model.rs` (criterion 9, thresholds through, JSON parse values), `tests/positions.rs` (one `FileReport` literal).
- **`README.md`** (T9): the `analyze` lines name `--sentences` and the `sentences` key.

## Decisions made

| Choice | Rationale | Rejected |
| :--- | :--- | :--- |
| `SentenceRow` and `render_sentences` live in `summary.rs`, beside `LocatedUnits`, `layout` and `render` | the delta's Implementation Details; the row reuses the cell helpers (`line_column`, `two_decimals`, `integer`, `absent`, `NOTHING`) | a new module `sentences.rs` — one more file (`lib.rs`) in T3 and a second home for cell formats |
| A row holds values (`Span`, `SurfaceCounts`, `Result<Readability, Absence>`, `NominalizationCount`, `Result<RowSyntax, Absence>`, `Vec<&'static str>`), built once in `examine` | text and JSON read one value; laws compare rows with summaries and diagnostics without re-deriving | a row borrowing `&SentenceAnalysis` — both renderers would re-derive center-embedding and flags |
| `readability: Result<Readability, Absence>` with `Absence::NoWords` for `None` | §7 typed outcome; the splitter's guarantee (≥ 1 word per sentence) is a law (P2), not an `expect` | `expect` (D10); `Option` (the table needs a reason) |
| `RowSyntax.center_embedding: Option<usize>` = `worst::deepest_embedding` (now `pub(crate)`) | criterion 6's equality holds by construction; `None` renders `none`, JSON `0` (Definitions) | a copy in `summary.rs` — two functions that can drift |
| Flag names from `flag_messages(sentence, thresholds)`, distinct, first-occurrence order | the delta: the flags cell and the diagnostic cannot drift apart (Decision 7) | reading `Flag`/`SyntacticFlag` directly — a second naming table |
| Columns decided once per run in `write_all` from `parser.is_some()` | criterion 2: "for every file of the run, whatever its sentences"; a model that fails to load exits 2 before any file, so "parser loaded" ⇔ `--model-path` given | per file from `parsed_sentences` (a file of too-long sentences would drop the columns) |
| CLI field `shows_sentences: bool` with `#[arg(long = "sentences")]`; `main` maps it to `SentenceRows { Hidden, Shown }` | ENGINEERING §1: booleans read as questions; the flag name is the criterion's; past the CLI boundary an enum (§7) | the delta's literal `sentences: bool` (reads as a collection, not a question) — reported to the coordinator, see *Open questions* |
| `Report.rows: Vec<SentenceRow>` always built; the mode decides display | rows are cheap (one `flag_messages` per sentence, already run by `diagnostics`); no `Option` depending on a flag (§7) | `Option<Vec<SentenceRow>>` in `Report` |
| `FileReport.sentences: Option<&'a [SentenceRow]>` | the delta; absence is normal ("not asked for", §7 step 2) and there is no paired flag; serde writes `null` | an enum with a custom `Serialize` — same JSON, more code |
| `layout<R: AsRef<[String]>>(rows: &[R])` | `[String; 4]` callers compile unchanged; the sentence table has 7 or 12 columns in one type (`Vec<String>`) | `const N` generic (two table types for one renderer); a second layout function (two layout rules) |
| `args_and_mode` extracted from `main` and used by the bin tests' `command_line` | audit 031: a test then pins what `main` passes through, not a copy of its match | the copy at `main.rs:552` |
| Criterion 4 tested twice: a bin property over generated documents (`examine` + `print_report` + `print_run` in memory, P9) and a CLI loop over fixture lists (the binary's `write_all`) | the property needs generated text, which a bin test can only hold in memory; the order of tables across files is `write_all`'s and only the binary shows it | only one of the two |
| `any_thresholds` and `with_flags` move from `verdict.rs`'s tests to `testing.rs` | P3, P7 need them; a third copy would drift | copies in `summary.rs` and `json.rs` tests |
| Criterion 8's 20 lines are pasted as the test's literal | the literal is the criterion; no existing test pins `sample.md`'s table byte for byte | composing it from the binary's output without `--sentences` (would not pin the file table criterion 8 restates) |

## Gate (CONSTITUTION + ENGINEERING)

| Principle | Result |
| :--- | :--- |
| A2 specs are contracts | PASS — no criterion changed; no assertion changed. Construction changes only: T5 the 9 test `FileReport` literals gain `sentences: None` (named by the delta); T1 the layout test helpers take any column count (assertions unchanged); T7 the bin helper `command_line` calls `args_and_mode` |
| A3 ≤ 5 files per task | PASS — max 4 (T2: 2, T5: 3, T7: 3, T8: 3, T9: 4); plan ticks only in T9 (audit 028) |
| A4 properties over constants | PASS — P1–P9; literals only where the literal is the criterion: headers, key names, criterion 8 and 9 outputs, the delta's JSON illustration |
| A6 seams | PASS — `SentenceRow` is the one seam of text and JSON; no excerpt (Q2), no per-passage rows (Non-Goals) |
| B4 hermetic | PASS with friction — no new dependency; `devenv shell` is denied in the agent sandbox, gates run with the pinned toolchain on `PATH` (Commands) |
| D5 one session | RISK — 9 tasks; cut point after T5 (library complete; text and compact unchanged; JSON gains `sentences: null` per file; `--sentences` not yet accepted) |
| D9 complexity ≤ 10, no `unsafe` | PASS — cells split into `surface_cells`, `syntax_cells`, `flags_cell`; `print_report`'s new branch goes into `print_sentences` |
| D10 §5 value objects | PASS — `SentenceRow`, `RowSyntax`, `SentenceColumns`, `SentenceRows` derive structural equality |
| D10 §6 pure core | PASS — rows, render and JSON pure; `main` decides columns and display |
| D10 §7 outcomes | PASS — `Result<_, Absence>` per absent value; `Option<usize>` center-embedding (`none` is a value of the Definitions); enums for columns and display; exhaustive matches, no `_` arm |
| D10 §8 banned constructs | PASS — no `unwrap`/`expect`/`panic!` outside tests; test helpers that unwrap carry `#[allow(clippy::unwrap_used)]` + `// why:` (audit 003) |
| Engineering §1 names | PASS with a deviation from the delta's snippet: `shows_sentences` (see Decisions) |
| Engineering §2 new dependency | N/A — none |
| Licenses | N/A — no new data or dependency |
| Phase 2 human gates | BLOCKING for T1 — Clarification (Q1, Q2), Spec-Approval and Comprehension of delta 002 are not recorded in `gates.md` |

Complexity tracking: none; the human gates are a precondition, not a violation to carry.

## Files to read first

`docs/ENGINEERING.md`; audits 003, 005, 011, 026, 027, 028, 029, 030, 031; the delta (M8, Definitions *Sentence values*, Non-Goals added, Implementation Details); this plan; [plan-M7.md](plan-M7.md) (P/W conventions, `layout` and JSON laws). Code: `src/summary.rs` (`layout`, `render`, `LocatedUnits`, `locate_units`, cell helpers, the `table_layout` test module), `src/diagnostic.rs` (`flag_messages`, `diagnostics`, `distinct_advice`), `src/analysis.rs` (`SentenceAnalysis`, `Syntax::parsed_or_absence`, `SentenceSyntax`, `syntactic_flags`), `src/worst.rs` (`deepest_embedding`, `sentence_aggregates`), `src/json.rs` (`FileReport`, `FileJson`, tests' `parsed`, `sorted_keys`), `src/main.rs` (`Mode`, `examine`, `write_all`, `print_report`, `print_document`; tests' `command_line`, `CountingParser`, `fixture`), `src/cli.rs`, `src/testing.rs`, `src/verdict.rs` tests (`any_thresholds`, `with_flags`), `tests/cli.rs` (`vernier_in_the_crate`, `json`, `NO_MODEL`, `missing`, `check_refuses_the_aggregate_option`), `tests/model.rs`, `tests/positions.rs:108`, `README.md` lines 7–13.

## Commands

```sh
export CARGO_HOME=$DEVENV_STATE/cargo CARGO_TARGET_DIR=$PWD/target
just verify                                   # spec-check, fmt, clippy -D warnings, cargo test
cargo test --lib summary::                    # T1, T3, T4
cargo test --lib json::                       # T5
cargo test --bin vernier                      # T7, T8
cargo test --test cli                         # T6–T8
VERNIER_TEST_MODEL=$PWD/.sdd/m3b-spike/models/rbeg-onnx cargo test --release --test model   # T7, T8, T9
# plant runs: move proptest-regressions/ aside first, restore after; run a property plant 3 times
```

## Type checking strategy

rustc and clippy (`-D warnings`, cognitive complexity 10, `unwrap_used`, `print_stdout`) via `just verify` after every GREEN and CLEAN. Expected rejections that are the RED of a task: T1 `layout(&Vec<Vec<String>>)` (E0308, expected `[String; 4]`); T3 no `sentence_rows` (E0425); T4 no `render_sentences`/`SentenceColumns`; T5 the 10 `FileReport` literals without `sentences` (E0063) — the construction change; T6 no field `shows_sentences`; T7 `Mode::Analyze` with one field (E0023 at `main.rs` 47, ~108 (`Mode::aggregate`, `Self::Analyze(aggregate)`), 283, 402, 430, 552), non-exhaustive matches on `SentenceRows`/`SentenceColumns` if an arm is missing; T8 `print_document` arity. `dead_code` rejects a `SentenceColumns` variant or a `SentenceRows` variant nothing constructs — so each lands with its first user.

## Testing strategy

| Layer | Covers | Needs |
| :--- | :--- | :--- |
| Lib unit + property, `summary.rs` | layout for any column count (P1); rows (P2–P5, W1–W4); cells and rendering (P6, W5, W6) | `testing` generators, test parsers, `any_thresholds`/`with_flags` (T2) |
| Lib unit + property, `json.rs` | `sentences` arrays and `null` (P7, P8, W7, W8) | as above, `readability::readability`, `include_str!("../tests/fixtures/sample.md")` |
| Bin unit + property, `main.rs` | the switch reaching the mode; columns from the parser; tables added and nothing else (P9) | `examine`, `print_report`, `print_run` in memory; a local document strategy (the library's `testing` is `cfg(test)` and invisible here, audit 029) |
| Integration, `tests/cli.rs` | criteria 1, 2 (text, compact, file lists, empty file), 4 (fixture lists), 7 (CLI), 8 | the binary; library `analyze`, `locate_units`, `sentence_rows`, `render_sentences` for expected tables |
| Model-gated, `tests/model.rs` | criterion 9; `--max-mdd`, `--max-tree-depth`, `--max-clauses` reaching the flags cell; JSON parse values | `VERNIER_TEST_MODEL`, ORT; not run by `just verify` unless set — run by hand in T7, T8, T9 |
| spec-check | unchanged spec files; T9's ticks | `just verify` |

## Properties

Notation: `R = sentence_rows(f, U.sentences, t)` with `U = locate_units(src, f)`; `S = summarize(src, fmt, f, Worst)`; `D = diagnostics(src, f, t)`; `distinct(xs)` = `xs` without repeats, first occurrence kept.

- **P1 (T1, layout)**: ∀ grid of `n ∈ 1..=12` columns, 1..=14 rows of non-empty cells without two spaces in a row and without a leading or trailing space (the existing `cell()` rule): `|layout(g)| = |g|`; every line starts with two spaces and ends without one; column `k` starts at `2 + Σ_{j<k}(w_j + 2)`, `w_j` = widest cell of column `j` in chars; cutting there gives back the cells; the last column is unpadded. Generator `any_grid()`: `n` drawn first, then rows of exactly `n` cells (in the strategy, audit 026).
- **P2 (T3, c5 + Definitions, real documents)**: ∀ `d ∈ markdown_document()`, `t ∈ any_thresholds()`, `f = analyze(d, Markdown, t)`: `|R| = S.counts.sentences`; `R[i].span = U.sentences[i]`; `R[i].span.start` is where `f.sentences[i].source_range.start` lies; `|R| > 0 ⇒ Σ R.words / |R| = S.readability.average_sentence_length` (|Δ| ≤ 1e-12) and `|R| = 0 ⇒ S.readability = None` (`absent (no sentences)`); `Σ R.counts = S.counts` for words, syllables, complex words; `Σ R.nominalizations = S.nominalizations` (both fields); `R[i].counts.sentences = 1` and `R[i].readability.ok() = readability(&R[i].counts)`, which is `Some` (M2 over the sentence's own counts, never absent); `R[i].syntax = Err(NoParse)`; `[r.span.start | r ∈ R, r.flags ≠ []] = [d.start | d ∈ D]` and `r.flags = distinct(d.flags.name)` pairwise.
- **P3 (T3, c5, test parser)**: ∀ `f₀ ∈ any_file_analysis()`, `t ∈ any_thresholds()`, `f = with_flags(f₀, t)`, `src = source_for(f)`: `|R| = |f.sentences|`; the flags law of P2 against `D`; `R[i].syntax` is `Err(f.sentences[i].syntax.parsed_or_absence() error)` when unparsed, else `Ok` with `tree_depth = metrics.depth`, `subordinate_clauses = metrics.clauses`, `passives = |passives|`.
- **P4 (T3, c6)**: ∀ `f ∈ any_file_analysis()`, default thresholds, `f = with_flags(f₀, defaults)`, `src = source_for(f)`; the distance-0 clause is asserted through `flags`: a row whose `center_embedding` is `Some(0)` has `CenterEmbedding` in `flags` exactly when the file's diagnostics hold it; for `m ∈ {length, MDD, depth, clauses, center-embedding}` with row value `v_m(r)` (`Some(words)`; `syntax.ok()?.mean_dependency_distance.ok()`; `syntax.ok().map(depth)`; `…clauses`; `syntax.ok()?.center_embedding`), `V = [(i, v) | v_m(R[i]) = Some(v)]`:
  `V ≠ ∅ ⇒ S.worst_sentences.m = Found { value: max V, at }` and `at = Some(p) ⇒ p = R[min{i | v_i = max V}].span`;
  `V = ∅ ⇒` length: `Absent(NoSentences)`; MDD: `Absent(NoContentDependency)` if some sentence is parsed else `Absent(NoParse)`; depth, clauses: `Absent(NoParse)`; center-embedding: `NoCandidate` (`none`) if some sentence is parsed else `Absent(NoParse)`.
- **P5 (T3, c6 single sentence)**: ∀ `d ∈ one_sentence()` (new, local: an opener from `The|We|Café|A` and 0..=29 words from `the|cat|implementation|deliberation|quickly|x2`, then `.`), `f = analyze(d, Markdown, defaults)`: `|R| = 1` (asserted, not assumed); `R[0].readability = Ok(S.readability)`; FRE, FKGL, Fog of `R[0]` = the worst passage's values; `R[0].nominalizations.ratio() = S.nominalizations.ratio()` = the worst passage ratio.
- **P6 (T4, c2, c3)**: ∀ `f`, `t` as P3, `c ∈ {Surface, WithSyntax}`: `|sentence_cells(r, c)| = |sentence_headers(c)|`; cell 0 = `line_column(r.span)`; words, nominalizations, depth, clauses, passives = `integer`; FRE, FKGL, Fog, MDD = `two_decimals` or `absent(a)`; an `Err(a)` syntax gives `absent(a)` in all five syntax cells; center-embedding `none` for `Ok` with `None`; flags `-` or the names joined with `, `; `render_sentences(R, c) = layout([headers(c)] ++ R.map(cells)).join("\n")`; `render_sentences([], c)` is the header line alone.
- **P7 (T5, c7)**: ∀ `f`, `t` as P3, document of `FileReport { sentences: Some(&R), .. }` read back: `|files[0].sentences| = |R|`, in order; every object's sorted keys = `SENTENCE_KEYS` (the 18 keys of *Sentence values*, the literal is the criterion); every value = `expected(R[i])` (oracle from the Definitions table: `Ok` → number, `Err` → `null`, center `None` → `0`, flags → array of names); `|R| > 0 ⇒` `readability(SurfaceCounts { words: Σ, sentences: |R|, syllables: Σ, complex_words: Σ })` equals `S.readability` within 1e-9 per score, and `Σ nominalizations = S.nominalizations.nominalizations`.
- **P8 (T5, c7 null)**: ∀ `s ∈ any_file_summary()`, `FileReport { sentences: None, .. }`: `files[0]` has the key `sentences` and it is `null`; `schema_version = 2`.
- **P9 (T7, c4)**: ∀ list of 0..=3 documents from a local `document()` strategy (1..=3 paragraphs of 1..=3 sentences of 1..=12 words from `the|cat|implementation|x2|Café`), `a ∈ {Worst, P90}`, `format ∈ {text, compact}`; `report_k = examine(args, a, "d{k}.md", doc_k, None)`: `print_report(Analyze(a, Shown), Surface, report_k) = print_report(Analyze(a, Hidden), Surface, report_k) ++ render_sentences(report_k.rows, Surface) ++ "\n"`; `print_run` writes the same under `Shown` and `Hidden`; `examine(.., Worst, ..).rows = examine(.., P90, ..).rows`.

## Witnesses

- **W1 (T3)**: `EXAMPLE_TEXT` with `FixtureParser(EXAMPLE_CONLLU)`, defaults: one row, words 13, `syntax = Ok { mean_dependency_distance: Ok(x) }` with `x` = the analysis's `mean_dependency_distance()` and `format!("{x:.2}") = "2.67"`, depth 4, clauses 1, center `Some(8)`, passives 0, flags `["CenterEmbedding"]`.
- **W2 (T3)**: W1's analysis with a second `CenterEmbedding { words_between: 9, .. }` pushed into its metrics and its flags recomputed by `syntactic_flags`: center `Some(9)`, flags `["CenterEmbedding"]` (once).
- **W3 (T3)**: `"The cat. A dog ran."`: without a parser every row's syntax `Err(NoParse)`; with `EveryTooLong` `Err(TooLongForTheModel)`; with `ProjectedRoots` `Ok` with MDD `Err(NoContentDependency)` and center `None`.
- **W4 (T3)**: `PASSIVE_TEXT` with `FixtureParser(PASSIVE_CONLLU)`: the row's `passives` = the sentence's `syntax.passives.len()` and > 0.
- **W5 (T4)**: W1's row rendered `WithSyntax` = criterion 9's two lines exactly. (If it differs, the fixture parse and the model disagree: halt and report.)
- **W6 (T4)**: W1 under `max_tree_depth: 3` (flags via `analyze_parsed`): flags cell `DeepTree, CenterEmbedding`.
- **W7 (T5)**: `tests/fixtures/sample.md` (`include_str!`), no parser, `sentences: Some(rows)`: `files[0].sentences[0]` equals the delta's illustration object exactly (`float_roundtrip`).
- **W8 (T5)**: `"The cat."` with `ProjectedRoots`: `center_embedding: 0`, `mean_dependency_distance: null`, `tree_depth`, `subordinate_clauses`, `passives` numbers.

## Scenario coverage

| Criterion | Check |
| :--- | :--- |
| c1 switch on `analyze`, listed in `--help` | cli unit `analyze_takes_the_sentences_switch`, `analyze_help_lists_the_sentences_switch`; CLI `analyze_help_lists_the_sentences_switch` (T6) |
| c1 `check --sentences` usage error | cli unit `check_refuses_sentences` (`ErrorKind::UnknownArgument`); CLI `check_refuses_the_sentences_switch` (stderr = clap's rendering, contains `'--sentences'`, stdout empty, exit 2) (T6) |
| c2 table after each file's, before the next M1 line or run block | P9 (bin); CLI `sentence_tables_sit_under_their_files_and_change_nothing_else` (T7) |
| c2 headers, syntax columns exactly with a model | header law `the_sentence_headers_are_the_criterions` (T4); bin `a_loaded_parser_adds_the_syntactic_columns` (T7); model c9 |
| c2 `compact` | CLI `analyze_prints_the_sentence_table_in_compact_too` (T7) |
| c2 a file without a sentence: header alone | P6 (`render_sentences([], c)`); CLI `a_file_without_a_sentence_gets_the_header_alone` (T7) |
| c3 cell formats | P6, W5, W6 (T4); c8 exact |
| c4 byte-identical less the tables; rows equal under worst/p90 | P9 (T7); CLI `sentence_tables_sit_under_their_files_and_change_nothing_else` over lists × {text, compact} × {worst, p90} (T7) |
| c5 count, positions, mean words, absent `no sentences` | P2 (T3) |
| c5 flags ⇔ diagnostics, distinct names in order | P2, P3, W2 (T3) |
| c6 hardest row = file's worst, first row at its position, absences | P4 (T3) |
| c6 one sentence: FRE, FKGL, Fog, ratio = whole and worst | P5 (T3) |
| c7 `sentences` arrays, keys, values, sums | P7, W7, W8 (T5); CLI `json_sentences_are_null_unless_asked`, `analyze_json_holds_the_samples_first_sentence` (T8); model `analyze_json_sentences_hold_the_parse_values` (T8) |
| c7 `null` otherwise and for `check`; `schema_version` 2 | P8 (T5); CLI `json_sentences_are_null_unless_asked` (T8) |
| c8 exact output + notice | CLI `analyze_prints_the_samples_sentence_table_exactly` (T7) |
| c8 `--max-sentence-len 10` | CLI `a_long_sentence_limit_flags_its_row` (T7) |
| c9 exact table with the model | model `the_examples_sentence_table_is_the_criterions` (T7); W5 without the model |
| Impl. details: 9 test `FileReport` literals | T5 (construction change) |
| Impl. details: README | T9 |
| Audit 031: thresholds reach the rows | CLI `a_long_sentence_limit_flags_its_row`; model `thresholds_reach_the_rows_flags` (T7) |

## Planted violations

Each names an input where the mutant differs (audit 005) and must fail 3 of 3 runs when its check is a property (audit 011); otherwise the named witness is the check. Ticks go into this table in T9 (audit 028).

| # | Task | Plant | Must fail (input) | Seen |
| :--- | :--- | :--- | :--- | :--- |
| 1 | T1 | `layout`'s widths from `rows[0]` only | P1 on `[["a","x"],["abc","y"]]` (column 2 at 5, not 7); M6's `columns_start_past_the_widest_cell_before_them` | [x] |
| 2 | T1 | last column padded too | P1 on `[["a","x"],["b","yy"]]` (line 1 ends `x `); `analyze_prints_the_long_fixtures_table_exactly` | [x] |
| 3 | T3 | `sentence_rows` zips `located.iter().skip(1)` | P2 on `"The cat."` (0 rows ≠ 1) | [x] |
| 4 | T3 | flag names not deduplicated | W2 (`["CenterEmbedding", "CenterEmbedding"]`) | [x] |
| 5 | T3 | flag names from `sentence.flags` only (surface) | W1 (`[]` ≠ `["CenterEmbedding"]`); P3 (`max_tree_depth` 0, a parsed sentence of depth ≥ 1) | [x] |
| 6 | T3 | center-embedding `Some(deepest.unwrap_or(0))` | W3 `ProjectedRoots` (`Some(0)` ≠ `None`); P4 (parsed file without embedding: rows 0, worst `NoCandidate`) | [x] |
| 7 | T3 | center-embedding from the first embedding | W2 (`Some(8)` ≠ `Some(9)`) | [x] |
| 8 | T3 | syntax `parsed().ok_or(Absence::NoParse)` (too long read as no parse) | W3 `EveryTooLong` | [x] |
| 9 | T3 | `passives: 0` | W4 | [x] |
| 10 | T3 | row readability = the file's readability | P2 on `"The cat. We ran quickly implementation deliberation."` (rows differ from their own counts' scores) | [x] |
| 11 | T3 | row nominalizations `{ nominalizations: 0, ..}` | P2 Σ law on `"The implementation."` | [x] |
| 12 | T3 | row MDD = `depth as f64` | P4 MDD on any parsed sentence with content dependencies; W1 | [x] |
| 13 | T4 | scores written `{:.1}` | W5 (`-21.1` ≠ `-21.11`); P6 | [x] |
| 14 | T4 | center `None` written `0` | P6 (`WithSyntax`, parsed without embedding); W3's rows rendered | [x] |
| 15 | T4 | `columns` ignored (always `WithSyntax`) | header law; P6 cell count for `Surface` | [x] |
| 16 | T4 | flags joined with `,` | W6 (`DeepTree,CenterEmbedding`) | [x] |
| 17 | T4 | no flags written as the empty string | P6 (any row without flags) | [x] |
| 18 | T4 | absent syntax cells written `-` | P6 (`EveryTooLong`-like rows, `WithSyntax`); W3 rendered | [x] |
| 19 | T4 | cells joined by one space, `layout` bypassed | P6 composition law; W5 | [x] |
| 20 | T5 | `#[serde(skip_serializing_if = "Option::is_none")]` on `FileJson.sentences` | P8 (any summary) | [x] |
| 21 | T5 | `center_embedding: null` when parsed without one | W8 (`null` ≠ `0`); P7 | [x] |
| 22 | T5 | `nominalization_ratio` over syllables | W7 (1/33 ≠ 1/13); P7 | [x] |
| 23 | T5 | `end_line`/`end_column` = the start | W7 (`end_column` 1 ≠ 110) | [x] |
| 24 | T5 | `flags` = the messages, not the names | P7 with flagged rows (`max_sentence_len` 0) | [x] |
| 25 | T5 | objects in reverse order | W7 (first object at 7:1); P7 on ≥ 2 sentences | [x] |
| 26 | T6 | the switch on the shared `Args` (so `check` takes it) | `check_refuses_sentences`; CLI `check_refuses_the_sentences_switch` | [x] |
| 27 | T6 | `#[arg(long = "sentences", hide = true)]` | `analyze_help_lists_the_sentences_switch` (unit and CLI) | [x] |
| 28 | T7 | `args_and_mode` maps every analyze to `Hidden` | `the_command_line_reaches_the_mode`; c8 exact | [x] |
| 29 | T7 | columns always `Surface` | `a_loaded_parser_adds_the_syntactic_columns` (`CountingParser`, sample.md and an empty file); model c9 | [x] |
| 30 | T7 | columns always `WithSyntax` | c8 exact (12 headers ≠ 7) | [x] |
| 31 | T7 | sentence table written before `render` | P9 (any document); c8 exact | [x] |
| 32 | T7 | table only in `text` (`(Mode::Analyze(_, rows), OutputFormat::Text)`) | `analyze_prints_the_sentence_table_in_compact_too` | [x] |
| 33 | T7 | all tables written after the loop in `write_all` | CLI list test on `[sample.md, long.md]` (sample's table after long's) | [x] |
| 34 | T7 | `examine` analyzes with the default thresholds literal | `a_long_sentence_limit_flags_its_row` (7:1 reads `-`); model `thresholds_reach_the_rows_flags` | [x] |
| 35 | T8 | `print_document` passes the rows for `check` too | `json_sentences_are_null_unless_asked` (`check`: array ≠ `null`) | [x] |
| 36 | T8 | `print_document` always passes `None` | `json_sentences_are_null_unless_asked` (`analyze --sentences`: `null` ≠ array) | [x] |
| 37 | T7 | `args_and_mode` passes `Aggregate::Worst` under `--sentences` | `the_command_line_reaches_the_mode` (P90, Shown); P90 CLI header; the bin (P90, Shown) case | [x] |

Not planted (equivalent mutant): the `thresholds` argument of `sentence_rows`. `flag_messages` takes names from the flags the analysis already holds; thresholds shape only the messages, which a row drops. Plant 34 covers the call site where thresholds decide the flags.

## Coverage gap

- The model-gated tests (criterion 9, plant 29's second check, plant 34's model check, T8's JSON parse values) run only with `VERNIER_TEST_MODEL`; `just verify` skips them with a printed reason. T7, T8 and T9 run them by hand (Commands).
- Terminal width and wrapping: Non-Goal; nobody checks how a 145-column table looks. The reviewer reads criterion 8's output in a terminal once (T9).
- Speed on large files: rows add one `flag_messages` per sentence; not measured (no criterion).
- P9 runs `examine` on generated documents in memory; `write_all`'s file loop is covered only by the fixture lists of the CLI test.

## Audit 027 checks

### Dependencies

| Task | Uses | Exists since |
| :--- | :--- | :--- |
| T1 | `layout`; test module `table_layout`'s `cell`, `width`, `column_starts`, `cut`, `layout_law` (generalised here); local `any_grid` (new) | M6 T9, M7 |
| T2 | `Thresholds`, `Flag`, `Syntax`, `syntactic_flags`, `FileAnalysis`; `verdict.rs` tests' `any_thresholds`, `with_flags` (moved here) | M5, M7 T13 |
| T3 | `markdown_document`, `any_file_analysis`, `source_for`, `FixtureParser`, `tokens_from_conllu`, `EXAMPLE_TEXT`, `EXAMPLE_CONLLU`, `PASSIVE_TEXT`, `PASSIVE_CONLLU`, `ProjectedRoots`, `EveryTooLong` (`testing`); `any_thresholds`, `with_flags` (T2); `locate_units`, `summarize`, `diagnostics`, `flag_messages`, `analyze`, `analyze_parsed`, `syntactic_flags`, `readability::readability`; `worst::deepest_embedding` (`pub(crate)` here); local `one_sentence` (new) | M2–M7; T2 |
| T4 | `SentenceRow`, `RowSyntax`, `sentence_rows` (T3); generic `layout` (T1); `line_column`, `two_decimals`, `integer`, `absent`, `NOTHING`; P3's generators; W1, W3 inputs (T3) | M6; T1–T3 |
| T5 | `SentenceRow`, `sentence_rows` (T3); json tests' `parsed`/`parsed_as`, `sorted_keys`; `any_file_summary`, `any_file_analysis`, `source_for`, `ProjectedRoots`; `any_thresholds`, `with_flags` (T2); `include_str!("../tests/fixtures/sample.md")` | M6 T11, M7 T12; T2, T3 |
| T6 | cli tests' `parse` helper, `Cli::command()`; `tests/cli.rs` `vernier_in_the_crate` | M5, M7 T6 |
| T7 | `sentence_rows`, `render_sentences`, `SentenceColumns`, `sentence_headers` (pub, T3/T4); `examine`, `print_report`, `print_run`, `CountingParser`, `fixture`, `command_line` (bin tests); `args_and_mode` (new here); proptest in the bin tests (dev-dependency); `tests/cli.rs` `vernier_in_the_crate`, `NO_MODEL`, `missing`, `THRESHOLDS`, `analyze`, `locate_units`, `SourceFormat`, `CARGO_TARGET_TMPDIR`; `tests/model.rs` `model`, `vernier_on` | M3b–M7; T3, T4, T6 |
| T8 | `print_document`, `SentenceRows` (T7); `tests/cli.rs` `json`; `tests/model.rs` `model`, `vernier_on` | M6, M7; T5, T7 |
| T9 | — | — |

### Turned-red tests

`rg -n 'FileReport \{' src tests` and `rg -n 'Mode::Analyze' src` are rerun before T5 and T7; a hit not listed here stops the task.

| Task | Change | Tests it turns red (all listed under the task) | Argued green |
| :--- | :--- | :--- | :--- |
| T1 | `layout<R: AsRef<[String]>>` | none: `[String; 4]` rows satisfy `AsRef<[String]>`; the `table_layout` helpers take `&[R]` and return `Vec<usize>` (call shape, assertions unchanged) | every `render`, `render_run` exact test (M6, M7) and P21 — refactor evidence |
| T2 | `any_thresholds`, `with_flags` move to `testing.rs` | none (imports in `verdict.rs`'s tests) | `verdict` tests, same count, before and after |
| T3 | new rows; `deepest_embedding` `pub(crate)` | none | additions only |
| T4 | new rendering | none | additions only |
| T5 | `FileReport.sentences` | compile (E0063), construction change: `src/json.rs` literals at lines 434, 439, 475, 540, 769, 805, 826, 849 and `tests/positions.rs:108` gain `sentences: None`; `src/main.rs:480` (production) too | no test compares a whole file object or its key set (`sorted_keys` is used on `metrics` and `run` only); tests index `files[i]["metrics"]`, `["diagnostics"]`, `["path"]` |
| T6 | `AnalyzeArgs.shows_sentences` | none (no `AnalyzeArgs` literal; `args_of`, `aggregate_of` match by field) | `check_refuses_aggregate`, `analyze_help_shows_the_aggregate_values` |
| T7 | `Mode::Analyze(Aggregate, SentenceRows)`; `print_report(.., columns, ..)`; `Report.rows` | compile: bin helper `command_line` (`main.rs:552`) → `args_and_mode(Cli::try_parse_from(line).unwrap().command)` (call shape) | every bin and CLI test without `--sentences`: `Hidden` writes what it wrote (criterion 4) |
| T8 | `print_document(aggregate, rows, ..)` | none (one caller, `write_all`) | JSON tests without `--sentences` see `null`, which they do not read |
| T9 | docs | none | — |

## Snippets

```rust
// src/summary.rs ─────────────────────────────────────────────────────────────
use crate::analysis::Thresholds;
use crate::diagnostic::{FlagMessage, flag_messages};
use crate::worst::deepest_embedding; // pub(crate) in T3

/// The cells of `rows` in aligned columns: two spaces in, each column but the last padded to
/// its widest cell (in chars), two spaces between columns (M6 criterion 8, any column count).
pub fn layout<R: AsRef<[String]>>(rows: &[R]) -> Vec<String> {
    let columns = rows.iter().map(|r| r.as_ref().len()).max().unwrap_or(0);
    let widths: Vec<usize> = (0..columns)
        .map(|k| {
            rows.iter()
                .filter_map(|r| r.as_ref().get(k))
                .map(|cell| cell.chars().count())
                .max()
                .unwrap_or(0)
        })
        .collect();
    rows.iter().map(|r| laid_out(r.as_ref(), &widths)).collect()
}

fn laid_out(cells: &[String], widths: &[usize]) -> String {
    let last = cells.len().saturating_sub(1);
    let padded: Vec<String> = cells
        .iter()
        .zip(widths)
        .enumerate()
        .map(|(k, (cell, &width))| if k == last { cell.clone() } else { format!("{cell:<width$}") })
        .collect();
    format!("  {}", padded.join("  "))
}

/// One sentence's own values (Definitions, *Sentence values*; delta 002 M8).
#[derive(Debug, Clone, PartialEq)]
pub struct SentenceRow {
    /// Its first character and the position just past its last.
    pub span: Span,
    /// M2's counts of the sentence.
    pub counts: SurfaceCounts,
    /// M2's scores over the sentence's counts; `NoWords` never happens for a split sentence.
    pub readability: Result<Readability, Absence>,
    pub nominalizations: NominalizationCount,
    /// The parse's values, or why the sentence has none.
    pub syntax: Result<RowSyntax, Absence>,
    /// The distinct names of its flags, in its diagnostic's order.
    pub flags: Vec<&'static str>,
}

/// A parsed sentence's syntactic values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RowSyntax {
    pub mean_dependency_distance: Result<f64, Absence>,
    pub tree_depth: usize,
    pub subordinate_clauses: usize,
    /// The deepest center-embedding's words between; `None` without one (`none`, JSON 0).
    pub center_embedding: Option<usize>,
    pub passives: usize,
}

/// A row per sentence of `file`; `located[i]` is where its `i`-th sentence lies
/// (`LocatedUnits.sentences`).
pub fn sentence_rows(file: &FileAnalysis, located: &[Span], thresholds: &Thresholds) -> Vec<SentenceRow> {
    file.sentences
        .iter()
        .zip(located)
        .map(|(sentence, span)| SentenceRow {
            span: *span,
            counts: sentence.counts,
            readability: sentence.readability.ok_or(Absence::NoWords),
            nominalizations: sentence.nominalizations,
            syntax: sentence.syntax.parsed_or_absence().map(row_syntax),
            flags: distinct_names(&flag_messages(sentence, thresholds)),
        })
        .collect()
}

fn row_syntax(syntax: &SentenceSyntax) -> RowSyntax {
    RowSyntax {
        mean_dependency_distance: syntax.mean_dependency_distance(),
        tree_depth: syntax.metrics.depth,
        subordinate_clauses: syntax.metrics.clauses,
        center_embedding: deepest_embedding(syntax),
        passives: syntax.passives.len(),
    }
}

fn distinct_names(flags: &[FlagMessage]) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = Vec::new();
    for flag in flags {
        if !names.contains(&flag.name) {
            names.push(flag.name);
        }
    }
    names
}

/// Which columns a sentence table has: decided once per run from whether a parser was loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SentenceColumns {
    Surface,
    WithSyntax,
}

const SURFACE_HEADERS: [&str; 6] = ["sentence", "words", "FRE", "FKGL", "Fog", "nominalizations"];
const SYNTAX_HEADERS: [&str; 5] = ["MDD", "depth", "clauses", "center-embedding", "passives"];

/// The sentence table's headers (M8 criterion 2).
pub fn sentence_headers(columns: SentenceColumns) -> Vec<&'static str> {
    let syntax: &[&str] = match columns {
        SentenceColumns::Surface => &[],
        SentenceColumns::WithSyntax => &SYNTAX_HEADERS,
    };
    [&SURFACE_HEADERS[..], syntax, &["flags"]].concat()
}

/// The header and one row per sentence, laid out as the file table (M8 criteria 2, 3).
pub fn render_sentences(rows: &[SentenceRow], columns: SentenceColumns) -> String {
    let header: Vec<String> = sentence_headers(columns).into_iter().map(str::to_owned).collect();
    let table: Vec<Vec<String>> = std::iter::once(header)
        .chain(rows.iter().map(|row| sentence_cells(row, columns)))
        .collect();
    layout(&table).join("\n")
}

fn sentence_cells(row: &SentenceRow, columns: SentenceColumns) -> Vec<String> {
    let syntax: Vec<String> = match columns {
        SentenceColumns::Surface => Vec::new(),
        SentenceColumns::WithSyntax => syntax_cells(&row.syntax).to_vec(),
    };
    surface_cells(row).into_iter().chain(syntax).chain([flags_cell(&row.flags)]).collect()
}

fn surface_cells(row: &SentenceRow) -> [String; 6] {
    let score = |pick: fn(&Readability) -> f64| {
        row.readability.as_ref().map_or_else(|a| absent(*a), |r| two_decimals(&pick(r)))
    };
    [
        line_column(&row.span),
        integer(&row.counts.words),
        score(|r| r.flesch_reading_ease),
        score(|r| r.flesch_kincaid_grade),
        score(|r| r.gunning_fog),
        integer(&row.nominalizations.nominalizations),
    ]
}

fn syntax_cells(syntax: &Result<RowSyntax, Absence>) -> [String; 5] {
    match syntax {
        Err(absence) => std::array::from_fn(|_| absent(*absence)),
        Ok(x) => [
            x.mean_dependency_distance.map_or_else(absent, |mdd| two_decimals(&mdd)),
            integer(&x.tree_depth),
            integer(&x.subordinate_clauses),
            x.center_embedding.map_or_else(|| "none".to_owned(), |n| integer(&n)),
            integer(&x.passives),
        ],
    }
}

fn flags_cell(flags: &[&str]) -> String {
    if flags.is_empty() { NOTHING.to_owned() } else { flags.join(", ") }
}

// src/json.rs ────────────────────────────────────────────────────────────────
pub struct FileReport<'a> {
    pub path: String,
    pub summary: &'a FileSummary,
    pub diagnostics: &'a [Diagnostic],
    /// The rows of `analyze --sentences`; `None` writes `"sentences": null`.
    pub sentences: Option<&'a [SentenceRow]>,
}

struct FileJson<'a> { path: &'a str, metrics: MetricsJson<FileStartJson>, diagnostics: Vec<DiagnosticJson<'a>>, sentences: Option<Vec<SentenceJson>> }
// FileJson::of: sentences: report.sentences.map(|rows| rows.iter().map(SentenceJson::of).collect())

#[derive(Serialize)]
struct SentenceJson {
    line: usize, column: usize, end_line: usize, end_column: usize,
    words: usize, syllables: usize, complex_words: usize,
    flesch_reading_ease: Option<f64>, flesch_kincaid_grade: Option<f64>, gunning_fog: Option<f64>,
    nominalizations: usize, nominalization_ratio: Option<f64>,
    mean_dependency_distance: Option<f64>, tree_depth: Option<usize>, subordinate_clauses: Option<usize>,
    center_embedding: Option<usize>, passives: Option<usize>,
    flags: Vec<&'static str>,
}

impl SentenceJson {
    fn of(row: &SentenceRow) -> Self {
        let scores = row.readability.as_ref().ok();
        let syntax = row.syntax.as_ref().ok();
        Self {
            line: row.span.start.line(),
            column: row.span.start.column(),
            end_line: row.span.end.line(),
            end_column: row.span.end.column(),
            words: row.counts.words,
            syllables: row.counts.syllables,
            complex_words: row.counts.complex_words,
            flesch_reading_ease: scores.map(|r| r.flesch_reading_ease),
            flesch_kincaid_grade: scores.map(|r| r.flesch_kincaid_grade),
            gunning_fog: scores.map(|r| r.gunning_fog),
            nominalizations: row.nominalizations.nominalizations,
            nominalization_ratio: row.nominalizations.ratio(),
            mean_dependency_distance: syntax.and_then(|x| x.mean_dependency_distance.ok()),
            tree_depth: syntax.map(|x| x.tree_depth),
            subordinate_clauses: syntax.map(|x| x.subordinate_clauses),
            // why: Definitions, *Sentence values*: a parsed sentence without one is 0 in JSON.
            center_embedding: syntax.map(|x| x.center_embedding.unwrap_or(0)),
            passives: syntax.map(|x| x.passives),
            flags: row.flags.clone(),
        }
    }
}

// src/cli.rs ─────────────────────────────────────────────────────────────────
    /// After each file's table, a row per sentence with its own values; in JSON, each file's
    /// `sentences`.
    #[arg(long = "sentences")]
    pub shows_sentences: bool,

// src/main.rs ────────────────────────────────────────────────────────────────
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Analyze(Aggregate, SentenceRows),
    Check,
}

/// Whether `analyze` prints a sentence table after each file's (delta 002 M8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SentenceRows {
    Hidden,
    Shown,
}

impl Mode {
    /// `analyze`'s choice; `check` never shows rows (JSON `null`).
    fn rows(self) -> SentenceRows {
        match self {
            Self::Analyze(_, rows) => rows,
            Self::Check => SentenceRows::Hidden,
        }
    }
}

/// The shared arguments and what the command line asked for.
fn args_and_mode(command: Command) -> (Args, Mode) {
    match command {
        Command::Analyze(analyze) => {
            let rows = if analyze.shows_sentences { SentenceRows::Shown } else { SentenceRows::Hidden };
            (analyze.args, Mode::Analyze(analyze.aggregate, rows))
        }
        Command::Check(args) => (args, Mode::Check),
    }
}

// examine: let units = locate_units(source, &analysis).map_err(ExamineError::Locate)?;
//          let rows = sentence_rows(&analysis, &units.sentences, &thresholds);  → Report { rows, units, .. }
// write_all: let columns = if parser.is_some() { SentenceColumns::WithSyntax } else { SentenceColumns::Surface };
//            print_report(args, mode, columns, &source, &report, style, out)?;
//            print_document(mode.aggregate(), mode.rows(), &reports, out, err)   (T8)
// print_report arm:
//     (Mode::Analyze(_, rows), _) => {
//         writeln!(out, "{}", render(&report.path, &report.summary))?;
//         print_sentences(rows, &report.rows, columns, out)
//     }
fn print_sentences<W: Write>(rows: SentenceRows, sentences: &[SentenceRow], columns: SentenceColumns, out: &mut W) -> io::Result<()> {
    match rows {
        SentenceRows::Shown => writeln!(out, "{}", render_sentences(sentences, columns)),
        SentenceRows::Hidden => Ok(()),
    }
}
// print_document (T8): sentences: match rows { SentenceRows::Shown => Some(r.rows.as_slice()), SentenceRows::Hidden => None }
```

The snippets are a shape, not compiled code: the implementor runs `just verify` on each and fixes imports and `rustfmt` layout; a snippet that does not compile against the real signature is fixed there and noted under *As built* (audit 029, 030).

## Tasks

Commit message per task: `<problem solved> — Delta 002 M8 Tn (spec-delta)`. Each task: RED (named tests fail for the stated reason) → GREEN (minimum change) → CLEAN (`just verify`). Plants are run after GREEN; ticks wait for T9.

| ID | Scenario | Files | RED | GREEN | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| T0 | plan | this plan | — (docs) | plan committed alone | done |
| T1 | refactor: `layout` for any column count (c2 "laid out as M6") | `src/summary.rs` | P1 `any_number_of_columns_start_past_the_widest_cell_before_them(grid in any_grid())` over `Vec<Vec<String>>` → E0308. Helpers `column_starts`, `cut`, `layout_law` take `&[R]`; the 4-column property keeps its grid and assertions. Plants 1, 2. Evidence: every M6/M7 table test green before and after | `layout<R: AsRef<[String]>>`, `laid_out` | done |
| T2 | refactor: shared thresholds generators | `src/testing.rs`, `src/verdict.rs` | — (refactor, test code only). Evidence: `cargo test --lib verdict::` same count green before and after | `pub(crate) fn any_thresholds`, `pub(crate) fn with_flags` in `testing.rs`; `verdict.rs` tests import them | done |
| T3 | a sentence's own values (c5, c6, Definitions) | `src/summary.rs`, `src/worst.rs` | P2 `rows_are_the_documents_sentences`, P3 `rows_flag_what_check_reports`, P4 `the_hardest_row_is_the_files_worst`, P5 `one_sentence_is_its_files_scores`, W1–W4 → E0425 (`sentence_rows`). Plants 3–12 | `SentenceRow`, `RowSyntax`, `sentence_rows`, `row_syntax`, `distinct_names`; `deepest_embedding` `pub(crate)` | done |
| T4 | the sentence table (c2 headers, c3 formats) | `src/summary.rs` | `the_sentence_headers_are_the_criterions` (the two header lists, literal), P6 `every_sentence_cell_reads_in_its_kinds_format`, W5 `the_examples_row_is_criterion_9s`, W6 `two_flags_are_joined_with_a_comma` → no `render_sentences`. Plants 13–19 | `SentenceColumns`, `sentence_headers`, `render_sentences`, `sentence_cells`, `surface_cells`, `syntax_cells`, `flags_cell` | done |
| T5 | JSON `sentences` (c7 library) | `src/json.rs`, `src/main.rs`, `tests/positions.rs` | P7 `sentence_objects_hold_their_rows`, P8 `sentences_is_null_unless_given`, W7 `samples_first_sentence_is_the_delta_s_illustration`, W8 `a_parsed_sentence_without_embedding_is_0` → `FileReport` has no `sentences`. **Changed tests (construction only):** *Turned-red tests* T5. Plants 20–25 | `FileReport.sentences`, `FileJson.sentences`, `SentenceJson::of`; `main.rs:480` `sentences: None` | done |
| — | **cut point (D5)** | — | after T5: the library is complete; text and compact unchanged; JSON gains `sentences: null` per file; `--sentences` not yet accepted; docs/HANDOVER.md is committed alone, in its own commit; its next action is T6 | — | — |
| T6 | `--sentences` on `analyze` only (c1) | `src/cli.rs`, `tests/cli.rs` | cli unit `analyze_takes_the_sentences_switch` (off by default, on with `--sentences`) → no field; `analyze_help_lists_the_sentences_switch` (unit: `render_long_help`; CLI: `analyze --help` stdout contains `--sentences`) → absent; CLI `analyze --sentences tests/fixtures/sample.md` exits 0 → exits 2. Argued green on arrival, plant-proven: `check_refuses_sentences` (unit, `ErrorKind::UnknownArgument`), `check_refuses_the_sentences_switch` (CLI, as `check_refuses_the_aggregate_option`). Plants 26, 27 | `AnalyzeArgs.shows_sentences` with `#[arg(long = "sentences")]` | done |
| T7 | the table after each file's (c2, c4, c8, c9) | `src/main.rs`, `tests/cli.rs`, `tests/model.rs` | bin: `the_command_line_reaches_the_mode` (`analyze --sentences x.md` → `Analyze(Worst, Shown)`, without → `Hidden`, `--aggregate p90 --sentences` → `(P90, Shown)`, `check` → `Check`), `a_loaded_parser_adds_the_syntactic_columns` (`run` on sample.md and on an empty file with `CountingParser { pieces: 7 }` (the empty file's header too has the syntax columns): the header's cells = `sentence_headers(WithSyntax)`, every row's five syntax cells `absent (too long for the model)`; with `None`: `Surface`), P9 `sentence_tables_are_all_that_the_switch_adds`. CLI: `analyze_prints_the_samples_sentence_table_exactly` (stdout = criterion 8's 20 lines + `\n`, stderr = `NO_MODEL` line, exit 0), `a_long_sentence_limit_flags_its_row` (`--max-sentence-len 10`: the same with row 7:1's last cell `LongSentence`), `analyze_prints_the_sentence_table_in_compact_too` (stdout = text's), `sentence_tables_sit_under_their_files_and_change_nothing_else` (lists `[sample]`, `[sample, long]`, `[passages, nominal, plain.txt]`, `[missing(), example, sample]` × `text|compact` × `worst|p90`: each readable file's table from the library — `render_sentences(sentence_rows(analyze(..), locate_units(..).sentences, THRESHOLDS), Surface)` — follows that file's table directly, and removing each yields stdout without `--sentences`), `a_file_without_a_sentence_gets_the_header_alone` (empty file under `CARGO_TARGET_TMPDIR`: last stdout line = the 7 headers laid out). Model: `the_examples_sentence_table_is_the_criterions` (example.md: the last 2 of 17 stdout lines = criterion 9's), `thresholds_reach_the_rows_flags` (`--max-mdd 2.5 --max-tree-depth 3 --max-clauses 0`: the flags cell = the distinct names of `check --format json` (same options) diagnostic flags joined `, `, and those are 4 names). **Changed test (call shape):** `command_line`. Plants 28–34, 37 | `args_and_mode`; `Mode::Analyze(Aggregate, SentenceRows)`; `Report.rows` in `examine`; `columns` in `write_all`; `print_report(.., columns, ..)`, `print_sentences` | done |
| T8 | JSON `sentences` through the binary (c7) | `src/main.rs`, `tests/cli.rs`, `tests/model.rs` | CLI `json_sentences_are_null_unless_asked` (`analyze --format json sample.md long.md`: every file object has the key (`contains_key("sentences")`) and its `sentences` is `null`; `check --format json sample.md`: `null`; `analyze --sentences --format json sample.md long.md <empty file>`: arrays of `metrics.sentences` objects, the empty file's `[]`; `schema_version` 2) → arrays missing; `analyze_json_holds_the_samples_first_sentence` (= the illustration). Model: `analyze_json_sentences_hold_the_parse_values` (example.md: `tree_depth` 4, `subordinate_clauses` 1, `center_embedding` 8, `passives` 0, `flags` `["CenterEmbedding"]`, `mean_dependency_distance` = the file's whole-file MDD, one sentence). Plants 35, 36 | `print_document(aggregate, rows, ..)` passing `Some(r.rows.as_slice())` under `Shown`; `Mode::rows` (first used here, so clippy's dead-code check passes) | done |
| T9 | close-out | `README.md`, `docs/HANDOVER.md`, this plan, the delta | — (docs). Re-read each M8 criterion against the code and the test that executes it (audit 013); run the model-gated tests; read criterion 8's output in a terminal | README: lines 7–13 name `analyze --sentences` (a sentence table after each file's table) and the JSON `sentences` key (`null` without it), status line: M8 implemented, fold-back pending. Plan: task statuses, *Planted violations* ticks, *As built*. Delta: only M8's criteria ticked and `## M8 — Per-sentence rows (Status: IMPLEMENTED)` (D3; no other edit; fold-back is not part of M8). HANDOVER: preconditions → what changed → how to check (`vernier analyze --sentences tests/fixtures/sample.md`), next action: the fold-back of delta 002 | done |

## As built (T9)

Commits: T0 1880ae4, T1 ce6f157, T2 140eaaa, T3 6521d70, T4 26be387, T5 1ced8d7, T6 cf5ac72, T7 294e687, T8 64a684c, T9 the close-out commit. No cut-point commit was made: the work ran on in one session.

- Plants 1–37 were each seen red and reverted (3/3 runs for the property plants; plants 3–25 in T3–T5, 26–37 in T6–T8). Plant 33 was seen red in two forms: the table dropped, then every table written after the loop in `write_all`. Plant 35 was written as `Some(rows)` under `Hidden` too, which also turns the `analyze` without `--sentences` case red.
- Plant 34 as planned (`examine` analyzes with the default thresholds literal) is red on `a_long_sentence_limit_flags_its_row`, four `check` CLI tests and the model's `thresholds_reach_the_rows_flags`; the narrower variant that changes only `sentence_rows`' argument stays green, the equivalent mutant listed under *Planted violations*.
- T7's bin test `a_loaded_parser_adds_the_syntactic_columns` writes its empty file under `std::env::temp_dir()` and removes it: `CARGO_TARGET_TMPDIR` exists only for integration tests. The CLI test uses `CARGO_TARGET_TMPDIR` as planned.
- T7's bin tests were deleted by an edit script after their red and written again after GREEN (audit 033); plants 28–31 and 37 were seen red on them.
- Criterion 8's literal in `tests/cli.rs` is generated from the delta's fenced block and has 20 lines (the plan said 20; the check was exact). `json_sentences_are_null_unless_asked` first expected `long.md` to have 1 sentence; it has 3 (a wrong guess in a new test, fixed before its first green).
- T8's JSON `sentences` key sits on the file object beside `metrics` (not inside it), as the delta's Implementation Details put it; the file's `metrics.sentences` stays the count.
- Counts after T9: 417 tests without a model (323 lib, 14 bin, 61 cli, 1 examples, 8 model skipped, 9 onnx, 1 positions); with `VERNIER_TEST_MODEL` the 8 model tests pass.

## If Q1 = "JSON only"

The delta is then rewritten (criteria 2, 3, 6, 8, 9, Definitions, Scope) and re-reviewed before T1. In this plan only these change:

- **T4**: `SURFACE_HEADERS` loses `FRE`, `FKGL`, `Fog`; `surface_cells` returns 3 cells; the header law's literal, P6 (no score cells), W5's expected lines; plant 13 moves to T5 (JSON scores).
- **T7**: the literals of `analyze_prints_the_samples_sentence_table_exactly`, `a_long_sentence_limit_flags_its_row` and `the_examples_sentence_table_is_the_criterions` lose the three columns.
- **T9**: README wording.

Unchanged: T1–T3 (a row keeps its readability; P5 stays, now a JSON-level law), T5 and T8 (JSON keeps the three keys), T6. Q2 = "yes" changes nothing in M8: the excerpt becomes a BACKLOG item.

## Open questions

1. **Q1, Q2** (delta markers): open for the user; the plan follows both fallbacks.
2. **Field name**: the delta's Implementation Details write `sentences: bool`; ENGINEERING §1 asks for booleans that read as questions, so the plan names it `shows_sentences` with `#[arg(long = "sentences")]` (the flag is unchanged). Confirm, or keep `sentences`.
3. **Close-out ticks**: T9 ticks M8's criteria in the delta and sets M8's Status to IMPLEMENTED, as M7's T16 did (D3 allows ticks and Status); the fold-back itself waits. Confirm, or leave the delta untouched until fold-back.
