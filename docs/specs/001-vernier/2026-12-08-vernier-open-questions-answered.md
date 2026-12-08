# Delta 001 — open questions answered (2026-12-08)

**Subject:** the eight `[NEEDS CLARIFICATION]` markers of [delta 001](history/delta-001-document-worst-case.md) (three in its Definitions, five under *Open questions for the user*), with the user's answers of 2026-12-08.
**Evidence:** literature (quoted below with URLs) and a measurement on three corpora, [measurements/document-aggregates.md](measurements/document-aggregates.md), whose programs and generated tables are in [measurements/document-aggregates/](measurements/document-aggregates/).
**Method in one line:** every candidate answer was scored on *validity* (does it order texts as humans judge their difficulty?), *reliability* (do two halves of a text agree?) and *diagnosis* (does it name one place to fix, free of label and metadata artifacts?).

## What delta 001 is (summary)

Spec 001's `analyze` prints, per file, *whole-file* values: Flesch Reading Ease (FRE), Flesch-Kincaid Grade (FKGL) and Gunning Fog from the file's total counts, the average sentence length, the pooled mean dependency distance (MDD), the nominalization ratio over all words, and a count of passive constructions.
The user, approving the spec on 2026-09-30, asked for a diagnosis of the whole document whose value is "by default the highest complexity found, not the average".
Delta 001 therefore reports, per file and metric, the value and position of the *worst sentence*, with the whole-file value beside it:

```text
tests/fixtures/long.md: 2 prose spans, 37 words
  metric                    worst              at    whole file
  Flesch-Kincaid Grade      13.02              3:20  6.12
  sentence length           30                 3:20  12.33
  ...
```

Its evidence ([measurements/document-worst-case.md](measurements/document-worst-case.md), the 56 Markdown files of commit ecabef0): the median whole-file FKGL is 8.7, the median file's hardest sentence of at least 8 words reaches 19.0.
It left eight questions open, each with a fallback; the user answered on 2026-12-08:

| # | Marker (delta text) | Fallback | User, 2026-12-08 |
|---|---|---|---|
| F | which sentences are candidates for the worst FRE/FKGL/Fog/nominalization ratio (Definitions) | ≥ 8 words, no flag | "decide with scientific rigor" |
| W | whole-file values stay beside the worst? (Definitions) | yes, own column | **yes** (firm) |
| P | passive voice: file count or the worst sentence's count? (Definitions) | count | ticked "worst sentence's count", "use scientific rigor" |
| 1 | a selectable aggregate, e.g. `--aggregate worst\|mean\|p90`? | no flag | **yes**, "but keep a sane default (worst is the main value, whole-file beside it)"; asked "wouldn't a percentile be the more scientific method here?" |
| 2 | `check` ends each file with its worst value per broken rule? | no | ticked, "use scientific rigor" |
| 3 | a 90th-percentile column? | no | asked for it, see 1 |
| 4 | unit of the three readability scores: sentence, paragraph or ~100-word window? | sentence | picked sentence, asked "what does scientific rigor propose?" |
| 5 | one worst value per metric over all files of a run? | no | ticked, "use scientific rigor" |

## Verdict

| # | Answer | Strength of evidence | Departs from the user's pick? |
|---|---|---|---|
| 4 | **Worst ~100-word passage** for FRE, FKGL, Fog and the nominalization ratio; worst **sentence** for sentence length and the syntactic metrics | strong: better on OneStop for all four (every CI above 0), on CLEAR for FRE and the nominalization ratio, a tie for FKGL and Fog; the formulas' own design | **yes** (sentence → passage for four metrics); fallback if overruled: sentence |
| F | **No floor** once the unit is a passage; if sentences stay: **≥ 8 words** | strong for "not ≥ 4, not terminator"; ≥ 8 vs ≥ 10 is a close call | — |
| 1 | **`--aggregate worst\|p90`, default `worst`**; no `mean` | worst stays default on diagnosis grounds, not validity (stated plainly below) | narrows the example list (no `mean`) |
| 3 | **No fixed p90 column**; p90 through the flag | equal to the worst in 25–30 of 56 repository files | — |
| W | **Keep** the whole-file column | strongest: the best predictor of human difficulty for every metric | — |
| P | **Count stays, with the number of sentences holding one**; not the worst sentence's count | moderate (300 parsed excerpts): the worst sentence's count is 0, 1 or 2 in 94 % of excerpts and is beaten by the share of sentences with a passive, Δρ +0.118 [+0.062, +0.172] | **yes** |
| 2 | **Yes**, in `check`'s `text` format only, after a file's diagnostics | argument + diagnostic counts | — |
| 5 | **Yes**, a run block in `analyze` (text and JSON) and a last line in `check` text, by the same fold | argument + M6's monoid laws | — |

