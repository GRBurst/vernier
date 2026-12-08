# Plan — spec 001 M7 (delta 001): Aggregate choice, run level and `check` summaries

Tier: `spec-delta`. Spec: [history/delta-001-document-worst-case.md](history/delta-001-document-worst-case.md), section *M7 — Aggregate choice, run level and `check` summaries* (criteria 1–10), its Definitions *Worst unit and 90th percentile of a metric* (the p90 half) and *Run metrics*, the MODIFIED block *Intro example*, and M7's *Implementation Details* (README, the intro re-run, the rewritten multi-file `analyze` tests). M6 is implemented ([plan-M6.md](plan-M6.md)); M7 reuses its types: `worst::{Harder, Worst, worse, worst, MetricWorst, PassageWorsts, SentenceWorsts, passage_worsts, sentence_worsts}`, `passage::{passage_bounds, Passage, passages}`, `summary::{FileSummary, Span, PassiveVoice, rows, layout, render, METRICS}`, `json` (`schema_version` 2), `testing::{markdown_document, any_file_analysis, any_file_summary, FixtureParser, EXAMPLE_*, PASSIVE_*, ProjectedRoots, EveryTooLong}`.
Gate record: [gates.md](gates.md), *Delta 001 — Spec-Approval — 2026-12-08* (PASSED with three conditions to confirm; condition 3 is this milestone: `--aggregate` offers `worst|p90`, no `mean`, and the p90 row names a position), *Review pass 5* (FAILED, its repairs unreviewed).
Evidence, reproduced on 2026-12-08 with today's binary (`target/debug/vernier` at 0d1c989; scratch in `.sdd/m7-plan/`):
- `analyze tests/fixtures/long.md tests/fixtures/passages.md` prints M6 criteria 9 and 10's tables unchanged. Their JSON counts sum to 7 prose spans, 164 words, 18 sentences, 250 syllables, 20 complex words, 10 nominalizations; the whole-run scores of those sums are FRE 68.623808 → `68.62`, FKGL 5.951138 → `5.95`, Fog 8.522493 → `8.52`, ASL 9.111111 → `9.11`, ratio 0.060976 → `0.061 (10 of 164 words)`. The delta's run block (criterion 8) equals M6's `layout()` rule over these cells byte for byte (`.sdd/m7-plan/layout.py`).
- Sentence lengths (`check --format compact --max-sentence-len 0`): passages.md `[6,5,9,11,6,8,8,6,9,6,6,6,30,4,7]` at 3:1, 3:25, 3:44, 3:82, 3:123, 5:1, 5:107, 5:198, 7:1, 7:38, 7:69, 7:98, 9:1, 11:1, 11:21; long.md `[3,30,4]` at 3:1, 3:20, 5:1; nominal.md `[14]` at 1:1; sample.md `[13,7,3,3]`; plain.txt `[5,3]`. passages.md's p90 is rank ⌈9·15/10⌉ = 14 of the sorted lengths → 11, first at 3:82; criterion 9's table equals the layout of those cells byte for byte. Pooled long.md + passages.md (18 values) the p90 is rank 17 → 30, first at long.md:3:20.
- `check long.md passages.md` prints the two diagnostics, each followed by one empty line. `check --model-path ../../m3b-spike/models/rbeg-onnx docs/architecture.md`, run in `.sdd/m7-plan/intro/` on a file of 41 empty lines and then the M3a sentence, prints the intro example's diagnostic byte for byte (exit 1, 3.8 s debug build).
- A scratch crate on the locked serde 1.0.229, serde_json 1.0.151 and clap 4.6.7 (`.sdd/m7-plan/flat/`): `#[serde(flatten)]` of an externally tagged enum's newtype variant writes `"p90": …` or `"whole_run": …` in place, and a flattened generic struct adds `"path"`; clap's `ValueEnum` on `enum Aggregate { Worst, P90 }` names the values `worst` and `p90`; `analyze -h` shows `[default: worst] [possible values: worst, p90]`, `analyze --help` lists both; `check --aggregate worst a.md` fails with `ErrorKind::UnknownArgument`.

No criterion is changed by this plan. A technical fact that contradicts the delta halts the task (PROCESS phase 4): audit, question to the coordinator, never a silent adaptation.
Audit rules applied: 005 and 011 (every plant names an input on which the mutant differs and that its check reaches, 3/3 for properties), 026 (preconditions filter in the strategy, not `prop_assume!`), 027 (section *Audit 027 checks*), 028 (≤ 5 staged files per commit; plan ticks only in T16), 029 (every format a criterion names has a red CLI test; an integration test uses only what is visible outside `cfg(test)`; snippets pass clippy and rustc's dead-code check).
Repaired on 2026-12-08 after its fresh-context review (`.sdd/m7-plan-review/findings.md`, B1–B3, N1–N9; audit 029).

## Motivation

M6 reports, per file, the worst passage or sentence of each metric. M7 completes delta 001: `analyze --aggregate p90` shows each metric's 90th percentile (the value at the hard-side 90 % rank, with its unit's position) in place of the worst value; a run of two or more files gets a run level, worst or p90 over the units of all files and whole-run values from the summed counts, as a run block in the table and as `run` in JSON; and `check`'s text names, after each flagged file's diagnostics and at the end of the run, the worst value of every rule broken. `check`'s compact output and its exit codes do not change; JSON keeps `schema_version` 2.

## Approach

- **`src/worst.rs`**: `Ranked` (a total order on values: `f64::total_cmp`, `usize::cmp`); `p90`; `Aggregate { Worst, P90 }` with `of` (dispatch), `label` (`worst`/`p90`) and clap's `ValueEnum`. `passage_worsts`/`sentence_worsts` gain an `aggregate`; their bodies move into `passage_aggregates`/`sentence_aggregates`, which take units paired with a location `L`, so a run pools the units of several files with `L` = file path + span.
- **`src/summary.rs`**: `summarize(.., aggregate)`; `FileSummary` gains `aggregate` and becomes `Summary<Span>`; the header names the aggregate; `LocatedUnits` + `locate_units` (every sentence and passage of a file located once); `RunSpan`, `RunFile`, `RunSummary`, `summarize_run` (`None` below two files); `run_rows`, `render_run`.
- **`src/json.rs`**: `document(aggregate, files, run)`: top-level `aggregate` and `run`; each metric's value key is `worst` or `p90`; run metrics carry `path` and `whole_run`.
- **`src/verdict.rs`** (new, pure): `Rule`, `broken_rules`, `file_line`, `run_line`.
- **`src/cli.rs`**: `Command::Analyze(AnalyzeArgs)` = the shared `Args` + `--aggregate`; `check` keeps `Args`, so clap refuses `--aggregate` there.
- **`src/main.rs`**: `Mode::Analyze(Aggregate)`; `Report` keeps its `analysis` and `units`; after the last file: the run block (`analyze`, text and compact), the run line (`check`, text), `run` in JSON; after each file's diagnostics, its file line (`check`, text).
- **`tests/model.rs`**: the spec's intro example, re-run with the model (model-gated).

## Decisions made

