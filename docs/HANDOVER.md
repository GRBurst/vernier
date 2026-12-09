# Handover

## 1. Preconditions verified

- 2026-12-09, after delta 002's fold-back (spec-delta commit, then the docs commit): `just verify` printed `✓ all gates green` with 419 tests (324 lib unit, 15 bin, 61 cli, 1 examples, 8 model, 9 onnx, 1 positions); `just spec-check` on `spec.md` and both deltas: 0 errors; the fold was compared with the delta (no block twice, audit 032).
- 2026-12-09, after delta 002 M8 (1880ae4..64a684c, then the close-out commit): `just verify` printed `✓ all gates green` with 417 tests (323 lib unit, 14 bin, 61 cli, 1 examples, 8 model, 9 onnx, 1 positions); the 8 model-backed tests print `skipped: VERNIER_TEST_MODEL is not set` without a model. `VERNIER_TEST_MODEL=$PWD/.sdd/m3b-spike/models/rbeg-onnx cargo test --release --test model`: 8 passed. Every M8 plant in `plan-M8.md` (1–37) was seen red, then reverted; property plants 3/3 (audit 011). Spec-Approval and Comprehension of delta 002 are recorded in `gates.md`.
- 2026-12-08, after delta 001's fold-back (d915215) and its docs commit: `just verify` printed `✓ all gates green` with 378 tests (300 lib unit, 11 bin, 51 cli, 1 examples, 5 model, 9 onnx, 1 positions); `just spec-check docs/specs/001-vernier/spec.md` printed `spec-check: 1 file(s), 0 error(s)`. `VERNIER_TEST_MODEL=$PWD/.sdd/m3b-spike/models/rbeg-onnx cargo test -q --release --test model`: 5 passed. Every fenced output of the folded spec (M6 criteria 9 and 10, M7 criteria 8, 9 and 10, the passages.md fixture block, the intro example run on a file whose line 42 is the example sentence) equals the binary's output byte for byte (scratch `.sdd/d001-fold/verify.py`, `check-fold.py`).
- 2026-12-08, after delta 001 M7 (8d630ba..8f4a762, then the close-out commit): `just verify` printed `✓ all gates green` with 376 tests (300 lib unit, 11 bin, 49 cli, 1 examples, 5 model, 9 onnx, 1 positions); the 5 model-backed tests print `skipped: VERNIER_TEST_MODEL is not set` without a model. `VERNIER_TEST_MODEL=$PWD/.sdd/m3b-spike/models/rbeg-onnx cargo test -q --test model`: 5 passed in T15 (2026-12-08, the intro example's run date) and again in T16. Every M7 plant in `plan-M7.md` (1–53 and 19b) was seen red, then reverted; generator-reached plants 3/3 (audit 011).
- 2026-12-08, after delta 001 M6 and its review follow-ups (cf7444a, then the close-out commit): `just verify` printed `✓ all gates green` with 325 tests (262 lib unit, 11 bin, 37 cli, 1 examples, 4 model, 9 onnx, 1 positions); the 4 model-backed tests print `skipped: VERNIER_TEST_MODEL is not set` without a model. `VERNIER_TEST_MODEL=$PWD/.sdd/m3b-spike/models/rbeg-onnx cargo test --release --test model`: 4 passed (M6 T11 and T12; the M6 review ran it again). Every M6 plant in `plan-M6.md` (1–40 and 1′) was seen red, then reverted; generator-reached plants 3/3 (audit 011) except plant 25, 2/3 on P20 and 3/3 on its witness W6.
- 2026-09-27, `export CARGO_HOME=$DEVENV_STATE/cargo` (audit 002): `just verify` printed `✓ all gates green`, with 231 tests (194 lib unit, 3 bin, 24 cli, 1 examples, 6 onnx, 2 model, 1 positions) after M3b; the 3 model-backed tests print `skipped: VERNIER_TEST_MODEL is not set` without a model.
- `VERNIER_TEST_MODEL=$PWD/.sdd/m3b-spike/models/rbeg-onnx cargo test --release --test model --test onnx` passed (ONNX Runtime 1.27.1 from devenv via `ORT_DYLIB_PATH`).
- Every M5 plant in `plan-M5.md` (1–19) and every M3b plant in `plan-M3b.md` (1–18) was seen red, then reverted.
- Every planted violation in `docs/specs/001-vernier/plan-M3a.md` was seen to fail (12/12, with the proptest seeds moved aside), then reverted; so was every F1 plant in `plan-M2.md` (7/7) and every M4 plant in `plan-M4.md` (1–13, plus 7″).
- Nested `devenv shell -- …` fails in the agent sandbox. Commits are unsigned (D13) and the pre-commit hook runs `just verify`.

## 2. What changed

- **Spec 001 markers resolved.** All 13 `[NEEDS CLARIFICATION]` markers are answered in `spec.md` (commit c8404d0), from the user's answers and from research. The research is in `docs/specs/001-vernier/research/{licenses,metrics}.md` and `2026-09-26-vernier-open-questions-answered.md`.
  - The user decided:
    - fixed advice per rule;
    - UDPipe's CC BY-NC-SA model is accepted for personal, non-commercial use;
    - no downloader, only `--model-path`;
    - the M3b parser choice is decided before M3b.
  - Clarification PASSED in `gates.md`. Review, Approval and Comprehension are still owed (BACKLOG 2).
- **M2 IMPLEMENTED** (not `DONE`, because the user's review and phase 2 are owed). The plan is `docs/specs/001-vernier/plan-M2.md`.
  - `src/words.rs` `words()`.
  - `src/syllables.rs`: `count_syllables` is a hand port of the regex heuristic, with no regex crate. `is_complex` subtracts a syllabic suffix and exempts capitalized words that do not start a sentence.
  - `src/readability.rs`: the `SurfaceCounts` monoid. `readability()` returns `Option<Readability>` (FRE, FKGL, Fog, ASL).
  - `src/prose.rs` `blocks()`, `src/block.rs` (spans joined into one text, with a byte map back to the source), `src/sentence.rs` (UAX #29, abbreviation merge, trim).
  - `src/analysis.rs`: `analyze`, `Thresholds`, `Flag::LongSentence`.
  - `src/summary.rs` renders two more lines per file. `check` prints `path:line:col: LongSentence: sentence has N words (max M)` and exits 1; an unreadable file still wins with exit 2.
  - `docs/specs/001-vernier/measurements/`: 500 CMUdict words, the generator and CMU's license. Agreement is 469/500 = 93.8 %; the misses are listed in `syllables.md`.
  - Spec fix in place (audit 004): line breaks in block prose read as spaces, and blank lines separate plain-text blocks.
- **M3a IMPLEMENTED** (plan `docs/specs/001-vernier/plan-M3a.md`, commits a57a0a1..271ef96):
  - `src/dependency.rs`: `Token`, the `Parser` trait, `DependencyTree::new` (rejects empty, ids out of order, head out of range, several roots, cycle — one `TreeError` each).
  - `src/syntax.rs`: content projection (drop `PUNCT`, renumber, reattach; a root when only `PUNCT` ancestors), `DependencyDistance` monoid (file MDD pools, never averages), `depth` in edges, `clause_count`, `center_embeddings`, `SyntacticMetrics`.
  - `src/analysis.rs`: `SyntacticFlag` (carries its value), `syntactic_flags`, `analyze_parsed(.., &impl Parser)`; `analyze` unchanged. `main.rs` renders the four messages (unit-tested only; no CLI path has a parser until M3b). `--max-tree-depth` help says edges.
  - The example parse is UDPipe 2's real output (LINDAT, `english-ewt-ud-2.17`): MDD 32/12 ≈ 2.67 (so `HighMdd` is not raised at 3.0), depth 4, 1 clause, center-embedding proposal/caused/8.
- **Follow-up F1, block prose across inline markup** (audit 006, plan-M2 section F1, commits 33d9158..4f05aaa): spans are joined directly when only emphasis/strong/strikethrough/super-/subscript/link delimiters lie between them, otherwise with one space (`ProseSpan::joins_previous`, set by `extract_blocks`). `**The proposal**, which` now reaches sentences as `The proposal, which`; `un*believ*able` is one word, also on M1's word line (`summarize` counts words on block text). Changed test: `analysis::parses_the_prose_not_the_markup` now keys on `EXAMPLE_TEXT` (it was keyed on the buggy text).
- **M4 IMPLEMENTED** (plan `docs/specs/001-vernier/plan-M4.md`, commits c04738a..f6659be):
  - `data/nominalization-stoplist.txt` (pybiber seed + research false positives) and its MIT notice.
  - `src/nominalization.rs`: `Stoplist::committed()`, `surface_lemma` (possessive, then `-ies`→`-y` or one final `-s`), `is_nominalization`, surface/parsed counts, the `NominalizationCount` monoid (`ratio()` is `None` without words).
  - `src/passive.rs`: `passive_heads`, `align` (forms in order; at the cursor, else at the next word start; a miss costs one position).
  - `analysis.rs`: `SentenceAnalysis.nominalizations` is the effective count (surface words without a parse, `NOUN` lemmas with one); `SentenceSyntax.passives`; `FileAnalysis.passives` is `None` without a parse. `summary` prints a fourth line: `nominalization ratio 0.286 (4 of 14 words), passive voice absent (no parse)` (since M5 a table row; since audit 014 passive voice is absent whenever no sentence was parsed).
  - Spec fixed in place: the `-ies` lemma (audit 007) and possessives (audit 008). Plan fixed: alignment after a substituted form (audit 009, with a documented one-offset limit).
  - Changed tests (layout only): `tests/cli.rs analyze_prints_surface_metrics` expects 8 lines with a stride of 4; summary's two full-render witnesses gain line 4; M3a P14's parse-only eraser also resets `passives`.
  - A by-hand run gave README 5/117, spec 46/2107. Candidate stoplist additions for later: `segment`, maybe `distance`, `evidence`, `density`, `reference`. **Resolved 2026-12-09** (`docs/specs/001-vernier/2026-12-09-next-work-questions-answered.md`, Q1): `segment` plus 31 measured false positives added (32 in all); `distance`, `evidence`, `density`, `reference` are real nominalizations and stay counted.
- **M3b spike report committed** (7f60be9): `docs/specs/001-vernier/research/m3b-parser-spike.md`, sample `measurements/parser-sample.md` (50 sentences), condensed logs `measurements/m3b-spike-data.md`.
  - udpipe (UDPipe 1 via `udpipe-rs` 0.2.0): builds offline in devenv, 1.3 MB binary, model 16 MB, per sentence median 13–17 ms / p95 32–49 ms, RSS ~104 MiB, lemmas yes, UAS vs UDPipe 2 83.0 %.
  - ONNX via `ort`: `download-binaries` breaks B4 (nix onnxruntime works), 27 MB binary, model 507 MB, median ~450 ms / p95 2.3 s (quadratic in sentence length), RSS ~1 GiB, no lemmas/XPOS, UAS 94.8 %, MST decoding.
  - The UDPipe 1 EWT model parses the M3a example wrong (root "proposal"); GUM and ParTUT models get proposal/caused/8. ONNX matches `EXAMPLE_CONLLU`.
  - `udpipe-rs` hard-wires its tokenizer (1/50 sentences re-split into an invalid tree); one-line fix in its Rust wrapper. Its `ureq`/`rustls`/`ring` dependency is mandatory but unused in the binary.
  - Recommendation: udpipe with a presegmented patch. Budget proposal (BACKLOG 6): load ≤ 2.5 s, p95 ≤ 50 ms per sentence, ≤ 1.5 s per 1000 words, RSS ≤ 200 MiB, as a measurement, not a gate.
- **M5 IMPLEMENTED** (plan `docs/specs/001-vernier/plan-M5.md`, commits b6eb32e..9153c4e; spike `research/m5-rendering-spike.md`):
  - `src/diagnostic.rs`: `FlagMessage`, `Diagnostic` (one per flagged sentence, start/end positions), compact render, annotate-snippets render (`Style` Plain/Color; colour only on a TTY without `NO_COLOR`; `term_width` huge so long lines are never elided), `= metrics:` lines (words, MDD, depth, clauses, center-embedding; `absent (no parse)`, since audit 015 also `absent (no content dependency)` / `absent (too long for the model)` from the typed `analysis::Absence`).
  - `check` default text = annotated warning; `--format compact` = `path:l:c: CognitiveOverload: <flag msgs joined by '; '>`; `--format json` = one document after all files (`src/json.rs`, serde, `schema_version` 1; since M6 `schema_version` 2), for `analyze` and `check`.
  - `analyze` prints M1's line + a metric/value table (since M6 four columns: `metric`, `worst`, `at`, `whole file`). `FileSummary.mean_dependency_distance`/`passives` are `None` until M3b.
  - `tests/positions.rs`: text, compact and JSON give the same line/column, at the sentence's first character. `docs/examples/github-actions.yml` + `tests/examples.rs`.
  - Audit 010: serde_json's default parser does not round-trip floats; tests read with the dev-only `float_roundtrip` feature.
  - Changed tests (layout only, stated in the plan): three exact-line `check` tests run with `--format compact`; analyze/summary tests read table rows; main's per-flag-lines test removed (law kept in `diagnostic::one_diagnostic_per_flagged_sentence_with_all_its_flags`).
- **M3b IMPLEMENTED** (route chosen by the user: ONNX via `ort`, 3d31b3c; plan `docs/specs/001-vernier/plan-M3b.md`, commits 88e806e..3d4f852; ADR `docs/adr/0001-onnx-runtime-via-ort.md` Accepted by the user 2026-09-30):
  - `src/mst.rs` Chu-Liu/Edmonds; `src/decoder.rs` labels, masked batch, length rule (n ≤ 509 pieces, read from `config.json`), goeswith, single-root fix plus a strict second pass (ud.py's fix leaves 2 roots in 12,073 of 3.06M multi-root cases), subword merge; `src/onnx.rs` `OnnxParser` (files checked before the runtime loads; `ort::init_from` because ort's implicit load panics; 16-row chunks, output identical to one batch).
  - Seams: `Parser::parse(&mut self) -> Parse { Tokens, TooLong }`; `Syntax { Unparsed, TooLong, Parsed }`; `AnalysisError::Parse` carries the sentence start. M4 parse lemma `_` falls back to `surface_lemma`.
  - CLI: `--model-path DIR` fills MDD/passives, syntactic flags and `= metrics:`; without it one stderr notice; missing/unusable model or runtime → named on stderr, exit 2; too-long sentence → one stderr notice, lines read `absent (too long for the model)`.
  - By hand: sample.md with the model gives the center-embedding proposal/caused/8, MDD 2.67, depth 4, 1 clause, 2.3 s, ~0.7 GB RSS; parity with the spike 0 diffs on 973 tokens; `parser-sample.md` 39–44 s (about 1.4× the spike's summed medians; BACKLOG 6).
  - Audits 011 (two plants unreachable by the first generators) and 012 (a scratch tick script corrupted plan rows).
  - Changed tests: `check_accepts_every_m5_flag_and_passes_without_rules` drops `--model-path` (M3b criterion 6 supersedes M1's "flag without effect"); test parsers take `&mut self` and return `Parse::Tokens` (assertions unchanged).
  - Gotcha (ADR 0001): a failed `init_from` in ort rc.13 still marks the library as loaded; load once per run only.
- **Delta 001 M6 IMPLEMENTED** (document worst case; plan `docs/specs/001-vernier/plan-M6.md`, repaired after its review in ce28545; commits 6b2f6fc..d4f013f, review follow-ups e40e503, 2637b6c, cf7444a):
  - `src/passage.rs`: `passage_bounds` (two pointers over the sentences' word counts, `PASSAGE_WORDS` = 100, plus the coverage passage ending with the last sentence), `Passage` with summed `SurfaceCounts` and `NominalizationCount`.
  - `src/worst.rs`: `Harder`, `worse`/`worst` (a monoid over `Option<Worst>`, the first on a tie), `MetricWorst { Absent, NoCandidate, Found { value, at } }`, `passage_worsts` (FRE, FKGL, Fog, ratio) and `sentence_worsts` (length, MDD, depth, clauses, center-embedding; syntactic ones over parsed sentences only). `Absence` gained `NoSentences` and `NoWords`.
  - `src/summary.rs`: `summarize(source, format, &FileAnalysis) -> Result<FileSummary, PositionError>` (computed once from the analysis; `with_parse` removed), `PassiveVoice` (passives, sentences with one, parsed sentences), worst values located as `Span`s, `rows()`/`layout()`: the four-column table with the 13 labels of `METRICS`.
  - `src/json.rs`: `schema_version` 2 with the delta's 18 keys (passage metrics `{worst, line, column, end_line, end_column, whole_file}`, sentence length and MDD `{worst, line, column, whole_file}`, tree depth, clauses and center-embedding `{worst, line, column}`).
  - Fixtures `tests/fixtures/passages.md` (c10) and `example.md` (c11, with the model). README: the analyze line names the columns; `schema_version` 2.
  - Changed tests, as the delta's change (A2): the M5 criterion 3/5 tests of the old table and JSON shapes (listed per task in `plan-M6.md` T5–T11 and in the commit messages).
  - Deviations: T11's production change was about 150 lines (declarative serde structs), above the ~50-line split guidance, in one plan task. Plant 25 (rounding by `(x*1000).round()`) is red 2/3 on P20 and 3/3 on W6. T5 and T7 touched 6 files each (audit 028). Audit 026: P11 flaked on `prop_assume!` past proptest's global reject limit (fixed in e32fb24). Audit 027: the plan's review rejected it for a generator created after its first use and an unlisted test turned red.
  - The M6 review (fresh context, `.sdd/m6-review/findings.md`): ACCEPT, no blocking finding. Follow-up e40e503 removed `analysis::file_nominalizations`, made `surface_counts` a test oracle, made `summary::passive_voice` read `FileAnalysis.passives`, read the worst ratio's `0.000` from `nominalizations == 0` in text and JSON alike, and replaced `W::default()` with an explicit zero. Not done: N4 (a flattened `StartJson`) and N5 (the `THRESHOLDS` literal in six test modules). Per-metric worst types, which would make sentence length's and MDD's `NoCandidate` unrepresentable, are also deferred.
  - By hand (the plan's coverage gap): `analyze docs/specs/001-vernier/spec.md` puts the worst FRE, FKGL, Fog and sentence length at 213:3 (FKGL 55.83, the 142-word sentence) and the worst ratio at 47:3 (`0.065 (7 of 108 words)`). `analyze README.md` puts the worst scores at 4:186, inside the long status line.
- **Delta 001 M7 IMPLEMENTED** (aggregate choice, run level, `check` summaries; plan `docs/specs/001-vernier/plan-M7.md`, repaired after its review in 8d630ba with audit 029; commits 78b2dd8..8f4a762):
  - `src/worst.rs`: `Ranked`, `p90` (rank `(9n).div_ceil(10)`, FRE `n.div_ceil(10)`, over `total_cmp`), `Aggregate { Worst, P90 }` (`clap::ValueEnum`, `of`, `label`), `passage_aggregates`/`sentence_aggregates` over pooled located units (M6's `*_worsts` call them).
  - `src/summary.rs`: `Summary<L>` (`FileSummary = Summary<Span>`, field `aggregate`), `header(aggregate, whole)`, `LocatedUnits`/`locate_units`, `RunSpan`, `RunFile`, `RunSummary`, `summarize_run` (None below 2 files; units pooled in file order; counts summed; whole-run values from the sums), `run_rows`, `render_run`.
  - `src/json.rs`: `aggregate` and `run` keys (`schema_version` still 2); shapes generic over `Place` (`FileStartJson`, `RunStartJson` with `path`) and `WholeJson { File, Run }`.
  - `src/verdict.rs` (new): `Rule`, `broken_rules`, `file_line`, `run_line`. `src/cli.rs`: `analyze --aggregate worst|p90` only. `src/main.rs`: `Mode::Analyze(Aggregate)`, `Report.analysis`/`units`, `print_run` (analyze: run block in text and compact; check: run line in text), the file line after a file's diagnostics in check's text, `print_document` with the run.
  - Changed tests, as the delta's change (A2): the multi-file `analyze` tests (T10) and call shapes (T2–T6, T12), listed per task in `plan-M7.md` *Turned-red tests*.
  - Deviations (`plan-M7.md` *As built*): plant 21 moved to T9 and plants 19, 20 rewritten (audit 030); two test-helper refactor commits (1253cda, 99ea82e).
  - By hand (the plan's coverage gap, debug build, no model): `analyze README.md docs/specs/001-vernier/spec.md` puts the run's worst FRE, FKGL, Fog and sentence length at `docs/specs/001-vernier/spec.md:213:3` (the 142-word sentence) and the worst ratio at `spec.md:47:3`; with `--aggregate p90` FRE 19.76 at `spec.md:58:3`, FKGL 24.20 at `spec.md:59:3`, Fog 26.57 and sentence length 64 at `spec.md:205:165`, ratio `0.039 (5 of 127 words)` at `README.md:4:1` (the status line). `check README.md docs/specs/001-vernier/spec.md` (exit 1) ends with `README.md: worst sentence length 49 at 4:752 (max 25)`, `docs/specs/001-vernier/spec.md: worst sentence length 142 at 213:3 (max 25)`, `run: worst sentence length 142 at docs/specs/001-vernier/spec.md:213:3 (max 25)`. With the model (release build, `--model-path .sdd/m3b-spike/models/rbeg-onnx`, 811 s, ~1 GB RSS; BACKLOG 6) the same check flags 98 sentences, spec.md's line names all five rules, and the run line reads `run: worst sentence length 142 at docs/specs/001-vernier/spec.md:213:3 (max 25); worst mean dependency distance 5.01 at docs/specs/001-vernier/spec.md:195:3 (max 3.00); worst tree depth 11 at docs/specs/001-vernier/spec.md:37:3 (max 5); worst subordinate clauses 9 at docs/specs/001-vernier/spec.md:195:3 (max 2); worst center-embedding 59 at docs/specs/001-vernier/spec.md:78:5`. Colour not checked: the sandbox has no PTY (`script` fails).
- **Delta 001 folded back into `spec.md`** (d915215, `(spec-delta)`; the delta's `**Status:**` is `FOLDED`, nothing else of it changed): the Scope bullet, the six Definitions entries (*Passage*, *Unit and candidates of a metric*, *Worst unit and 90th percentile of a metric*, *File metrics*, *Run metrics*) in place of the old *File metrics*, the intro example (with `check`'s file line; the sentence after it reads "This is the verbatim output of this command (2026-12-08), run on …", T15's model run), the Provenance entry (approved 2026-12-08), seven Non-Goals, M5 criteria 3 and 5 as "Superseded by M6 criterion 7." and "…8." (M5 stays fully ticked, its numbering kept), the references in M5 criterion 1 and M3a criterion 3, and M6 and M7 appended with their ticks and Status IMPLEMENTED. Docs commit: README status line, BACKLOG 11 (resolved) and 13, audit 032 (the mock fold had passed spec-check with the intro block twice; the real fold was compared with the delta line by line). `gates.md` is untouched: a fold-back is no gate. References that still read "delta 001 M7 criterion N" or "M6 criterion N" in `src/`, `tests/` and the plans stay true: the criteria keep their numbers in `spec.md`, and the delta file stays.
- **Delta 002 M8 IMPLEMENTED** (`analyze --sentences`; plan `docs/specs/001-vernier/plan-M8.md`, repaired after its review in 1880ae4; commits ce6f157..64a684c; the delta's M8 criteria are ticked; its Status became FOLDED at fold-back):
  - `src/summary.rs`: `layout<R: AsRef<[String]>>` (any column count; the M6/M7 tables render unchanged), `SentenceRow`, `RowSyntax`, `sentence_rows` (one row per sentence from `SentenceAnalysis`, its located span and the flag names of `diagnostic::flag_messages`, so a row's flags and `check`'s diagnostic cannot drift), `SentenceColumns { Surface, WithSyntax }`, `sentence_headers`, `render_sentences`. `worst::deepest_embedding` is `pub(crate)`.
  - `src/json.rs`: `FileReport.sentences: Option<&[SentenceRow]>`, `FileJson.sentences` (null or an array of objects holding the Definitions' *Sentence values* keys); `schema_version` still 2.
  - `src/cli.rs`: `AnalyzeArgs.shows_sentences` (`--sentences`; `check` refuses it as a usage error). `src/main.rs`: `args_and_mode`, `Mode::Analyze(Aggregate, SentenceRows)`, `Mode::rows`, `Report.rows` (built in `examine` under the command line's thresholds), the columns decided once in `write_all` from whether a parser is loaded, `print_sentences` after each file's table, `print_document` passing the rows under `--sentences`.
  - Test support: `testing::{any_thresholds, with_flags}` moved to `src/testing.rs`.
  - Deviations (`plan-M8.md` *As built*): the bin test with an empty file uses `std::env::temp_dir()`; the T7 bin tests were lost to an edit script and rewritten after GREEN (audit 033); no cut-point commit.
  - Not done by hand: criterion 8's output was read through the tests, not on a real terminal (the sandbox has no PTY); a 145-column table's wrapping is a Non-Goal.
- **Delta 002 folded back into `spec.md`** (`(spec-delta)` commit; the delta's `**Status:**` is `FOLDED`): the Scope bullet and the passive Non-Goal replaced, the row-per-sentence Non-Goal removed, the Definitions entry *Sentence values*, five Non-Goals, the Provenance entry (approved 2026-12-09, carries out BACKLOG 12) and M8 appended with its ticks and Status DONE. As built, `cli.rs` names the field `shows_sentences` with `#[arg(long = "sentences")]`, where the delta wrote `sentences: bool`; M8's Implementation Details record the as-built name. Docs commit: README, BACKLOG 12 (resolved), this handover, the overview.
- The git history was rebased on 2026-09-27 09:14, outside the agent, and rewritten again during M5. The content is identical (`git range-diff` shows `=`), and the hashes changed. The hashes above are the current ones.
- A changed M1 test: `check … --max-sentence-len 10` on sample.md now exits 1 (sample.md has a 13-word sentence). The old test passes 30, and a new test asserts the flag at 10.

## 3. How to check

```sh
export CARGO_HOME=$DEVENV_STATE/cargo
just verify                                   # ✓ all gates green
cargo run -q -- analyze tests/fixtures/sample.md
# tests/fixtures/sample.md: 7 prose spans, 26 words
#   metric                    worst                  at   whole file
#   sentences                 -                      -    4
#   ...
#   Flesch Reading Ease       31.04                  7:1  31.04
#   sentence length           13                     7:1  6.50
#   ...
#   nominalization ratio      0.038 (1 of 26 words)  7:1  0.038 (1 of 26 words)
#   passive voice             -                      -    absent (no parse)
cargo run -q -- check tests/fixtures/long.md; echo $?
# warning[CognitiveOverload]: Sentence exceeds human working-memory capacity
#  --> tests/fixtures/long.md:3:20
#   ... (sentence underlined)
#   = metrics:
#     - words: 30 (LongSentence, max 25)
#     - mean dependency distance: absent (no parse)  ...
# 1
cargo run -q -- check --format compact tests/fixtures/long.md
# tests/fixtures/long.md:3:20: CognitiveOverload: LongSentence: sentence has 30 words (max 25)
cargo run -q -- check --format json tests/fixtures/long.md   # {"schema_version": 2, "files": [...]}
cargo run -q --release -- check --format compact --model-path .sdd/m3b-spike/models/rbeg-onnx tests/fixtures/sample.md
# tests/fixtures/sample.md:7:1: CognitiveOverload: CenterEmbedding: subject "proposal" separated from verb "caused" by 8 words
VERNIER_TEST_MODEL=$PWD/.sdd/m3b-spike/models/rbeg-onnx cargo test --release --test model
just spec-check docs/specs/001-vernier/spec.md                 # spec-check: 1 file(s), 0 error(s)
cargo run -q -- analyze --sentences tests/fixtures/sample.md   # the file table, then the sentence table:
#   sentence  words  FRE     FKGL   Fog    nominalizations  flags
#   7:1       13     -21.11  19.43  23.66  1                -
#   9:3       7      103.04  0.63   2.80   0                -
#   10:3      3      34.59   9.18   14.53  0                -
#   12:3      3      62.79   5.25   1.20   0                -
cargo run -q -- analyze --sentences --format json tests/fixtures/sample.md   # each file object has "sentences": [ {...}, ... ] (null without --sentences)
cargo run -q -- analyze --aggregate p90 tests/fixtures/passages.md     # header `p90`; sentence length 11 at 3:82
cargo run -q -- analyze tests/fixtures/long.md tests/fixtures/passages.md
# … both tables, then
# run: 2 files, 7 prose spans, 164 words
#   metric                    worst                    at                               whole run
#   ...
#   sentence length           30                       tests/fixtures/long.md:3:20      9.11
cargo run -q -- check tests/fixtures/long.md tests/fixtures/nominal.md; echo $?
# … long.md's diagnostic, then
# tests/fixtures/long.md: worst sentence length 30 at 3:20 (max 25)
#
# run: worst sentence length 30 at tests/fixtures/long.md:3:20 (max 25)
# 1
```

## Open tasks

- Spec 001 `DONE` 2026-12-09 (`gates.md` *Comprehension — 2026-12-09*, Spec-Approval conditions confirmed). Not checked by hand and still worth a look on a real terminal: M5 colour with and without `NO_COLOR=1`; the GitHub Actions example in a real repository.
- Proposed gate (audit 028): a pre-commit check that fails a commit staging more than 5 files without a split marker. Not added; the user decides.
- `just spec-check <file>` on a non-spec file (plan, audit) fails its title rule; the hook's default run checks specs only. Expected, not friction.
- Subagents: set `overrideModel` and `overrideThinkingLevel` on every spawn by the routing in `~/.pi/agent/AGENTS.md` (audit 025; every spawn of spec 001 inherited Opus `high`).

- **Phase 2, 2026-09-30.** Review pass 1 (fresh-context `spec-review1`) FAILED with 11 blocking findings: ticked criteria had drifted from as-built plan decisions. Spec repaired in place (8723cc6, audit 013); three code defects the repair had written into the spec were fixed instead (b7bbf3d..b9e0fa4, audits 014 passive voice absent without any parse, 015 typed absence reasons). `gates.md` has both blocks.
- **Review passes 2–4, 2026-09-30** (fresh-context `spec-review2..4`; 7, 3, 5 blocking findings; repairs by subagents, all test first). Code fixes: fallible stdout/stderr writes, no panics (audits 016, 019; `clippy::print_stdout`/`print_stderr` denied), fixed advice `= help:` per flag kind (M5 9, audit 017, a lost user decision), exclusive end positions past closing markup (audit 018), model limit ≥ 1 piece (020), graph contract checked at load: inputs, types, logits width (021), no folding of tall sentences (022), clap help/version through the fallible writer (`Cli::try_parse`, 023), model path missing / not a directory / not a file named correctly (024). History was rewritten again during pass 4 (pass-1 commit now f2d5974); the hashes above b7bbf3d may be stale.
- Tests after pass 4: lib 218, bin 11, cli 34, examples 1, model 3 (skipped without `VERNIER_TEST_MODEL`), onnx 9, positions 1.

## Next action

Spec 001 is `DONE` (2026-12-09), with delta 001 and delta 002 folded back (M1–M8 `DONE`). **Next action: the user names the next goal, or a BACKLOG trigger fires** (3 config file, 4 inline suppression, 5 languages, 6 performance budget, 10 UDPipe backend: follow-up the user deferred; 12 is resolved). Re-enter `devenv shell` once so the `commit-size` hook is installed.

Session 2026-12-09, after DONE (all direct-patch):
- 285b452 evidence report `docs/specs/001-vernier/2026-12-09-next-work-questions-answered.md` (stoplist candidates, parser speed, which backlog items are workable).
- b53def6 stoplist +32 measured false positives (precision docs 90.7 → 98.8 %, OneStopEnglish 88.1 → 98.1 %, held-out CLEAR 87.5 → 92.8 %; recall unchanged).
- 4decca7 ONNX intra-op spinning off: outputs byte-identical, parser-sample `check` median 39.3 s → 28.7 s, user CPU 499 s → 194 s on a loaded machine (`measurements/performance-baseline.md`, new dated section).
- bf2d8d9 `just spec-check` has a delta mode and a `block-twice` rule (BACKLOG 13 resolved). It does not compare a fold with its delta, so audit 032's rule stands. The next delta is checked by bare `just spec-check`.
- User answers 2026-12-09 (report Q3): (A) yes to both: the >5-files gate (BACKLOG 15) and the review-pass restart rule (BACKLOG 14), not yet done; (B) UDPipe backend not now, keep as follow-up (BACKLOG 10); (C) no false positive without a text fix yet (BACKLOG 4 waits). The user stopped the session here to push and check the first CI run.
- CI: the user pushed; the first `verify` run on GitHub is green (2026-12-09), so BACKLOG 7 is fully resolved.
- BACKLOG 14 (PROCESS phase 4: a Clarification rewrite restarts the review pass count) and BACKLOG 15 (commit-msg hook `commit-size`: > 5 staged files needs a `split-exempt: <reason>` line; `tools/commit-size/`, tests in `just verify`) are done. `.pre-commit-config.yaml` is generated and gitignored: the hook is active only after the next `devenv shell` entry regenerates it (nested devenv is denied in the agent sandbox).

Measurement corpus for delta 001: `git worktree add --detach .sdd/d001-corpus ecabef0` (exists now), programs in `measurements/document-worst-case/`, built copy in `.sdd/d001-spike/` (run with `VERNIER_CORPUS=$PWD/../d001-corpus`).

## Known-bad approaches

- Trusting `just spec-check` on a mock fold-back: it passed a fold with a block twice; compare the fold with the delta line by line and re-run the fenced outputs (audit 032).
- Scratch files in `/tmp` inside the agent sandbox; use `.sdd/` (audit 001).
- Cargo with the default `CARGO_HOME` (audit 002).
- Signed commits from the agent sandbox (D13).
- Checking "slice = span text" with decoded pulldown text: character references break it; the span must borrow the slice.
- Reordering the syllable heuristic's alternatives is not a meaningful mutation (audit 005).
- A float witness exactly on a rounding tie (59.635 → "59.63" or "59.64"); pick counts away from ties for rendered output.