Two answers depart from the user's pick (4 and P); they need the user's confirmation.

---

## 4. The unit of the readability scores: a passage of about 100 words

**Recommendation.** Take the worst FRE, FKGL, Fog and nominalization ratio over *passages*: from each sentence of a file, the shortest run of consecutive sentences of that file that holds at least 100 words (a sliding window, crossing paragraph and heading boundaries); a sentence from which the rest of the file holds fewer than 100 words starts no passage (an earlier passage covers it); a file of fewer than 100 words is one passage, the whole file.
Keep the *sentence* as the unit of sentence length, MDD, tree depth, subordinate clauses and center-embedding, which are defined per sentence and are `check`'s rules.

**Reason.**
1. *The formulas were built for 100-word samples.* DuBay, *The Principles of Readability* (2004, https://files.eric.ed.gov/fulltext/ED490073.pdf): Flesch's Reading Ease "used only two variables, the number of syllables and the number of sentences for each 100-word sample"; Gunning's Fog "uses two variables, average sentence length and the number of words with more than two syllables for each 100 words"; Sherman found "individual writers are remarkably consistent in their average sentence lengths. This consistency was to become the basis for the validity of using samples of a text rather than the whole thing".
2. *On one sentence the formulas measure its length.* Over sentences of ≥ 8 words, a sentence's FKGL correlates with its word count at Spearman 0.74–0.79 (repository, OneStopEnglish, CLEAR), Fog 0.74–0.76; the worst FKGL sentence is the file's longest sentence in 35 of 56 repository files and 73 % of CLEAR excerpts. Sentence length is already its own row.
3. *Sentence-level readability is weak in the literature.* Vajjala & Meurers (EACL 2014, https://aclanthology.org/E14-1031.pdf): "In comparison to the document-level model, which … had a correlation of 0.92, the sentence-level model achieves only a correlation of 0.4." Schumacher et al. (EMNLP 2016, https://arxiv.org/abs/1606.08425): "the very notion of readability at the sentence level may depend on context as well as word- and sentence-level features".
4. *Measured, passages beat or tie sentences as the unit of the peak* on both human criteria (CLEAR: Spearman ρ with teachers' difficulty scores for 4724 excerpts; OneStopEnglish: how often the worst value orders the 3 levels of 189 articles correctly, texts cut to equal length; paired bootstrap 95 % CIs of passage minus sentence):

   | metric | worst sentence (≥ 8 w): ρ / accuracy | worst passage (sliding): ρ / accuracy | Δρ CLEAR | Δ accuracy OneStop |
   |---|---|---|---|---|
   | FKGL | 0.532 / 0.886 | 0.541 / 0.945 | [−0.003, +0.022] | [+0.029, +0.088] |
   | FRE | 0.528 / 0.750 | 0.565 / 0.919 | [+0.026, +0.048] | [+0.122, +0.227] |
   | Fog | 0.523 / 0.859 | 0.531 / 0.942 | [−0.003, +0.019] | [+0.054, +0.118] |
   | nominalization ratio | 0.376 / 0.519 | 0.453 / 0.681 | [+0.064, +0.090] | [+0.116, +0.215] |

   Non-overlapping 100-word windows score alike (FKGL 0.553 / 0.925) and are the most reliable peak on the repository (split-half 0.86 against 0.76 for the worst sentence).
5. *A ratio needs a word base.* Corpus linguistics reports such features as rates over a fixed number of words: Coh-Metrix, e.g. "Agentless passive voice density, incidence", gives "how many syntactic structures there are per 1,000 words in the text" (https://files.eric.ed.gov/fulltext/EJ1366102.pdf); Nini's tagger, replicating Biber (1988), gives "the frequency per 100 tokens for all the linguistic variables" (https://corpus.bfsu.edu.cn/MATv1.2Manual.pdf.pdf). An 8-word sentence with one nominalization has a ratio of 0.125, seven times the repository's median whole-file 0.018.
6. *It removes the floor problem and dilutes the metadata artifact* (question F): a passage holds ≥ 100 words, so a one-word label cannot be a worst value; the audits' `**Severity:** … **Tags:** …` paragraph *is* the worst sentence's nominalization ratio in all 25 audits without a floor and in 6 with the 8-word floor; as a passage it is diluted, not removed: the worst nominalization passage contains it in 20 of the 25 short audits, but deleting the paragraph moves that passage's ratio by at most 0.028 (median 0.009) and the worst passage's FKGL by at most 0.12.

**Why sliding, not cut from the file's start:** a passage starts at every sentence, so adding a line at the top does not shift every window; its position is a sentence's; validity is close (FKGL ρ 0.541 vs 0.553, accuracy 0.945 vs 0.925; no paired test between the two).
**Why not paragraphs:** the worst unit measured for every metric (FKGL ρ 0.438, Δ against the worst sentence [−0.111, −0.076]); paragraphs range from one-word list items to 150-word blocks.

**What the user gives up:** one-sentence precision for these four rows. A passage spans a median 7 sentences (108 words) in the repository; it points to a paragraph-sized place, while the sentence-length row and `check`'s diagnostics still name single sentences. A sentence of ≥ 100 words is a passage by itself: spec.md's 142-word sentence stays the worst FKGL (55.83) as a passage.

**Minimal example** (repository, FKGL, the worst value per file):

| file | whole file | worst sentence | worst passage |
|---|---:|---:|---:|
| docs/HANDOVER.md | 8.08 | 30.8 at 110:137 (74 words) | 18.6 at 109:165 (3 sentences, 131 words) |
| research/metrics.md | 8.36 | 32.3 at 127:5 (57 words) | 20.1 at 33:5 (3 sentences, 121 words) |
| median over the 56 files | 8.66 | 19.02 | 11.45 |

**Alternatives.** Sentence with a floor (the user's pick; the fallback if this is overruled; see F). Paragraph (rejected, above). Non-overlapping windows (equal validity, unstable under edits).

**Delta changes.** Definitions: a new entry *Passage* (the definition above; position = its first sentence's first character); *Worst sentence of a metric* becomes *Worst unit of a metric*, the unit being a passage for FRE, FKGL, Fog and the nominalization ratio and a sentence for the rest; the worst FRE, FKGL and Fog are the M2 scores of the passage's summed counts (M6 criterion 3); a worst ratio of 0 still names no place. The reason `no sentence of 8 words or more` and M6 criterion 4's 8-word case go. M6 criterion 2's laws hold over a file's passages (passages never cross files). JSON: a passage metric also carries `end_line`/`end_column`, as diagnostics do, since its extent is not one sentence. M6 criterion 8's example (`long.md`, 37 words) becomes one passage, so its worst FRE/FKGL/Fog equal the whole-file values at `3:1`; M6 should add a fixture of more than 100 words where they differ. The Non-Goal "SHALL NOT take the readability scores' worst value over paragraphs or windows" becomes "… over a single sentence or a paragraph".

---

## F. Which sentences are candidates (the floor)

**Recommendation.** With passages (answer 4): **no floor**; the question disappears for FRE, FKGL, Fog and the nominalization ratio, and sentence length needs none (a short sentence cannot be the longest).
If the user keeps sentences: **at least 8 words, fixed, no flag** (the fallback).

**Reason (sentence unit).** Measured on CLEAR (ρ with difficulty) and OneStopEnglish (ordering accuracy, equal length), paired 95 % CIs against ≥ 8:

| floor | FRE ρ / acc | FKGL ρ / acc | nominalization ρ | repository: worst on ≤ 3 words (FRE) / on metadata (FRE, nom.) | sentences excluded, repository |
|---|---|---|---|---|---|
| none | 0.451 / 0.699 | 0.528 / 0.869 | 0.353 | 12 / 13, 25 | 0 % |
| ≥ 4 | 0.483 / 0.714 (Δρ [−0.054, −0.034]) | 0.533 / 0.883 | 0.353 (Δρ [−0.035, −0.012]) | 0 / 13, 25 | 9 % |
| **≥ 8** | **0.528 / 0.750** | **0.532 / 0.886** | **0.376** | **0 / 2, 6** | **25 %** |
| ≥ 10 | 0.537 / 0.757 (Δρ [+0.003, +0.014]) | 0.532 / 0.888 (Δρ [−0.001, +0.001]) | 0.390 (Δρ [+0.004, +0.021]) | 0 / 0, 0 | 32 % |
| ≥ 12 | 0.541 / 0.774 | 0.529 / 0.886 | 0.406 | 0 / 0, 0 | 41 % |
| terminator `.?!` | 0.451 / 0.702 | 0.528 / 0.876 | 0.352 | 8 / 0, 0 | 12 % |

- ≥ 4 is measurably worse than ≥ 8 for FRE, Fog and the nominalization ratio, and keeps the metadata paragraph as the worst ratio in all 25 audits.
- A terminator alone keeps one-word worst cases (`Done.`, 8 files) and loses unterminated list items.
- Above 8 the gain is small (FRE +0.008 ρ, nothing for FKGL/Fog) while each step excludes 7–8 % more sentences; the user asked for "the highest complexity found", and excluding a third of the sentences works against that.

**Delta changes.** With passages: delete the marker and the candidate sentence for the four ratio scores. With sentences: delete the marker, keep "the sentences of at least 8 words".

---

## 1 and 3. The main value, the `--aggregate` flag and the 90th percentile

**Recommendation.** The main value stays the **worst** (the maximum; for FRE the minimum), with its position, and the whole-file value beside it.
Add **`--aggregate worst|p90`** to `analyze`, default `worst`: `p90` shows the 90th percentile (nearest rank, in the hard direction: FRE's 10th) of each sentence metric's candidate units in the `worst` column's place, with `-` under `at`.
No `mean`; no fixed p90 column.

**"Wouldn't a percentile be the more scientific method?"** It depends on the question asked, and the measurement separates three:

| question | best aggregate | evidence |
|---|---|---|
| How hard is this document overall? | the **whole-file value** (or the sentence mean, nearly identical) | best for every metric: FKGL ρ 0.553, accuracy 0.981, against the worst sentence's 0.532 / 0.886 (Δ accuracy [+0.068, +0.123]) |
| Where is its hardest part? | the **worst** (maximum) | the only aggregate that is one place a writer can fix; it is what `check` already judges |
| How hard is its hard part, comparably across files of different length? | **p90** | on the repository the maximum grows with length (FKGL sentences: ρ with sentence count 0.43), p90 does not (0.03); OneStop accuracy above the maximum (Δ [+0.022, +0.079]) |

The user's stated goal, a diagnosis whose value is "the highest complexity found", is the second question, so `worst` stays the default; the whole-file column answers the first, and the flag the third.

**Reason for the default, plainly:** on validity alone the evidence argues for the average, not for any tail value: no maximum or percentile beats the whole-file value. On CLEAR (median 177 words, so a passage is close to the whole) the worst passage ties it (FKGL 0.541–0.553 vs 0.553, FRE 0.565 vs 0.560); on OneStop every tail value falls below it (FKGL worst passage 0.945, p90 of sentences 0.937, worst sentence 0.886, whole file 0.981). The worst is kept as the main value for diagnosis, and because its known weakness is handled:
the maximum is "the least robust" statistic, but "if extreme values are real (not measurement errors), and of real consequence … outliers … are important"; "if outliers have little or no impact on actual outcomes … robust alternatives should be used, such as other quantiles: the 10th and 90th percentiles" (https://en.wikipedia.org/wiki/Sample_maximum_and_minimum).
A real hard passage is of real consequence to the reader who meets it; the measurement errors, one-word labels and metadata, are what the passage unit (or the 8-word floor) removes.

**Why no fixed p90 column (question 3):** with nearest rank, p90 equals the worst whenever a file has at most 9 candidates: 25 of the 56 repository files (sentences of ≥ 8 words) or 30 (passages); 3643 of 4724 CLEAR excerpts. A fixed column would repeat the worst in half the files; it differs only in long files (gates.md: FKGL passage p90 16.9 against worst 50.2).
**Why no `mean`:** the sentence mean and the whole-file value are nearly one number (Spearman across texts 0.95–0.99 on CLEAR and OneStop, 0.79–0.96 on the repository); the whole-file column already shows it.

**Minimal example.**

gates.md at commit ecabef0 (185 sentences, 179 passages), FKGL with passages as the unit (values from the measurement):

```text
$ vernier analyze docs/specs/001-vernier/gates.md
  metric                    worst   at     whole file
  Flesch-Kincaid Grade      50.20   168:5  9.95
$ vernier analyze --aggregate p90 docs/specs/001-vernier/gates.md
  metric                    p90     at     whole file
  Flesch-Kincaid Grade      16.90   -      9.95
```

The worst is one 127-word sentence (a passage by itself); p90 says that the hardest tenth of the file's passages reaches grade 16.9.

**Alternatives.** p90 as the default (robust and length-neutral, but names no place, and equals the worst in half the files); mean as the default (most valid for overall difficulty, but it is the "average" the user rejected, and the whole-file column carries it); a fixed p90 column (redundant in short files); no flag (the fallback; the user asked for one).

**Delta changes.** Delete the Non-Goals "SHALL NOT offer a choice of document aggregate" and "SHALL NOT report percentiles"; add a criterion for `--aggregate worst|p90` (`analyze` only; `check` always judges the worst, as its exit code does), its header (`p90` instead of `worst`), its `at` (`-`) and its JSON (`p90` in place of `worst`, `line`/`column` `null`, and the run's chosen aggregate named at the top level). Questions 1 and 3 close.

---

## W. Whole-file values stay beside the worst

**Recommendation.** Keep them, in their own column (the user's firm answer; the fallback).

**Reason.** They are the best-validated numbers vernier prints: for every metric, the whole-file value orders texts by human difficulty at least as well as any worst value and clearly better on OneStop (worst sentence → worst passage → whole file, OneStop accuracy: FKGL 0.886 → 0.945 → 0.981; FRE 0.750 → 0.919 → 0.970; nominalization ratio 0.519 → 0.681 → 0.742), as the literature leads one to expect: the formulas were built on pooled 100-word samples (DuBay, answer 4), and document-level models outperform sentence-level ones (0.92 against 0.4, Vajjala & Meurers, answer 4).
Without them, a reader sees only the peak and cannot tell a uniformly hard file from an easy file with one bad sentence: gates.md's worst FKGL is 50.2, its whole-file value 9.95.

**Delta changes.** Delete the marker; the table stays as drafted.

---

## P. Passive voice: the file's count, with the sentences that hold one

**Recommendation.** Keep the whole-file count (the fallback), and show beside it how many parsed sentences hold a passive, `7 (in 6 of 21 sentences)` (README.md at ecabef0, [document-worst-case.md](measurements/document-worst-case.md), *Parse coverage and pooled values*); do **not** report the worst sentence's count.

**Reason.** On a random sample of 300 CLEAR excerpts (seed 20261208; 2968 sentences, all parsed with M3b's model; [measurement](measurements/document-aggregates.md) section 5):
- 81.3 % of parsed sentences have no passive and 15.3 % have one; the worst sentence's count is 0, 1 or 2 in 283 of 300 excerpts (94 %). Such a maximum sorts documents into about three tied groups.
- Spearman with difficulty (95 % CI): share of sentences with a passive 0.374 [0.266, 0.478]; file count 0.293 [0.175, 0.406]; rate per 100 words 0.289 [0.174, 0.396]; worst passage's count 0.259 [0.148, 0.379]; worst sentence's count 0.256 [0.143, 0.370].
- Paired: the share beats the worst sentence's count (Δρ +0.118 [+0.062, +0.172]) and the file count (+0.081 [+0.041, +0.124]); the file count and the worst sentence's count do not differ (+0.037 [−0.014, +0.084]).
- The share is free of length (ρ with words −0.020), which matters because the repository's files run from 12 to 4921 words; a raw count grows with length (CLEAR's excerpts, all 140–200 words, cannot show this).
- Showing "in N of M sentences" beside the count thus puts the best-measured passive aggregate on screen without dropping M3's count; the worst sentence's count adds nothing that the file count lacks.
- Rates are the convention for such features (Coh-Metrix "incidence" per 1,000 words; Biber-style "frequency per 100 tokens", quoted in answer 4).

**Alternatives.** The worst sentence's count (the user's tick; rejected above); a rate per 100 words (equal validity, less readable than "6 of 21 sentences"); the worst passage's count (ρ 0.259, no better than the worst sentence's); the share alone as the value (the most valid, but it replaces M3's count, which the user did not ask to drop).

**Delta changes.** Delete the marker; the passive row's whole-file cell reads `7 (in 6 of 21 sentences)` (the parsed sentences); JSON keeps `passives` and adds `sentences_with_passive`.

---

## 2. `check` ends each flagged file with its worst values

**Recommendation.** Yes, in the `text` format only: after a file's diagnostics, when it has at least one, one line naming, for each broken rule, the worst value, its position and the maximum:

```text
tests/fixtures/long.md: worst sentence length 30 at 3:20 (max 25)
docs/specs/001-vernier/spec.md: worst sentence length 142 at 213:3 (max 25)
```

(several broken rules join on one line with `; `). `compact` and JSON stay as drafted.

**Reason.**
- Diagnostics bury the document's verdict in long files: on the repository, `check` flags 408 sentences in 47 of 56 files (sentences over 25 words alone), a median of 3 per file, up to 79; 22 files have 5 or more.
- Linters pair per-item messages with per-file totals: ESLint's JSON gives every file `"errorCount"`, `"warningCount"` beside its messages (https://eslint.org/docs/latest/use/formatters/).
- It costs no new computation: the values are M6's worst values of the rule metrics, so the line agrees with `analyze` by construction (a law M6 can test: the line's value equals `analyze`'s worst for that metric).
- `compact` is one line per diagnostic, `path:line:col: code: message`, a format editors and CI parse line by line; a summary line would break it. JSON already carries the file metrics.
- A clean file prints nothing, as before.

**Alternatives.** No line (the fallback; the verdict stays implicit); a line for every file (noise on clean files); also in `compact` (breaks its contract).

**Delta changes.** Delete the Non-Goal "THE `check` command SHALL NOT print a per-file summary…"; add an M6 criterion for the line's format, its placement and its equality with `analyze`'s worst.

---

## 5. A worst value over all files of a run

**Recommendation.** Yes. When `analyze` is given two or more files, it ends with a run block in the same four columns, `at` reading `PATH:LINE:COL`, and the whole-run value from the summed counts; JSON gains a top-level `run` object with the same metric shapes plus `path`. `check`'s `text` format ends with the same kind of line as answer 2, over the run, when two or more files were checked and at least one was flagged.

**Reason.**
- In a docs tree it names the one place to start: over the repository's 56 files the worst FKGL, Fog and sentence length are all one sentence, `docs/specs/001-vernier/spec.md:213:3` (142 words, FKGL 55.83), as a sentence and as a passage.
- It is the same fold one level up. M6 already makes `Option<Worst>` a monoid (none the identity, associative, a tie keeping the first); folding the files' worsts in argument order therefore equals the worst over all candidates of all files, whatever the grouping, and a tie keeps the first file. Passages never cross files, so this holds for them too. The whole-run values are sums of counts, also a monoid (M2's scores, MDD's Σ distance and Σ dependencies, the nominalization counts).
- CI logs are read from the bottom; the last line is the run's verdict.
- Caveat for the flag: p90 is not a monoid over per-file results; a run's p90 needs every unit's value of the run (cheap in memory for a CLI). A run's worst nominalization ratio can be a tiny file (here `tests/fixtures/nominal.md`, 14 words, 0.286), as it can be within a file.

**Alternatives.** Each file alone (the fallback; the reader scans N tables); a run block in JSON only (text users lose it).

**Delta changes.** Delete the Non-Goal "THE tool SHALL NOT report a worst value over all files of a run"; add M6 criteria for the run block (text, JSON) and `check`'s run line, and a property test: the run's worst equals the fold of the files' worsts and the worst over the concatenated candidates.

---

## Assumptions and limits

1. The human criteria judge *overall* difficulty; no corpus here labels a text's hardest passage. Validity numbers show how a peak relates to overall difficulty, not that it finds the right peak.
2. CLEAR (grades 3–12 excerpts, CC BY-NC-SA 4.0) and OneStopEnglish (news rewritten for learners, CC BY-SA 4.0) are not technical Markdown; the repository corpus covers that side only for stability and artifacts. Data was used locally and not committed.
3. CLEAR excerpts are short (median 177 words), so maximum, p90 and passages lie close together there; OneStop's 550–820-word texts separate them.
4. The parsed sample for passive voice is 300 CLEAR excerpts (2968 sentences); its CIs are about ±0.11 wide.
5. The sliding passages' split-half reliability was measured differently from the other units and is not compared.

## What happens next

The user confirms the two departures (4: passages for four metrics; P: no worst-sentence passive count). Then the delta's markers are replaced as listed under each *Delta changes*, its Non-Goals carriers removed or rewritten, and M6 planned from the result.