| Choice | Rationale | Rejected |
| :--- | :--- | :--- |
| p90 sorts values through `Ranked` (`f64::total_cmp`, `usize::cmp`) and finds its unit as the first candidate whose value compares `Equal` | the Implementation Details' total order; values stay their own type (sentence length stays an integer in JSON) | `partial_cmp().unwrap_or(Equal)` — an arbitrary fallback (§7); converting every value to `f64` — JSON would write `30.0` |
| `Aggregate` lives in `worst.rs` and derives clap's `ValueEnum`; `label()` is the header and the JSON key | one enum names the flag value, the header and the key; a derive adds no I/O to the core; verified on the locked clap (`p90`) | a second enum in `cli.rs` with a `From` — two names for one concept |
| The aggregate is a parameter of `passage_worsts`, `sentence_worsts` and `summarize` | M6's review removed test-only API (L1); one function per question | `summarize_as(.., aggregate)` beside `summarize` — `summarize` would serve only tests |
| `FileSummary.aggregate`: the summary says which values it holds; `render` reads it for the header and each JSON metrics object for its key | a p90 summary cannot be printed under `worst`; `render`'s signature stays | `render(path, s, aggregate)` — caller and summary can disagree. The document's top-level `aggregate` and `summarize_run`'s are parameters (an empty run has no summary to read it from); `main` passes the one value of `Mode::Analyze(a)` to all (review N8: the duplication is kept as decided; P10 draws them independently) |
| Names kept: `MetricWorst`, `PassageWorsts`, `SentenceWorsts`, `worst_passages`, `worst_sentences` hold the p90 under `--aggregate p90` (doc comments say so) | the default and `check` stay worst; a rename is a separate refactor | renaming to *aggregate* across 6 files and ~60 tests inside this milestone (recorded as friction for the retro) |
| `passage_aggregates`/`sentence_aggregates` over `&[(L, &unit)]` with a generic location `L`; the file functions call them with `L = Range<usize>`, the run with `L = RunSpan` | one candidate rule for files and runs; a passage never crosses files because each file's passages are made from its own sentences before pooling | a second, run-only fold; folding `FileSummary` worsts for `worst` and pooling only for `p90` — two paths. Pooling gives the fold of the files' worsts by M6's monoid law; P11 and P20 state both equalities of criterion 3 |
| Every sentence and passage of a file is located once, in `examine` (`locate_units`, its error → `ExamineError::Locate`) | the run is then infallible, and a file with a sentence that cannot be located is not reported: *Run metrics* taken literally | locating the run's winners at the end from the sources — a `PositionError` there would hit a file already printed |
| `RunSpan<'a> { path: &'a str, span: Span }` carries the path as the diagnostics show it | the renderer needs no lookup | `InFile { file: usize }` — `paths.get(i)` is an `Option` with no meaning |
| `summarize_run` returns `None` below two reported files | the run block, the run line and `run: null` key on one value | each caller counting files |
| `Summary<L>` generic, `type FileSummary = Summary<Span>`, `RunSummary { files, metrics: Summary<RunSpan> }` | one cells function and one JSON shape serve file and run; the alias keeps every `FileSummary { .. }` literal compiling | a separate run struct with copied fields |
| Run counts from the files' summaries (M1 `spans`, `words`; `counts`, `nominalizations`, `passive_voice`, `parsed_sentences`); whole-run MDD from the summed `analysis.dependency_distance` | *Run metrics*: sums of the files' counts, the whole-file formula over summed counts; MDD pooled, never averaged | `totals.words` for `<W> words` — M1's count is the line's |
| `check`'s parts read the table's own cells: `rows(&summary)` for a file, `run_rows(&run)` for the run | criterion 6 requires analyze's value and position; equal by construction, and P24/P25 state it | formatting the values a second time in `verdict.rs` |
| A rule is broken when some sentence carries its flag (`broken_rules(&FileAnalysis)`, typed `Rule`, exhaustive matches) | criterion 6's definition; P23 also states ⇔ worst value above the maximum (the delta's *Why*) | matching `FlagMessage.name` strings |
| `run_line(&run, &[&FileAnalysis], &t)` takes the reported files' analyses and forms the union of their broken rules itself | the union is then pure and P25 states it (review N4); `main` only passes every report's analysis | `run_line(&run, &union, &t)` with the union built in `main` — no property sees a wrong union |
| `verdict.rs`, a new pure module | the lines are a function of summaries and thresholds; properties reach them | `diagnostic.rs` (per sentence, 1128 lines); `main.rs` (shell, no properties) |
| JSON keys through `#[serde(flatten)]` of `ValueJson::{Worst, P90}`, `WholeJson::{File, Run}` (`Run` added in T12, where it is first built: rustc's `dead_code` denies it in T11, review N2) and a start struct per place | key presence by type, as M6 decided; verified on the locked serde | `skip_serializing_if` (drops a `null` key); `serde_json::Value` maps (the schema leaves the types) |
| The CLI exact tests compose stdout from the binary's single-file output (pinned by M6 criteria 9 and 10) and the library's `render_text`, plus the delta's literal lines | no second copy of the M6 tables or of an annotated diagnostic | pasting 30 table lines again |
| The intro example is a model-gated test that writes `docs/architecture.md` (41 empty lines, then `tests/fixtures/example.md`, M6's fixture of exactly the M3a sentence and `\n`) under `CARGO_TARGET_TMPDIR` and runs from there (`EXAMPLE_TEXT` is `cfg(test)` in the library, invisible to `tests/model.rs`; review B3) | the relative path shows as `docs/architecture.md`; no fixture of empty lines | a by-hand run only |

## Gate (CONSTITUTION + ENGINEERING)

| Principle | Result |
| :--- | :--- |
| A2 specs are contracts | PASS — no criterion changed. Tests changed as the delta's change, listed in their tasks: T5 the JSON oracle's value key (criterion 2), T10 the three multi-file `analyze` tests (criterion 5, named by the Implementation Details). Every other changed test changes call shape only, listed per task |
| A3 ≤ 5 files per task | PASS — max 5 (T3, T6, T16; T3 and T6 marked "ticks deferred"); plan ticks only in T16 (audit 028) |
| A4 properties over constants | PASS — P1–P25; literals only where the literal is the criterion: the criterion 8, 9 and 10 outputs, the c6/c7 example lines, the key names, the intro example |
| A6 seams | PASS — `L` of `*_aggregates` and `Summary<L>` are the seams the run uses; no BACKLOG 12 (rows per sentence) |
| B4 hermetic | PASS with friction — no new dependency; `devenv shell` is denied in the agent sandbox, so gates run with the devenv toolchain already on `PATH` (Commands) |
| D5 one session | RISK — 16 tasks; a cut point after T6 (see Tasks) |
| D9 complexity ≤ 10, no `unsafe` | PASS — one helper per row kind as in M6; `write_all`'s new branch goes into `print_run`; `summarize_run` built from small sum helpers |
| D10 §5 newtypes / value objects | PASS — `Aggregate`, `Rule`, `RunSpan`, `LocatedUnits`, `Summary` derive structural equality |
| D10 §6 pure core | PASS — `worst`, `summary`, `json`, `verdict` pure; `main` reads, calls and writes |
| D10 §7 outcomes | PASS — `Option<Worst>` for p90, `Option<RunSummary>` below two files, `Option<String>` for a line without a broken rule; exhaustive matches on `Aggregate`, `Rule`, `Flag`, `SyntacticFlag`, `MetricWorst`; no new error type |
| D10 §8 banned constructs | PASS — no `unwrap`/`expect`/`panic!` outside tests; test helpers that unwrap carry `#[allow(clippy::unwrap_used)]` + `// why:` (audit 003) |
| Engineering §2 new dependency | N/A — none (clap and serde are present) |
| Licenses | N/A — no new data or dependency |
| Phase 2 human gates | VIOLATION — delta 001: review pass 5 FAILED and its repairs are unreviewed; Comprehension is not recorded; Spec-Approval PASSED with three conditions to confirm, and condition 3 is what M7 builds. The user directed implementation ("approve with my answers and implement", 2026-12-08) |

Complexity tracking: the gate VIOLATION is the only one; need: the user's direction to implement; simpler alternative rejected: wait for a sixth review and Comprehension. If the user overrules condition 3, M7's `--aggregate` becomes a later delta.

## Files to read first

`docs/ENGINEERING.md`; audits 003, 005, 011, 013, 026, 027, 028; the delta (M7, Definitions *Worst unit and 90th percentile*, *Run metrics*, the intro MODIFIED block); this plan; [plan-M6.md](plan-M6.md) (its properties P7–P23 are reused by name below as "M6 Pn"); `src/worst.rs`, `src/passage.rs`, `src/summary.rs`, `src/json.rs`, `src/main.rs`, `src/cli.rs`, `src/analysis.rs` (`Flag`, `SyntacticFlag`, `Thresholds`, `FileAnalysis`, `syntactic_flags`), `src/diagnostic.rs` (`render_text`, the `max` formats), `src/testing.rs`, `tests/cli.rs`, `tests/positions.rs`, `tests/model.rs`.

## Commands

```sh
export CARGO_HOME=$DEVENV_STATE/cargo        # audit 002
just verify                                  # spec-check, fmt, clippy -D warnings, cargo test
cargo test --lib worst                       # one module while red
git diff --cached --name-only | wc -l        # before each commit: ≤ 5 (audit 028)
VERNIER_TEST_MODEL=$PWD/.sdd/m3b-spike/models/rbeg-onnx cargo test --release --test model   # T15; ORT_DYLIB_PATH is set
```

`devenv shell` is denied in the agent sandbox; the sandbox already runs inside devenv's environment (`DEVENV_STATE`, `ORT_DYLIB_PATH`; `just` and `cargo` on `PATH` are the pinned nix ones). Never a global cargo config (B4). Scratch goes to `.sdd/m7/` (audit 001). Commits: `git -c commit.gpgsign=false commit` (D13); the pre-commit hook runs `just verify`. For a plant run, move `proptest-regressions/` and `tests/*.proptest-regressions` aside and restore them before the commit (M6 N6); a seed is committed only for a real find.

## Type checking strategy

`rustc` + `clippy -D warnings` (`just lint`) after every GREEN. Expected rejections, each the signal to update the callers the task lists:
- a `passage_worsts(f)`/`sentence_worsts(f)` without its `aggregate` (T2), a `summarize(..)` without it (T3), a `document(..)` without `aggregate` (T5) or `run` (T12), `examine(..)` without it (T6);
- a `FileSummary { .. }` literal without `aggregate` (T4);
- `Command::Analyze(args) | Command::Check(args)` binding two types (T6);
- `p90`/`Aggregate::of` on a value type without `Ranked` (T1, T2);
- a `match` on `Aggregate`, `Rule`, `Flag` or `SyntacticFlag` missing a variant.

## Testing strategy

| Layer | Covers | Needs |
| :--- | :--- | :--- |
| Unit `worst` (p90, T1) | c1 rank laws: P1–P6, W1 | `proptest`; a new local `long_candidates` (0..=40 values; small sets for ties, wide ranges for distinct values) |
| Unit `worst` (file, T2) | c1 per metric: P7, W2, W2b | M6's oracles in `worst.rs` (`scores`, `parsed_sentences`, `first_greatest`, `absence`); `markdown_document`, `any_file_analysis` |
| Unit `worst` (run, T7) | c3 core: P11–P14, W6 | `any_file_analysis`; local `files()` (0..=4 files, a repeated file in ¼ of runs) |
| Unit `summary` | P8 (T3), P9 (T4), P15 (T8), P16–P20 (T9), P21 (T10), W3, W4, W7, W8 | `markdown_document`; `testing::source_for` (T8), `testing::any_run` (T9) |
| Unit `json` | c2/c4: P10 (T5), P22 (T12), W5 | `any_file_summary` (draws `aggregate` from T4), `any_run` |
| Unit `cli` | c2 flag, default, refusal, help | `Cli::try_parse_from`, `Cli::command()` |
| Unit `verdict` | c6/c7: P23–P25, W11 | local `with_flags`, `any_thresholds`; `any_run`, `source_for`, `FixtureParser` + `EXAMPLE_CONLLU` |
| Integration `tests/cli.rs` | c2 refusal and p90 table (c9), c5/c8 run block, c4 JSON run, c6/c7/c8/c10 `check` lines; the rewritten multi-file `analyze` tests | fixtures `long.md`, `passages.md`, `nominal.md`, `sample.md`, `plain.txt`; `vernier_in_the_crate` |
| Integration `tests/positions.rs` | unchanged law (M5 c6); call shape only | — |
| Integration `tests/model.rs` | the intro example (Implementation Details) | `VERNIER_TEST_MODEL`, `ORT_DYLIB_PATH` |
| By hand | the run block and p90 on real prose; colour unaffected | see *Coverage gap* |

## Properties

Notation: `c` a candidate list `[Worst { value, unit }]`, `n = |c|`, `≤` the total order of `Ranked`; `r(h, n)` = ⌈9n/10⌉ for `Harder::Higher`, ⌈n/10⌉ for `Harder::Lower` (oracle: the smallest `r` with `10·r ≥ 9·n`, resp. `10·r ≥ n`, found by counting up from 0, not the code's `div_ceil`; W1 pins literal ranks). `C_m(f)` the candidate list of metric `m` in file `f` as M6 P10 (passages) and M6 P14 (sentences) state it, each with its unit's source range. A file's `p90` value under a metric is `p90(h_m, C_m(f))`. Generators: `long_candidates` draws `n ∈ 0..=40` (`n ≥ 11` in about 3 of 4 lists) with values from `{0,1,2,3}` (ties), `0..1000` (mostly distinct), `{0.0, 0.5, 1.0}` or `-50.0..120.0`, units their indices. `files()` = `vec(any_file_analysis(), 0..=4)`, in ¼ of the runs its first file repeated. `any_run()` (T9) = `vec((path, source, analysis), 0..=4)`: `any_file_analysis` with `source_for(&analysis)` and paths `f0.md`, `f1.md`, …, or `markdown_document` analyzed (each half of the runs). `source_for(f)` = `"a"` repeated to the last sentence's end (every offset a character boundary).

**p90 of candidates (c1, T1)**
- **P1 existence:** `p90(h, c) = None ⇔ n = 0`.
- **P2 member, first:** its value is some `c_i.value`, and its unit is the unit of the first `c_i` whose value compares `Equal`.
- **P3 rank:** with `v` its value: `#{i | c_i.value ≤ v} ≥ r(h, n)` and `#{i | c_i.value < v} < r(h, n)`.
- **P4 no harder than the worst:** `¬ h.is_strictly_harder(v, worst(h, c).value)`.
- **P5 small lists:** `(h = Higher ∧ n ≤ 9) ∨ (h = Lower ∧ n ≤ 10) ⇒ p90(h, c) = worst(h, c)` (value and unit).
- **P6 dispatch:** `Aggregate::Worst.of(h, c) = worst(h, c)`, `Aggregate::P90.of(h, c) = p90(h, c)`.

**File p90 (c1, T2)**, ∀ `f` ∈ `markdown_document` analyzed and `any_file_analysis`, ∀ metric `m`:
- **P7:** the variant of `m` under `P90` equals its variant under `Worst` (same `Absent` reason, `NoCandidate`, or `Found`); when `Found`, its value is `p90(h_m, C_m(f))`'s (the ratio: the passage count whose ratio it is) and its `at` is the range of the first candidate with that value — `None` for a value 0 of subordinate clauses or a ratio of 0.

**Summary (T3, T4)**
- **P8 values follow the aggregate (T3):** ∀ `d`, `a ∈ {Worst, P90}`: `summarize(d, md, &f, a)?`'s `worst_passages`/`worst_sentences` are `passage_worsts(&f, a)`/`sentence_worsts(&f, a)` with each range turned into `Span { start, end }` by `LineIndex` (M6 P19's positions).
- **P9 header (T4):** ∀ `s ∈ any_file_summary()`: the second line of `render(p, &s)` splits into `["metric", s.aggregate.label(), "at", "whole file"]`; ∀ `d`, `a`: `summarize(d, md, &f, a)?.aggregate = a`.

**JSON (T5)**
- **P10 value key:** ∀ `s ∈ any_file_summary()`, `a`: the document `document(a, [s])` has `"aggregate": a.label()`; each of the nine metric objects has M6 P22's keys with `worst` replaced by `s.aggregate.label()`, holding M6 P22's value; nothing else changes (M6 P22, P23 hold with that key).

**Run core (c3, T7)**, ∀ `F = [f_0..f_k] ∈ files()` (and `markdown_document` runs for the passage metrics), units of `f_i` located by `(i, range)`, `pool(F)` their concatenation in file order:
- **P11 worst = fold:** for each metric, `found(*_aggregates(pool(F), Worst))` = `fold_i worse(h_m, acc, found(m's worst of f_i) tagged i)` from `None` (the harder wins, the earlier file on a tie, `None` the identity), as `(value, at)` pairs; and it equals `worst(h_m, ∪_i C_m(f_i))`.
- **P12 p90 = pooled:** `found(*_aggregates(pool(F), P90))` value = `p90(h_m, C_m(f_0) ++ … ++ C_m(f_k))`'s, `at` its first pooled candidate's (with P7's `None` rule).
- **P13 run absences:** M6 P12 and P15 over the union: `Absent(NoSentences)` (scores, length) and `Absent(NoWords)` (ratio) ⇔ no file has a sentence; `Absent(NoParse)` ⇔ no sentence of any file parsed; MDD `Absent(NoContentDependency)` ⇔ parsed but none with a content dependency; center-embedding `NoCandidate` ⇔ parsed but none with one.
- **P14 one file:** `*_aggregates(pool([f]), a)` = `*_worsts(&f, a)` with every `at` tagged `(0, at)`, for both aggregates.

**Located units (T8)**
- **P15:** ∀ `d` and ∀ synthetic `f` with `source_for(f)`: `locate_units(src, &f)?.sentences[i] = Span(pos(s_i.start), pos(s_i.end))` for every `i`, its length `|f.sentences|`; `.passages` = `passages(&f.sentences)` in order, each with the `Span` of its `source_range`; a range past the end of the source gives `Err(OutOfBounds)`.

**Run summary (c3, T9)**, ∀ `R ∈ any_run()`, `a`, with `S_i = summarize(src_i, fmt, &f_i, a)?`, `U_i = locate_units(src_i, &f_i)?`, `run = summarize_run(&[RunFile { path_i, &f_i, &S_i, &U_i }], a)`:
- **P16:** `run = None ⇔ |R| < 2`.
- **P17 sums:** `run.files = |R|`; `spans`, `words`, every field of `counts`, both fields of `nominalizations`, and `parsed_sentences` are `Σ_i` of `S_i`'s.
- **P18 passives:** `run.passive_voice = None ⇔ ∀ i: S_i.passive_voice = None`; else `passives` and `sentences_with_passive` are the sums over the files where present.
- **P19 whole run:** `readability = readability(Σ_i S_i.counts)` (exact); `mean_dependency_distance = Err(NoParse) ⇔ Σ_i S_i.parsed_sentences = 0`, else `(Σ_i f_i.dependency_distance).mean()` or `Err(NoContentDependency)` (exact).
- **P20 located with the path:** under `Worst`, each metric's run `Found { value, at }` = `fold_i worse(h_m, ·, S_i's Found { value, at } with at ↦ RunSpan { path_i, at })` (the run agrees with the file tables); under both aggregates every passage metric's `at` is `RunSpan { path_i, s }` with `s` among `U_i.passages`' spans (a passage never crosses files) and every sentence metric's among `U_i.sentences`.

**Run block (c5, T10)**
- **P21:** ∀ `R`, `a`: `render_run(&run)` = `run: {files} files, {spans} prose spans, {words} words` + `layout([["metric", a.label(), "at", "whole run"]] ++ run_rows(&run))`; `run_rows` has M6 P20's 13 rows (labels, count rows `[label, -, -, Σ]`, value formats), `at` written `PATH:LINE:COL` or `-`; under `Worst`, each metric row's value cell equals the value cell of the same row in `rows(&S_i)` for the file `i` its unit lies in, and its `at` is `path_i:` + that row's `at`. A row whose `at` is `-` names no file (an absence, `none`, or a `Found` 0 of the ratio or clauses): it is M6 P20's format of the run's own value, and a `Found` 0 reads as every file's `Found` 0 of that row does (`0.000`, `0`) (review N7).

**JSON run (c4, T12)**
- **P22:** ∀ `R`, `a`: `run` is `null` ⇔ `|R| < 2`; else `{files, metrics}` with `files = |R|` and `metrics` holding the 18 keys of M6 P22, each metric object shaped as P10's with `whole_run` in place of `whole_file` and `path` beside `line` and `column` (`null` exactly when `line` is), holding `run.metrics`' values.

**`check`'s lines (c6, c7; T13, T14)**, `t ∈ any_thresholds()` (`max_sentence_len ∈ 0..=40`, `max_mdd ∈ {0.5, 1.25, 2.5, 3.0, 6.0}`, `max_tree_depth ∈ 0..=6`, `max_clauses ∈ 0..=3`), `with_flags(f, t)` = `f` with every sentence's `flags` and parsed `syntax.flags` recomputed from `t` (`LongSentence` iff words > max; `analysis::syntactic_flags`):
- **P23 broken rules:** `broken_rules(&f)` = the rules of `Rule::ALL`, in that order, whose flag some sentence carries; and `r ∈ broken_rules(&f)` ⇔ `r`'s metric's worst is `Found` with value > its maximum (center-embedding: `Found`).
- **P24 file line:** `file_line(p, &S, &broken, &t) = None ⇔ broken = []`; else `p: ` + parts joined `; `, part `r` = `worst {row[0]} {row[1]} at {row[2]}` + ` (max {m_r})` (none for center-embedding), with `row = rows(&S)[r's row]` (analyze's cells) and `m_r` as the diagnostic writes it (`{}`; MDD `{:.2}`).
- **P25 run line:** ∀ `R` with `|R| ≥ 2`: `run_line(&run, &[&f_0, …, &f_k], &t) = None ⇔ U = []`, `U` = the union of the files' `broken_rules` in `Rule::ALL` order, formed inside `run_line` (review N4); else `run: ` + parts as P24 over `run_rows(&run)`; each part's value and `at` are those of the earliest file holding the run's worst (the fold of the files' parts).

## Witnesses

- **W1 (T1):** passages.md's lengths `[6,5,9,11,6,8,8,6,9,6,6,6,30,4,7]`, `Higher`: p90 `11`, unit 3 (worst `30`, unit 12); values `0..=10`: `Higher` p90 `9` (rank 10), `Lower` `1` (rank 2); `Lower [3.0, 1.0]` → `1.0`; `Higher [1, 1]` → unit 0; `[]` → `None`.
- **W2 (T2):** passages.md under `P90`: sentence length `Found { 11, at: range of "The dog ran to us and we gave it a bone." }`; the four passage metrics equal their worst (5 passages ≤ 9); long.md under `P90` equals its worst everywhere (3 sentences, 1 passage).
- **W2b (T2):** a `FileAnalysis` literal of 25 sentences of 10 words, sentence `i` with `10 + i` syllables (consistent totals, as `any_file_analysis` builds them): 16 passages of 10 sentences, no coverage passage; its `P90` FKGL differs from its worst FKGL and equals the oracle's. It is plant 6's deterministic witness: `any_file_analysis` never reaches 11 passages (at most 10), `markdown_document` does in about 21.5 % of documents (review, *Checked and fine* 3).
- **W3 (T3):** `summarize(passages.md, md, &f, P90)`: sentence length `Found { 11, at.start 3:82 }`; FKGL `7.66…` at 3:82–11:20 as under `Worst`.
- **W4 (T4):** `render` of W3's summary: header line `  metric                    p90                      at    whole file`; under `Worst` the M6 header.
- **W5 (T5):** W3's summary in `document(P90, ..)`: `"aggregate": "p90"`, `sentence_length` = `{"p90": 11, "line": 3, "column": 82, "whole_file": 127/15}`; under `Worst`, `"aggregate": "worst"` and M6's objects.
- **W6 (T7):** `[long.md, passages.md]` analyzed, `Worst`: sentence length `Found { 30, at (0, long.md's 3:20 range) }` (passages.md's 9:1 also has 30: the earlier file wins), FKGL at `(1, passages.md's 3:82 range)`, ratio `Found { 10 of 107, at (1, the coverage range) }`; `P90`: sentence length `30` at `(0, 3:20)` (18 values, rank 17); passage metrics as `Worst` (6 passages). Two files of lengths `1..=6` and `7..=12`: `P90` sentence length `11` (rank 11 of 12); the worse of the two files' p90s would be `12`.
- **W7 (T8):** passages.md: 15 sentence spans starting at Evidence's positions; 5 passages starting 3:1, 3:25, 3:44, 3:82, 3:82; the sliding passage from 3:82 ends at 11:20, the coverage passage at 11:59.
- **W8 (T9):** `[long.md, passages.md]`, `Worst`: `files 2`, spans 7, words 164, counts 18/250/20, `readability(Σ)` (`68.62`, `5.95`, `8.52`, `9.11` rounded), nominalizations `10 of 164`, MDD `Err(NoParse)`, passive voice `None`, parsed 0; FKGL at `RunSpan { "passages.md", 3:82–11:20 }`, sentence length `30` at `RunSpan { "long.md", 3:20 }`.
- **W9 (T10, c8):** the delta's run block after the two tables, byte for byte.
- **W10 (T12):** `analyze --format json long.md passages.md`: `run.files` 2, `run.metrics.sentence_length` = `{"worst": 30, "path": <long.md as given>, "line": 3, "column": 20, "whole_run": 164/18}`, `run.metrics.flesch_kincaid_grade.path` = passages.md as given, `end_line` 11, `end_column` 20; with `--aggregate p90` the same object keyed `p90` (`30` at long.md:3:20); `check --format json long.md`: `run` `null`, `aggregate` `"worst"`.
- **W11 (T13):** long.md, default thresholds → `long.md: worst sentence length 30 at 3:20 (max 25)`; `EXAMPLE_TEXT` parsed by `FixtureParser` from `EXAMPLE_CONLLU`, default thresholds → `f.md: worst center-embedding 8 at 1:1`; with `{max_sentence_len 10, max_mdd 2.0, max_tree_depth 3, max_clauses 0}` → `f.md: worst sentence length 13 at 1:1 (max 10); worst mean dependency distance 2.67 at 1:1 (max 2.00); worst tree depth 4 at 1:1 (max 3); worst subordinate clauses 1 at 1:1 (max 0); worst center-embedding 8 at 1:1`; sample.md, default → `None`.
- **c8, c9, c10:** the delta's outputs byte for byte (c9 in T6; c8 `analyze` in T10, `check` in T14; c10 in T14); stderr M3b criterion 5's notice.
- **Intro (T15):** on `docs/architecture.md` = 41 `\n` + `tests/fixtures/example.md`, the delta's intro example output with the model: the diagnostic, an empty line, `docs/architecture.md: worst center-embedding 8 at 42:1`, an empty line; exit 1.

## Scenario coverage

| Delta M7 criterion | Check |
| :--- | :--- |
| 1 p90 and its unit; none without candidate; no range for 0 clauses/ratio; = a candidate, ≤ worst, = worst for ≤ 9 (FRE ≤ 10), rank laws | P1–P6, W1 (T1); P7, W2, W2b (T2) |
| 2 `--aggregate worst\|p90`, default and help; M6 c4–c8 and c4–c5 for p90 with `p90` as header and key; `check` refuses | P7 (c4, c5), P8 (c6), P9, W4 (c8 header), P10, W5 (c7 key) (T2–T5); `cli` unit tests and `check_refuses_the_aggregate_option`, c9 exact (T6); P21/P22 under `P90` (T10, T12) |
| 3 run worst = fold = pooled worst with the path; run p90 pooled; whole-run formulas; counts and absent counts | P11–P14, W6 (T7); P16–P20, W8 (T9) |
| 4 JSON `aggregate`, `run` (`null` below two files; `files`, `metrics`, `whole_run`, `path`), `schema_version` 2 | P10, W5 (T5); P22, W10, `analyze_json_holds_the_run_of_two_files`, `check_json_holds_the_run_of_two_files` (`check --format json long.md sample.md`: `run.files` 2, `aggregate` `worst`; analyze and check alike, review N5) (T12) |
| 5 run block after the last table, in `text` or `compact`; none for one file | P21 (T10); c8 `analyze` exact (T10); `analyze_prints_the_run_block_in_compact_too` (T10: long.md + passages.md, compact stdout = text stdout, review B2); `analyze_prints_the_long_fixtures_table_exactly`, `an_unreadable_file_does_not_hide_the_others` (existing, one reported file) |
| 6 file line after a flagged file's diagnostics; parts, order, formats; empty line; none without a diagnostic; = analyze's value and position | P23, P24, W11 (T13); `check_names_the_worst_broken_rule_after_the_diagnostics` (T13); `check_on_sample_exits_0` (existing) |
| 7 run line last, for ≥ 2 reported files with a file line; run worst with `PATH:LINE:COL` | P25 (T14); c8 `check`, c10 exact, `check_prints_no_run_line_without_a_file_line`, `check_prints_no_run_line_for_one_reported_file` (T14) |
| 8 two fixtures: `analyze` run block exact; `check` lines | `analyze_prints_the_run_block_of_two_files_exactly` (T10); `check_prints_each_files_line_and_the_run_line` (T14) |
| 9 passages.md `--aggregate p90` exact | `analyze_prints_the_passages_fixtures_p90_table_exactly` (T6) |
| 10 long.md + nominal.md `check` exact, exit 1, notice | `check_counts_a_file_without_a_diagnostic_toward_the_run` (T14) |
| Impl. details: README (`--aggregate`, run block, `check` lines) | T6, T10, T14 (diff review); status line T16 |
| Impl. details / MODIFIED intro example: re-run with the model, its date | `the_spec_intro_example_is_vernier_s_output` (T15); T16's HANDOVER records T15's run date, and the fold-back writes "This is the verbatim output of this command (<that date>), run on …" into spec.md (D3 allows only ticks and Status in the approved delta; review B1) |
| Impl. details: multi-file `analyze` tests rewritten as the delta's change | T10 (listed there) |
| `check` compact and exit codes unchanged; `schema_version` 2 | `check_compact_prints_no_file_or_run_line` (T14: `check --format compact long.md nominal.md` stdout = long.md's single compact line, the Non-Goal on `compact`; review N5); `json_is_one_document_for_all_files` and the exit-code tests stay green unchanged (every task) |

## Planted violations (tick when the red was seen)

Each names an input where the mutant differs (audit 005) and must fail 3 of 3 runs when its check is a property (audit 011); otherwise the named witness is the check. Ticks go into this table in T16 (audit 028).

| # | Task | Plant | Must fail (input) | Seen |
| :--- | :--- | :--- | :--- | :--- |
| 1 | T1 | rank `9 * n / 10` (floor) | P3 on values `0..=10` (rank 9 ≠ 10); P1 at `n = 1` (rank 0 → `None`); W1 | [x] |
| 2 | T1 | FRE (`Lower`) ranked as `Higher` | P3, P5 on `Lower [3.0, 1.0]` (`3.0` ≠ `1.0`); W1 | [x] |
| 3 | T1 | the unit is the last candidate with the value | P2 on `[(1, 0), (1, 1)]` (values from `{0,1,2,3}` tie often); W1 `[1, 1]` | [x] |
| 4 | T1 | values sorted descending before taking rank `r` | P3, P5 on `Higher 0..=10` (`1` ≠ `9`) | [x] |
| 5 | T1 | `Aggregate::P90.of` calls `worst` | P6 on `n ≥ 11` distinct values; W1 (`30` ≠ `11`) | [x] |
| 6 | T2 | passage scores ignore the aggregate | W2b (16 passages); P7 on documents with ≥ 11 passages of distinct FKGL | [x] |
| 7 | T2 | sentence metrics ignore the aggregate | W2 (`30` ≠ `11`); P7 on `any_file_analysis` with ≥ 10 sentences | [x] |
| 8 | T2 | under `P90` a clause value 0 keeps its unit | P7 with the "every clause count 0" knob | [x] |
| 9 | T2 | the ratio's p90 taken with `Harder::Lower` | P7 ratio on documents with ≥ 2 passages of different ratios (half the documents hold nominalizations) | [x] |
| 10 | T3 | `summarize` ignores `aggregate` | W3 (`30` ≠ `11`); P8 on documents with ≥ 10 sentences | [x] |
| 11 | T4 | the header always reads `worst` | W4; P9 on summaries drawn with `P90` | [x] |
| 12 | T4 | `summarize` stores `Aggregate::Worst` whatever it computed | P9's second half (`a = P90`); W4 through `summarize` | [x] |
| 13 | T5 | every metric keyed `worst` | P10 on `P90` summaries; W5 | [x] |
| 14 | T5 | top-level `aggregate` always `"worst"` | P10 with `a = P90`; W5 | [x] |
| 15 | T5 | only passage metrics keyed `p90` | P10 key sets (`sentence_length` keeps `worst`); W5 | [x] |
| 16 | T6 | `--aggregate` in the shared `Args` (both commands) | `check_refuses_the_aggregate_option` (exit 1 ≠ 2); `check_refuses_aggregate` (cli unit) | [x] |
| 17 | T6 | default `p90` | `analyze_prints_the_long_fixtures_table_exactly` (header `p90`); `analyze_defaults_to_the_worst` (cli unit) | [x] |
| 18 | T6 | `main` ignores the parsed aggregate | c9 exact (`30  9:1` ≠ `11  3:82`, header) | [x] |
| 19 | T7 | units taken last first (`units.iter().rev()` for `sentence_aggregates`' lengths; the `*_aggregates` receive pooled units, no files: audit 030) | W6 (tie: long.md first); P11 on runs with a repeated file | [x] |
| 20 | T7 | run absences decided by the first unit only (`any_parsed` from `units.first()`; audit 030) | P13 on runs whose first unit is unparsed and a later one parsed without an MDD or center-embedding candidate | [x] |
| 21 | T9 | run p90 = the worse of the files' p90s (`summarize_run` folds the files' summaries' sentence values with `worse` instead of pooling; moved from T7, where no function sees files: audit 030) | W8b two files `1..=6`, `7..=12` through `summarize_run` under `P90` (`12` ≠ `11`); P12 and W6 check `*_aggregates` only | [x] |
| 19b | T9 | `summarize_run` pools the files last first (audit 030) | P20 under `Worst` (the earlier file on a tie) | [x] |
| 22 | T8 | a passage span ends where its first sentence ends | P15 on any passage of ≥ 2 sentences; W7 (11:59) | [x] |
| 23 | T8 | a sentence span ends at its start | P15 on any sentence | [x] |
| 24 | T9 | passages built over all files' sentences together | P20 (a passage across `f0`/`f1` is in no `U_i`); W8 (FKGL) | [x] |
| 25 | T9 | passives absent when absent in any file | P18 on runs mixing modes "no parser" and "all parsed" | [x] |
| 26 | T9 | whole-run MDD the mean of the files' MDDs | P19 on two parsed files with different dependency counts | [x] |
| 27 | T9 | whole-run scores the mean of the files' scores | P19 on most runs; W8 (`68.62`) | [x] |
| 28 | T9 | `summarize_run` returns `Some` for one file | P16 | [x] |
| 29 | T9 | every run unit's path the first file's | P20 on runs whose worst lies in a later file; W8 (FKGL at passages.md) | [x] |
| 30 | T9 | `words` summed from `counts.words` (M2) | P17 on synthetic files (M1 words of `"aaaa"` = 1 ≠ the drawn words) | [x] |
| 31 | T10 | run `at` without the path | P21; c8 exact | [x] |
| 32 | T10 | run header's last cell `whole file` | c8 exact; P21 | [x] |
| 33 | T10 | plant 28 again | `analyze_prints_the_long_fixtures_table_exactly` and `an_unreadable_file_does_not_hide_the_others` (a run block after one table) | [x] |
| 34 | T10 | the run block laid out with the file table's widths | c8 exact (`at` column 31 wide) | [x] |
| 51 | T10 | the run block printed only in `text` (`print_run` matches `(Analyze, Text)`) | `analyze_prints_the_run_block_in_compact_too` (compact stdout lacks the 16 run lines; review B2) | [x] |
| 35 | T12 | `run` an object for one file | P22; W10 `check --format json long.md` | [x] |
| 36 | T12 | run metrics keep `whole_file` | P22 key sets; W10 | [x] |
| 37 | T12 | run `path` `null` although located | P22; W10 | [x] |
| 38 | T12 | file metrics gain `path` too | P10 key sets (M6 P22, P23); W5 | [x] (with the paired type edit `Span`'s start writing a `path`) |
| 52 | T12 | `check`'s JSON `run` always `null` (`print_document` passes `None` for `Check`) | `check_json_holds_the_run_of_two_files` (`null` ≠ `{files: 2, …}`; review N5) | [x] |
| 39 | T13 | parts in first-flagged order | P24 on files whose first flagged sentence breaks a later rule only (any `t`, two flagged sentences) | [x] |
| 40 | T13 | a rule reads the wrong table row (`DeepTree` reads the clauses row) | P24 on files breaking `DeepTree` (parsed sentences with depth > `max_tree_depth`); W11 with its custom thresholds (`worst tree depth 1` ≠ `4`) (review N4: `file_line` receives no sentences, so the plan's first plant 40 was not constructible) | [x] |
| 41 | T13 | MDD maximum written `{}` | W11 (`max 2` ≠ `max 2.00`); P24 with `max_mdd 2.5` | [x] |
| 42 | T13 | center-embedding part with `(max …)` | W11 default `EXAMPLE` | [x] |
| 43 | T13 | no empty line after the file line | `check_names_the_worst_broken_rule_after_the_diagnostics` | [x] |
| 44 | T13 | `Some("path: ")` without a broken rule | P24 (`None ⇔ []`); `check_on_sample_exits_0` (stdout `""`) | [x] |
| 45 | T14 | an empty line after the run line | c10 exact | [x] |
| 46 | T14 | run rules = the last file's (inside `run_line`) | P25 on runs whose files break different rules (the union is formed in `run_line`, review N4); c10 (long, then nominal) | [x] |
| 47 | T14 | run part's position without the path | c10 exact; P25 | [x] |
| 48 | T14 | run line printed without a broken rule (`run: `) | `check_prints_no_run_line_without_a_file_line`; P25 | [x] |
| 49 | T14 | run part's value the first file's worst | P25 on runs whose worst lies in a later file | [x] (written against `run_line`'s signature: the sentence-length cell replaced by `files[0]`'s worst; audit 030) |
| 53 | T14 | the file and run lines printed in `compact` too | `check_compact_prints_no_file_or_run_line` (review N5) | [x] (the run line in `compact`, T14; the file line in `compact`, T16: also red on `check_compact_prints_one_line_per_flagged_sentence`) |
| 50 | T15 | no file line in `check`'s text | the intro test with `VERNIER_TEST_MODEL` (red 3/3) | [x] 3/3 with the model |

## Coverage gap (run by hand)

- The intro example (T15) and every model-backed test need the model and ONNX Runtime; `just verify` skips them without `VERNIER_TEST_MODEL`. Run the `--test model` command once in T15 and once in T16; record both in HANDOVER.
- Whether the p90 and the run's worst point at prose a reader finds hard: by hand, `analyze --aggregate p90 README.md docs/specs/001-vernier/spec.md` and `analyze README.md docs/specs/001-vernier/spec.md` (the run's worst FKGL, Fog and sentence length should sit at spec.md's 142-word sentence, `spec.md:213:3` in the delta's evidence, if the line has not moved); `check README.md docs/specs/001-vernier/spec.md` and read the file and run lines.
- p90 over overlapping passages: the delta's evidence measured its equality with the worst only, not its validity; not a test's job — a by-hand look at the p90 rows.
- Colour: the new lines are plain text; a terminal run with and without `NO_COLOR` shows only the diagnostics coloured (the sandbox has no PTY).
- Rounding of rendered values: the cells are M6's (`{:.N}`), so the gap is M6's; the new run values are checked against literal witnesses away from ties (W8: 68.6238, 8.5225).

## Audit 027 checks

### Dependencies (each exists by the task that uses it)

| Task | Uses | Exists since |
| :--- | :--- | :--- |
| T1 | `Harder`, `Worst`, `worst` (`src/worst.rs`); proptest; local `long_candidates` | M6 T2; this task |
| T2 | M6's worst.rs oracles `scores`, `ratio_law`, `parsed_sentences`, `first_greatest`, `absence`; `markdown_document`, `any_file_analysis`, `analyzed`; `include_str!("../tests/fixtures/passages.md")`; `p90`, `Aggregate` | M6 T1–T4; T1 |
| T3 | `summary`'s `located_passages`, `located_sentences`, `measured`, `markdown_document`; `Aggregate` | M6 T7; T1 |
| T4 | `any_file_summary`, `Aggregate::label` (added here), `render`, `layout` | M6 T8–T9; this task |
| T5 | json's `expected_metrics`, `metrics_law`, `document_of`, `parsed`; `any_file_summary` drawing `aggregate` | M6 T11; T4 |
| T6 | `vernier_in_the_crate`, `NO_MODEL` (`tests/cli.rs`); `Cli::command()`; `Aggregate` + `ValueEnum` (added here) | M6 T9; this task |
| T7 | `any_file_analysis`, `markdown_document`, `analyzed`, M6 oracles (as T2); local `files()` | M6 T4; this task |
| T8 | `LineIndex`, `Span`, `passages`; `testing::source_for` (added here) | M5, M6; this task |
| T9 | `locate_units`, `source_for` (T8); `summarize` (T3); `*_aggregates` (T7); `testing::any_run` (added here) | T3, T7, T8 |
| T10 | `summarize_run`, `RunFile`, `locate_units` (public, for `tests/cli.rs`'s expected run block); `any_run`; M6 P20's `expected` oracle in `summary.rs` (made generic over the `at` writer, assertions unchanged) | T8, T9 |
| T11 | json's M6 tests (evidence only) | M6 T11 |
| T12 | `any_run`, `summarize_run`; P10's oracle (T5) | T5, T9 |
| T13 | `rows`, `FileSummary`; `analysis::syntactic_flags`, `Flag`, `Thresholds`; `FixtureParser`, `EXAMPLE_TEXT`, `EXAMPLE_CONLLU`, `tokens_from_conllu`, `any_file_analysis`, `source_for`; local `with_flags`, `any_thresholds`; `vernier_in_the_crate`; `diagnostic::{diagnostics, render_text, Style}` | M3a, M5, M6, T8; this task |
| T14 | `run_rows`, `RunSummary`, `summarize_run`, `any_run`; `with_flags`, `any_thresholds` (T13) | T9, T10, T13 |
| T15 | `model()`, `vernier` helpers of `tests/model.rs`; `CARGO_TARGET_TMPDIR`; `tests/fixtures/example.md` (read with `include_str!`; not `EXAMPLE_TEXT`, which is `cfg(test)` in the library and invisible to an integration test, review B3) | M3b, M6 T12 |

### Turned-red tests (each listed, or argued green)

| Task | Change | Tests it turns red (all listed under the task) | Argued green |
| :--- | :--- | :--- | :--- |
| T1 | new `Ranked`, `p90`, `Aggregate` | none | additions only |
| T2 | `passage_worsts`, `sentence_worsts` gain `aggregate` | every call in `src/worst.rs`'s test modules (16 calls, lines 415–953 at 0d1c989: `scores`, `ratio_law`, `the_worst_passage_is_the_first_hardest`, `a_file_without_sentences_has_absent_passage_worsts`, `the_passages_fixture_has_its_worst_passages`, `the_long_fixture_is_its_own_worst_passage`, `candidates_law`, `absence_law`, `the_worst_sentence_is_the_first_greatest_candidate`, `sentence_worsts_are_absent_for_their_reasons`, `syntactic_worsts_are_at_parsed_sentences` and the W4 tests through `a_file_too_long_for_the_model_has_no_syntactic_worst`, `the_example_sentence_is_its_own_worst_syntax`, `the_long_fixtures_longest_sentence_is_its_worst`, `a_file_under_100_words_is_its_own_worst_passage` (review N6)); `src/summary.rs` `summarize_takes_the_parse_metrics` (755–756), P19's `sentence_law` (1001) and `passage_law` (1023): `+ Aggregate::Worst`, call shape only | — |
| T3 | `summarize` gains `aggregate` | `src/summary.rs` `unparsed`, `summarize_takes_the_parse_metrics`, `summarize_counts_the_parsed_nominalizations`, `passive_voice_is_absent_when_every_sentence_is_too_long`, `a_parsed_file_without_content_dependency_names_that_reason`, `measured`, `the_long_fixtures_worst_values_are_located`, `a_documents_cells_read_in_their_kinds_format`, `parsed_rows`; `src/json.rs` `measured`, `passives_are_null_when_every_sentence_is_too_long`, `parsed_metrics`; `tests/cli.rs` `unparsed_summary`; `tests/positions.rs` `every_format_points_at_the_sentence_start`: `+ Aggregate::Worst`, call shape only | — |
| T4 | `FileSummary.aggregate`; `HEADER` → `header(aggregate, "whole file")` | `FileSummary` literals in `renders_one_line_per_file`, `renders_counts_and_scores`, `summarize_takes_the_parse_metrics` (its expected literal), `a_ratio_rounds_half_to_even`; `testing::any_file_summary` (draws `aggregate`): `+ aggregate`, values unchanged | `HEADER` is used only by `render`; M6 P20 (`rows`) and P22 (JSON writes `worst` for every summary until T5) do not read `aggregate`; `analyze_prints_a_metrics_table_and_exits_0_on_a_flagged_file` and the exact tables read the `Worst` header |
| T5 | `document(aggregate, files)`; value key by `summary.aggregate` | **the delta's change (criterion 2's JSON key, A2):** json's `passage_metric`, `sentence_metric`, `parse_only_metric`, `expected_metrics` take the key from `s.aggregate.label()`, so `metrics_hold_each_file_metric_in_its_shape`, `a_documents_metrics_hold_its_summary`, `the_document_carries_the_summaries_and_positions` (metrics half) read `p90` for `P90` summaries; call shape: json's `parsed` helper (`parsed_as(a, files)`, `parsed = parsed_as(Worst, ..)`), `tests/positions.rs` (`document(Aggregate::Worst, ..)`) | the fixed JSON witnesses (`the_long_fixtures_fkgl_is_the_illustration`, `the_passages_fixtures_worst_ratio_is_the_coverage_passages`, `a_file_without_a_center_embedding_has_worst_0_and_no_position`, `the_example_sentences_syntax_is_at_1_1`, `passive_voice_counts_its_constructions_and_sentences`, `the_empty_files_keys_are_all_there`) use `Worst` summaries; CLI JSON tests index keys, never compare the top-level key set |
| T6 | `Command::Analyze(AnalyzeArgs)`; `Mode::Analyze(Aggregate)`; `examine(.., aggregate)` | `cli.rs` `args_of` (`Command::Analyze(a) => a.args`); `main.rs` `command_line` (`Mode::Analyze(a.aggregate)`), `examine_parses_each_sentence_once`, `each_too_long_sentence_gets_the_specified_notice`, `a_parse_failure_names_the_sentence_position` (`+ Aggregate::Worst`): call shape only | `main.rs` `args()` matches `Command::Analyze(_)`; `help_or_version_is_clap_s_text`, `a_usage_error_is_clap_s_text_on_stderr` compare the binary with the same `Cli`'s rendering; `max_tree_depth_help_says_edges` reads the flattened argument |
| T7 | internals moved into `*_aggregates` | none | refactor half: M6 P10–P17 and W2–W4 green before and after, unchanged |
| T8 | new `LocatedUnits`, `locate_units`, `source_for` | none | additions only |
| T9 | `FileSummary` becomes `type FileSummary = Summary<Span>` | none | struct literals, field access, `PartialEq`, `Copy` work through the alias; no `impl FileSummary` exists |
| T10 | analyze prints a run block for ≥ 2 reported files; `Report` gains `analysis`, `units` | **the delta's change (criterion 5, named by the Implementation Details, A2):** `tests/cli.rs` `analyze_prints_span_and_word_counts_per_file` (expected = the two files' lines + `expected_run(&[md, txt])`, the library's `render_run(summarize_run(..))`), `analyze_prints_surface_metrics` (`lines.len() = 2 · per_file + 2 + 13`, the per-file slices unchanged), `no_model_prints_one_notice_and_keeps_stdout` (analyze's stdout + the run block; its compact `check` half unchanged) | single-file `analyze` tests; `an_unreadable_file_does_not_hide_the_others` (one reported file); `a_closed_stdout_exits_2_without_a_panic` (the first failed write ends the run); `main.rs` tests run single files and read `Report` fields by name |
| T11 | JSON shapes generic over place and whole key | none | refactor: every json and CLI JSON test green before and after, unchanged |
| T12 | `document(aggregate, files, run)` | json's `parsed_as`, `tests/positions.rs`: `+ None`, call shape only | `a_failed_stderr_write_keeps_the_exit_code`, `a_sentence_that_cannot_be_parsed_exits_2`, `json_exit_codes_follow_the_command` index `files` |
| T13 | `check` text: a file line after a flagged file's diagnostics | none | `check_prints_a_cognitive_overload_diagnostic` (indexed lines, `contains`), `check_underlines_a_hard_wrapped_sentence` (lines 1 and the underline's), `check_shows_every_line_of_a_tall_sentence` (the line holds no ` \|` and does not start with `...`), `check_writes_no_escape_codes_off_a_terminal` (plain text, starts with `warning`), `check_on_sample_exits_0` (no diagnostic), `an_unreadable_file_wins_over_a_flag` (`contains`); compact and JSON unchanged; `tests/model.rs` uses compact and JSON |
| T14 | `check` text: the run line | none | multi-file text `check` runs in tests: `an_unreadable_file_wins_over_a_flag` (one reported file), `a_closed_stdout_exits_2_without_a_panic` (fails at the first write) |
| T15 | none | none | — |

## Snippets

```rust
// src/worst.rs — T1
/// A total order on metric values: equal values sort together, a NaN never panics.
pub trait Ranked: Copy + PartialOrd { fn rank_cmp(&self, other: &Self) -> Ordering; }
impl Ranked for f64 { fn rank_cmp(&self, other: &Self) -> Ordering { self.total_cmp(other) } }
impl Ranked for usize { fn rank_cmp(&self, other: &Self) -> Ordering { self.cmp(other) } }

/// The 90th percentile: the value at rank ⌈9n/10⌉ of the values sorted ascending (`Lower`, Flesch
/// Reading Ease: ⌈n/10⌉, the same tail on the hard side), with the first candidate holding it.
pub fn p90<T: Ranked, U>(harder: Harder, candidates: impl IntoIterator<Item = Worst<T, U>>) -> Option<Worst<T, U>> {
    let all: Vec<Worst<T, U>> = candidates.into_iter().collect();
    let mut values: Vec<T> = all.iter().map(|c| c.value).collect();
    values.sort_by(T::rank_cmp);
    let value = *values.get(p90_rank(harder, values.len()).checked_sub(1)?)?;
    all.into_iter().find(|c| c.value.rank_cmp(&value).is_eq())
}
fn p90_rank(harder: Harder, n: usize) -> usize {
    // the Implementation Details' (9 * n + 9) / 10 and (n + 9) / 10; clippy's manual_div_ceil denies those (review N1)
    match harder { Harder::Higher => (9 * n).div_ceil(10), Harder::Lower => n.div_ceil(10) }
}

/// Which value of a metric's candidates a report shows (delta 001 M7): its worst (the default) or its 90th percentile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]        // + clap::ValueEnum in T6
pub enum Aggregate { Worst, P90 }
impl Aggregate {
    pub fn of<T: Ranked, U>(self, harder: Harder, candidates: impl IntoIterator<Item = Worst<T, U>>) -> Option<Worst<T, U>>;
    //   Worst => worst(harder, candidates), P90 => p90(harder, candidates)
    pub fn label(self) -> &'static str;               // T4: "worst" | "p90"
}

// T2: passage_worsts(file, aggregate), sentence_worsts(file, aggregate); score_worst, ratio_worst and highest take
//     `aggregate` and call `aggregate.of(harder, candidates)` where they call `worst(harder, candidates)`; `highest`'s
//     `T: PartialOrd` becomes `T: Ranked`.

// T7
pub fn passage_aggregates<L: Clone>(units: &[(L, &Passage)], aggregate: Aggregate) -> PassageWorsts<L>;
pub fn sentence_aggregates<L: Clone>(units: &[(L, &SentenceAnalysis)], aggregate: Aggregate) -> SentenceWorsts<L>;
//   M6's bodies with `unit.source_range.clone()` replaced by the unit's `L`; absences from the units given
//   (any sentence, any parsed sentence), so a pooled list gives the run's absences.
pub fn passage_worsts(file: &FileAnalysis, aggregate: Aggregate) -> PassageWorsts<Range<usize>>;
//   let all = passages(&file.sentences); passage_aggregates(&all.iter().map(|p| (p.source_range.clone(), p)).collect::<Vec<_>>(), aggregate)
pub fn sentence_worsts(file: &FileAnalysis, aggregate: Aggregate) -> SentenceWorsts<Range<usize>>;
//   sentence_aggregates(&file.sentences.iter().map(|s| (s.source_range.clone(), s)).collect::<Vec<_>>(), aggregate)

// src/summary.rs
pub fn summarize(source: &str, format: SourceFormat, file: &FileAnalysis, aggregate: Aggregate)
    -> Result<FileSummary, PositionError>;                                         // T3; sets `aggregate` from T4
fn header(aggregate: Aggregate, whole: &str) -> [String; 4];                        // T4 (whole = "whole file"), T10 ("whole run")

/// Where each sentence (`sentences[i]` is `file.sentences[i]`'s) and each passage of a file lies.  — T8
#[derive(Debug, Clone, PartialEq)]
pub struct LocatedUnits { pub sentences: Vec<Span>, pub passages: Vec<(Span, Passage)> }
pub fn locate_units(source: &str, file: &FileAnalysis) -> Result<LocatedUnits, PositionError>;
fn span(index: &LineIndex<'_>, range: &Range<usize>) -> Result<Span, PositionError>;   // extracted from M6's `locate`

// T9
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Summary<L> {
    pub spans: usize, pub words: usize, pub counts: SurfaceCounts, pub readability: Option<Readability>,
    pub nominalizations: NominalizationCount, pub mean_dependency_distance: Result<f64, Absence>,
    pub passive_voice: Option<PassiveVoice>, pub parsed_sentences: usize,
    pub aggregate: Aggregate,                                                          // T4
    pub worst_passages: PassageWorsts<L>, pub worst_sentences: SentenceWorsts<L>,
}
pub type FileSummary = Summary<Span>;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunSpan<'a> { pub path: &'a str, pub span: Span }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RunSummary<'a> { pub files: usize, pub metrics: Summary<RunSpan<'a>> }
#[derive(Debug, Clone, Copy)]
pub struct RunFile<'a> { pub path: &'a str, pub analysis: &'a FileAnalysis, pub summary: &'a FileSummary, pub units: &'a LocatedUnits }
/// The run over `files` (the reported files, in the order given); `None` below two.
pub fn summarize_run<'a>(files: &[RunFile<'a>], aggregate: Aggregate) -> Option<RunSummary<'a>>;
//   passages: files.flat_map(|f| f.units.passages.iter().map(|(s, p)| (RunSpan { path: f.path, span: *s }, p)))
//   sentences: files.flat_map(|f| f.units.sentences.iter().zip(&f.analysis.sentences).map(|(s, x)| (RunSpan { path: f.path, span: *s }, x)))
//   counts = Σ f.summary.counts; readability(counts); nominalizations Σ; spans, words, parsed_sentences Σ;
//   passive_voice: Σ over Some, None when all None; MDD: Err(NoParse) when Σ parsed_sentences = 0, else
//   files.filter_map(|f| f.analysis.dependency_distance).sum::<DependencyDistance>().mean().ok_or(NoContentDependency)

