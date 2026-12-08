# Document aggregates: which value should stand for a file

**Measured:** 2026-12-08, for the open questions of [delta 001](../history/delta-001-document-worst-case.md); the answers are in [2026-12-08-vernier-open-questions-answered.md](../2026-12-08-vernier-open-questions-answered.md).
**Library:** vernier at commit 04ff615 (`analysis::analyze`, `analysis::analyze_parsed`, `prose::blocks`), used by path from a scratch crate.
**Programs:** [document-aggregates/](document-aggregates/) (Rust feature extractor, Python stdlib statistics, `run.sh`); the generated tables are in [document-aggregates/results/](document-aggregates/results/).

## Question

Delta 001 reports, per file and sentence metric, the worst sentence beside the whole-file value.
Its open questions ask which sentences may be the worst (a floor), which aggregate should be the main value (maximum, 90th percentile, mean, whole file), and over which unit the readability scores should be taken (sentence, paragraph, window of about 100 words).
This measurement compares these choices on three criteria:

1. **Validity:** does the aggregate order texts the way human difficulty judgments do?
2. **Reliability:** do two halves of the same text give the same ranking?
3. **Diagnosis:** does the value point to one place a writer can fix, and is it free of label and metadata artifacts?

No corpus labels a document by its *hardest* passage; both human criteria below judge the *whole* text.
Validity therefore measures how well a peak value tracks overall difficulty, not whether it finds the right peak.

## Data (fetched by URL, not committed)

| corpus | what | label | size | license | URL |
|---|---|---|---|---|---|
| CLEAR (Crossley et al. 2023) | excerpts of 140–200 words for grades 3–12, literary and informational | `BT_easiness`: Bradley–Terry score from teachers' pairwise "which is easier" judgments | 4724 excerpts, median 177 words, 8 sentences | CC BY-NC-SA 4.0 | https://github.com/scrosseye/CLEAR-Corpus (`CLEAR_corpus_final.xlsx`) |
| OneStopEnglish (Vajjala & Lučić 2018) | news articles rewritten at three levels | elementary < intermediate < advanced | 189 titles × 3 = 567 texts; median 549 / 695 / 824 words | CC BY-SA 4.0 | https://github.com/nishkalavallabhi/OneStopEnglishCorpus (`Texts-SeparatedByReadingLevel`) |
| repository | the 56 tracked Markdown files of commit ecabef0, as in [document-worst-case.md](document-worst-case.md) | none | 2102 sentences | MIT (this repository) | worktree `.sdd/d001-corpus` |

Crossley et al. on the label: teachers judged pairs "which of the two texts would be easier for a student to understand"; 111,347 comparisons by 1116 raters; split halves of the raters' scores correlate "r = .63", and each half with the full score "r = ~.85" (https://link.springer.com/article/10.3758/s13428-022-01802-x).
The label is itself noisy, which caps any correlation with it.