// T10
pub fn run_rows(run: &RunSummary<'_>) -> [[String; 4]; 13];       // M6's cells, `at` = PATH:LINE:COL or "-"
pub fn render_run(run: &RunSummary<'_>) -> String;                 // "run: N files, P prose spans, W words" + layout([header(a, "whole run")] ++ run_rows)
fn cells<L>(summary: &Summary<L>, at: fn(&L) -> String) -> [[String; 3]; 13];   // M6's row_cells, generic; rows() = cells(s, LINE:COL)

// src/json.rs
pub fn document(aggregate: Aggregate, files: &[FileReport<'_>], run: Option<&RunSummary<'_>>)   // T5 without `run`, T12 with
    -> Result<String, serde_json::Error>;
#[derive(Serialize)] enum ValueJson<W> { #[serde(rename = "worst")] Worst(Option<W>), #[serde(rename = "p90")] P90(Option<W>) }   // T5
#[derive(Serialize)] enum WholeJson { #[serde(rename = "whole_file")] File(Option<f64>) }   // T11; T12 adds #[serde(rename = "whole_run")] Run(Option<f64>) (review N2)
#[derive(Serialize)] struct FileStartJson { line: Option<usize>, column: Option<usize> }                                 // T11
#[derive(Serialize)] struct RunStartJson<'a> { path: Option<&'a str>, line: Option<usize>, column: Option<usize> }        // T12
#[derive(Serialize)] struct PassageMetricJson<S> { #[serde(flatten)] value: ValueJson<f64>, #[serde(flatten)] start: S,
    end_line: Option<usize>, end_column: Option<usize>, #[serde(flatten)] whole: WholeJson }
#[derive(Serialize)] struct SentenceMetricJson<S, W> { #[serde(flatten)] value: ValueJson<W>, #[serde(flatten)] start: S, #[serde(flatten)] whole: WholeJson }
#[derive(Serialize)] struct ParseOnlyMetricJson<S> { #[serde(flatten)] value: ValueJson<usize>, #[serde(flatten)] start: S }
/// How a unit's location is written: its start (with its path in a run) and its end.
trait Place: Copy { type Start: Serialize; fn start(at: Option<Self>) -> Self::Start; fn end(at: Option<Self>) -> Option<Position>; }
//   impl Place for Span (FileStartJson), impl<'a> Place for RunSpan<'a> (RunStartJson<'a>);
//   MetricsJson<S>::of<L: Place<Start = S>>(s: &Summary<L>, whole: fn(Option<f64>) -> WholeJson)
#[derive(Serialize)] struct Document<'a> { schema_version: u32, aggregate: &'static str, files: Vec<FileJson<'a>>, run: Option<RunJson<'a>> }
#[derive(Serialize)] struct RunJson<'a> { files: usize, metrics: MetricsJson<RunStartJson<'a>> }

// src/cli.rs — T6
pub enum Command { Analyze(AnalyzeArgs), Check(Args) }
#[derive(Debug, clap::Args)]
pub struct AnalyzeArgs {
    #[command(flatten)] pub args: Args,
    /// Which value of each passage or sentence metric the table and JSON show: its worst, or its 90th percentile.
    #[arg(long, value_enum, default_value_t = Aggregate::Worst)] pub aggregate: Aggregate,
}

// src/verdict.rs — T13, T14
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule { LongSentence, HighMdd, DeepTree, ClauseOverload, CenterEmbedding }
impl Rule {
    pub const ALL: [Rule; 5] = [Rule::LongSentence, Rule::HighMdd, Rule::DeepTree, Rule::ClauseOverload, Rule::CenterEmbedding];
    fn row(self, rows: &[[String; 4]; 13]) -> &[String; 4];   // match with literal indices 6..=10 (checked at compile time)
    fn maximum(self, t: &Thresholds) -> Option<String>;        // len {}, MDD {:.2}, depth {}, clauses {}, CenterEmbedding None
    fn of_flag(flag: Flag) -> Self; fn of_syntactic(flag: &SyntacticFlag) -> Self;   // exhaustive
}
pub fn broken_rules(file: &FileAnalysis) -> Vec<Rule>;    // Rule::ALL filtered by "some sentence carries its flag"
pub fn file_line(path: &str, summary: &FileSummary, broken: &[Rule], t: &Thresholds) -> Option<String>;
pub fn run_line(run: &RunSummary<'_>, files: &[&FileAnalysis], t: &Thresholds) -> Option<String>;   // T14; the union of the files' broken_rules is formed here (review N4)
fn parts(rows: &[[String; 4]; 13], broken: &[Rule], t: &Thresholds) -> Option<String>;      // None for []; "worst {label} {value} at {at}[ (max {m})]" joined "; "

// src/main.rs
enum Mode { Analyze(Aggregate), Check }                                                   // T6
struct Report { path, summary, diagnostics, too_long, analysis: FileAnalysis, units: LocatedUnits }   // T10
fn examine<P>(args: &Args, aggregate: Aggregate, path: &Path, source: &str, parser: Option<&mut P>) -> Result<Report, ExamineError<P::Error>>;  // T6
fn thresholds(args: &Args) -> Thresholds;                                                  // T13, extracted from examine
fn print_run<W: Write>(mode: Mode, args: &Args, reports: &[Report], out: &mut W) -> io::Result<()>;
//   (Analyze(a), Text|Compact): summarize_run(..., a) → writeln!(out, "{}", render_run(&run))          — T10
//   (Check, Text): summarize_run(..., Worst).and_then(|run| run_line(&run, &analyses, &t)) → writeln!(out, "{line}")   — T14
//   (Check, Compact) | (_, Json): nothing (JSON: run inside print_document, T12)
// print_report (Check, Text), T13: after the diagnostics, file_line(..) → writeln!(out, "{line}\n")
```

## Tasks

One task = one scenario = one commit (`git -c commit.gpgsign=false commit`, D13; the message states the problem and ends `— Delta 001 M7 Tn (spec-delta)`); `just verify` passes at every commit (the pre-commit hook runs it). Before each commit `git diff --cached --name-only | wc -l` ≤ 5 (audit 028); this plan is not staged before T16 (its ticks and statuses go into T16). Never more than one failing check at a time: write a task's tests one law at a time. Every task starts `todo`.

| ID | Scenario | Files | RED (must fail first) | GREEN | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| T0 | plan | this plan | — (docs) | plan committed alone | done |
| T1 | p90 of candidates (c1) | `src/worst.rs` | P1–P6, W1 against `p90 → None` and `Aggregate::of → worst`; plants 1–5 | `Ranked` (f64, usize), `p90`, `p90_rank`, `Aggregate { Worst, P90 }`, `Aggregate::of` | done 78b2dd8 |
| T2 | a file's p90 per metric (c1) | `src/worst.rs`, `src/summary.rs` | P7, W2, W2b against `passage_worsts`/`sentence_worsts` ignoring `aggregate`; plants 6–9. **Changed tests (call shape only):** see *Turned-red tests* T2 | `aggregate` threaded into `score_worst`, `ratio_worst`, `highest` (`aggregate.of`); `summarize` passes `Aggregate::Worst` | done 8fed0dc |
| T3 | the summary takes the aggregate (c2: M6 c6 for p90) | `src/summary.rs`, `src/json.rs`, `src/main.rs`, `tests/cli.rs`, `tests/positions.rs` (5, ticks deferred) | P8, W3 against `summarize` computing `Worst` whatever it is given; plant 10. **Changed tests (call shape only):** *Turned-red tests* T3 | `summarize(.., aggregate)`; `examine` passes `Aggregate::Worst` | done f188efd |
| T4 | the header names the aggregate (c2: M6 c8 for p90) | `src/summary.rs`, `src/testing.rs`, `src/worst.rs` | P9, W4 against a header fixed at `worst`; plants 11, 12. **Changed tests (field added, values unchanged):** *Turned-red tests* T4 | `FileSummary.aggregate` (set by `summarize`), `Aggregate::label`, `header(aggregate, "whole file")` in place of `HEADER`; `any_file_summary` draws `aggregate` | done 27cea71 |
| T5 | JSON names the aggregate (c2: M6 c7 for p90; c4 `aggregate`) | `src/json.rs`, `src/main.rs`, `tests/positions.rs` | P10, W5 against every value key `worst` and no `aggregate`; plants 13–15. **Changed tests, the delta's change (A2), and call shape:** *Turned-red tests* T5 | `document(aggregate, files)`, `Document.aggregate`, `ValueJson` flattened into the three metric shapes; `print_document` passes `Aggregate::Worst` | done b725aee |
| T6 | `--aggregate` on `analyze` only (c2, c9) | `src/cli.rs`, `src/worst.rs`, `src/main.rs`, `tests/cli.rs`, `README.md` (5, ticks deferred) | cli unit tests `analyze_accepts_both_aggregates`, `analyze_defaults_to_the_worst`, `check_refuses_aggregate` (`ErrorKind::UnknownArgument`), `analyze_help_shows_the_aggregate_values` (`analyze --help` holds `--aggregate`, `[default: worst]`, `worst`, `p90`; `check --help` no `--aggregate`), `aggregate_labels_are_the_flag_values` (`Aggregate::from_str(a.label(), false) = Ok(a)`); then `tests/cli.rs` `check_refuses_the_aggregate_option` (exit 2, stderr clap's text naming `--aggregate`, stdout empty) and `analyze_prints_the_passages_fixtures_p90_table_exactly` (c9, `vernier_in_the_crate(["analyze", "--aggregate", "p90", "tests/fixtures/passages.md"])`, stdout byte for byte, stderr `NO_MODEL`); plants 16–18. **Changed tests (call shape only):** *Turned-red tests* T6 | `AnalyzeArgs`; `ValueEnum` on `Aggregate`; `Mode::Analyze(Aggregate)`; `process` → `examine(.., aggregate, ..)` (`Check` → `Worst`), `print_document(aggregate, ..)`; README's analyze line gains `--aggregate worst\|p90` | done 120a9df |
| — | **cut point (D5)** | — | after T6 `analyze --aggregate p90` is complete in text, compact and JSON (c1, c2, c9); the run level and `check`'s lines are not there. The state is runnable (`--aggregate p90` in text, compact and JSON with `aggregate`; no `run`). If the session cannot finish T7–T16, it stops here: close-out as T16 ticking only what holds, c1 and c9 (c2 also needs criteria 4 and 5 for p90, the JSON `run` and the run block; review N3), Status stays PLANNED; the split (M7a T1–T6 / M7b T7–T16) recorded in HANDOVER, BACKLOG 11 and this plan, not in the approved delta (D3) | — | — |
| T7 | the run's aggregate over pooled units (c3 core) | `src/worst.rs` | P11–P14, W6 against `passage_aggregates`/`sentence_aggregates` stubbed to return every metric `Absent(NoParse)`; then the extraction (M6's tests green before and after, unchanged); plants 19–21 | `passage_aggregates`, `sentence_aggregates`; `passage_worsts`/`sentence_worsts` call them | done 70c8add (plants 19, 20 rewritten against the functions' signatures, plant 21 moved to T9: audit 030) |
| T8 | every unit of a file located (c3 groundwork) | `src/summary.rs`, `src/testing.rs` | P15, W7 against `locate_units` returning empty lists; plants 22, 23 | `LocatedUnits`, `locate_units`, `span` (extracted from `locate`); `testing::source_for` | done 737c859 |
| T9 | the run summary (c3) | `src/summary.rs`, `src/testing.rs` | P16–P20, W8, W8b (`a_runs_p90_pools_its_files_units`: two files of lengths `1..=6`, `7..=12`, `P90` sentence length `11` in the second file; audit 030) against `summarize_run → None`; plants 19b, 21, 24–30 | `Summary<L>`, `type FileSummary`, `RunSpan`, `RunFile`, `RunSummary`, `summarize_run`; `testing::any_run` | done 1253cda (refactor: test helpers to `testing`), f220965 |
| T10 | the run block (c5, c8 `analyze`) | `src/summary.rs`, `src/main.rs`, `tests/cli.rs`, `README.md` | P21 against `render_run` returning only its first line; then `analyze_prints_the_run_block_of_two_files_exactly` (from the crate's directory: stdout = `analyze long.md`'s stdout + `analyze passages.md`'s stdout + the delta's run block, byte for byte; stderr `NO_MODEL`) against `main` printing no run block; then `analyze_prints_the_run_block_in_compact_too` (long.md + passages.md: `--format compact` stdout = the text stdout; review B2) against plant 51; plants 31–34, 51. **Changed tests, the delta's change (A2):** *Turned-red tests* T10 | `cells` generic, `run_rows`, `render_run` (`header(aggregate, "whole run")`); `Report.analysis`, `Report.units` (`examine`: `locate_units(..).map_err(ExamineError::Locate)?`); `print_run` (analyze); README names the run block | done 09d95b1 |
| T11 | refactor: JSON shapes generic over the place and the whole-value key | `src/json.rs` | — (refactor). Evidence: every `json` and CLI JSON test green before and after, unchanged | `Place`, `FileStartJson`, `WholeJson` with `File` only (`Run` in T12, review N2); `MetricsJson<S>::of(summary, WholeJson::File)` | done 5473b8a |
| T12 | JSON `run` (c4) | `src/json.rs`, `src/main.rs`, `tests/positions.rs`, `tests/cli.rs` | P22 against `run` always `null`; then `analyze_json_holds_the_run_of_two_files` (W10) against `print_document` passing `None`; then `check_json_holds_the_run_of_two_files` (`check --format json long.md sample.md`: `run.files` 2, `aggregate` `"worst"`; review N5) against plant 52; plants 35–38, 52. **Changed tests (call shape only):** *Turned-red tests* T12 | `WholeJson::Run`, `RunStartJson`, `Place for RunSpan`, `RunJson`, `document(.., run)`; `print_document` passes `summarize_run` of the reports (`Check` → `Worst`) | done 99ea82e (refactor: run test helpers to `testing`), a1969ac |
| T13 | `check`'s file line (c6) | `src/verdict.rs`, `src/lib.rs`, `src/main.rs`, `tests/cli.rs` (4; `with_flags`, `any_thresholds` local to `verdict`'s tests) | P23, P24, W11 against `broken_rules → []` and `file_line → None`; then `check_names_the_worst_broken_rule_after_the_diagnostics` (from the crate's directory, `check tests/fixtures/long.md`: stdout = `render_text("tests/fixtures/long.md", source, d, Plain)` + `"\n\n"` + `"tests/fixtures/long.md: worst sentence length 30 at 3:20 (max 25)\n\n"`, exit 1) against `main` printing no line; plants 39–44 | `Rule`, `broken_rules`, `file_line`, `parts`; `thresholds(args)` extracted; `print_report` writes the line and an empty line | done 3492695 (W11 written after P24 was green, seen red against `file_line → None`) |
| T14 | `check`'s run line (c7, c8 `check`, c10) | `src/verdict.rs`, `src/main.rs`, `tests/cli.rs`, `README.md` | P25 against `run_line → None`; then `check_counts_a_file_without_a_diagnostic_toward_the_run` (c10: `check tests/fixtures/long.md tests/fixtures/nominal.md`, exit 1, stdout = long.md's `render_text` + `"\n\n"` + the delta's three lines + `"\n"`, stderr `NO_MODEL`), `check_prints_each_files_line_and_the_run_line` (c8: long.md and passages.md, stdout = each file's `render_text` + `"\n\n"` + its line + `"\n\n"`, then `run: worst sentence length 30 at tests/fixtures/long.md:3:20 (max 25)\n`), `check_prints_no_run_line_without_a_file_line` (`check sample.md plain.txt`: stdout `""`, exit 0), `check_prints_no_run_line_for_one_reported_file` (`check long.md <missing>`: no line starts `run:`, exit 2), `check_compact_prints_no_file_or_run_line` (`check --format compact long.md nominal.md`: stdout = long.md's one compact line; the Non-Goal on `compact`, review N5; red against plant 53); plants 45–49, 53 | `run_line` (the union inside, review N4); `print_run` (check text); README names the file and run lines | done fe1ace0 |
| T15 | the intro example with the model (Implementation Details) | `tests/model.rs` | `the_spec_intro_example_is_vernier_s_output` (model-gated: writes `$CARGO_TARGET_TMPDIR/intro/docs/architecture.md` = 41 `\n` + `include_str!("fixtures/example.md")` (the sentence and `\n`; review B3), runs `check --model-path <model> docs/architecture.md` with `current_dir` there; exit 1; stdout = the delta's example between the command and `$ echo $?`, byte for byte); skipped with a printed reason without the model. Its RED is plant 50 seen red with the model, then reverted; the whole `--test model` runs with the model | — (witness only) | done 8f4a762 — model run 2026-12-08 `VERNIER_TEST_MODEL=$PWD/.sdd/m3b-spike/models/rbeg-onnx cargo test -q --test model`: 5 passed; plant 50 red 3/3 with the model |
| T16 | close-out | the delta (only M7's criteria, ticked after re-reading each against the code, audit 013, and `## M7 — … (Status: IMPLEMENTED)`; the intro sentence is not touched: D3, review B1), `README.md` (status line: M7 implemented, the fold-back next), `docs/HANDOVER.md` (T15's run date, and that the fold-back writes "This is the verbatim output of this command (<that date>), run on …" in spec.md's intro), `docs/BACKLOG.md` (item 11: M7 implemented, fold-back next), this plan (statuses, plant ticks) | `just verify`; every plant seen red; the model run (T15); the by-hand runs of the coverage gap | — | done — criteria 1–10 re-read against the code and ticked (audit 013); README, HANDOVER (T15's run date), BACKLOG 11 updated; `--test model` run again: 5 passed |

## Open questions (for the coordinator)

1. Spec-Approval condition 3 (`--aggregate worst|p90`, no `mean`, the p90 row with a position) is still unconfirmed by the user, and M7 builds exactly it. Resolved by the coordinator (2026-12-08): proceed as M6 did under the user's "approve … and implement"; an overruling becomes a later delta.

The plan's first question (editing the intro sentence in the approved delta) is resolved: the fold-back writes it, and T16's HANDOVER records T15's run date (review B1, D3).

## As built (T16)

- Plant 21 was not constructible at T7, where no function sees files; it moved to T9 with plant 19b and witness W8b, and plants 19 and 20 were rewritten against the functions' signatures (audit 030).
- T9 and T12 each start with a refactor commit that moves test helpers to `src/testing.rs` (1253cda, 99ea82e); every test green before and after, unchanged.
- T13's W11 tests were written after P24 was green, so their red was seen against the stub `file_line → None`.
- Plant 38 compiles only with a paired type edit (`Span`'s start writing a `path`); red on every file-metrics JSON test.
- Plant 53 was seen red in two halves: the run line in `compact` (T14), the file line in `compact` (T16). Extra plant 28b (a run summary for one file) turned `check_prints_no_run_line_for_one_reported_file` red.
- README gained a `check README.md docs/*.md` line naming the file and run lines (T14).