Preparation (`scripts/prep.py`): each corpus line is a paragraph, written as a plain-text file (vernier's plain-text format: a blank line between paragraphs), OneStop's level header lines dropped.
Sanity: vernier's whole-text FRE against CLEAR's own FRE column r = 0.986, sentence counts r = 0.989.

## Method

**Units.** *Sentence:* vernier's sentence. *Paragraph:* the sentences of one vernier block, counts pooled. *Window:* consecutive sentences pooled until they reach 100 words; two kinds, *non-overlapping* (`w`: cut from the file's start; a remainder under 100 words joins the last window) and *sliding* (`ws`: from every sentence, the shortest run of at least 100 words; a run that reaches the file's end short is no window; a file under 100 words is one window, the whole file). Windows cross block boundaries. A pooled unit's scores come from its summed counts (M2's formulas), as the whole-file value does.

**Floors** (sentence unit only): candidates are all sentences (`f0`), those of at least 4 or 8 words (`f4`, `f8`), or those ending in `.`, `?` or `!` after closing markup and quotes (`ft`); the sweep in `results/sentences.md` adds 2, 6, 10, 12 and 15 words.

**Aggregates**, each in the hard direction (for FRE the low end): mean, median, p75, p90 (nearest rank), maximum; and the whole-file value.

**Statistics** (`scripts/stats.py`, `scripts/floor_ci.py`):
- CLEAR: Spearman ρ between the aggregate and difficulty (−`BT_easiness`); 95 % percentile bootstrap over excerpts (200 resamples; 300 for the floor comparison), paired differences Δ against the worst sentence of ≥ 8 words (`s.f8.max`, delta 001's fallback).
- OneStop: pairwise ordering accuracy over the 3 level pairs of each title (ties count ½), bootstrap over titles; once on the full texts and once on texts cut to the same number of words per title (*eq-words*: the shortest level's length), because a maximum grows with text length and the advanced texts are 50 % longer.
- Split-half reliability: the aggregate on odd against even units of every text (sentences for the sentence unit, windows for `w`, paragraphs for `p`; for the whole-file value, odd against even sentences pooled), Spearman across texts, stepped up by Spearman–Brown (2r/(1+r)). The sliding windows' split-half is built over each half's own sentences and is not comparable with the others.
- Length confound: ρ between the aggregate and the number of sentences, across the repository's files (whose lengths vary from 1 to 219 sentences, 12 to 4921 words).

## Results

### 1. Aggregates and units (`results/stats-key.md`, `results/stats-full.md`)

ρ = Spearman with CLEAR difficulty; acc = OneStop ordering accuracy (full texts / eq-words); split-half = CLEAR / OneStop / repository; ρ n = ρ with sentence count across repository files.

| metric | aggregate | ρ CLEAR | acc full / eq | split-half | ρ n |
|---|---|---:|---|---|---:|
| FKGL | whole file | 0.553 | 0.981 / 0.981 | 0.81 / 0.88 / 0.62 | −0.24 |
| FKGL | sentence mean (≥ 8 w) | 0.562 | 0.979 / 0.979 | 0.78 / 0.83 / 0.70 | −0.25 |
| FKGL | sentence p90 (≥ 8 w) | 0.525 | 0.956 / 0.937 | 0.59 / 0.73 / 0.72 | 0.03 |
| FKGL | **worst sentence (≥ 8 w)** | **0.532** | **0.922 / 0.886** | **0.59 / 0.67 / 0.76** | **0.43** |
| FKGL | worst sentence (no floor) | 0.528 | 0.906 / 0.869 | 0.55 / 0.64 / 0.69 | 0.54 |
| FKGL | worst paragraph | 0.438 | 0.885 / 0.848 | 0.64 / 0.73 / 0.64 | 0.55 |
| FKGL | worst window (non-overlapping) | 0.553 | 0.948 / 0.925 | 0.73 / 0.81 / 0.86 | 0.27 |
| FKGL | worst window (sliding) | 0.541 | 0.965 / 0.945 | (0.78 / 0.76 / 0.64) | 0.28 |
| FRE | whole file | 0.560 | 0.966 / 0.970 | 0.87 / 0.88 / 0.46 | −0.10 |
| FRE | sentence p10 (≥ 8 w) | 0.548 | 0.892 / 0.868 | 0.74 / 0.71 / 0.57 | 0.10 |
| FRE | **worst sentence (≥ 8 w)** | **0.528** | **0.806 / 0.750** | **0.74 / 0.65 / 0.76** | **0.59** |
| FRE | worst sentence (no floor) | 0.451 | 0.764 / 0.699 | 0.68 / 0.58 / 0.63 | 0.58 |
| FRE | worst paragraph | 0.471 | 0.827 / 0.795 | 0.75 / 0.74 / 0.43 | 0.49 |
| FRE | worst window (non-overlapping) | 0.561 | 0.930 / 0.906 | 0.80 / 0.82 / 0.80 | 0.36 |
| FRE | worst window (sliding) | 0.565 | 0.958 / 0.919 | (0.85 / 0.81 / 0.49) | 0.30 |
| Fog | whole file | 0.541 | 0.963 / 0.965 | 0.81 / 0.87 / 0.64 | −0.22 |
| Fog | sentence p90 (≥ 8 w) | 0.520 | 0.943 / 0.935 | 0.58 / 0.70 / 0.64 | −0.01 |
| Fog | **worst sentence (≥ 8 w)** | **0.523** | **0.895 / 0.859** | **0.58 / 0.65 / 0.72** | **0.40** |
| Fog | worst paragraph | 0.430 | 0.860 / 0.821 | 0.63 / 0.74 / 0.66 | 0.52 |
| Fog | worst window (non-overlapping) | 0.542 | 0.928 / 0.904 | 0.62 / 0.79 / 0.85 | 0.21 |
| Fog | worst window (sliding) | 0.531 | 0.957 / 0.942 | (0.78 / 0.76 / 0.59) | 0.22 |
| sentence length | average (whole file) | 0.424 | 0.959 / 0.961 | 0.73 / 0.80 / 0.77 | −0.12 |
| sentence length | p90 | 0.404 | 0.936 / 0.922 | 0.49 / 0.59 / 0.68 | 0.04 |
| sentence length | **longest sentence** | **0.404** | **0.896 / 0.859** | **0.49 / 0.59 / 0.73** | **0.42** |
| nominalization ratio | whole file | 0.474 | 0.800 / 0.742 | 0.69 / 0.74 / 0.44 | 0.01 |
| nominalization ratio | sentence p90 (≥ 8 w) | 0.423 | 0.638 / 0.585 | 0.64 / 0.62 / 0.22 | 0.30 |
| nominalization ratio | **worst sentence (≥ 8 w)** | **0.376** | **0.588 / 0.519** | **0.64 / 0.52 / 0.68** | **0.65** |
| nominalization ratio | worst paragraph | 0.402 | 0.611 / 0.565 | 0.63 / 0.63 / 0.33 | 0.28 |
| nominalization ratio | worst window (non-overlapping) | 0.474 | 0.769 / 0.679 | 0.56 / 0.69 / 0.72 | 0.47 |
| nominalization ratio | worst window (sliding) | 0.453 | 0.771 / 0.681 | (0.69 / 0.71 / 0.66) | 0.50 |
| baseline | number of sentences | −0.379 | 0.738 / 0.057 | | |
| baseline | number of words | 0.111 | 0.987 / 0.825 | | |

Bold: delta 001's fallback. Paired 95 % CIs against it (Δ = row − bold):

| comparison | Δρ CLEAR | Δacc eq-words |
|---|---|---|
| FKGL whole − worst sentence | [+0.009, +0.035] | [+0.068, +0.123] |
| FKGL p90 − worst sentence | [−0.011, −0.001] | [+0.022, +0.079] |
| FKGL worst paragraph − worst sentence | [−0.111, −0.076] | [−0.070, −0.007] |
| FKGL worst window (non-overlapping) − worst sentence | [+0.010, +0.036] | [+0.009, +0.070] |
| FKGL worst window (sliding) − worst sentence | [−0.003, +0.022] | [+0.029, +0.088] |
| FRE whole − worst sentence | [+0.020, +0.042] | [+0.178, +0.265] |
| FRE p10 − worst sentence | [+0.014, +0.026] | [+0.078, +0.164] |
| FRE worst window (non-overlapping) − worst sentence | [+0.021, +0.043] | [+0.115, +0.198] |
| FRE worst window (sliding) − worst sentence | [+0.026, +0.048] | [+0.122, +0.227] |
| Fog worst window (non-overlapping) − worst sentence | [+0.007, +0.031] | [+0.014, +0.085] |
| Fog worst window (sliding) − worst sentence | [−0.003, +0.019] | [+0.054, +0.118] |
| Fog whole − worst sentence | [+0.006, +0.031] | [+0.078, +0.140] |
| Fog p90 − worst sentence | [−0.008, +0.002] | [+0.046, +0.107] |
| sentence length average − longest | [+0.003, +0.034] | [+0.073, +0.136] |
| sentence length p90 − longest | [−0.006, +0.006] | [+0.034, +0.091] |
| sentence length worst window (non-overlapping) − longest | [+0.004, +0.034] | [−0.015, +0.063] |
| nominalization whole − worst sentence | [+0.083, +0.110] | [+0.176, +0.279] |
| nominalization p90 − worst sentence | [+0.035, +0.058] | [+0.016, +0.119] |
| nominalization worst window (non-overlapping) − worst sentence | [+0.083, +0.110] | [+0.116, +0.217] |
| nominalization worst window (sliding) − worst sentence | [+0.064, +0.090] | [+0.116, +0.215] |

Findings:
- **The whole-file value (or the sentence mean, nearly the same) tracks human difficulty best** for every metric: no maximum or percentile beats it. On CLEAR the window maxima tie it (FKGL non-overlapping 0.553 against 0.553, FRE sliding 0.565 against 0.560), since a 177-word excerpt holds few windows; on OneStop every tail value is below it (eq-words FKGL 0.981 against at most 0.945, FRE 0.970 against at most 0.919).
  The sentence mean and the whole-file value are almost one number: Spearman across texts 0.95–0.99 on CLEAR and OneStop, 0.79–0.96 on the repository (`results/sentences.md`).
- **The maximum grows with text length:** ρ with the number of sentences 0.40–0.65 for the worst sentence, against −0.24 to 0.01 for the whole-file value and −0.01 to 0.10 for p90 (0.30 for the nominalization ratio's p90). The eq-words column removes this help, and the maximum's accuracy drops most (FKGL 0.922 → 0.886, FRE 0.806 → 0.750).
- **p90 sits between maximum and mean** and is the only tail aggregate free of the length confound. On CLEAR it equals the maximum for most excerpts (nearest rank with ≤ 9 candidates; 3643 of 4724 excerpts), hence the tiny negative Δρ.
- **Windows beat sentences as the unit of the peak** for FRE, FKGL, Fog and the nominalization ratio on both human criteria (every CI above 0, except the sliding windows' Δρ for FKGL and Fog on CLEAR, whose short excerpts hold about 4 windows), and non-overlapping windows are the most reliable peak on the repository (FKGL 0.86 against 0.76). For sentence length, windows add little (ρ 0.425 against 0.404; eq-words accuracy CI [−0.015, +0.063]).
- **Paragraphs are the worst unit** for every metric (FKGL ρ 0.438).
- Repository split-half values are low for the whole-file FRE (0.46) and nominalization ratio (0.44): the repository's files have similar averages, so their ranks are fragile; the maximum's higher repository reliability partly reflects file length (ρ n 0.43), since both halves of a long file contain long sentences.

### 2. Floors (`results/sentences.md`, `results/floor-ci.md`)

Worst sentence by floor. ρ CLEAR, OneStop eq-words accuracy; on the repository, the files whose worst sentence has ≤ 3 words, whose worst sentence is an audit's `**Severity:** … **Tags:** …` metadata paragraph (of 25 audits), and the share of sentences excluded.

| floor | FRE ρ / acc | FKGL ρ / acc | Fog ρ / acc | nominalization ρ / acc | repo worst ≤ 3 w (FRE, FKGL, Fog, nom) | repo metadata worst (FRE, nom) | excluded CLEAR / repo |
|---|---|---|---|---|---|---|---|
| none | 0.451 / 0.699 | 0.528 / 0.869 | 0.508 / 0.830 | 0.353 / 0.505 | 12, 7, 9, 13 | 13, 25 | 0 % / 0 % |
| ≥ 4 | 0.483 / 0.714 | 0.533 / 0.883 | 0.515 / 0.847 | 0.353 / 0.506 | 0 | 13, 25 | 4.1 % / 9.0 % |
| ≥ 8 | 0.528 / 0.750 | 0.532 / 0.886 | 0.523 / 0.859 | 0.376 / 0.519 | 0 | 2, 6 | 18.2 % / 24.8 % |
| ≥ 10 | 0.537 / 0.757 | 0.532 / 0.888 | 0.523 / 0.865 | 0.390 / 0.522 | 0 | 0, 0 | 26.6 % / 32.2 % |
| ≥ 12 | 0.541 / 0.774 | 0.529 / 0.886 | 0.520 / 0.869 | 0.406 / 0.526 | 0 | 0, 0 | 35.0 % / 40.5 % |
| ≥ 15 | 0.546 / 0.808 | 0.517 / 0.890 | 0.510 / 0.871 | 0.411 / 0.559 | 0 (4 files without a candidate) | 0, 0 | 46.9 % / 52.6 % |
| terminated | 0.451 / 0.702 | 0.528 / 0.876 | 0.508 / 0.833 | 0.352 / 0.500 | 8, 5, 7, 7 | 0, 0 | 0.7 % / 12.2 % |
| ≥ 8 and terminated | 0.528 / 0.750 | 0.532 / 0.886 | 0.524 / 0.859 | 0.375 / 0.518 | 0 | 0, 0 | 18.6 % / 28.9 % |

Paired CIs against ≥ 8 (`results/floor-ci.md`): ≥ 4 is worse for FRE (Δρ [−0.054, −0.034], Δacc [−0.065, −0.010]), Fog (Δρ [−0.013, −0.003]) and the nominalization ratio (Δρ [−0.035, −0.012]); ≥ 10 gains Δρ [+0.003, +0.014] for FRE and [+0.004, +0.021] for the ratio, nothing for FKGL (Δρ [−0.001, +0.001]) or Fog; ≥ 12 gains [+0.007, +0.022] and [+0.021, +0.044].
FKGL barely depends on the floor (ρ 0.528–0.533 from no floor to ≥ 12 words).
A terminator alone keeps one-word worst cases (`Done.`): 8 repository files for FRE.

### 3. A sentence's score is mostly its length (`results/sentences.md`)

Over sentences of ≥ 8 words, Spearman between a sentence's score and its word count: FKGL 0.737 / 0.786 / 0.784 (repository / OneStop / CLEAR), Fog 0.738 / 0.737 / 0.763, FRE 0.398 / 0.485 / 0.491.
The worst FKGL sentence (≥ 8 words) is also the file's longest sentence in 35 of 56 repository files (62 %), 62 % of OneStop texts and 73 % of CLEAR excerpts; for Fog in 54 %, 54 % and 69 %; for FRE in 36 %, 17 % and 43 %.

### 4. Where the worst lies (`results/windows-loc.md`, `results/window-shape.md`)

Sliding windows on the repository: median 7.5 windows per file, a window holds a median 7 sentences and 108 words (OneStop 6 and 109, CLEAR 6 and 108); 8 of 56 files are under 100 words and are one window, the whole file.
The worst FKGL window contains the file's longest sentence in 43 of 56 files (Fog 39, FRE 34, nominalization ratio 23).
A sentence of 100 words or more is a window by itself: in gates.md (127 words) and spec.md (142 words) the worst window *is* the worst sentence.
In other long files they part: HANDOVER.md, worst sentence FKGL 30.8 at 110:137 (74 words) against worst window 18.6 at 109:165 (3 sentences, 131 words); research/metrics.md 32.3 at 127:5 (57 words) against 20.1 at 33:5 (3 sentences, 121 words); CONSTITUTION.md 18.5 at 27:3 (27 words) against 11.7 at 3:47 (8 sentences, 106 words).
Files where the 90th percentile equals the maximum (nearest rank, ≤ 9 candidates): sentences of ≥ 8 words 25 of 56 repository files, 3643 of 4724 CLEAR excerpts, none of OneStop; sliding windows 30 of 56, 4509 of 4724, 3 of 567.

The audits' `Severity:` metadata paragraph, worst value with it minus without it over the 25 audits (median, maximum, files changed): worst sentence ≥ 8 words: FKGL and Fog 0 files, FRE 0 / 9.689 / 2, nominalization 0 / 0.125 / 6; worst sliding window: FKGL 0 / 0.120 / 3, Fog 0 / 0.187 / 4, FRE 0 / 3.118 / 4, nominalization 0.009 / 0.028 / 20.
In a window the paragraph is diluted by 100 words: it is often inside the worst window but moves its value little.

Medians over the repository's files (lower median, as in document-worst-case.md): whole file, worst sentence of ≥ 8 words, worst sliding window: FKGL 8.66, 19.02, 11.45; Fog 10.29, 22.00, 14.33; FRE 62.15, 20.38, 46.55; nominalization ratio 0.018, 0.111, 0.036.
The worst window still stands well above the whole file (FKGL +2.8 grades), but far below the worst sentence, whose extra height is mostly its length (section 3).

Run level, over all 56 files (`results/window-shape.md`): the worst FKGL, Fog and sentence length are one sentence, spec.md:213:3 (142 words; FKGL 55.83, Fog 58.77), as a sentence and as a window; the worst FRE sentence is research/metrics.md:266:3 (13 words, −53.65), the worst FRE window spec.md:213:3 (−52.28); the worst nominalization ratio is tests/fixtures/nominal.md:1:1 (0.286, a 14-word file, so one window).

### 5. Passive voice and syntax (parsed CLEAR subset, `results/passive.md`)

300 CLEAR excerpts drawn at random (seed 20261208), parsed with the rbeg ONNX model of M3b; all 300 parsed completely, 2968 sentences, none too long for the model.
Spearman with difficulty, 95 % bootstrap CI over excerpts:

| aggregate | ρ with difficulty (−BT_easiness) [95 % CI, 1000 resamples] | ρ with excerpt words |
|---|---|---:|
| passive: file count | 0.293 [0.175, 0.406] (n 300) | 0.060 |
| passive: per 100 words | 0.289 [0.174, 0.396] (n 300) | -0.065 |
| passive: share of sentences with one | 0.374 [0.266, 0.478] (n 300) | -0.020 |
| passive: worst sentence's count (max) | 0.256 [0.143, 0.370] (n 300) | 0.034 |
| passive: worst 100-word window's count | 0.259 [0.148, 0.379] (n 300) | 0.038 |
| MDD: pooled (whole file) | 0.409 [0.303, 0.494] (n 300) | 0.058 |
| MDD: worst sentence (max) | 0.251 [0.137, 0.364] (n 300) | 0.127 |
| MDD: p90 of sentences | 0.373 [0.271, 0.473] (n 300) | 0.034 |
| tree depth: mean | 0.419 [0.317, 0.522] (n 300) | -0.006 |
| tree depth: worst sentence (max) | 0.367 [0.255, 0.456] (n 300) | 0.021 |
| clauses: per sentence (mean) | 0.260 [0.155, 0.367] (n 300) | -0.060 |
| clauses: worst sentence (max) | 0.167 [0.052, 0.277] (n 300) | 0.006 |
| center-embedding: worst (max, none = 0) | 0.241 [0.132, 0.347] (n 300) | 0.130 |
| baseline: words | 0.097 [-0.015, 0.201] (n 300) | 1.000 |
| baseline: sentences | -0.424 [-0.520, -0.323] (n 300) | 0.241 |

Paired differences (row minus column, 1000 resamples):

| a | b | Δρ | 95 % CI |
|---|---|---:|---|
| passive: share of sentences with one | passive: worst sentence's count (max) | +0.118 | [+0.062, +0.172] |
| passive: file count | passive: worst sentence's count (max) | +0.037 | [-0.014, +0.084] |
| passive: per 100 words | passive: worst sentence's count (max) | +0.033 | [-0.021, +0.082] |
| passive: share of sentences with one | passive: file count | +0.081 | [+0.041, +0.124] |
| MDD: pooled (whole file) | MDD: worst sentence (max) | +0.158 | [+0.100, +0.218] |
| tree depth: mean | tree depth: worst sentence (max) | +0.052 | [-0.029, +0.137] |
| clauses: per sentence (mean) | clauses: worst sentence (max) | +0.093 | [+0.020, +0.173] |

- A sentence has no passive in 81.3 % of parsed sentences and one in 15.3 % (2: 2.7 %, ≥ 3: 0.7 %); the worst sentence's count is 0, 1 or 2 in 283 of 300 excerpts (0: 70, 1: 159, 2: 54, 3: 13, 4: 3, 6: 1). Its maximum has almost no range and is the weakest passive aggregate (0.256), significantly below the share of sentences with a passive (Δρ +0.118 [+0.062, +0.172]), not significantly below the file count (+0.037 [−0.014, +0.084]).
- Passive aggregates all correlate weakly with difficulty (0.26–0.37); the share of sentences with a passive is the strongest, above the file count (Δρ +0.081 [+0.041, +0.124]). The share and the rate per 100 words are free of length (ρ with words −0.020, −0.065); the count is not once files differ in length (CLEAR's excerpts do not; the repository's files run from 12 to 4921 words).
- The syntactic metrics repeat the pattern of section 1: the pooled or mean value beats the maximum (MDD pooled 0.409 against worst sentence 0.251, Δρ +0.158 [+0.100, +0.218], p90 0.373; tree depth mean 0.419 against max 0.367, Δρ +0.052 [−0.029, +0.137]; subordinate clauses mean 0.260 against max 0.167, Δρ +0.093 [+0.020, +0.173]; center-embedding max 0.241). For `check`'s rule metrics the worst sentence stays the diagnosis; the pooled or mean value is the better whole-file number.

## Limitations

- The human labels judge whole texts; no corpus here labels a text's hardest passage, so the measurement cannot show that a maximum finds the *right* peak, only how it relates to overall difficulty and how stable it is.
- CLEAR and OneStop are educational and news prose; vernier's target, technical Markdown, has lists, tables and labels they lack. The repository corpus covers that side only for stability and artifacts, not validity.
- CLEAR excerpts are short (median 8 sentences, 177 words): there the maximum, p90 and windows are close to the whole text; OneStop's 550–820-word texts separate them.
- OneStop levels were made by rewriting, mostly by splitting sentences and simpler words, which favours exactly the length-based formulas.
- The parsed subset is 300 short CLEAR excerpts (2968 sentences), so its CIs are about ±0.11 wide, and it says nothing about length effects.

## Rerun

Copy `document-aggregates/` to `.sdd/d001-agg/` (its `Cargo.toml` finds vernier at `../..`) and run `./run.sh` there inside `devenv shell`; it fetches the data, checks out commit ecabef0 as `.sdd/d001-corpus`, and writes every table of `results/` into `out/`.
The surface part takes minutes; the parsed subset needs `ORT_DYLIB_PATH` and took about three hours on a heavily loaded machine (0.2–0.55 sentences/s).
